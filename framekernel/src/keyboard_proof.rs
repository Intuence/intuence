//! Boot proof of the keyboard (ADR-0022 I1, I2, I4, I5; TASKS item 289, K3): the controller's interrupt on
//! the boot processor, the keyboard's thread, and `tests/kernel/typed-keys`, which the kernel carries in its
//! image, lent the display and the keyboard.
//!
//! - **The lender's refusals** (I1, KB2): a process that holds the display and was not granted the keyboard
//!   is refused it; so is one granted it that does not hold the display; and a launch whose keyboard entry is
//!   not a keyboard's loan fails, and the console has the screen again.
//! - **The loan:** the program finds the keyboard in its start record with `read` and `wait` alone. Its first
//!   `keyboard_read` answers `should_wait`, and the handle can be neither copied nor sent. When the display is
//!   taken back, the keyboard is too: the program's wait ends, its read answers `loan_ended`, and it says so.
//!   After that it is lent neither the display nor the keyboard again (it has ended).
//! - **A read before the thread's round** ([`before_round`]) loses no wake-up.
//!
//! **If a person presses keys meanwhile** (ADR-0013 Amendment 7; TASKS item 429), that spoils what these cases
//! expect, and it is no fault. So a case in which the controller gave a byte is no pass. It is run again once the
//! keys are up, and the cases have [`NEW_TRIES`] new tries together. If keys came in the last one too, the check is
//! "not checked", and the keyboard is lent to nobody in that boot. **A key excuses only what a key can cause:** one
//! that is waiting at a program's first read, one that a program hears later, and a loan or a hand-over that the
//! secure attention key ended, if the kernel has marked that process. Everything else fails at once. So does a key
//! that was not that program's own to get, which is asked of every key that any program got, in every try. The rules
//! are in `keyboard_rules.rs`. This file says of each thing on which side it stands ([`Try::must`],
//! [`Try::unless_a_key`]).
//!
//! No boot of the project's own types anything here but the typed build's, and every other's log must say 0 bytes and
//! no new try. **The typed build** (`--cfg intuence_typed_keys`, which `cargo xtask boot-typed-keys` gives) is typed
//! into with QEMU's `sendkey`: at some of these cases, as a person would who doesn't know of them, and then a fixed
//! sequence, a key held across a new loan and the secure attention key, in steps of its own (`typed.rs`). Before every
//! case a key chooses the boot, and in three of them the kernel then stops as planted (TASKS item 420). For two of those
//! this build alone sets the mark of `typed_text.rs`. That is all the flag changes: the interrupt, the decoder, the queue
//! and the read are the same code in both builds. xtask's `typed_keys.rs` lists the files that may name it.
//!
//! A machine with no i8042, or whose IRQ 1 cannot be routed, says so, and has nothing to prove; so does one
//! whose display cannot be lent, since the keys follow the display (KB2), and a boot without randomness, which
//! launches nothing. If the proof fails, the keyboard is lent to nobody in that boot (ADR-0013 R2).
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::fmt::{self, Write};

use intuence_abi::start::role;
use intuence_abi::{Error, Handle, ObjectType, rights};
use intuence_frame::objref::ObjectRef;

use crate::bootproof::Tally;
use crate::console::{Console, LENDING};
use crate::cpu::CpuIndex;
use crate::display::{self, BACK_SECONDS};
use crate::handles::Need;
use crate::ipc::{self, Object};
use crate::kbd::{self, NotLent};
use crate::keyboard::{Cause, Over, Refused};
use crate::keyboard_rules::{
    self, ASK_SECONDS, Came, Judged, NEW_TRIES, Nothing, REST_SECONDS, Seen,
};
use crate::launch::{self, Given, ProgramLimits};
use crate::lending::State;
use crate::process::{BOOT_PROOF_PRINCIPAL, Ending, Limits, MemoryLimits, ObjectLimits, Process};
use crate::program::TYPED_KEYS;
use crate::{memory, sched};

#[cfg(intuence_typed_keys)]
mod typed;

/// Every build but the typed one: nobody is asked to type, there are no further steps, nobody asks for the keyboard after
/// a check that has not passed, and no program draws, so each has the same limits.
#[cfg(not(intuence_typed_keys))]
mod typed {
    use super::{Launched, RUN};
    use crate::console::Console;
    use crate::cpu::CpuIndex;
    use crate::launch::ProgramLimits;
    use crate::process::Process;

    pub(super) fn limits(_: &[&[u8]]) -> &'static ProgramLimits {
        &RUN
    }

    pub(super) const fn before_the_cases(
        _: &mut Console,
        _: &Process,
        _: CpuIndex,
        _: u64,
    ) -> bool {
        true
    }

    pub(super) const fn before_the_first_read(_: u32, _: u64) {}

    pub(super) const fn after_the_first_read(_: u32, _: u64) {}

    pub(super) const fn before_the_round(_: u32, _: &Launched<'_>, _: u64) {}

    pub(super) const fn steps(_: &mut Console, _: &Process, _: CpuIndex, _: u64) -> bool {
        true
    }

    pub(super) const fn lent_to_nobody(_: &mut Console, _: u64) -> bool {
        true
    }
}

#[cfg(intuence_alpha)]
use crate::alpha::first_page;

/// The alpha alone has pages: there its first one is drawn while the check waits for the keys.
#[cfg(not(intuence_alpha))]
const fn first_page(_: Tally, _: bool) {}

// The program's constants (`tests/kernel/typed-keys/src/main.rs`), copied.
/// Its tag for "ready": its first read, the copy and the send are done.
const READY: u32 = 0x5245_4144;
/// Its tag for "the loan ended", with its waits in the high half.
const ENDED: u32 = 0x454E_4445;
/// Its exit code once the loan has ended and it is let go.
const LET_GO: u64 = 0x474F_4E45;
/// Its tag for "it read", with 1 if the read answered as its argument expects (TASKS item 289's U1).
const TOOK: u32 = 0x544F_4F4B;
/// Its tag for "its binding fired", with 1 if it did.
const WOKEN: u32 = 0x574F_4B45;
/// Its argument for one read that answers loan_ended before the keyboard thread's round.
const BEFORE_END: &[u8] = b"before-end";

/// Bytes of one event, as `keyboard_read` writes it.
const EVENT: usize = crate::keyboard::EVENT_BYTES;

/// Seconds the program may take to start, and to end once told.
const PATIENCE: u64 = 30;

/// What the launcher holds: its end of each program's BOOTSTRAP.
const LAUNCHER: Limits = Limits {
    handles: 4,
    channels: 4,
    message_bytes: 64,
    debug_calls: false,
    memory: MemoryLimits::NONE,
    // The one event it makes: the keyboard entry of the launch that names no loan.
    objects: ObjectLimits {
        events: 1,
        ..ObjectLimits::NONE
    },
    // It never runs (ADR-0005 G5, G6).
    threads: 0,
    children: 0,
};

/// What the program is given (ADR-0005 G6): its five start handles and a port, room for many events' messages,
/// the developer calls, since it reports what its record holds, one port with one binding, and one thread. It may
/// map nothing. In the typed build the one launch whose program draws has limits of its own ([`typed::limits`]).
/// The keyboard is no limit: [`launch`] gives the right to it where it is lent.
const RUN: ProgramLimits = ProgramLimits {
    limits: Limits {
        handles: 8,
        channels: 0,
        message_bytes: 4096,
        debug_calls: true,
        memory: MemoryLimits::NONE,
        objects: ObjectLimits {
            events: 0,
            ports: 1,
            bindings: 1,
            bindings_per_port: 1,
        },
        threads: 1,
        children: 0,
    },
    stack_pages: 8,
};

/// A process the kernel lends to and never runs: room for the one handle it may be lent, and the right to the
/// keyboard if `keyboard` says so.
fn holder(keyboard: bool) -> Option<ObjectRef<Process>> {
    let limits = Limits {
        handles: 2,
        ..LAUNCHER
    };
    let holder = Process::proof(limits, (0, 0), BOOT_PROOF_PRINCIPAL)?;
    if keyboard {
        holder.let_keyboard();
    }
    ObjectRef::try_new(holder).ok()
}

/// The console has the screen, and may lend it again.
fn with_the_console() -> bool {
    LENDING.state() == State::Console
}

fn verdict(ok: bool) -> &'static str {
    if ok { "" } else { ": keyboard failed" }
}

/// What the program said over its channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Heard {
    /// A tag, and its value.
    Tag(u32, u32),
    /// An event, as `keyboard_read` wrote it.
    Key([u8; EVENT]),
    /// A message of another length.
    Other(usize),
}

/// A launched program, and the launcher's end of its channel.
struct Launched<'a> {
    process: ObjectRef<Process>,
    launcher: &'a Process,
    end: Handle,
}

impl Launched<'_> {
    /// The next thing it said, if it has said one.
    fn heard(&self) -> Option<Heard> {
        let Ok(ipc::Read::Message { bytes, .. }) =
            ipc::channel_read(&self.launcher.handles, self.end, Need::NOTHING, EVENT, 0)
        else {
            return None;
        };
        Some(match bytes.len() {
            8 => {
                let word = u64::from_le_bytes(bytes.as_slice().try_into().ok()?);
                Heard::Tag(word as u32, (word >> 32) as u32)
            }
            EVENT => Heard::Key(bytes.as_slice().try_into().ok()?),
            n => Heard::Other(n),
        })
    }

    /// Waits until it says `tag`, or ends, collecting the events it sends meanwhile: the tag's value.
    fn until(
        &self,
        tag: u32,
        keys: &mut Vec<[u8; EVENT]>,
        others: &Cell<usize>,
        tsc_hz: u64,
    ) -> Option<u32> {
        let found = Cell::new(None);
        let keys = RefCell::new(keys);
        let done = || {
            while found.get().is_none() {
                match self.heard() {
                    Some(Heard::Tag(t, value)) if t == tag => found.set(Some(value)),
                    Some(Heard::Key(key)) => keys.borrow_mut().push(key),
                    Some(Heard::Tag(..) | Heard::Other(_)) => others.set(others.get() + 1),
                    None => break,
                }
            }
            found.get().is_some() || self.process.ending().is_some()
        };
        sched::yield_until(done, tsc_hz, PATIENCE);
        let _ = done();
        found.get()
    }

    /// Whether the secure attention key ended its loan of the screen first: the kernel's own mark, and the only thing
    /// that makes an early end the key's (ADR-0013 Amendment 7, F1).
    fn escaped(&self) -> bool {
        kbd::what_ended(self.process.id()).cause == Some(Cause::KeysCame)
    }

    /// Writes it one message, its word to read: false if the write failed.
    fn tell(&self) -> bool {
        let l = self.launcher;
        let word = Vec::from([0; 8]);
        ipc::channel_write(
            &l.handles,
            &l.account,
            l.identity(),
            self.end,
            Need::NOTHING,
            word,
            &[],
            Need::NOTHING,
        )
        .is_ok()
    }

    /// Lets it go: the launcher's end of its channel is closed, which it waits for once its loan has ended.
    /// How it ended, and whether the console has the screen.
    fn let_go(self, tsc_hz: u64) -> (Option<Ending>, bool) {
        let _ = ipc::handle_close(self.launcher, self.end, Need::NOTHING);
        let over = || self.process.ending().is_some() && with_the_console();
        sched::yield_until(over, tsc_hz, BACK_SECONDS);
        if !with_the_console() {
            let _ = display::recall();
            sched::yield_until(with_the_console, tsc_hz, BACK_SECONDS);
        }
        (self.process.ending(), with_the_console())
    }
}

/// Why the program was not launched: a lender's own answer, where one refused it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NotLaunched {
    /// The display was not lent to it.
    Display(display::NotLent),
    /// The keyboard was not, after the display was.
    Keyboard(NotLent),
    /// The launch failed otherwise.
    Launch(Error),
}

impl NotLaunched {
    /// Whether the secure attention key did it, and nothing failed by itself as well.
    const fn by_a_key(self) -> bool {
        matches!(
            self,
            Self::Display(display::NotLent::Escaped { step_failed: false })
                | Self::Keyboard(NotLent::Refused(Refused::Escaped))
        )
    }
}

impl fmt::Display for NotLaunched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Display(why) => write!(f, "it was not lent the display: {why}"),
            Self::Keyboard(why) => write!(f, "it was not lent the keyboard: {why}"),
            Self::Launch(error) => write!(f, "its launch failed with {error:?}"),
        }
    }
}

/// What gives the program its keyboard entry.
type GiveKeys<'a> = dyn Fn(&ObjectRef<Process>) -> Result<Handle, NotLent> + 'a;

/// Launches the program from `launcher` on `cpu`, lent the display, given the keyboard by `keys`, and
/// given `args`.
fn launch<'a>(
    com1: &Console,
    launcher: &'a Process,
    keys: &GiveKeys<'_>,
    args: &[&[u8]],
    cpu: CpuIndex,
) -> Result<Launched<'a>, NotLaunched> {
    let (theirs, ours) = ipc::create_channel(&launcher.account).map_err(NotLaunched::Launch)?;
    let end = launcher
        .grant(Object::Channel(ours), rights::CHANNEL)
        .map_err(NotLaunched::Launch)?;
    // What a lender answered: the launch itself carries an error of the system calls and no more.
    let refused = Cell::new(None);
    let screen = |child: &ObjectRef<Process>| {
        display::lend_display(child, com1).map_err(|why| {
            refused.set(Some(NotLaunched::Display(why)));
            Error::NotSupported
        })
    };
    let board = |child: &ObjectRef<Process>| {
        // The right and the loan are given in one place, so no constant that somebody copies gives the right.
        child.let_keyboard();
        keys(child).map_err(|why| {
            refused.set(Some(NotLaunched::Keyboard(why)));
            Error::AccessDenied
        })
    };
    let given = Given {
        bootstrap: Some(theirs),
        directory: None,
        display: Some(&screen),
        keyboard: Some(&board),
        image: None,
        args,
        env: &[],
    };
    let launched = launch::load_program(launcher, &TYPED_KEYS, typed::limits(args))
        .and_then(|loaded| launch::start_program(loaded, given, cpu));
    match launched {
        Ok(launched) => Ok(Launched {
            process: launched.process,
            launcher,
            end,
        }),
        Err(error) => {
            let _ = ipc::handle_close(launcher, end, Need::NOTHING);
            Err(refused.get().unwrap_or(NotLaunched::Launch(error)))
        }
    }
}

/// What the program must report of its start record, and then of its first read, its copy and its send, if nobody
/// presses a key.
fn reports() -> Vec<u64> {
    reports_with(Error::ShouldWait.raw())
}

/// The same with `first`, the status of its first read.
fn reports_with(first: i64) -> Vec<u64> {
    let entry = |role: u32, object: ObjectType, rights: u32| {
        [
            u64::from(role) << 32 | object as u64,
            u64::from(rights) | 1 << 32,
        ]
    };
    let mut all = Vec::from([
        entry(role::SELF_PROCESS, ObjectType::Process, rights::PROCESS),
        entry(role::SELF_THREAD, ObjectType::Thread, rights::THREAD),
        entry(role::BOOTSTRAP, ObjectType::Channel, rights::CHANNEL),
        entry(role::DISPLAY, ObjectType::MemoryObject, rights::MAP),
        entry(role::KEYBOARD, ObjectType::Keyboard, rights::KEYBOARD),
    ])
    .concat();
    let denied = Error::AccessDenied.raw();
    all.extend([first, denied, denied].map(|status| status as u64));
    all
}

// ------------------------------------------------------------------ one try of a case, and its judgement

/// One try of a case, while it runs (ADR-0013 Amendment 7): what it runs with, and what it has shown so far.
struct Try<'a> {
    com1: &'a mut Console,
    launcher: &'a Process,
    cpu: CpuIndex,
    tsc_hz: u64,
    /// The new tries that are left for all cases together.
    left: u32,
    /// The controller's bytes before this try's first loan.
    bytes: u64,
    /// Something is wrong that no key can cause.
    fault: bool,
    /// Something is wrong that a key can cause.
    by_a_key: bool,
    /// The first program that was not launched, and why.
    missing: Option<(&'static str, NotLaunched)>,
}

impl<'a> Try<'a> {
    /// The new tries that there have been.
    const fn tried_again(&self) -> u32 {
        NEW_TRIES.saturating_sub(self.left)
    }

    /// Something that no key can change: if it does not hold, the check has failed. Returns `holds`.
    fn must(&mut self, holds: bool) -> bool {
        self.fault |= !holds;
        holds
    }

    /// Something that a key can change: if it does not hold and `a_key_did` that, the case is run again, if a byte
    /// came, and has failed if none did. If no key did it, the check has failed. Returns `holds`.
    fn unless_a_key(&mut self, holds: bool, a_key_did: bool) -> bool {
        if a_key_did {
            self.by_a_key |= !holds;
        } else {
            self.fault |= !holds;
        }
        holds
    }

    /// The check has failed, whatever else this try shows, and the record says by `what`.
    fn fails(&mut self, what: fmt::Arguments<'_>) {
        self.fault = true;
        kbd::wait_for_lines(kbd::lines_promised(), self.tsc_hz);
        let _ = writeln!(
            self.com1,
            "intuence-kernel: keyboard: {what}{}",
            verdict(false)
        );
    }

    /// Launches the program as `who`, given the keyboard by `keys`, and given `args`. `None` if it was not launched,
    /// which this try has then been told.
    fn launched(
        &mut self,
        who: &'static str,
        keys: &GiveKeys<'_>,
        args: &[&[u8]],
    ) -> Option<Launched<'a>> {
        match launch(self.com1, self.launcher, keys, args, self.cpu) {
            Ok(program) => Some(program),
            Err(why) => {
                self.not_launched(who, why);
                None
            }
        }
    }

    /// `who` was not launched, which the record says if the case fails.
    fn not_launched(&mut self, who: &'static str, why: NotLaunched) {
        self.not_lent(why);
        self.missing.get_or_insert((who, why));
    }

    /// A process was not lent what it was to have. That is excused if the secure attention key alone did it. The
    /// console must have the screen again all the same, in time.
    fn not_lent(&mut self, why: NotLaunched) {
        self.unless_a_key(false, why.by_a_key());
        if why == NotLaunched::Display(display::NotLent::Escaped { step_failed: true }) {
            self.fails(format_args!(
                "a step of lending the screen failed by itself"
            ));
        }
        self.console_is_back();
    }

    /// Waits for the console to have the screen again.
    fn console_is_back(&mut self) {
        sched::yield_until(with_the_console, self.tsc_hz, BACK_SECONDS);
        if !with_the_console() {
            self.fails(format_args!(
                "the console did not get the screen back within {BACK_SECONDS} s"
            ));
        }
    }

    /// Whether `program` found in its start record what it must, was told to wait by its first read, and was refused
    /// the copy and the send of its handle. A key can have been waiting at that read, or the secure attention key can
    /// have ended the loan by then. Nothing else may differ.
    fn reported(&mut self, program: &Launched<'_>) -> bool {
        let got = program.process.reports();
        let first = |status: i64| got == reports_with(status);
        let a_key_did = first(0) || (first(Error::LoanEnded.raw()) && program.escaped());
        self.unless_a_key(got == reports(), a_key_did)
    }

    /// The program lent to as `who` had the process ID `id` and was given `keys`, and its loan is over: each must have
    /// been its own to get, by `end`, the last end that the core had then. If one was not, the record names the rule,
    /// and nothing of the key. `who` stands in it where a case has several programs.
    fn own_keys(&mut self, who: Option<&str>, id: u64, keys: &[[u8; EVENT]], end: Option<Over>) {
        match (keyboard_rules::broken(id, keys, end), who) {
            (Some(rule), Some(who)) => self.fails(format_args!("{who}: {rule}")),
            (Some(rule), None) => self.fails(format_args!("{rule}")),
            (None, _) => {}
        }
    }

    /// Judges the try, once it has looked at everything, and writes what the record says of it: `words`, with what
    /// closes a line of theirs, if the case is judged. If it is not, only that keys came (N3).
    fn judged(&mut self, words: impl FnOnce(&mut Console, &'static str)) -> Judged {
        // Whoever was to be lent a queue with somebody's key in it has said so already ([`kbd::KEY_WAITING`]).
        self.must(kbd::keys_left_waiting() == 0);
        // The thread's line on the secure attention key first, whole.
        kbd::wait_for_lines(kbd::lines_promised(), self.tsc_hz);
        let judged = keyboard_rules::judge(
            Seen {
                fault: self.fault,
                by_a_key: self.by_a_key,
                byte_came: kbd::bytes() != self.bytes,
            },
            self.left,
        );
        match judged {
            Judged::Passed | Judged::Failed => {
                let verdict = verdict(judged == Judged::Passed);
                if let Some((who, why)) = self.missing {
                    let _ = writeln!(
                        self.com1,
                        "intuence-kernel: keyboard: {who} was not launched: {why}{verdict}"
                    );
                }
                words(self.com1, verdict);
            }
            Judged::Again => {
                let _ = writeln!(
                    self.com1,
                    "intuence-kernel: keyboard: keys came during this check, so it is tried again ({} of {NEW_TRIES})",
                    self.tried_again() + 1
                );
            }
            Judged::NotChecked => {
                let _ = writeln!(
                    self.com1,
                    "intuence-kernel: keyboard: not checked, because keys came in the last try too"
                );
            }
        }
        judged
    }
}

/// Between two tries: waits until the keys are up and nothing comes ([`keyboard_rules::at_rest`]), [`REST_SECONDS`]
/// at the most. In the alpha its first page is there meanwhile, with the marks of `tally`, since lending had cleared
/// the screen, and after [`ASK_SECONDS`] it asks the person to let go of all keys.
fn rest(tally: Tally, tsc_hz: u64) {
    let now = || crate::time::monotonic_nanos() / 1_000;
    let last = Cell::new((kbd::bytes(), now()));
    let at_rest = || {
        let ((bytes, since), came) = (last.get(), kbd::bytes());
        if came != bytes {
            last.set((came, now()));
            return false;
        }
        keyboard_rules::at_rest(now().saturating_sub(since), kbd::a_key_is_down())
    };
    first_page(tally, false);
    sched::yield_until(at_rest, tsc_hz, ASK_SECONDS);
    if !at_rest() {
        first_page(tally, true);
        sched::yield_until(at_rest, tsc_hz, REST_SECONDS - ASK_SECONDS);
        first_page(tally, false);
    }
}

// ------------------------------------------------------------------ the proof's cases

/// The lender's refusals (I1, KB2).
fn refused(run: &mut Try<'_>) -> Judged {
    let (launcher, tsc_hz) = (run.launcher, run.tsc_hz);
    // A process that holds the display and was not granted the keyboard.
    let (ungranted, not_lent) = holder(false).map_or((false, None), |p| {
        let screen = display::lend_display(&p, run.com1);
        let refused = kbd::lend_keyboard(&p);
        let _ = display::recall();
        match screen {
            Ok(_) => run.console_is_back(),
            Err(why) => run.not_lent(NotLaunched::Display(why)),
        }
        (refused == Err(NotLent::NotGranted), screen.err())
    });
    run.must(ungranted);
    let ungranted = ungranted && not_lent.is_none();
    // A process granted the keyboard that does not hold the display.
    let undisplayed = holder(true)
        .is_some_and(|p| kbd::lend_keyboard(&p) == Err(NotLent::Refused(Refused::NoDisplay)));
    run.must(undisplayed);
    // A launch whose keyboard entry is an event's handle, not a keyboard's loan (S13). It is typed-keys' own
    // image through the same `start_program` path, with a real start record: Q12's reason for a second
    // program, that the script interpreter takes no start record, is met by a Rust image (the coordinating
    // session's ruling on Q12). It fails with wrong_type before the child's first instruction. No loan is
    // made and the mark does not move. The child's handles are gone (the event is ours alone again), as are
    // its memory and the launcher's end of its channel.
    // The launcher's table grows at its first handle, the end `launch` grants it, and keeps that room once
    // the end is closed (272 bytes: four slots and the free list). That room is the launcher's, which
    // `prove`'s own count takes back with it, so it is made before this count: a handle granted and closed.
    let warmed = ipc::create_channel(&launcher.account).is_ok_and(|(theirs, ours)| {
        drop(theirs);
        launcher
            .grant(Object::Channel(ours), rights::CHANNEL)
            .is_ok_and(|end| ipc::handle_close(launcher, end, Need::NOTHING).is_ok())
    });
    ipc::reap_closed();
    let handles = launcher.handle_count();
    // Settled first and again before the compare, as `prove` does around every case (TASKS item 67).
    let settled_before = sched::settle(tsc_hz).is_ok();
    let before = memory::stats();
    let (failed, quiet, alone) = match crate::event::Event::create(&launcher.account) {
        Ok(mut event) => {
            let not_a_loan = |child: &ObjectRef<Process>| {
                child
                    .grant(Object::Event(event.clone()), rights::EVENT)
                    .map_err(NotLent::Failed)
            };
            let failed = launch(run.com1, launcher, &not_a_loan, &[], run.cpu)
                .map(|program| program.let_go(tsc_hz))
                .err();
            sched::yield_until(with_the_console, tsc_hz, BACK_SECONDS);
            ipc::reap_closed();
            let settled = sched::settle(tsc_hz).is_ok();
            let quiet = kbd::quiet();
            (
                failed,
                quiet,
                settled && ObjectRef::get_mut(&mut event).is_some(),
            )
        }
        Err(error) => (Some(NotLaunched::Launch(error)), kbd::quiet(), false),
    };
    let wrong_type = failed == Some(NotLaunched::Launch(Error::WrongType));
    let console = with_the_console();
    let same = || {
        memory::stats().map(|(h, f)| (h.bytes_in_use, f))
            == before.map(|(h, f)| (h.bytes_in_use, f))
    };
    let settled_after = sched::settle(tsc_hz).is_ok();
    sched::yield_until(same, tsc_hz, 2);
    let memory = warmed && settled_before && settled_after && same();
    let after = memory::stats();
    let kept = launcher.handle_count() == handles;
    match failed {
        // The one end that it must have.
        Some(NotLaunched::Launch(Error::WrongType)) => {}
        Some(why) => run.not_lent(why),
        None => _ = run.must(false),
    }
    run.must(quiet && alone && memory && kept && console);
    run.judged(|com1, verdict| {
        if let Some(why) = not_lent {
            let _ = writeln!(
                com1,
                "intuence-kernel: keyboard: the display was not lent to the process without the right: {why}"
            );
        }
        if !wrong_type {
            let _ = writeln!(
                com1,
                "intuence-kernel: keyboard: the launch ended with {failed:?}"
            );
        }
        if !memory {
            let (heap_now, frames_now) = after.map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
            let (heap_before, frames_before) = before.map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
            let _ = writeln!(
                com1,
                "intuence-kernel: keyboard: after the launch that names no loan: heap {heap_now} bytes (was {heap_before}), {frames_now} free frames (was {frames_before}); settled before {settled_before}, after {settled_after}"
            );
        }
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: refused to a process with the display and without the right: {ungranted}; to one with the right and without the display: {undisplayed}; a launch whose keyboard entry names no loan failed with wrong_type: {wrong_type}; no loan was made and the mark did not move: {quiet}; the event it was given is ours alone again: {alone}; the heap and the free frames are as they were: {memory}; so are the launcher's handles: {kept}; the console had the screen again: {console}{verdict}"
        );
    })
}

/// The program, lent the display and the keyboard, until the display is taken back.
fn lent(run: &mut Try<'_>) -> Judged {
    let (tsc_hz, again) = (run.tsc_hz, run.tried_again());
    let keyboard = |child: &ObjectRef<Process>| {
        let handle = kbd::lend_keyboard(child);
        if handle.is_ok() {
            typed::before_the_first_read(again, tsc_hz);
        }
        handle
    };
    let Some(program) = run.launched(TYPED_KEYS.name, &keyboard, &[]) else {
        return run.judged(|_, _| ());
    };
    let id = program.process.id();
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = run.must(program.until(READY, &mut keys, &others, tsc_hz).is_some());
    typed::after_the_first_read(again, tsc_hz);
    let record = run.reported(&program);
    // The display goes back, and the keys with it (KB1).
    let held = LENDING.state() == State::Lent;
    let recalled = display::recall();
    let recalled = run.unless_a_key(held && recalled, program.escaped());
    let ended = program.until(ENDED, &mut keys, &others, tsc_hz);
    let silent = run.must(ended.is_some() && others.get() == 0);
    let (ending, back) = program.let_go(tsc_hz);
    let gone = run.must(ending == Some(Ending::Exited(LET_GO)));
    run.must(back);
    run.own_keys(None, id, &keys, kbd::last_end());
    let heard_nothing = run.unless_a_key(keys.is_empty(), true);
    let waits = ended.unwrap_or(0);
    run.judged(|com1, verdict| {
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: {} was lent the display and the keyboard, with read and wait alone, and its first read was told to wait and its copy and its send of the handle refused: {}; taken back with the display, its read answered loan_ended after {} waits through wait_one and {} through a port: {}; it ended with its own code: {gone}; the console had the screen again: {back}{verdict}",
            TYPED_KEYS.name,
            ready && record,
            waits & 0xFFFF,
            waits >> 16,
            recalled && silent && heard_nothing,
        );
    })
}

/// A read before the keyboard thread's round loses no wake-up (TASKS item 289's U1, (b)), and neither does
/// the next loan's beginning before that round. Each holder arms a binding for `readable`; the thread's
/// rounds are held off; the display is taken back, which ends the keyboard's loan; and the holder's read
/// answers loan_ended before any round. The first is woken once the rounds are let go. For the second, the
/// next loan begins before any round, and that alone must wake it: the rounds are let go only after.
fn before_round(run: &mut Try<'_>) -> Judged {
    /// The three programs, as the record names them.
    const FIRST: &str = "a holder that reads before the round";
    const SECOND: &str = "a holder that reads before the next loan";
    const NEXT: &str = "the next holder";
    let tsc_hz = run.tsc_hz;
    let others = Cell::new(0);
    let took = |holder: &Launched<'_>, keys: &mut Vec<[u8; EVENT]>| {
        holder.tell() && holder.until(TOOK, keys, &others, tsc_hz) == Some(1)
    };

    let Some(first) = run.launched(FIRST, &kbd::lend_keyboard, &[BEFORE_END]) else {
        return run.judged(|_, _| ());
    };
    // Each program has a list of its own, which is judged by the end of its own loan.
    let (id, mut keys) = (first.process.id(), Vec::new());
    let ready = run.must(first.until(READY, &mut keys, &others, tsc_hz).is_some());
    typed::before_the_round(run.tried_again(), &first, tsc_hz);
    kbd::hold_thread(true);
    let recalled = run.unless_a_key(display::recall(), first.escaped());
    let took_first = run.must(took(&first, &mut keys));
    kbd::hold_thread(false);
    let woken = run.must(first.until(WOKEN, &mut keys, &others, tsc_hz) == Some(1));
    let after = ready && recalled && took_first && woken;
    let (ending, first_back) = first.let_go(tsc_hz);
    let first_gone = run.must(ending == Some(Ending::Exited(LET_GO)));
    run.own_keys(Some(FIRST), id, &keys, kbd::last_end());
    let mut heard = !keys.is_empty();

    let (mut next_loan, mut next_ended, mut gone, mut back) = (false, false, false, false);
    if let Some(second) = run.launched(SECOND, &kbd::lend_keyboard, &[BEFORE_END]) {
        let (mut keys, mut next_keys) = (Vec::new(), Vec::new());
        let ready = run.must(second.until(READY, &mut keys, &others, tsc_hz).is_some());
        kbd::hold_thread(true);
        let recalled = run.unless_a_key(display::recall(), second.escaped());
        let took_second = run.must(took(&second, &mut keys));
        sched::yield_until(with_the_console, tsc_hz, BACK_SECONDS);
        // The core keeps the last end alone, so this one is read before the next loan begins.
        let (id, end) = (second.process.id(), kbd::last_end());
        let next = launch(run.com1, run.launcher, &kbd::lend_keyboard, &[], run.cpu);
        let next_ready = next
            .as_ref()
            .is_ok_and(|next| next.until(READY, &mut next_keys, &others, tsc_hz).is_some());
        // Still before any round: only the next loan's beginning can have woken it. If the secure attention key
        // kept that loan from beginning, nothing could.
        let woken = second.until(WOKEN, &mut keys, &others, tsc_hz) == Some(1);
        kbd::hold_thread(false);
        run.unless_a_key(woken, next.is_err());
        next_loan = ready && recalled && took_second && next_ready && woken;
        let (mut next_gone, mut next_back) = (false, false);
        match next {
            Ok(next) => {
                let id = next.process.id();
                run.must(next_ready);
                let recalled = run.unless_a_key(display::recall(), next.escaped());
                let ended = next.until(ENDED, &mut next_keys, &others, tsc_hz);
                next_ended = run.must(ended.is_some()) && recalled;
                let (ending, screen) = next.let_go(tsc_hz);
                next_gone = run.must(ending == Some(Ending::Exited(LET_GO)));
                next_back = run.must(screen);
                run.own_keys(Some(NEXT), id, &next_keys, kbd::last_end());
            }
            Err(why) => run.not_launched(NEXT, why),
        }
        let (ending, second_back) = second.let_go(tsc_hz);
        let second_gone = run.must(ending == Some(Ending::Exited(LET_GO)));
        run.must(second_back);
        run.own_keys(Some(SECOND), id, &keys, end);
        gone = first_gone && second_gone && next_gone;
        back = first_back && second_back && next_back;
        heard |= !(keys.is_empty() && next_keys.is_empty());
    }
    run.must(first_back && others.get() == 0);
    run.unless_a_key(!heard, true);
    run.judged(|com1, verdict| {
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: a holder whose read answered loan_ended before the keyboard thread's round was woken through its port by that round: {after}; one whose read did so before the next loan began, both before any round, was woken through its port by that beginning: {next_loan}; the next holder's read answered loan_ended once its display was taken back: {next_ended}; all three ended with their own code: {gone}; the console had the screen again: {back}{verdict}"
        );
    })
}

/// Runs the cases one after the other, each until it is judged, and in the typed build its own steps, one before them and
/// the others behind them: what they came to, and the new tries that it took.
///
/// A case that could not be checked ends the check, with every try used up: the ones after it would be disturbed as
/// well, and the keyboard is lent to nobody after that. A case that failed does not end it, so the record shows all
/// that is wrong. `tally` is what the boot's checks have come to by now, for [`rest`].
fn cases(
    com1: &mut Console,
    launcher: &Process,
    cpu: CpuIndex,
    tsc_hz: u64,
    tally: Tally,
) -> (Came, u32) {
    const CASES: [fn(&mut Try<'_>) -> Judged; 3] = [refused, lent, before_round];
    // The typed build may have set the mark of `crate::typed_text` by then: no case after that.
    if !typed::before_the_cases(com1, launcher, cpu, tsc_hz) {
        return (Came::Failed, 0);
    }
    let (mut came, mut left) = (Came::Passed, NEW_TRIES);
    for case in CASES {
        loop {
            let judged = case(&mut Try {
                com1: &mut *com1,
                launcher,
                cpu,
                tsc_hz,
                left,
                bytes: kbd::bytes(),
                fault: false,
                by_a_key: false,
                missing: None,
            });
            match judged {
                Judged::Passed => break,
                Judged::Failed => {
                    came = Came::Failed;
                    break;
                }
                Judged::Again => {
                    left = left.saturating_sub(1);
                    rest(tally, tsc_hz);
                }
                Judged::NotChecked => return (came.max(Came::NotChecked), NEW_TRIES),
            }
        }
    }
    if came == Came::Passed {
        came = Came::of(typed::steps(com1, launcher, cpu, tsc_hz));
    }
    (came, NEW_TRIES.saturating_sub(left))
}

/// The proof, with a leak check of its own. Called from the boot flow on the boot processor `bsp`, whose
/// x2APIC ID is `apic`, with every scheduler running, and after the display's own proofs. `tally` is what the checks
/// before it came to. Unless it has passed, the keyboard is lent to nobody in this boot (ADR-0013 R2, and Amendment 7's
/// F4). `Err` says why there was nothing to test (Amendment 6).
pub(crate) fn prove(
    com1: &mut Console,
    cpus: &[CpuIndex],
    bsp: CpuIndex,
    apic: u32,
    tsc_hz: u64,
    random: bool,
    tally: Tally,
) -> Result<Came, Nothing> {
    if !kbd::start(com1, apic) {
        kbd::withhold();
        return Ok(Came::Failed);
    }
    let nothing = |com1: &mut Console, why: fmt::Arguments<'_>| {
        let _ = writeln!(
            com1,
            "intuence-kernel: keyboard: {why}; there is nothing to prove"
        );
        Err(Nothing::NotWorking)
    };
    // Its start said why: no controller, or IRQ 1 not routed.
    if !kbd::up() {
        return Err(if crate::i8042::present() {
            Nothing::NotWorking
        } else {
            Nothing::NoController
        });
    }
    if !random {
        return nothing(
            com1,
            format_args!("randomness is withheld, so nothing is launched"),
        );
    }
    if let Err(why) = display::memory() {
        return nothing(
            com1,
            format_args!("the display cannot be lent ({why}), and the keys follow it"),
        );
    }
    // Settled first, so that only this proof moves the counts (TASKS item 67).
    let settled_before = sched::settle(tsc_hz);
    let before = memory::stats();
    let cpu = cpus.iter().copied().find(|&c| c != bsp).unwrap_or(bsp);
    let (came, tried_again) = Process::proof(LAUNCHER, (0, 0), BOOT_PROOF_PRINCIPAL)
        .map_or((Came::Failed, 0), |launcher| {
            cases(com1, &launcher, cpu, tsc_hz, tally)
        });
    let same = || {
        memory::stats().map(|(h, f)| (h.bytes_in_use, f))
            == before.map(|(h, f)| (h.bytes_in_use, f))
    };
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    sched::yield_until(same, tsc_hz, 2);
    let back = same() && settled_before.is_ok() && settled_after.is_ok();
    // The last question, whatever the cases came to (I2; TASKS item 429): nothing is lent, and no key is queued. A
    // key that the check's last loan had left would otherwise be the next program's, whichever that is.
    let nothing_is_left = kbd::nothing_is_left();
    if !nothing_is_left && kbd::quiet() {
        let _ = writeln!(com1, "intuence-kernel: keyboard: {}", kbd::KEY_WAITING);
    }
    let back = back && nothing_is_left;
    let (heap_now, frames_now) = memory::stats().map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
    // After the counts are read, so that the words' own allocation is not in them.
    let unsettled = sched::not_settled(settled_before, settled_after);
    let (heap_before, frames_before) = before.map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
    let _ = writeln!(
        com1,
        "intuence-kernel: keyboard: every launched process and all they held are gone: heap {heap_now} bytes (was {heap_before}), {frames_now} free frames (was {frames_before}); {} bytes from the controller, tried again {tried_again} times{unsettled}{}",
        kbd::bytes(),
        verdict(back)
    );
    let came = came.max(Came::of(back));
    if came == Came::Passed {
        return Ok(came);
    }
    kbd::withhold();
    Ok(came.max(Came::of(typed::lent_to_nobody(com1, tsc_hz))))
}
