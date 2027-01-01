//! The one place that starts the program a person types into (ADR-0021 Amendment 2, P1; TASKS item 444). In the
//! package's kernel alone, once in a start, behind the record's last line about the checks.
//!
//! The program lies ready since its own check ([`super::prepare`]), and only the kernel can reach it. Here:
//!
//! 1. **The machine is counted,** settled and before the loans, since each loan has objects of its own.
//! 2. **The mark for a stop's report is set** (`crate::typed_text`), and then the program is lent the screen and the
//!    keyboard, in that order. The right to the keyboard comes from here and from nowhere else (P3).
//! 3. **It is compared once more,** now with both loans, from its own table and from the list that its start record is
//!    written from (P4). Then its record is written, its first thread is queued, and the line `started` follows. Said
//!    before, that line could stand in the record of a program that then can't be started, since a full queue is seen
//!    only by the queueing itself. Another processor can run the program from then on, and it can end before the line is
//!    written. **`started` stands before the line about its end all the same:** the boot flow alone writes the program's
//!    lines, and it waits for the end only behind this one.
//! 4. **The boot flow waits** until the program's loan of the screen is over, whoever ended it. It halts the processor
//!    between two looks, since a person can take minutes.
//! 5. **What came first is the line about its end** (`alpha_page/typing_program.rs`). The last page stands a second
//!    after the end at the latest, once the screen is back.
//! 6. **If the program has ended, its memory is counted,** and one line more says whether it is free again
//!    ([`crate::freed`]).
//!
//! **A program that isn't started** is given up by a kernel thread, with interrupts on (`launch::given_up`), and never
//! here. If a loan had been made, it is taken back here first of all, and never left to that thread. A program that no
//! thread can take on comes back here, and is handed on again until one can ([`hand_on`]).
//!
//! **What every line here may say.** Those behind the program's prefix are P5's, and none has a number. The other lines
//! are for the project's own tests: the package's console leaves them out (`crate::after_the_checks`), and no rule rests
//! on that. None of them has an address, a key or a number that the program chose. What a comparison finds has a place
//! for an address ([`Differs::Page`]), but the comparison made here asks for no page, so it never gives one.
#![forbid(unsafe_code)]

use core::cell::Cell;
use core::fmt::{self, Write};

use intuence_abi::{Error, Handle};
use intuence_frame::objref::ObjectRef;
use intuence_frame::trap::Pinned;

use super::{AtRest, NAME, Waiting, counts};
use crate::alpha::LastPage;
use crate::alpha_page::{
    Became, End, Kind, Memory, PAGE_WAITS_MS, Row, TYPING_PROGRAM, page_is_due,
};
use crate::console::{Console, LENDING};
use crate::cpu::{CpuIndex, rdtsc};
use crate::first_file::Differs;
use crate::freed::{self, Counts, Held, Screen, Seen};
use crate::keyboard::{Cause, Refused};
use crate::launch::given_up;
use crate::launch::ready_child::{ReadyChild, Tried};
use crate::lending::State;
use crate::process::{Ending, Limits, Process};
use crate::sched::{OTHERS_PATIENCE, Unsettled};
use crate::{display, ipc, kbd, memory, sched, typed_text};

/// The machine right before the loans: whether it was settled, and its counts.
type Before = (Result<(), Unsettled>, Option<Counts>);

/// Starts `program` and stays with it to its end: this is all that the boot flow does after the checks. `page` is the
/// last page, which isn't drawn yet.
///
/// The boot processor's scheduler runs for as long as that takes, as it does for the picture.
pub(crate) fn after_the_checks(
    flow: Pinned<'_>,
    com1: &mut Console,
    program: Waiting,
    page: &mut LastPage,
) {
    let tsc_hz = crate::time::tsc_hz();
    let mut times = Times::new();
    let Waiting {
        child,
        limits,
        held,
    } = program;
    // Without its timer nothing would end a wait here.
    if !sched::start_boot_processor(flow) {
        not_run(com1, &NotRun::NoTimer, page, tsc_hz);
        hand_on(child, tsc_hz);
        return;
    }
    let before: Before = (sched::settle(tsc_hz), counts(memory::stats()));
    let left = match start(com1, child, &limits) {
        Begun::Runs(process) => {
            say(com1, Became::Started);
            times.note(Step::Started);
            stay(
                flow,
                com1,
                process,
                (before, held),
                page,
                &mut times,
                tsc_hz,
            );
            None
        }
        Begun::Back(child, why) => {
            not_run(com1, &why, page, tsc_hz);
            Some(child)
        }
    };
    // The last page comes once the screen is back, however long that takes: the other processors' idle flows ask a
    // processor that doesn't answer again and again, and this one has nothing else to do.
    while !page.stands() && display::returning() {
        sched::yield_until(|| !display::returning(), tsc_hz, OTHERS_PATIENCE);
    }
    page.show(None);
    // Behind everything that a person sees or a record has, since it can go on for as long as the machine does.
    if let Some(child) = left {
        hand_on(child, tsc_hz);
    }
    sched::stop_boot_processor(flow);
}

/// Has `program` given up, which the record says is not started. The last page stands already.
pub(crate) fn not_started(flow: Pinned<'_>, program: Waiting) {
    let running = sched::start_boot_processor(flow);
    hand_on(program.child, crate::time::tsc_hz());
    if running {
        sched::stop_boot_processor(flow);
    }
}

/// One line about the program, behind its prefix.
fn say(com1: &mut Console, words: impl fmt::Display) {
    let _ = writeln!(com1, "{TYPING_PROGRAM}{words}");
}

/// Why the program was not started. For the project's own tests, but for whether a person's keys did it.
enum NotRun {
    /// The boot processor's timer didn't start, so nothing would end a wait there.
    NoTimer,
    /// A lender refused.
    Screen(display::NotLent),
    /// A lender refused.
    Keyboard(kbd::NotLent),
    /// It is not what it has to be.
    Differs(Differs),
    /// The kernel could not do it.
    Failed(Error),
}

impl NotRun {
    /// No program ran, so there is only the lenders' own answer to go by. Both have one of their own for the keys that
    /// take the screen back. If a step of lending the screen failed by itself too, that is a failure.
    fn became(&self) -> Became {
        match self {
            Self::Screen(display::NotLent::Escaped { step_failed: false })
            | Self::Keyboard(kbd::NotLent::Refused(Refused::Escaped)) => Became::TakenBack,
            _ => Became::DidNotStart,
        }
    }
}

impl fmt::Display for NotRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTimer => f.write_str("the boot processor's timer did not start"),
            Self::Screen(why) => write!(f, "the screen: {why}"),
            Self::Keyboard(why) => write!(f, "the keyboard: {why}"),
            Self::Differs(what) => write!(f, "{what}"),
            Self::Failed(error) => f.write_str(error.name()),
        }
    }
}

/// What came of [`start`].
enum Begun {
    /// The program is started. Nothing here can give it up any more.
    Runs(ObjectRef<Process>),
    /// It isn't, for this reason. It still waits, and may have been lent something.
    Back(ReadyChild, NotRun),
}

/// Lends `child` the screen and the keyboard, compares it once more and starts it, on the boot processor, which every
/// machine has. It can move from there.
fn start(com1: &Console, child: ReadyChild, limits: &Limits) -> Begun {
    // Nothing clears it: what is typed can lie in memory and in registers long after the loans.
    typed_text::typed_text_from_here();
    let why = Cell::new(None);
    let screen = |child: &ObjectRef<Process>| {
        display::lend_display(child, com1).map_err(|refused| {
            why.set(Some(NotRun::Screen(refused)));
            Error::NotSupported
        })
    };
    let keyboard = |child: &ObjectRef<Process>| {
        // The right and the loan are given in one place, so no constant that somebody copies gives the right.
        child.let_keyboard();
        kbd::lend_keyboard(child).map_err(|refused| {
            why.set(Some(NotRun::Keyboard(refused)));
            Error::AccessDenied
        })
    };
    let first_thread = child.first_thread().clone();
    let look = |process: &ObjectRef<Process>, handles: &[(Handle, u32)]| {
        AtRest {
            process,
            first_thread: &first_thread,
            handles,
        }
        .compare(limits, false, None, true)
        .map_err(|differs| {
            why.set(Some(NotRun::Differs(differs)));
            Error::WrongType
        })
    };
    match child.try_start(CpuIndex::BOOT, Some(&screen), Some(&keyboard), look) {
        Tried::Started(process) => Begun::Runs(process),
        Tried::Refused(child, error) => {
            Begun::Back(child, why.take().unwrap_or(NotRun::Failed(error)))
        }
    }
}

/// The program never ran: what it had been lent is taken back, the record says what became of it, and the last page is
/// drawn.
fn not_run(com1: &mut Console, why: &NotRun, page: &mut LastPage, tsc_hz: u64) {
    // First of all, before anything here waits (the Chief Security Architect's condition of 2026-12-31). The keyboard's
    // loan ends with the screen's.
    let _ = display::recall();
    let _ = writeln!(
        com1,
        "intuence-kernel: {NAME}: the program was not started: {why}"
    );
    let became = why.became();
    // If the keys came, their own line comes first, whole.
    kbd::wait_for_lines(kbd::lines_promised(), tsc_hz);
    say(com1, became);
    sched::yield_until(with_the_console, tsc_hz, OTHERS_PATIENCE);
    page.show(became.row());
}

/// Hands `child` to a kernel thread, which gives it up, and waits for that. It is the last thing that the boot flow does:
/// the last page stands, and the record has all its lines.
///
/// **A child that no thread can take on is never dropped here.** Its net would give it up on the spot, with interrupts
/// off. It is handed on again a second later, for as long as the machine is on. Nothing can start it meanwhile, and it has
/// no loan, so nobody waits for it.
fn hand_on(mut child: ReadyChild, tsc_hz: u64) {
    let before = given_up::so_far().count;
    loop {
        // A full queue would refuse the thread, as it refuses the child's own first one. So this waits for a processor
        // with room first.
        let cpu = sched::a_processor_with_room(CpuIndex::BOOT, tsc_hz).unwrap_or(CpuIndex::BOOT);
        match given_up::by_a_thread(child, cpu) {
            None => break,
            Some(back) => child = back,
        }
        sched::yield_until(|| false, tsc_hz, 1);
    }
    let done = || given_up::so_far().count != before;
    sched::yield_until(done, tsc_hz, OTHERS_PATIENCE);
}

/// The console has the screen, and may lend it again.
fn with_the_console() -> bool {
    LENDING.state() == State::Console
}

/// `ending`, as the line on it is judged by.
fn end(ending: Ending) -> End {
    match ending {
        Ending::Exited(code) => End::Exited(code),
        Ending::Faulted { vector, .. } => End::Exception(vector),
        Ending::Refused { .. } => End::RefusedCall,
        Ending::Damaged(_) => End::DamagedPage,
    }
}

/// Waits for the end of `process`'s loan, says how it came, draws the last page, and counts the program's memory if it
/// has ended. `before` and `held` are what the machine held right before the loans, and what the ready program held.
fn stay(
    flow: Pinned<'_>,
    com1: &mut Console,
    process: ObjectRef<Process>,
    (before, held): (Before, Held),
    page: &mut LastPage,
    times: &mut Times,
    tsc_hz: u64,
) {
    let id = process.id();
    while kbd::what_ended(id).cause == Some(Cause::Running) {
        sched::rest(flow);
    }
    let over = rdtsc();
    times.note(Step::Over);
    let cause = kbd::what_ended(id).cause;
    let ending = || process.ending().map(end);
    // Of a program that lost its screen in another way there is nothing to wait for: it may go on for ever.
    let known = || cause != Some(Cause::ProgramEnded) || ending().is_some();
    let judged = || {
        // The core has said that the loan is over, and never says anything else again.
        Became::after(cause, ending()).unwrap_or(Became::EndedByAFault(Kind::LostSight))
    };
    let waited = || millis(rdtsc().wrapping_sub(over), tsc_hz);
    let due = || page_is_due(with_the_console(), known(), waited());
    sched::yield_until(
        || due() || waited() >= PAGE_WAITS_MS,
        tsc_hz,
        OTHERS_PATIENCE,
    );
    if !with_the_console() {
        // Whoever ended the loan gives the screen back: the program's end, its own call, or the keyboard's thread after
        // the keys. If none has done it in that second, it is taken here.
        let _ = display::recall();
    }
    if due() {
        show(page, if known() { judged().row() } else { None }, times);
    }
    sched::yield_until(known, tsc_hz, OTHERS_PATIENCE);
    // If the keys came, their own line comes first, whole.
    kbd::wait_for_lines(kbd::what_ended(id).lines, tsc_hz);
    let became = judged();
    say(com1, became);
    show(page, became.row(), times);
    if became.has_ended() {
        drop(process);
        let (memory, freed) = count(before, held, tsc_hz);
        say(com1, memory);
        show(page, memory.row(), times);
        times.note(Step::Counted);
        times.say(com1, (held, freed), tsc_hz);
    }
}

/// Shows the last page with `row`, and notes the moment in which it comes to stand, however late that is.
fn show(page: &mut LastPage, row: Option<Row>, times: &mut Times) {
    let stood = page.stands();
    page.show(row);
    if !stood && page.stands() {
        times.note(Step::Page);
    }
}

/// Counts the machine after the program's end, and judges whether all that it had is free again. Nothing here holds on
/// to the program any more.
///
/// Three waits, each of ten seconds at the most but the last: the settle's own; two things that no settle waits for, the
/// keyboard's object, which its thread gives back in a round of its own, and the screen; and two seconds until the
/// counts agree, as every check waits that compares them.
fn count((settled_before, before): Before, held: Held, tsc_hz: u64) -> (Memory, Option<Held>) {
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    sched::yield_until(kbd::quiet, tsc_hz, OTHERS_PATIENCE);
    let screen = || {
        // Asked first. The other way round, the last step of the way back could come between the two questions, and a good
        // start would say of a screen that is back that it never comes.
        let returning = display::returning();
        Screen::of(LENDING.state(), returning)
    };
    sched::yield_until(|| screen() != Screen::OnItsWay, tsc_hz, OTHERS_PATIENCE);
    let freed = || {
        let now = counts(memory::stats())?;
        Some(before?.more_than(now))
    };
    sched::yield_until(|| freed() == Some(held), tsc_hz, 2);
    let freed = freed();
    let Some(came_free) = freed else {
        // Not reached: the heap exists, or no program would have been made.
        return (Memory::NotAccountedFor, None);
    };
    let judged = freed::judge(&Seen {
        before: settled_before,
        after: settled_after,
        keyboard_is_back: kbd::quiet(),
        screen: screen(),
        held,
        freed: came_free,
    });
    (judged, freed)
}

/// `ticks` of the time-stamp counter in milliseconds.
fn millis(ticks: u64, tsc_hz: u64) -> u64 {
    ticks / (tsc_hz / 1_000).max(1)
}

/// The steps here whose times the build for tests says.
#[derive(Clone, Copy)]
enum Step {
    /// The program's first thread had been queued.
    Started,
    /// The boot flow saw that the program's loan of the screen was over.
    Over,
    /// The last page stood, for the first time.
    Page,
    /// The line on the program's memory was written.
    Counted,
}

/// When those steps came. The published kernel keeps none of it, and doesn't have the words either.
#[cfg(not(intuence_open_record))]
struct Times;

#[cfg(not(intuence_open_record))]
impl Times {
    const fn new() -> Self {
        Self
    }

    const fn note(&mut self, _: Step) {}

    const fn say(&self, _: &mut Console, _: (Held, Option<Held>), _: u64) {}
}

/// When those steps came, on the time-stamp counter, behind the moment in which the boot flow came here. 0 for one that
/// didn't come.
#[cfg(intuence_open_record)]
struct Times {
    here: u64,
    steps: [u64; 4],
}

#[cfg(intuence_open_record)]
impl Times {
    fn new() -> Self {
        Self {
            here: rdtsc(),
            steps: [0; 4],
        }
    }

    fn note(&mut self, step: Step) {
        if let Some(at) = self.steps.get_mut(step as usize) {
            *at = rdtsc();
        }
    }

    /// Says how long the steps took, and what the ready program held against what came free.
    fn say(&self, com1: &mut Console, (held, freed): (Held, Option<Held>), tsc_hz: u64) {
        let [started, over, page, counted] = self.steps;
        let from = |start: u64, end: u64| millis(end.saturating_sub(start), tsc_hz);
        let _ = writeln!(
            com1,
            "intuence-kernel: alpha: open record build: {} ms from the last line about the checks to the start, {} ms from the program's end to the last page and {} ms to the line on its memory",
            from(self.here, started),
            from(over, page),
            from(over, counted)
        );
        let _ = write!(
            com1,
            "intuence-kernel: alpha: open record build: ready it held {held}"
        );
        let _ = match freed {
            Some(freed) => writeln!(com1, "; {freed} came free"),
            None => writeln!(com1, "; what came free could not be counted"),
        };
    }
}
