//! The typed part of the keyboard proof (ADR-0022 I2 to I5; TASKS item 289, K3, ruling Q4): only in the
//! kernel built with `--cfg intuence_typed_keys`, which `cargo xtask boot-typed-keys` and `boot-test`'s typed
//! scenario boot. Every line here says "typed keys boot", a text F2 keeps out of every other image.
//!
//! xtask types through QEMU's second monitor, with `sendkey`, at some of these lines.
//!
//! **Before every case xtask chooses the boot** ([`before_the_cases`]; ADR-0021 Amendment 2, P6; TASKS item 420), so one
//! kernel serves all the typed boots. A program has the screen and the keyboard, and the key that it reads says how the
//! boot goes on:
//!
//! - **n:** all that follows here.
//! - **s:** the kernel stops at once, with four known values in RAX, RBX, RCX and RDX. Nobody has set the mark of
//!   `crate::typed_text` yet, so the report shows them. This boot shows that xtask's search finds them.
//! - **r:** the mark is set first, then a second program is lent both, and the kernel stops while it has them
//!   ([`after_the_mark`]). The report shows none of the four.
//! - **e:** the same, but the secure attention key comes, and the kernel stops once the screen is back. The mark outlasts
//!   the loans, so the report shows none of the four here either.
//!
//! A stop comes only once a line has said that its situation is there. If a launch fails or a wait runs out, a line of its
//! own says so as a failure, no stop follows, and neither does any case, since the mark may be set. Only this build sets
//! it in the keyboard's proof. Every key here is typed by the project's own test.
//!
//! **Then during the ordinary cases,** as a person would who doesn't know of them (ADR-0013 Amendment 7; TASKS item
//! 429). Every boot's cases run here too, and each such try is run again:
//!
//! - **Before a program's first read** ([`before_the_first_read`]), in the first try of [`super::lent`]: a key is
//!   waiting there.
//! - **After it** ([`after_the_first_read`]), in the second try: the program hears a key. From the third try on there is
//!   a line that xtask may leave unanswered. If it types there too, keys came in every try, and the check must end as
//!   "not checked", with the keyboard lent to nobody after it ([`lent_to_nobody`]).
//! - **The secure attention key** ([`before_the_round`]) where [`super::before_round`] begins with one new try left. The
//!   last try is then a quiet one.
//!
//! **And in steps of its own,** once those cases have passed ([`steps`]). There a key is awaited, so a byte is no
//! disturbance. But every key that a program got is judged by the same rules ([`own`]):
//!
//! 1. **The sequence** ([`sequence`]): a, b, shift with c, return, delete and keypad enter, a few tenths of a
//!    second apart, then 1 to 5 at once. The program reads them all, in order, with shift's bit on c, and
//!    waits for them both with `wait_one` and through a port. The burst is judged as a set, each key pressed
//!    before it is released, since QEMU may let its releases cross.
//! 2. **A held key** ([`held`]): x, held for [`HOLD_MS`]. Its press reaches the program, and the display is
//!    taken back on it, the keyboard with it. The program's read answers `loan_ended`, and a second copy of
//!    the program is lent both while x is still down. Its first read is told to wait, and it never reads x's
//!    release (I5): the release of a key pressed in another loan reaches nobody.
//! 3. **The secure attention key:** control, alt and delete. The second program reads the two modifiers'
//!    presses and nothing of delete, then `loan_ended`. The console says the key was pressed (I4), and the
//!    process is lent neither the display nor the keyboard again.
//! 4. **A key left unread** ([`unread`]): the program, given the argument `unread`, reads nothing after
//!    it is ready, and y is typed. The display is taken back with y still queued, and the next holder's
//!    first read is told to wait, and it reads nothing of y (I2): a loan's end empties its queue, so a key
//!    typed in one loan reaches nobody in the next.
//! 5. **A key read before the thread's round** ([`key_before_round`]; TASKS item 289's U1, (a)): the program,
//!    given the argument `before-key`, arms a binding for `readable`. The keyboard thread's rounds are held
//!    off and z is typed, so its press and its release are queued and nothing has raised `readable`. The
//!    program reads one event, which leaves the release queued, and its binding must fire once the rounds
//!    are let go: a read that had raised `readable` itself would have left that round nothing to raise.
//!
//! And the secure attention key at three more moments (I4 as Amendment 2 has it; TASKS item 427):
//!
//! 6. **The program has the screen and no keyboard** ([`screen_alone`]): given the argument `alone`, it draws,
//!    closes its keyboard handle, draws again and reads back what it drew then: its loan of the screen goes on
//!    without the keyboard's. It draws no more, and the key is typed. It ends the screen's loan all the same, and
//!    the process is lent neither again.
//! 7. **Between the two loans** ([`between_the_loans`]): the program has been lent the screen and not yet the
//!    keyboard, and has not begun to run. The key is typed there. The keyboard's lender then refuses, since the
//!    process is escaped from, the program never runs, and the launch says why.
//! 8. **After the program has ended by itself** ([`after_a_fault`]): given the argument `fault`, it faults, and
//!    the key is typed once the kernel has recorded that. What came first stays: the program ended the loan, the
//!    process is not marked, and `crate::picture` calls it a failure. With the mark it would not, and that is
//!    asked too.
//!
//! And more keys than the proof's channel has room for:
//!
//! 9. **Twelve keys while nobody reads the channel** ([`many`]; TASKS item 429): the program waits for room, and none of
//!    their events is left out. A person may press as many while the proof waits for something else.
//!
//! What this cannot show: a key that arrives while the display is on its way back, or between any two steps of a
//! lender. xtask cannot type into those windows, which last as long as the kernel takes. The host tests of
//! `handover.rs` and of the core's record go through every order there. Nor a key that is typed while the controller is
//! set up, before the first case: the setup itself reads what is there. Nor a program that is drawing when the key
//! comes: its next access would end it, and step 6 has to ask for a second loan. `picture.rs` has that case.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::fmt::Write;
use core::sync::atomic::Ordering;

use intuence_frame::objref::ObjectRef;

use super::{
    ENDED, EVENT, Heard, LET_GO, Launched, NotLaunched, PATIENCE, READY, RUN, TOOK, WOKEN, holder,
    launch, reports, verdict, with_the_console,
};
use crate::alpha_page::Picture;
use crate::console::{Console, LENDING};
use crate::cpu::CpuIndex;
use crate::display::{self, BACK_SECONDS};
use crate::kbd::{self, NotLent};
use crate::keyboard::{Cause, Kind, Refused};
use crate::keyboard_rules;
use crate::launch::ProgramLimits;
use crate::lending::State;
use crate::paging::PAGE;
use crate::picture::{self, Came, Screen, Seen};
use crate::process::{Ending, Limits, MemoryLimits, Process};
use crate::program::TYPED_KEYS;
use crate::sched;

/// The argument of the one launch whose program draws ([`screen_alone`]).
const ALONE: &[u8] = b"alone";

/// What that launch's program is given: what every other is ([`RUN`]), and one mapping, for the display.
const DRAWS: ProgramLimits = ProgramLimits {
    limits: Limits {
        memory: MemoryLimits {
            mappings: 1,
            ..MemoryLimits::NONE
        },
        ..RUN.limits
    },
    ..RUN
};

/// What the program launched with `args` is given.
pub(super) fn limits(args: &[&[u8]]) -> &'static ProgramLimits {
    if args == [ALONE] { &DRAWS } else { &RUN }
}

/// The program's tag for "it drew without its keyboard", with 1 if it read back what it had drawn: one of its
/// constants (`tests/kernel/typed-keys/src/main.rs`), copied.
const DREW: u32 = 0x4452_4557;

/// How long xtask holds x: the second loan must begin within it (ruling Q15).
const HOLD_MS: u64 = 3_000;

// Usages on the keyboard page, 0x07 (item 510: the numbers alone).
const A: u16 = 0x04;
const B: u16 = 0x05;
const C: u16 = 0x06;
const E: u16 = 0x08;
const N: u16 = 0x11;
const R: u16 = 0x15;
const S: u16 = 0x16;
const X: u16 = 0x1B;
const Z: u16 = 0x1D;
const ONE: u16 = 0x1E;
const FIVE: u16 = 0x22;
const RETURN: u16 = 0x28;
const DELETE: u16 = 0x4C;
const KEYPAD_ENTER: u16 = 0x58;
const LEFT_CONTROL: u16 = 0xE0;
const LEFT_SHIFT: u16 = 0xE1;
const LEFT_ALT: u16 = 0xE2;

/// The modifier bits (I3): bit n for usage `0xE0 + n`.
const CONTROL: u8 = 0b001;
const SHIFT: u8 = 0b010;
const ALT: u8 = 0b100;

const PRESSED: u8 = Kind::Pressed as u8;
const RELEASED: u8 = Kind::Released as u8;

/// Events in the sequence: six keys alone, shift and c, and five at once, each pressed and released.
const SEQUENCE: usize = 2 * (5 + 2 + 5);
/// Of which the burst's are the last.
const BURST: usize = 2 * 5;

/// The keys of [`many`], from a on, each pressed and released: more events than the launcher's channel has room for
/// (sixteen messages).
const MANY: u16 = 12;

/// How long the check waits, in seconds, at a line that xtask may leave unanswered ([`after_the_first_read`]).
const UNANSWERED: u64 = 10;

/// An event's usage, kind and modifiers.
fn key(event: &[u8; EVENT]) -> (u16, u8, u8) {
    let [_, _, _, _, _, _, _, _, _, _, u0, u1, kind, modifiers, _, _] = *event;
    (u16::from_le_bytes([u0, u1]), kind, modifiers)
}

/// When an event's key arrived: microseconds of the monotonic clock.
fn time(event: &[u8; EVENT]) -> u64 {
    let [t0, t1, t2, t3, t4, t5, t6, t7, ..] = *event;
    u64::from_le_bytes([t0, t1, t2, t3, t4, t5, t6, t7])
}

fn say(com1: &mut Console, line: core::fmt::Arguments<'_>) {
    let _ = writeln!(com1, "intuence-kernel: keyboard: typed keys boot: {line}");
}

/// Asks xtask for one key with `line`, and waits for its press and its release, for `seconds` at the most.
fn one_key(line: core::fmt::Arguments<'_>, tsc_hz: u64, seconds: u64) {
    let bytes = kbd::bytes().saturating_add(2);
    say(&mut sched::here_console(), line);
    sched::yield_until(|| kbd::bytes() >= bytes, tsc_hz, seconds);
}

/// How far behind the image's base the address in [`registers`] lies.
const IN_THE_IMAGE: u64 = 0x5AFE;

/// What a planted stop has in RAX, RBX, RCX and RDX: in three of them eight letters, as a program that copies text has
/// them, and in the fourth an address in the kernel's image. xtask's `typed_keys.rs` has the same.
fn registers() -> [u64; 4] {
    [
        u64::from_le_bytes(*b"rosewood"),
        u64::from_le_bytes(*b"icebergs"),
        u64::from_le_bytes(*b"marigold"),
        crate::phys::kernel_virtual_base().wrapping_add(IN_THE_IMAGE),
    ]
}

/// Before the first case: the key that xtask types chooses how the boot goes on. Whether the boot goes on with the cases:
/// no stop was chosen, and the program that heard the key is gone.
pub(super) fn before_the_cases(
    com1: &mut Console,
    launcher: &Process,
    cpu: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "the program that hears the first key was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let id = program.process.id();
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = program.until(READY, &mut keys, &others, tsc_hz).is_some();
    say(com1, format_args!("a key chooses how this boot goes on"));
    // Its release too, so that no byte of it comes during the first case.
    let _ = gather(&program, &mut keys, &others, tsc_hz, |k| k.len() >= 2);
    let chosen = match keys.iter().map(key).collect::<Vec<_>>().as_slice() {
        &[(pressed, PRESSED, 0), (released, RELEASED, 0)] if pressed == released => Some(pressed),
        _ => None,
    };
    let both = ready && has_both(&program);
    if chosen == Some(S) && both {
        say(
            com1,
            format_args!(
                "s: the program is ready and has both loans: the kernel stops here, before any mark, with four known registers"
            ),
        );
        crate::cpu::stop_with(registers());
    }
    let (known, choice) = match chosen {
        Some(N) => (true, "n: no stop is planted in this boot"),
        Some(R) => (true, "r: a stop with the mark set and a program running"),
        Some(E) => (
            true,
            "e: a stop with the mark set, once the keys have taken the screen",
        ),
        Some(S) => (
            false,
            "s: no stop, since the program is not ready or does not have both loans",
        ),
        _ => (false, "no choice is known by what the program heard"),
    };
    let recalled = display::recall();
    let ended = program.until(ENDED, &mut keys, &others, tsc_hz).is_some();
    let silent = others.get() == 0;
    let (ending, back) = program.let_go(tsc_hz);
    let gone = ending == Some(Ending::Exited(LET_GO));
    let own = own(com1, "the program that heard the first key", id, &keys);
    let ok = both && known && recalled && ended && silent && gone && back && own;
    say(
        com1,
        format_args!(
            "{choice}; the program that heard the key ended with its own code: {gone}; the console had the screen again: {back}{}",
            verdict(ok)
        ),
    );
    match chosen {
        Some(R) if ok => after_the_mark(com1, launcher, cpu, tsc_hz, false),
        Some(E) if ok => after_the_mark(com1, launcher, cpu, tsc_hz, true),
        _ => ok,
    }
}

/// Whether `program` has the screen and the keyboard, and nothing has ended either loan. No key is queued while the
/// keyboard is lent to nobody (I2), so something is left only while it is lent.
fn has_both(program: &Launched<'_>) -> bool {
    LENDING.state() == State::Lent
        && kbd::what_ended(program.process.id()).cause == Some(Cause::Running)
        && !kbd::nothing_is_left()
        && program.process.ending().is_none()
}

/// The two stops with the mark set (ADR-0021 Amendment 2, P6; TASKS item 420), just before the loans, as the place that
/// starts a program for a person to type into will set it. The kernel stops while the program has both loans or, if
/// `the_keys_come`, once the secure attention key has ended them, the console has the screen again and the keyboard's
/// thread has written its line: a mark that went out with the loan would be out by then.
///
/// It comes back only if that situation is not there, and always says no: a launch failed, or a wait ran out.
fn after_the_mark(
    com1: &mut Console,
    launcher: &Process,
    cpu: CpuIndex,
    tsc_hz: u64,
    the_keys_come: bool,
) -> bool {
    crate::typed_text::typed_text_from_here();
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "with the mark set, the program was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = program.until(READY, &mut keys, &others, tsc_hz).is_some()
        && program.process.reports() == reports();
    let both = has_both(&program);
    if !(ready && both) {
        say(
            com1,
            format_args!(
                "with the mark set, the program is ready: {ready}; it has both loans: {both}{}",
                verdict(false)
            ),
        );
        let _ = program.let_go(tsc_hz);
        return false;
    }
    if !the_keys_come {
        say(
            com1,
            format_args!(
                "with the mark set, the program is ready and has both loans: the kernel stops here, with four known registers"
            ),
        );
        crate::cpu::stop_with(registers());
    }
    let before = lines();
    say(
        com1,
        format_args!(
            "with the mark set, the program is ready and has both loans: the secure attention key"
        ),
    );
    let gone = || program.escaped() && with_the_console();
    sched::yield_until(gone, tsc_hz, PATIENCE);
    // The keyboard's thread says the key after it ends the loan: its line first, whole.
    kbd::wait_for_lines(kbd::what_ended(program.process.id()).lines, tsc_hz);
    let (escaped, back) = (program.escaped(), with_the_console());
    let said = lines() == before + 1;
    if escaped && back && said {
        say(
            com1,
            format_args!(
                "with the mark set, the keys ended both loans, the console has the screen again and the thread has written the key's line: the kernel stops here, with four known registers"
            ),
        );
        crate::cpu::stop_with(registers());
    }
    say(
        com1,
        format_args!(
            "with the mark set, the keys ended both loans: {escaped}; the console has the screen again: {back}; the thread has written the key's line: {said}{}",
            verdict(false)
        ),
    );
    let _ = program.let_go(tsc_hz);
    false
}

/// In an ordinary case, after `again` new tries of it: the program has been lent the keyboard, and has not run yet.
pub(super) fn before_the_first_read(again: u32, tsc_hz: u64) {
    if again == 0 {
        one_key(
            format_args!("a key before the first read"),
            tsc_hz,
            PATIENCE,
        );
    }
}

/// The same once the program has said that it is ready, and so has read once.
pub(super) fn after_the_first_read(again: u32, tsc_hz: u64) {
    match again {
        0 => {}
        1 => one_key(format_args!("a key after the first read"), tsc_hz, PATIENCE),
        _ => one_key(
            format_args!("a key in try {} too, or none", again + 1),
            tsc_hz,
            UNANSWERED,
        ),
    }
}

/// The same in the case after that, with `first` ready, the program that waits for the keyboard thread's round. The
/// secure attention key ends its loan if exactly one new try is left.
pub(super) fn before_the_round(again: u32, first: &Launched<'_>, tsc_hz: u64) {
    if again + 1 != keyboard_rules::NEW_TRIES {
        return;
    }
    say(
        &mut sched::here_console(),
        format_args!("during a check, the secure attention key"),
    );
    sched::yield_until(|| first.escaped() && with_the_console(), tsc_hz, PATIENCE);
}

/// Whether every key that the holder `who` got was its own to get: its process ID is `id`, and its loan was the last
/// that ended. By the ordinary cases' own rule; the record says which part of it a key broke.
fn own(com1: &mut Console, who: &str, id: u64, keys: &[[u8; EVENT]]) -> bool {
    let broken = keyboard_rules::broken(id, keys, kbd::last_end());
    if let Some(rule) = broken {
        say(com1, format_args!("{who}: {rule}{}", verdict(false)));
    }
    broken.is_none()
}

/// The steps of this build alone, once the ordinary cases have passed. Each launches programs of its own.
pub(super) fn steps(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let steps = [
        sequence,
        unread,
        key_before_round,
        screen_alone,
        between_the_loans,
        after_a_fault,
        many,
    ];
    steps.map(|step| step(com1, launcher, cpu, tsc_hz)) == [true; 7]
}

/// After a check that has not passed, also because keys kept coming: the keyboard is lent to nobody (ADR-0013 R2, and
/// Amendment 7's F4). A process that was granted it, and that has the screen, asks for it.
pub(super) fn lent_to_nobody(com1: &mut Console, tsc_hz: u64) -> bool {
    let refused = holder(true).is_some_and(|process| {
        let screen = display::lend_display(&process, com1).is_ok();
        let refused = kbd::lend_keyboard(&process) == Err(NotLent::NoKeyboard);
        let _ = display::recall();
        sched::yield_until(with_the_console, tsc_hz, BACK_SECONDS);
        screen && refused && with_the_console()
    });
    say(
        com1,
        format_args!(
            "the check has not passed, and a process that was granted the keyboard and had the screen was not lent it after that: {refused}{}",
            verdict(refused)
        ),
    );
    refused
}

/// Both lenders refuse `process`, since the secure attention key ended its loan (I4).
fn refused_both(process: &ObjectRef<Process>, com1: &Console) -> bool {
    let screen = display::lend_display(process, com1);
    screen == Err(display::NotLent::Escaped { step_failed: false })
        && kbd::lend_keyboard(process) == Err(NotLent::Refused(Refused::Escaped))
}

/// The secure attention keys whose line the keyboard's thread has written.
fn lines() -> u64 {
    kbd::ESCAPES_SAID.load(Ordering::Acquire)
}

/// Collects what `program` sends until `enough` accepts the events so far, it ends, or [`PATIENCE`] is up.
/// Whether `enough` accepted them.
fn gather(
    program: &Launched<'_>,
    keys: &mut Vec<[u8; EVENT]>,
    others: &Cell<usize>,
    tsc_hz: u64,
    enough: impl Fn(&[[u8; EVENT]]) -> bool,
) -> bool {
    let keys = RefCell::new(keys);
    let done = || {
        while let Some(heard) = program.heard() {
            match heard {
                Heard::Key(key) => keys.borrow_mut().push(key),
                Heard::Tag(..) | Heard::Other(_) => others.set(others.get() + 1),
            }
        }
        enough(keys.borrow().as_slice()) || program.process.ending().is_some()
    };
    sched::yield_until(done, tsc_hz, PATIENCE);
    let _ = done();
    enough(keys.borrow().as_slice())
}

/// The keys typed alone, in order: each pressed and released, but shift and c, whose releases may come in
/// either order.
fn alone(events: &[[u8; EVENT]]) -> bool {
    let got: Vec<_> = events.iter().map(key).collect();
    let first = [
        (A, PRESSED, 0),
        (A, RELEASED, 0),
        (B, PRESSED, 0),
        (B, RELEASED, 0),
        (LEFT_SHIFT, PRESSED, SHIFT),
        (C, PRESSED, SHIFT),
    ];
    let after = [
        (RETURN, PRESSED, 0),
        (RETURN, RELEASED, 0),
        (DELETE, PRESSED, 0),
        (DELETE, RELEASED, 0),
        (KEYPAD_ENTER, PRESSED, 0),
        (KEYPAD_ENTER, RELEASED, 0),
    ];
    let (Some(head), Some(shifted), Some(tail)) = (got.get(..6), got.get(6..8), got.get(8..14))
    else {
        return false;
    };
    let mut releases: Vec<_> = shifted
        .iter()
        .map(|&(usage, kind, _)| (usage, kind))
        .collect();
    releases.sort_unstable();
    head == first && releases == [(C, RELEASED), (LEFT_SHIFT, RELEASED)] && tail == after
}

/// The burst, after the keys typed alone: 1 to 5, each pressed once and released once after, with no
/// modifier.
fn burst(events: &[[u8; EVENT]]) -> bool {
    let Some(burst) = events.get(SEQUENCE - BURST..SEQUENCE) else {
        return false;
    };
    let got: Vec<_> = burst.iter().map(key).collect();
    (ONE..=FIVE).all(|usage| {
        let at = |kind| got.iter().position(|&event| event == (usage, kind, 0));
        let each = got.iter().filter(|&&(u, ..)| u == usage).count();
        each == 2 && matches!((at(PRESSED), at(RELEASED)), (Some(p), Some(r)) if p < r)
    })
}

/// Steps 1 to 3: the sequence and x's press, on which the first holder's screen goes back, and then the second holder
/// ([`held`]).
fn sequence(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "{} was not launched: {why}{}",
                    TYPED_KEYS.name,
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let id = program.process.id();
    let (mut events, others) = (Vec::new(), Cell::new(0));
    let ready = program.until(READY, &mut events, &others, tsc_hz).is_some();
    let record = program.process.reports() == reports();
    let (typed, pressed) = keys(com1, &program, &mut events, &others, tsc_hz);
    // The display goes back, and the keys with it (KB1).
    let held_it = LENDING.state() == State::Lent;
    let recalled = display::recall();
    let ended = program.until(ENDED, &mut events, &others, tsc_hz);
    let silent = others.get() == 0;
    let (ending, back) = program.let_go(tsc_hz);
    let gone = ending == Some(Ending::Exited(LET_GO));
    let own = own(com1, "the first holder", id, &events);
    let over = held_it && recalled && ended.is_some() && silent;
    let ok = ready && record && typed && over && gone && back && own;
    say(
        com1,
        format_args!(
            "the first holder's first read was told to wait: {}; the display was taken back on x's press, and its read answered loan_ended: {over}; it ended with its own code: {gone}; the console had the screen again: {back}{}",
            ready && record,
            verdict(ok)
        ),
    );
    let second = held(com1, launcher, cpu, tsc_hz, pressed, ended.unwrap_or(0));
    second && ok
}

/// The sequence, then x's press. Whether the sequence came as typed and x's press followed it alone, and when
/// x's press arrived.
fn keys(
    com1: &mut Console,
    program: &Launched<'_>,
    keys: &mut Vec<[u8; EVENT]>,
    others: &Cell<usize>,
    tsc_hz: u64,
) -> (bool, Option<u64>) {
    say(
        com1,
        format_args!("{} is ready; type the sequence", TYPED_KEYS.name),
    );
    let _ = gather(program, keys, others, tsc_hz, |k| k.len() >= SEQUENCE);
    let count = keys.len() == SEQUENCE;
    let (alone, burst) = (alone(keys), burst(keys));
    say(
        com1,
        format_args!(
            "{} read {} events: a, b, shift with c, return, delete and keypad enter, in order, each pressed then released, shift's bit on c: {alone}; 1 to 5 at once, each pressed before it was released: {burst}{}",
            TYPED_KEYS.name,
            keys.len(),
            verdict(count && alone && burst)
        ),
    );
    say(com1, format_args!("hold x"));
    let _ = gather(program, keys, others, tsc_hz, |k| k.len() > SEQUENCE);
    let pressed = match keys.get(SEQUENCE..) {
        Some([x]) if key(x) == (X, PRESSED, 0) => Some(time(x)),
        _ => None,
    };
    (count && alone && burst && pressed.is_some(), pressed)
}

/// After the first program's loan ended on x's press, with `waits` its waits each way: a second loan while x
/// is held, and the secure attention key.
fn held(
    com1: &mut Console,
    launcher: &Process,
    cpu: CpuIndex,
    tsc_hz: u64,
    pressed: Option<u64>,
    waits: u32,
) -> bool {
    let both = (waits & 0xFFFF) >= 1 && (waits >> 16) >= 1;
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "a second {} was not launched: {why}{}",
                    TYPED_KEYS.name,
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = program.until(READY, &mut keys, &others, tsc_hz).is_some();
    let began = crate::time::monotonic_nanos() / 1_000;
    let record = program.process.reports() == reports();
    let took = pressed.map_or(u64::MAX, |at| began.saturating_sub(at) / 1_000);
    let within = took < HOLD_MS;
    // x's release, once the hold is over: one more byte from the controller.
    let bytes = kbd::bytes();
    sched::yield_until(|| kbd::bytes() > bytes, tsc_hz, PATIENCE);
    let released = kbd::bytes() > bytes;
    let (id, before) = (program.process.id(), lines());
    say(com1, format_args!("the secure attention key"));
    let ended = program.until(ENDED, &mut keys, &others, tsc_hz).is_some();
    // Each clause reads its own keys. x was down when this loan began, so it goes to nobody (I6): the new
    // holder reads nothing of it, its release included. The chord's clause reads the rest.
    let got: Vec<_> = keys.iter().map(key).collect();
    let no_x = !got.iter().any(|&(usage, _, _)| usage == X);
    let rest: Vec<_> = got
        .iter()
        .copied()
        .filter(|&(usage, _, _)| usage != X)
        .collect();
    let chord = rest
        == [
            (LEFT_CONTROL, PRESSED, CONTROL),
            (LEFT_ALT, PRESSED, CONTROL | ALT),
        ];
    sched::yield_until(with_the_console, tsc_hz, BACK_SECONDS);
    // The keyboard's thread says the key after it ends the loan: its line first, whole.
    kbd::wait_for_lines(kbd::what_ended(id).lines, tsc_hz);
    let said = lines() == before + 1;
    let refused = refused_both(&program.process, com1);
    let silent = others.get() == 0;
    let (ending, back) = program.let_go(tsc_hz);
    let gone = ending == Some(Ending::Exited(LET_GO));
    let own = own(com1, "the second holder", id, &keys);
    let ok = both
        && own
        && pressed.is_some()
        && ready
        && record
        && within
        && released
        && no_x
        && ended
        && chord
        && said
        && silent
        && refused
        && gone
        && back;
    say(
        com1,
        format_args!(
            "the first holder waited through wait_one and through a port: {both}; x, held from its loan into the next one's, which began {took} ms after the press, within the hold of {HOLD_MS} ms: {}; the new holder's first read was told to wait, and it read no release of x: {}; at the secure attention key it read left control and left alt pressed, and nothing of delete, then loan_ended: {}; it is lent neither the display nor the keyboard again: {refused}; it ended with its own code: {gone}; the console had the screen again: {back}{}",
            pressed.is_some() && within,
            ready && record && released && no_x,
            chord && ended && silent,
            verdict(ok)
        ),
    );
    ok
}

/// A holder that reads nothing after it is ready, and the one after it (TASKS item 289's control 11). y is
/// typed while the first holds the keyboard, and stays queued; the kernel takes the display back with it
/// there. A loan's end empties its queue (I2), so the next holder's first read is told to wait, and it reads
/// nothing of y.
fn unread(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let unread: &[u8] = b"unread";
    let first = match launch(com1, launcher, &kbd::lend_keyboard, &[unread], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "a holder that reads nothing more was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = first.until(READY, &mut keys, &others, tsc_hz).is_some();
    // y's make and its break: two bytes from the controller.
    let bytes = kbd::bytes().saturating_add(2);
    say(com1, format_args!("one key unread"));
    sched::yield_until(|| kbd::bytes() >= bytes, tsc_hz, PATIENCE);
    let typed = kbd::bytes() >= bytes;
    let recalled = display::recall();
    let (ending, first_back) = first.let_go(tsc_hz);
    let first_gone = ending == Some(Ending::Exited(LET_GO));
    let next = match launch(com1, launcher, &kbd::lend_keyboard, &[], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "the holder after it was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let next_ready = next.until(READY, &mut keys, &others, tsc_hz).is_some();
    let record = next.process.reports() == reports();
    let recalled_next = display::recall();
    let ended = next.until(ENDED, &mut keys, &others, tsc_hz).is_some();
    let (ending, back) = next.let_go(tsc_hz);
    let next_gone = ending == Some(Ending::Exited(LET_GO));
    // Neither holder sends a key: the first reads none, and the queue the second is lent is empty. Had y been
    // left there, the second's first read would have returned it, and its record would say so.
    let nothing = keys.is_empty() && others.get() == 0;
    let left = ready && typed && recalled;
    let empty = next_ready && record && nothing;
    let ok =
        left && empty && recalled_next && ended && first_gone && next_gone && first_back && back;
    say(
        com1,
        format_args!(
            "a holder that read nothing after it was ready had y typed, and the display was taken back with y queued: {left}; the next holder's first read was told to wait, and it read nothing of y: {empty}; taken back with the display, its read answered loan_ended: {}; both ended with their own code: {}; the console had the screen again: {}{}",
            recalled_next && ended,
            first_gone && next_gone,
            first_back && back,
            verdict(ok)
        ),
    );
    ok
}

/// Step 5: a key read before the keyboard thread's round (TASKS item 289's U1, (a)). The program hands on what it read
/// then, z's press, and what it reads after its binding has fired, z's release.
fn key_before_round(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let before_key: &[u8] = b"before-key";
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[before_key], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "a holder that reads before the round was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = program.until(READY, &mut keys, &others, tsc_hz).is_some();
    kbd::hold_thread(true);
    // z's make and its break: two bytes from the controller, each queued by the interrupt that brought it.
    let bytes = kbd::bytes().saturating_add(2);
    say(com1, format_args!("one key read before the thread's round"));
    sched::yield_until(|| kbd::bytes() >= bytes, tsc_hz, PATIENCE);
    let typed = kbd::bytes() >= bytes;
    let took = program.tell() && program.until(TOOK, &mut keys, &others, tsc_hz) == Some(1);
    kbd::hold_thread(false);
    let press_alone = keys.iter().map(key).eq([(Z, PRESSED, 0)]);
    let woken = program.until(WOKEN, &mut keys, &others, tsc_hz) == Some(1);
    let _ = gather(&program, &mut keys, &others, tsc_hz, |k| k.len() >= 2);
    let both = keys.iter().map(key).eq([(Z, PRESSED, 0), (Z, RELEASED, 0)]);
    let recalled = display::recall();
    let id = program.process.id();
    let (ending, back) = program.let_go(tsc_hz);
    let gone = ending == Some(Ending::Exited(LET_GO));
    let own = own(com1, "a holder that reads before the round", id, &keys);
    let silent = others.get() == 0;
    let read_before = ready && typed && took && press_alone && woken;
    let ok = read_before && both && recalled && silent && gone && back && own;
    say(
        com1,
        format_args!(
            "a holder that read z's press before the keyboard thread's round, its release still queued, was woken through its port by that round: {read_before}; it read the release after that: {both}; it ended with its own code: {gone}; the console had the screen again: {back}{}",
            verdict(ok)
        ),
    );
    ok
}

/// Step 9: more keys than the launcher's channel has room for, while the launcher reads nothing (TASKS item 429). The
/// program hands on every key that it has read. If the channel is full, it waits.
fn many(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "a holder of many keys was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let id = program.process.id();
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    let ready = program.until(READY, &mut keys, &others, tsc_hz).is_some();
    let bytes = kbd::bytes().saturating_add(2 * u64::from(MANY));
    say(com1, format_args!("twelve keys with the channel unread"));
    sched::yield_until(|| kbd::bytes() >= bytes, tsc_hz, PATIENCE);
    let typed = kbd::bytes() >= bytes;
    // One second more, so that the program has written as many as there is room for, and waits.
    sched::yield_until(|| false, tsc_hz, 1);
    let events = 2 * usize::from(MANY);
    let _ = gather(&program, &mut keys, &others, tsc_hz, |k| k.len() >= events);
    let all = keys
        .iter()
        .map(key)
        .eq((A..A + MANY).flat_map(|usage| [(usage, PRESSED, 0), (usage, RELEASED, 0)]));
    let recalled = display::recall();
    let ended = program.until(ENDED, &mut keys, &others, tsc_hz).is_some();
    let silent = others.get() == 0;
    let (ending, back) = program.let_go(tsc_hz);
    let gone = ending == Some(Ending::Exited(LET_GO));
    let own = own(com1, "a holder of many keys", id, &keys);
    let whole = ready && typed && all && keys.len() == events;
    let ok = whole && recalled && ended && silent && gone && back && own;
    say(
        com1,
        format_args!(
            "a holder of more keys than the channel had room for, while nobody read it, handed on every one, in order: {whole}; taken back with the display, its read answered loan_ended: {}; it ended with its own code: {gone}; the console had the screen again: {back}{}",
            recalled && ended && silent,
            verdict(ok)
        ),
    );
    ok
}

/// Step 6: the program has closed its keyboard and kept the screen, on which it drew once more. The key ends the
/// screen's loan whoever has the keyboard, and here nobody has.
fn screen_alone(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[ALONE], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "a holder that closes its keyboard was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let (mut keys, others) = (Vec::new(), Cell::new(0));
    // It says 1 with the first if it read back what it had drawn, and with the second if its close of the
    // keyboard's handle, which came before that drawing, succeeded.
    let drew = program.until(DREW, &mut keys, &others, tsc_hz) == Some(1);
    let closed = program.until(READY, &mut keys, &others, tsc_hz) == Some(1);
    let drew = drew && closed;
    say(
        com1,
        format_args!(
            "a holder drew on the screen once more after it had closed its keyboard, and read back what it had drawn: {drew}{}",
            verdict(drew)
        ),
    );
    let id = program.process.id();
    let on = || kbd::what_ended(id).cause == Some(Cause::Running);
    let (alone, before) = (closed && on(), lines());
    say(
        com1,
        format_args!("the secure attention key with the screen lent alone"),
    );
    sched::yield_until(|| !on() && with_the_console(), tsc_hz, PATIENCE);
    let what = kbd::what_ended(id);
    let taken = what.cause == Some(Cause::KeysCame) && with_the_console();
    kbd::wait_for_lines(what.lines, tsc_hz);
    let said = lines() == before + 1;
    let refused = refused_both(&program.process, com1);
    let (ending, back) = program.let_go(tsc_hz);
    let gone = ending == Some(Ending::Exited(LET_GO));
    let silent = keys.is_empty() && others.get() == 0;
    let ok = drew && alone && taken && said && refused && gone && silent && back;
    say(
        com1,
        format_args!(
            "a holder closed its keyboard and kept the screen: {alone}; the secure attention key ended its loan of the screen, and the console had the screen again: {taken}; it is lent neither again: {refused}; it ended with its own code: {gone}{}",
            verdict(ok)
        ),
    );
    ok
}

/// Step 7: the key is typed once the program has been lent the screen, and before the keyboard's lender is asked.
fn between_the_loans(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    let (before, both) = (lines(), Cell::new(false));
    let out: &Console = com1;
    let keys = |child: &ObjectRef<Process>| {
        let id = child.id();
        let on = || kbd::what_ended(id).cause == Some(Cause::Running);
        let was_on = on();
        say(
            &mut sched::here_console(),
            format_args!("the secure attention key between the two loans"),
        );
        sched::yield_until(|| !on(), tsc_hz, PATIENCE);
        let by_key = kbd::what_ended(id).cause == Some(Cause::KeysCame);
        let handle = kbd::lend_keyboard(child);
        both.set(was_on && by_key && refused_both(child, out));
        handle
    };
    let why = launch(out, launcher, &keys, &[], cpu)
        .map(|program| program.let_go(tsc_hz))
        .err();
    let told = why == Some(NotLaunched::Keyboard(NotLent::Refused(Refused::Escaped)));
    let back = || with_the_console() && lines() > before;
    sched::yield_until(back, tsc_hz, BACK_SECONDS);
    let said = lines() == before + 1;
    let (both, quiet, back) = (both.get(), kbd::quiet(), with_the_console());
    let ok = both && told && said && quiet && back;
    say(
        com1,
        format_args!(
            "the secure attention key came once a program had been lent the screen, and before it was lent the keyboard: both lenders refused it then: {both}; it was not launched, for that reason: {told}; no loan of the keyboard began: {quiet}; the console had the screen again: {back}{}",
            verdict(ok)
        ),
    );
    ok
}

/// Step 8: the program has ended by a fault of its own, and the key comes after that.
fn after_a_fault(com1: &mut Console, launcher: &Process, cpu: CpuIndex, tsc_hz: u64) -> bool {
    /// A page fault's vector.
    const PAGE_FAULT: u64 = 14;
    let fault: &[u8] = b"fault";
    let program = match launch(com1, launcher, &kbd::lend_keyboard, &[fault], cpu) {
        Ok(program) => program,
        Err(why) => {
            say(
                com1,
                format_args!(
                    "a holder that faults was not launched: {why}{}",
                    verdict(false)
                ),
            );
            return false;
        }
    };
    let over = || program.process.ending().is_some() && with_the_console();
    sched::yield_until(over, tsc_hz, PATIENCE);
    let page = match program.process.ending() {
        Some(Ending::Faulted {
            vector: PAGE_FAULT,
            address,
            ..
        }) => address & !(PAGE - 1),
        _ => 0,
    };
    let (faulted, before) = (page != 0 && with_the_console(), lines());
    say(
        com1,
        format_args!("the secure attention key after the program's own fault"),
    );
    sched::yield_until(|| lines() > before, tsc_hz, PATIENCE);
    let said = lines() == before + 1;
    let what = kbd::what_ended(program.process.id());
    let first = what.cause == Some(Cause::ProgramEnded) && !program.process.escaped();
    let (ending, back) = program.let_go(tsc_hz);
    // As if the page it touched were its whole screen, and the way back had taken it: so nothing but the mark
    // decides, and both answers show it.
    let judged = |marked| {
        picture::judge(&Seen {
            came: Came::Silent(ending.into()),
            marked,
            screen: Screen {
                at: page,
                pages: 1,
                taken: 1,
                refused: false,
            },
            back,
        })
    };
    let failure = judged(what.cause == Some(Cause::KeysCame)) == Picture::Failed;
    let by_the_mark = judged(true) == Picture::TakenBack;
    let ok = faulted && said && first && failure && by_the_mark && back;
    say(
        com1,
        format_args!(
            "a holder ended by a fault of its own: {faulted}; the secure attention key that came after it did not change what had ended its loan: {first}; that is a failure: {failure}; with the key's mark it would not be one: {by_the_mark}; the console had the screen again: {back}{}",
            verdict(ok)
        ),
    );
    ok
}
