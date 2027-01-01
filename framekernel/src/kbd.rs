//! The keyboard, as the kernel lends it (ADR-0022 I1, I2, I4, I5 and I7; TASKS item 289, K3): its
//! interrupt, its thread, one object for each loan, the lender and `keyboard_read`.
//!
//! **Who holds what.**
//! - [`CORE`] is the keyboard's core and the decoder (`keyboard.rs`, `ps2.rs`), under one lock that
//!   is only ever taken with interrupts off. The interrupt handler, the read, both lenders, the
//!   display's way back, a program's end and the thread each take it for one short section. They
//!   know a loan by its number, and its holder by its process ID.
//! - [`RECORD`] is the thread's record of the keyboard's present loan: its number and its object
//!   (I2, P11). The lender writes it in the same section that begins the loan. The thread takes it
//!   out when its loan ends; a loan that begins before that round takes the ended loan's record out
//!   itself, and closes and drops it once its locks are released ([`close_record`]). The interrupt
//!   handler never takes or drops a reference (ADR-0022 I2, Amendment 1). Lock order: [`RECORD`],
//!   then [`CORE`].
//!
//! **The screen's loan is in the core too** (I4, Amendment 2; TASKS item 427), from the first step
//! of its lender to its end: whose it is, whether the screen has been given, and what ended it
//! first. So the chord ends the screen's loan whoever has the keyboard, and the keyboard is lent
//! only to the process that has the screen. The process's own flag is set in the hold in which that
//! record goes out ([`end_screen`]).
//!
//! **The thread** wakes when a key was queued, a chord was pressed or a loan ended. In one section
//! it finds the loan that ended, and sets the present object's `readable` from the queue's state
//! (I1, I7). After the section it wakes the object's waiters, raises an ended loan's `readable` once
//! and drops its record, takes the display back from a process the chord escaped from, and says so
//! on the console. It never prints a key (KB9).
//!
//! **The capability** (I1): until VNBF manifests carry capabilities, a process may be lent the
//! keyboard only if the kernel gave it the right to it (`Process::let_keyboard`), which only two places
//! do, right where they lend: the boot proof, and in the package's kernel the one that starts the program
//! a person types into (ADR-0021 Amendment 2, P3; TASKS item 444). That grant is a stand-in for the
//! manifest's declaration.
#![forbid(unsafe_code)]

use core::fmt::Write as _;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use intuence_abi::{Error, Handle, rights, signals};
use intuence_frame::objref::ObjectRef;
use intuence_frame::sync::SpinLock;
use intuence_frame::sync::ports::Source;

use crate::cpu::{self, CpuIndex, without_interrupts};
use crate::handles::Need;
use crate::ipc::{Object, note_cross_cpu_wakes};
use crate::keyboard::{
    CAPACITY, Cause, EVENT_BYTES, Event, Keyboard, Kind, NotBegun, Over, Read, Refused, Write,
};
use crate::port::Ports;
use crate::process::Process;
use crate::ps2::Decoder;
use crate::wait::{KernelThreads, WaitQueue};

/// The keyboard's core and the decoder, under one lock taken only with interrupts off.
struct Core {
    keyboard: Keyboard<CAPACITY>,
    decoder: Decoder,
}

static CORE: SpinLock<Core> = SpinLock::new(Core {
    keyboard: Keyboard::new(),
    decoder: Decoder::new(),
});

/// The thread's record of the present loan.
struct Present {
    loan: u64,
    object: ObjectRef<KeyboardObject>,
}

static RECORD: SpinLock<Option<Present>> = SpinLock::new(None);

/// The thread sleeps here until there is work.
static WAKE: WaitQueue = WaitQueue::new();
/// There is work for the thread.
static WORK: AtomicBool = AtomicBool::new(false);
/// The keyboard is up: routed, its thread running and its interrupt on.
static UP: AtomicBool = AtomicBool::new(false);
/// Bytes the controller gave in IRQ 1's handler: one in each.
static IRQS: AtomicU64 = AtomicU64::new(0);

/// One loan's object (I1): what a keyboard handle names. Its `readable` is raised by the thread's
/// round once an event is queued for the present loan, and lowered by a read that leaves nothing,
/// so it can be 0 with events queued until that round, or while the keyboard proof holds the
/// rounds. It is raised for good at its loan's end, by the round or by the next loan's lend.
pub(crate) struct KeyboardObject {
    loan: u64,
    signals: AtomicU32,
    waiters: WaitQueue,
    source: Source<Ports>,
}

impl KeyboardObject {
    /// Its signals now.
    pub(crate) fn signals(&self) -> u32 {
        self.signals.load(Ordering::Acquire)
    }

    /// The threads waiting on it.
    pub(crate) const fn waiters(&self) -> &WaitQueue {
        &self.waiters
    }

    /// The bindings armed on it.
    pub(crate) const fn source(&self) -> &Source<Ports> {
        &self.source
    }

    /// Its loan's number.
    pub(crate) const fn loan(&self) -> u64 {
        self.loan
    }

    /// Sets `readable` to `on`, under [`CORE`]'s lock so that every setter's order is the lock's,
    /// or once its record is out of [`RECORD`] ([`close_record`]): true if it was raised now, and
    /// its waiters must be woken once the lock is released.
    fn store_readable(&self, on: bool) -> bool {
        let old = self
            .signals
            .swap(if on { signals::READABLE } else { 0 }, Ordering::AcqRel);
        on && old & signals::READABLE == 0
    }

    /// Lowers `readable`, under [`CORE`]'s lock: a read left nothing for it. Never a raise, so there
    /// is nobody to wake.
    fn lower_readable(&self) {
        self.signals.store(0, Ordering::Release);
    }

    /// Wakes its waiters and fires its bindings: with no lock held, as every waker does.
    fn notify(&self) {
        note_cross_cpu_wakes(self.waiters.wake_all());
        self.source.deliver(&KernelThreads, || self.signals());
    }
}

/// The keyboard object `handle` names in `caller`'s table, if the handle meets `need`.
fn object_of(
    caller: &Process,
    handle: Handle,
    need: Need,
) -> Result<ObjectRef<KeyboardObject>, Error> {
    without_interrupts(|| match caller.handles.lock().get(handle, need)? {
        (Object::Keyboard(object), _) => Ok(object.clone()),
        _ => Err(Error::WrongType),
    })
}

/// A byte the controller gave in IRQ 1's handler (`i8042.rs`, I5), at `time` microseconds of the
/// monotonic clock: through the decoder into the core, under its lock. True if the keyboard's
/// thread was woken for it, so that the handler asks for a reschedule. Only the handler calls it
/// (the names gate).
pub(crate) fn from_controller(byte: u8, time: u64) -> bool {
    IRQS.fetch_add(1, Ordering::Relaxed);
    let wrote = {
        let core = &mut *CORE.lock();
        crate::keystroke::write_byte(&mut core.decoder, &mut core.keyboard, byte, time)
    };
    if matches!(wrote, Some(Write::Queued | Write::Chord(_))) {
        WORK.store(true, Ordering::Release);
        WAKE.wake_one()
    } else {
        false
    }
}

/// Tells the thread there is work.
fn poke() {
    WORK.store(true, Ordering::Release);
    let _ = WAKE.wake_one();
}

/// The keyboard proof holds the thread's rounds off (TASKS item 289's U1), so that a read can come
/// before the round that follows it: only [`hold_thread`] sets it, under [`RECORD`]'s lock.
static HELD: AtomicBool = AtomicBool::new(false);

/// The keyboard's thread (I2, I4).
extern "sysv64" fn thread(_: u64) -> ! {
    loop {
        WAKE.wait_until(|| WORK.load(Ordering::Acquire) && !HELD.load(Ordering::Acquire));
        WORK.store(false, Ordering::Release);
        serve();
    }
}

/// Holds the thread's rounds off (`true`), or lets them go and wakes the thread (`false`): for the
/// keyboard proof alone (the names gate), which shows that a read made before the thread's round
/// loses no wake-up. Set under [`RECORD`]'s lock, which a round holds while it reads the state. A
/// round that took the lock first has read its state before this returns, but it may still wake
/// waiters, close a record and take the display back after that. Every later round waits for the
/// release, its work kept.
pub(crate) fn hold_thread(held: bool) {
    without_interrupts(|| {
        let _record = RECORD.lock();
        HELD.store(held, Ordering::Release);
    });
    if !held {
        let _ = WAKE.wake_one();
    }
}

/// A record whose loan has ended, out of [`RECORD`] (I1): its object's `readable` is raised for
/// good, and its waiters woken if that raised it. Nothing lowers it after, since a read lowers it
/// only while its loan is the present one. Called with no lock held.
fn close_record(over: Present) {
    if over.object.store_readable(true) {
        over.object.notify();
    }
}

/// One round of the thread's work.
fn serve() {
    let round = without_interrupts(|| {
        let mut record = RECORD.lock();
        if HELD.load(Ordering::Acquire) {
            // The keyboard proof holds the rounds off: this one's work waits for the release.
            WORK.store(true, Ordering::Release);
            return None;
        }
        let core = &mut *CORE.lock();
        let notice = core.keyboard.take_notice();
        let present = core.keyboard.present().map(|p| p.number);
        let ended = if record.as_ref().is_some_and(|r| Some(r.loan) != present) {
            record.take()
        } else {
            None
        };
        let raised = record.as_ref().and_then(|r| {
            r.object
                .store_readable(core.keyboard.readable(r.loan))
                .then(|| r.object.clone())
        });
        Some((notice, ended, raised))
    });
    let Some((notice, ended, raised)) = round else {
        return;
    };
    if let Some(object) = raised {
        object.notify();
    }
    if let Some(over) = ended {
        close_record(over);
    }
    match notice {
        Some(Some(holder)) => {
            crate::display::escaped(holder);
            // Something else can have ended the loan first with its record still in: then the process has no
            // mark, and the line is true because the program itself has ended. No other cause leaves a record.
            say(format_args!(
                "the secure attention key: process {holder}'s loan ended, and it is lent nothing more in this boot"
            ));
            ESCAPES_SAID.fetch_add(1, Ordering::Release);
        }
        Some(None) => {
            say(format_args!("the secure attention key: nothing was lent"));
            ESCAPES_SAID.fetch_add(1, Ordering::Release);
        }
        None => {}
    }
}

/// The secure attention keys whose line the thread has written, one for each notice of the core's.
pub(crate) static ESCAPES_SAID: AtomicU64 = AtomicU64::new(0);

/// How long [`wait_for_lines`] waits, in seconds.
const LINES_SECONDS: u64 = 10;

/// Waits until the thread has written the secure attention key's lines that were promised when the
/// core was asked ([`WhatEnded::lines`]). The holder learns that its loan ended before that line is
/// written, so whoever writes about a loan's end waits here first, and both lines stay whole. If
/// the thread has not written them after ten seconds, the caller goes on: a line that is written
/// into another is better than one that is never written.
pub(crate) fn wait_for_lines(lines: u64, tsc_hz: u64) {
    crate::sched::yield_until(
        || ESCAPES_SAID.load(Ordering::Acquire) >= lines,
        tsc_hz,
        LINES_SECONDS,
    );
}

/// The secure attention key's lines promised so far in this boot, for [`wait_for_lines`]: for a caller that
/// is not asking what ended a loan ([`what_ended`]).
pub(crate) fn lines_promised() -> u64 {
    without_interrupts(|| CORE.lock().keyboard.notices())
}

/// What the record says if a key was queued while the keyboard was lent to nobody: where a loan was to
/// begin ([`lend_keyboard`]), and at the keyboard's check's last question ([`nothing_is_left`]). It names
/// no key, no number and no program.
pub(crate) const KEY_WAITING: &str =
    "a key was still waiting while nobody had the keyboard: keyboard failed";

fn say(line: core::fmt::Arguments<'_>) {
    let _ = writeln!(
        crate::sched::here_console(),
        "intuence-kernel: keyboard: {line}"
    );
}

/// Why the keyboard was not lent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotLent {
    /// No keyboard is up on this machine.
    NoKeyboard,
    /// The process was not granted it (I1).
    NotGranted,
    /// The core refused: escaped, without the screen (KB2), lent already, a key still queued from
    /// before, or out of loan numbers.
    Refused(Refused),
    /// The kernel has no memory for the object, or the process no room for the handle.
    Failed(Error),
}

impl core::fmt::Display for NotLent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoKeyboard => f.write_str("not supported: no keyboard is up"),
            Self::NotGranted => f.write_str("refused: the process was not granted the keyboard"),
            Self::Refused(Refused::Escaped) => {
                f.write_str("refused: the secure attention key ended its loan in this boot")
            }
            Self::Refused(Refused::NoDisplay) => {
                f.write_str("refused: the process does not hold the display")
            }
            Self::Refused(Refused::Lent) => f.write_str("refused: it is lent already"),
            Self::Refused(Refused::KeyWaiting) => {
                f.write_str("refused: a key was still waiting while nobody had it")
            }
            Self::Refused(Refused::Exhausted) => f.write_str("refused: no loan number is left"),
            Self::Failed(e) => write!(f, "failed: {e:?}"),
        }
    }
}

/// The first step of the screen's lender (`handover.rs`): `leave` takes the screen from the console,
/// and the record of loan `loan` to `process` goes into the core, all in one hold of its lock. Only
/// `display.rs` calls this, [`give_screen`] and [`end_screen`] (the names gate).
///
/// # Errors
///
/// [`NotBegun`], with nothing changed.
pub(crate) fn begin_screen<E>(
    loan: u64,
    process: &Process,
    leave: impl FnOnce() -> Result<(), E>,
) -> Result<(), NotBegun<E>> {
    without_interrupts(|| {
        CORE.lock()
            .keyboard
            .begin_screen(loan, process.id(), process.escaped(), leave)
    })
}

/// The last question of the screen's lender: loan `loan`'s record is there, and nothing has ended
/// it. Then the screen counts as given.
pub(crate) fn give_screen(loan: u64) -> bool {
    without_interrupts(|| CORE.lock().keyboard.give_screen(loan))
}

/// Whether the secure attention key ended a loan of `process`'s in this boot (I4): the record or the
/// process's own flag says so, both read in one hold of the lock. For the screen's lender, whose loan
/// was over early. The flag alone would not do: another processor can have closed the loan, and be on
/// its way to the hold in which the record goes out and the flag is set.
pub(crate) fn is_escaped(process: &Process) -> bool {
    without_interrupts(|| {
        let core = CORE.lock();
        core.keyboard.is_escaped(process.id(), process.escaped())
    })
}

/// Loan `loan` of the screen is over (KB1, I4), before its way back begins. In one hold of the
/// core's lock its record goes out, the keyboard's loan ends, and its `holder` is flagged if the
/// secure attention key ended the loan first. `gave_back`: the program closed its handle itself.
///
/// The clock is read in that hold too, for the loan's end ([`last_end`]). The handler reads a key's time
/// before it takes the lock, and the clock never gives less than it gave before. So no key that was
/// queued for this loan has a later time.
pub(crate) fn end_screen(loan: u64, holder: Option<&Process>, gave_back: bool) {
    let keys = without_interrupts(|| {
        let core = &mut *CORE.lock();
        let now = crate::time::monotonic_nanos() / 1_000;
        core.keyboard.end_screen(loan, gave_back, now, || {
            if let Some(process) = holder {
                process.set_escaped();
            }
        })
    });
    if keys {
        poke();
    }
}

/// The core was told of a program's end ([`tell_of_end`]). `Process::close_out` asks for one, so
/// that no place where a process ends can leave it out.
#[must_use = "`Process::close_out` takes it"]
pub(crate) struct ToldOfEnd(());

/// The last thread of the process `id` has just been counted out (I4), or the kernel has given the process
/// up before its first (`Process::give_up`). Called in the same section with interrupts off, so that nothing on this processor comes between the two. If the process has
/// the screen and nothing ended that loan before, its end did. Only `process.rs` calls it (the names
/// gate).
pub(crate) fn tell_of_end(id: u64) -> ToldOfEnd {
    without_interrupts(|| CORE.lock().keyboard.program_ended(id));
    ToldOfEnd(())
}

/// What the core says of a process's loan of the screen ([`what_ended`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WhatEnded {
    /// What ended it first; [`Cause::Running`] while nothing has. Once it says anything else it
    /// never changes. `None` if the core knows nothing of a loan of this process's: it had none, or
    /// another loan has ended since.
    pub cause: Option<Cause>,
    /// The secure attention key's lines promised so far in this boot, for [`wait_for_lines`]. The
    /// key can have come after something else had ended the loan, and it writes its line then too.
    pub lines: u64,
}

/// What ended the screen's loan of the process `id`, asked in one hold of the lock. For the boot
/// proofs that judge a program by its end (the names gate).
pub(crate) fn what_ended(id: u64) -> WhatEnded {
    without_interrupts(|| {
        let keyboard = &CORE.lock().keyboard;
        WhatEnded {
            cause: keyboard.cause_of(id),
            lines: keyboard.notices(),
        }
    })
}

/// The last loan of the screen that is over, with the time of its end. For the keyboard's check alone
/// (the names gate), which holds every key that a program got against it (ADR-0013 Amendment 7, F1).
/// It asks once the program's loan is over and before the next one begins.
pub(crate) fn last_end() -> Option<Over> {
    without_interrupts(|| CORE.lock().keyboard.last_over())
}

/// How many keys were still queued when a loan of the keyboard was to begin: 0 unless the kernel has
/// failed ([`Refused::KeyWaiting`]). For the keyboard's check alone (the names gate).
pub(crate) fn keys_left_waiting() -> usize {
    without_interrupts(|| CORE.lock().keyboard.keys_left_waiting())
}

/// Whether the keyboard is lent to nobody and no key is queued, both asked in one hold of the lock (I2;
/// TASKS item 429): the last question of the keyboard's check, so that no program after it can be lent a
/// queue with somebody else's key in it.
pub(crate) fn nothing_is_left() -> bool {
    without_interrupts(|| {
        let keyboard = &CORE.lock().keyboard;
        keyboard.present().is_none() && keyboard.queued() == 0
    })
}

/// Whether a key counts as down: its press came, and its release has not. The keyboard's check waits for
/// the release between two tries.
pub(crate) fn a_key_is_down() -> bool {
    without_interrupts(|| CORE.lock().keyboard.a_key_is_down())
}

/// Lends the keyboard to `process` (I1, I2): a new loan, its object, and a handle in the process's
/// table with `read` and `wait` alone. Only a process that was granted the keyboard, and that
/// has the screen, is lent it. Everything but the grant is asked in the one section in which the
/// loan begins, so nothing can end the screen's loan between the question and the answer (KB2).
///
/// If a key was still queued though nobody had the keyboard, the kernel has failed. The keyboard is not
/// lent, and the line that says so ([`KEY_WAITING`]) is written here for every lender, once both locks
/// are released: the interrupt handler takes the core's, and a line on the serial port is slow.
///
/// # Errors
///
/// [`NotLent`].
pub(crate) fn lend_keyboard(process: &ObjectRef<Process>) -> Result<Handle, NotLent> {
    // Given once, and for good, so it can be asked outside the section.
    if !process.may_hold_keyboard() {
        return Err(NotLent::NotGranted);
    }
    let (loan, object, replaced) = without_interrupts(|| {
        let mut record = RECORD.lock();
        let core = &mut *CORE.lock();
        if !UP.load(Ordering::Acquire) {
            return Err(NotLent::NoKeyboard);
        }
        let loan = core
            .keyboard
            .begin_loan(process.id(), process.escaped())
            .map_err(NotLent::Refused)?;
        let object = KeyboardObject {
            loan: loan.number,
            signals: AtomicU32::new(0),
            waiters: WaitQueue::new(),
            source: Source::new(),
        };
        match ObjectRef::try_new(object) {
            // A record still here is of a loan that has ended (a loan begins only when none is
            // present) and that the thread has not yet had a round for: it is closed here (U1).
            Ok(object) => Ok((
                loan.number,
                object.clone(),
                record.replace(Present {
                    loan: loan.number,
                    object,
                }),
            )),
            Err(_) => {
                let _ = core.keyboard.end_loan(loan.number);
                Err(NotLent::Failed(Error::NoMemory))
            }
        }
    })
    .inspect_err(|why| {
        if *why == NotLent::Refused(Refused::KeyWaiting) {
            say(format_args!("{KEY_WAITING}"));
        }
    })?;
    if let Some(over) = replaced {
        close_record(over);
    }
    // If the loan has ended since, the handle says so at its first use, as any handle does whose
    // loan ends.
    process
        .grant(Object::Keyboard(object), rights::KEYBOARD)
        .map_err(|e| {
            end(loan);
            NotLent::Failed(e)
        })
}

/// Ends loan `loan`, if it is still the present one, and tells the thread.
fn end(loan: u64) {
    if without_interrupts(|| CORE.lock().keyboard.end_loan(loan)) {
        poke();
    }
}

/// A process closed a handle to loan `loan`'s object (I2).
pub(crate) fn closed(loan: u64) {
    end(loan);
}

/// `keyboard_read`'s core (I1): up to `capacity` events of the handle's loan, as the bytes that a
/// program reads. The answer is how many events there are, and their bytes, which lie in the
/// caller's `bytes`. The events are taken under the keyboard's lock into this frame's buffer, and
/// become bytes here once the lock is released, so that no event leaves the keyboard's files
/// (ADR-0021 Amendment 2, P6). The caller copies the bytes out after: a copy can fault (KB10, S11).
///
/// The system call alone calls it (the names gate).
pub(crate) fn read_key_bytes<'b>(
    caller: &Process,
    handle: Handle,
    need: Need,
    capacity: usize,
    bytes: &'b mut [u8; EVENT_BYTES * CAPACITY],
) -> Result<(usize, &'b [u8]), Error> {
    let mut taken = [Event {
        time: 0,
        usage: 0,
        kind: Kind::Released,
        modifiers: 0,
        dropped_before: false,
    }; CAPACITY];
    let room = taken.get_mut(..capacity).ok_or(Error::InvalidArgs)?;
    let n = read(caller, handle, need, room)?;
    let filled = bytes.get_mut(..EVENT_BYTES * n).ok_or(Error::Fault)?;
    let (chunks, _) = filled.as_chunks_mut::<EVENT_BYTES>();
    for (chunk, event) in chunks.iter_mut().zip(&taken) {
        *chunk = event.to_bytes();
    }
    Ok((n, filled))
}

/// Up to `out.len()` events of the handle's loan, taken under the lock, with the object's `readable`
/// lowered if nothing is left.
///
/// A read only ever lowers `readable` (U1). Every raise is the thread's or the next loan's: each
/// change that can raise it (an event queued, a loan's end) wakes the thread, whose round raises it
/// and wakes the waiters, and a loan that begins before that round closes the ended loan's record
/// itself ([`close_record`]). A read that raised it would wake nobody, and the round would then
/// find it raised already and wake nobody either: a waiter would sleep with events queued, or with
/// its loan ended. So the system call wakes no one, and sends no processor an interrupt.
fn read(caller: &Process, handle: Handle, need: Need, out: &mut [Event]) -> Result<usize, Error> {
    let object = object_of(caller, handle, need)?;
    let read = without_interrupts(|| {
        let core = &mut *CORE.lock();
        let read = core.keyboard.read(object.loan, out);
        if !core.keyboard.readable(object.loan) {
            object.lower_readable();
        }
        read
    });
    match read {
        Read::Events(n) => Ok(n),
        Read::ShouldWait => Err(Error::ShouldWait),
        Read::LoanEnded => Err(Error::LoanEnded),
    }
}

/// Starts the keyboard on the boot processor, whose x2APIC ID is `apic` (I5): the handler is
/// registered, IRQ 1 routed to it, the thread started there, and the controller's interrupt turned
/// on. Says what it did on `com1`; false if any step failed on a machine whose controller answered.
pub(crate) fn start(com1: &mut crate::console::Console, apic: u32) -> bool {
    if !crate::i8042::present() {
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: not supported: no i8042 controller answered"
        );
        return true;
    }
    if intuence_frame::irq::register(cpu::KEYBOARD_VECTOR, crate::i8042::on_interrupt).is_err() {
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: its vector is taken: keyboard failed"
        );
        return false;
    }
    let route = match crate::irq::route_keyboard(apic) {
        Ok(route) => route,
        Err(why) => {
            let _ = writeln!(
                com1,
                "intuence-kernel: keyboard: not supported: IRQ 1 is not routed: {why}"
            );
            return true;
        }
    };
    if crate::sched::spawn(CpuIndex::BOOT, thread, 0).is_err() {
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: its thread did not start: keyboard failed"
        );
        return false;
    }
    let enabled = crate::i8042::enable_interrupt();
    let on = enabled.is_ok();
    UP.store(on, Ordering::Release);
    let config = match enabled {
        Ok(b) | Err(Some(b)) => b,
        Err(None) => 0xFF,
    };
    let _ = writeln!(
        com1,
        "intuence-kernel: keyboard: IRQ 1 {route} to vector {:#x} on the boot processor; its thread started; the controller's configuration read back {config:#04x}{}",
        cpu::KEYBOARD_VECTOR,
        if on {
            " (interrupt and translation on)"
        } else {
            ", the interrupt or translation is not on: keyboard failed"
        }
    );
    on
}

/// Whether the keyboard is up.
pub(crate) fn up() -> bool {
    UP.load(Ordering::Acquire)
}

/// The keyboard is lent to nobody for the rest of the boot: its proof failed, or could not check what
/// it is for (ADR-0013 R2 and Amendment 7). A loan that is open ends. In one hold of the lock, as the
/// lender asks and begins in one, so that no loan can begin after it.
pub(crate) fn withhold() {
    let ended = without_interrupts(|| {
        let core = &mut *CORE.lock();
        UP.store(false, Ordering::Release);
        core.keyboard
            .present()
            .is_some_and(|loan| core.keyboard.end_loan(loan.number))
    });
    if ended {
        poke();
    }
}

/// No loan is open or recorded, neither the keyboard's nor the screen's, so no mark names a process: as
/// before the first lend, or after a loan's end (the coordinating session's ruling on Q12).
pub(crate) fn quiet() -> bool {
    without_interrupts(|| {
        let record = RECORD.lock();
        let core = CORE.lock();
        record.is_none() && core.keyboard.present().is_none() && core.keyboard.screen().is_none()
    })
}

/// Bytes the handler took (counts only, KB9).
pub(crate) fn bytes() -> u64 {
    IRQS.load(Ordering::Relaxed)
}
