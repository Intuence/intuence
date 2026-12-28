//! The boot proof's part on calls that meet (ADR-0005 K4 (2), (5) and (6), K9 (5), (13) and (18); TASKS item
//! 246): a start of a child, and at the same time another start, a change to the child's memory, or a
//! holder of that memory that moves.
//!
//! - **Held still** ([`held_still`]): the kernel takes the other side's place and stops halfway through it.
//!   While it holds a child's address space closed, as a start does, another start and all three changes
//!   are refused. While one of the child's mappings is being changed, a start is refused. So the order is
//!   known here and each call has one right answer: these are the cases that show whether a check is
//!   missing.
//! - **Two threads** of one program make the calls, on two processors where there are more than one. One
//!   message lets both go. Which of them comes first isn't known, and both answer into one log. So a round
//!   is right if its answers are, in whatever order they came, together with what the kernel then finds:
//!   - both start the same child: one start is done, and one thread has run;
//!   - each starts a child of its own, where the kernel waits for one child: one is ready, and the other is
//!     its creator's as before;
//!   - one starts the child and the other maps an object into it, to which a handle is open: either the
//!     start is done and the map is refused, or the other way round;
//!   - one starts the child, again and again, and the other passes its last handle to the stack's object on,
//!     by a copy and in a message to itself: every start is refused. Once the handle is closed, one is done.
//!
//! **What this doesn't show.** That any one order came up. How the rounds ended is counted and printed, and
//! nothing is judged by it: on one processor nearly all of them have one thread behind the other. Every
//! order is what the Loom models of `intuence_sync::stage` go through.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::convert::Infallible;
use core::fmt::Write;
use core::ops::Range;
use core::sync::atomic::Ordering;

use intuence_abi::limits::DEADLINE_INFINITE;
use intuence_abi::{Error, Handle, OK, process_limits, rights, signals, syscall as sys};
use intuence_frame::objref::ObjectRef;
use intuence_frame::sync::stage;

use super::super::memory_objects::{
    FIXED, OBJECT_1, PLENTY, Program, READ, READ_WRITE, create_object, limits, map_object,
    map_pages, out, protect_mapping, request_at, unmap_mapping,
};
use super::super::ready::{kernel_channel, tell};
use super::super::{
    Arg, CODE, Imm, LIST, RECV, STACK_1, Step, close, copy_handle, create, dup, h, read_handles,
    readable, send, slot_addr, step, wait,
};
use super::ready_child::{record_of, stack_into};
use super::{
    A, ASKED_LIMITS, ASKED_START, CHILD, CHILD_STACK, CORE, GIVEN, GO, GRANTS, Guarded, INTO_CHILD,
    KEPT, KEPT_2, MAPPED, O, O_2, SECOND, WRONG, aim, asked_limits, costs, has_page,
    is_its_creators, not_set_up, outfit, pinned, process_create, put, reached, until_told, verdict,
    wrong_at,
};
use crate::console::Console;
use crate::cpu::{CpuIndex, without_interrupts};
use crate::handles::Need;
use crate::launch::ready_child::{ReadyChild, open_place, wait_over};
use crate::mapping::{Allow, PAGE};
use crate::memory_object::process_of;
use crate::paging::Access;
use crate::process::{Ending, Launches, Limits, MemoryLimits, Process};
use crate::sched;

/// How many rounds each race has, each with a program of its own.
const ROUNDS: usize = 16;
/// How often the last handle to the stack's object is passed on, and how many starts are tried meanwhile.
const MOVES: usize = 16;

/// Where the second thread's script is, on pages of its own.
const SCRIPT_1: u64 = 0x56_0000;
const SCRIPT_1_PAGES: u64 = 2;
/// The steps of one move, and of the longest script there: its wait, its moves and its end.
const MOVE: usize = 6;
const _: () = assert!((1 + MOVES * MOVE + 1) as u64 * 64 <= SCRIPT_1_PAGES * PAGE);

/// The map request for a second object in the child, beside its stack.
const BESIDE: u64 = 5;
const BESIDE_AT: u64 = CHILD_STACK + 2 * PAGE;
const _: () = assert!(
    wrong_at(WRONG.len()) <= request_at(BESIDE) && request_at(BESIDE + 1) <= out(0),
    "behind the other requests and before the results"
);

/// The slot of a second channel from the kernel, for the one thread that goes on after a race.
const AFTER: u64 = 16;

/// A program that may launch in the form `how` and can pay for `children` children under `child`. It has no
/// script yet.
fn creator(how: Launches, child: Limits, children: u64) -> Option<Program> {
    let (cost, _) = costs(child)?;
    let bound = Limits {
        children: cost.checked_mul(children)?,
        ..limits(2, 1, PLENTY)
    };
    outfit(bound, how, child.handles)
}

/// A start of `process` that gives it no handle.
pub(super) fn start_bare(process: Arg, want: i64) -> Step {
    let (asked, none) = (Imm(ASKED_START), Imm(0));
    let args = [process, asked, Imm(GIVEN), none, Imm(GRANTS), none];
    step("", sys::PROCESS_START, &args, want)
}

/// The child whose handle is in `creator`'s `slot`.
pub(super) fn child_in(creator: &Process, slot: u64) -> Option<ObjectRef<Process>> {
    let handle = creator.memory()?.read_u64(slot_addr(slot))?;
    process_of(creator, handle, Need::NOTHING).ok()
}

/// Whether `child` has run: its one call ended it, with the place of its record.
pub(super) fn has_run(child: &Process, tsc_hz: u64) -> bool {
    let raised = || child.termination().raised();
    sched::yield_until(raised, tsc_hz, sched::OTHERS_PATIENCE);
    let at = record_of(child);
    raised() && at.is_some() && child.ending() == at.map(Ending::Exited)
}

// ------------------------------------------------------------------ held still

/// What [`held_still`] found.
struct HeldStill {
    /// A start and all three changes were refused while the space was closed.
    closed: bool,
    /// The changes were done once it was open again.
    open: bool,
    /// A start was refused while a mapping was being changed.
    busy: bool,
    /// The same start was done after that, and the child ran.
    ran: bool,
}

/// A child whose creator finds the kernel halfway through another start of it, and then halfway through a
/// change to its stack.
///
/// The child may have one mapping, and has it. So a map that didn't ask whether the space is open would be
/// refused all the same, but with `limit`. Once it is open the unmap makes room for the map.
fn held_still(com1: &mut Console, bsp: CpuIndex, tsc_hz: u64) -> Option<HeldStill> {
    let mut program = creator(Launches::Start, CHILD, 1)?;
    let s = &mut program.script;
    s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
    stack_into(s, A, O);
    s.call(create_object(OBJECT_1, O_2, OK));
    let made = 0..s.reported();
    until_told(s);

    let denied = Error::AccessDenied.raw();
    s.call(start_bare(h(A), Error::InvalidArgs.raw()));
    s.call(map_object(h(A), h(O_2), INTO_CHILD, out(MAPPED), denied));
    s.call(unmap_mapping(h(A), CHILD_STACK, PAGE, denied));
    s.call(protect_mapping(h(A), CHILD_STACK, PAGE, READ, denied));
    let closed = made.end..s.reported();
    until_told(s);

    // The map comes last, so the child runs with a stack that it can write to.
    s.call(protect_mapping(h(A), CHILD_STACK, PAGE, READ, OK));
    s.call(unmap_mapping(h(A), CHILD_STACK, PAGE, OK));
    s.call(map_object(h(A), h(O_2), INTO_CHILD, out(MAPPED), OK));
    s.call(close("", h(O_2), OK));
    let open = closed.end..s.reported();
    until_told(s);

    s.call(start_bare(h(A), Error::ShouldWait.raw()));
    let busy = open.end..s.reported();
    until_told(s);

    s.call(start_bare(h(A), OK));
    s.call(wait("", h(A), signals::TERMINATED, DEADLINE_INFINITE, OK));
    let over = busy.end..s.reported();

    let ready = Guarded::new(program)?;
    let (holder, go) = kernel_channel(&ready, GO)?;
    let creator = &ready.process;
    pinned(&ready, bsp)?;
    let there = |part: &Range<usize>| reached(creator, part.end, tsc_hz);
    let on = |part: &Range<usize>| tell(&holder, go) && there(part);
    there(&made).then_some(())?;
    let child = child_in(creator, A)?;
    let space = creator.memory()?;
    aim(creator, &space)?;
    drop(space);

    let held = stage::close(&*child, || Ok::<(), Infallible>(())).is_ok();
    let on_closed = on(&closed);
    if held {
        stage::open(&*child, || {});
    }
    let on_open = on(&open);
    let begun = without_interrupts(|| child.mappings.lock().begin(CHILD_STACK, 1, false));
    let on_busy = on(&busy);
    if let Ok(allow) = begun {
        without_interrupts(|| child.mappings.lock().end(CHILD_STACK, allow));
    }
    let on_over = on(&over);
    let ran = has_run(&child, tsc_hz);
    let gone = ready.gone(tsc_hz, sched::OTHERS_PATIENCE);
    ready.explain(com1, "launch", "process.launch");
    Some(HeldStill {
        closed: held && on_closed && ready.right_in(&closed),
        open: on_open && ready.right_in(&open),
        busy: begun == Ok(Allow::ReadWrite) && on_busy && ready.right_in(&busy),
        ran: on_over && ready.right_in(&over) && ran && gone,
    })
}

// ------------------------------------------------------------------ two threads

/// A program with two threads. Its first one has made what a race needs and waits for the kernel. The second
/// one waits for the same message from its first step on.
struct Racers {
    ready: Guarded,
    /// The kernel's channel to it: the process that has the kernel's end, and that end.
    holder: Process,
    go: Handle,
    /// How many reports it had made before the race.
    before: usize,
}

impl Racers {
    /// `program`, whose own script is the first thread's, with `second` for the other one. The first thread
    /// starts on `cpu`, and the kernel comes back once it has made `before` reports.
    fn new(
        mut program: Program,
        second: &[Step],
        before: usize,
        cpu: CpuIndex,
        tsc_hz: u64,
    ) -> Option<Self> {
        let image = &mut program.image;
        image.map(STACK_1, 1, Access::ReadWrite)?;
        image.map(SCRIPT_1, SCRIPT_1_PAGES, Access::Read)?;
        image.write_script(SCRIPT_1, second)?;
        let ready = Guarded::new(program)?;
        let (holder, go) = kernel_channel(&ready, GO)?;
        pinned(&ready, cpu)?;
        reached(&ready.process, before, tsc_hz).then_some(())?;
        Some(Self {
            ready,
            holder,
            go,
            before,
        })
    }

    /// Starts the second thread on `cpu`, and sends the message once both threads wait for it.
    fn go(&self, cpu: CpuIndex, tsc_hz: u64) -> Option<()> {
        let process = &self.ready.process;
        Process::start_thread_pinned(process, cpu, CODE, STACK_1 + PAGE, SCRIPT_1).ok()?;
        let both = || process.waiting.load(Ordering::Acquire) == 2;
        sched::yield_until(both, tsc_hz, sched::OTHERS_PATIENCE);
        (both() && tell(&self.holder, self.go)).then_some(())
    }

    /// Both threads have ended by themselves, and all that the program held is back.
    fn gone(&self, tsc_hz: u64) -> bool {
        self.ready.gone(tsc_hz, sched::OTHERS_PATIENCE)
            && self.ready.process.ending() == Some(Ending::Exited(0))
    }

    /// What both threads have reported in the race so far, in the order of the values.
    fn answers(&self) -> Vec<u64> {
        let reports = self.ready.process.reports().into_iter();
        let mut answers: Vec<u64> = reports.skip(self.before).collect();
        answers.sort_unstable();
        answers
    }
}

/// The one refusal among `answers`, if the others are `done` calls that were done.
fn refusal(answers: &[u64], done: usize) -> Option<i64> {
    let (&refused, others) = answers.split_last()?;
    let right = others.len() == done && others.iter().all(|&answer| answer == OK as u64);
    right.then_some(refused as i64)
}

/// How a round ended.
struct Round {
    /// Which of the right ways it was. `None` for any other.
    way: Option<usize>,
    answers: Vec<u64>,
}

/// How the rounds of a race ended.
#[derive(Default)]
struct Tally {
    /// How many ended in each of the right ways.
    ways: [usize; 4],
    /// The first one that ended in another way, and its answers.
    wrong: Option<(usize, Vec<u64>)>,
}

impl Tally {
    /// Runs [`ROUNDS`] rounds. `None` if one could not be set up.
    fn of(mut round: impl FnMut() -> Option<Round>) -> Option<Self> {
        let mut tally = Self::default();
        for k in 0..ROUNDS {
            let Round { way, answers } = round()?;
            if let Some(count) = way.and_then(|way| tally.ways.get_mut(way)) {
                *count = count.saturating_add(1);
            } else if tally.wrong.is_none() {
                tally.wrong = Some((k, answers));
            }
        }
        Some(tally)
    }

    /// Whether every round ended in one of the right ways. If not, a line says how the first wrong one did.
    fn right(&self, com1: &mut Console, race: &str) -> bool {
        if let Some((k, answers)) = &self.wrong {
            let _ = writeln!(
                com1,
                "intuence-kernel: launch: {race}, round {k}: the answers {answers:x?}, or what the kernel found after them, are not right{}",
                verdict(false)
            );
        }
        self.wrong.is_none()
    }
}

/// Both threads start the same child.
fn same_child(cpus: [CpuIndex; 2], tsc_hz: u64) -> Option<Round> {
    let mut program = creator(Launches::Start, CHILD, 1)?;
    let s = &mut program.script;
    s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
    stack_into(s, A, O);
    let before = s.reported();
    let race = [readable(h(GO)), start_bare(h(A), OK)];
    for step in race {
        s.call(step);
    }
    let [one, other] = cpus;
    let racers = Racers::new(program, &race, before, one, tsc_hz)?;
    let creator = &racers.ready.process;
    let child = child_in(creator, A)?;
    let space = creator.memory()?;
    aim(creator, &space)?;
    drop(space);
    racers.go(other, tsc_hz)?;
    let gone = racers.gone(tsc_hz);
    let ran = has_run(&child, tsc_hz);

    let answers = racers.answers();
    let way = match refusal(&answers, 3) {
        Some(e) if e == Error::InvalidArgs.raw() => Some(0),
        Some(e) if e == Error::AccessDenied.raw() => Some(1),
        _ => None,
    };
    Some(Round {
        way: way.filter(|_| gone && ran),
        answers,
    })
}

/// Each thread starts a child of its own, and the kernel waits for one child. Then each unmaps the stack of
/// its child: that is done in the child that is still its creator's, and refused in the one that is ready.
fn one_place(cpus: [CpuIndex; 2], tsc_hz: u64) -> Option<Round> {
    let place = open_place().ok()?;
    let mut program = creator(Launches::Ready(place.clone()), CHILD, 2)?;
    let s = &mut program.script;
    for (child, object) in [(A, O), (SECOND, O_2)] {
        s.call(process_create(ASKED_LIMITS, child, out(CORE), OK));
        stack_into(s, child, object);
    }
    let before = s.reported();
    let race = |child| {
        [
            readable(h(GO)),
            start_bare(h(child), OK),
            unmap_mapping(h(child), CHILD_STACK, PAGE, OK),
        ]
    };
    for step in race(A) {
        s.call(step);
    }
    let [one, other] = cpus;
    let racers = Racers::new(program, &race(SECOND), before, one, tsc_hz)?;
    let creator = &racers.ready.process;
    let (a, b) = (child_in(creator, A)?, child_in(creator, SECOND)?);
    // No child runs here, so the entry point stays where nothing can run.
    racers.go(other, tsc_hz)?;
    let gone = racers.gone(tsc_hz);

    let answers = racers.answers();
    let denied = Error::AccessDenied.raw() as u64;
    let done = OK as u64;
    let answered = answers == [done, done, done, done, denied, denied];
    let ready = wait_over(&place);
    let right = |filled: &ObjectRef<Process>, refused: &ObjectRef<Process>| {
        let is_ready = |ready: &ReadyChild| ObjectRef::same(ready.process(), filled);
        ready.as_ref().is_some_and(is_ready)
            && has_page(filled, CHILD_STACK, Allow::ReadWrite)
            && !has_page(refused, CHILD_STACK, Allow::ReadWrite)
            && is_its_creators(refused)
    };
    let way = if right(&a, &b) {
        Some(0)
    } else {
        right(&b, &a).then_some(1)
    };
    if let Some(ready) = ready {
        ready.give_up();
    }
    Some(Round {
        way: way.filter(|_| gone && answered),
        answers,
    })
}

/// One thread starts the child, and the other maps an object into it, to which a handle stays open. So the
/// two can't both be done.
///
/// A map that was asked for before the start can come to the child's records only after the child's end. The
/// answer is `invalid_args` then, since a process that has ended has no address space any more (D5). All that
/// is found here is that the child has run and ended, and not whether it had when the map was refused. So a
/// kernel that gave this answer for a child that still runs would pass. Two other parts hold that case: with
/// the space closed, [`held_still`]; and for a child that runs, the memory proof's line "once it runs, that
/// handle maps, unmaps and protects nothing there", where each call has to be refused with `access_denied`
/// while the child waits for a message. The order in the records themselves is a host test's:
/// `the_end_comes_before_the_stage_and_the_stage_before_the_records`.
fn map_and_start(cpus: [CpuIndex; 2], tsc_hz: u64) -> Option<Round> {
    // Room for a second mapping, so that nothing but the start can refuse it.
    let room = Limits {
        memory: MemoryLimits {
            mappings: 2,
            ..CHILD.memory
        },
        ..CHILD
    };
    let mut program = creator(Launches::Start, room, 1)?;
    let mut asked = asked_limits(room.handles);
    let mappings = (room.memory.mappings as u32).to_le_bytes();
    put(&mut asked, process_limits::MAPPINGS_AT, &mappings);
    program.image.write(ASKED_LIMITS, &asked)?;
    let beside = map_pages(READ_WRITE, FIXED, 0, 1, BESIDE_AT);
    program.image.write(request_at(BESIDE), &beside)?;

    let s = &mut program.script;
    s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
    stack_into(s, A, O);
    s.call(create_object(OBJECT_1, O_2, OK));
    let before = s.reported();
    s.call(readable(h(GO)));
    s.call(start_bare(h(A), OK));
    let second = [
        readable(h(GO)),
        map_object(h(A), h(O_2), BESIDE, out(MAPPED), OK),
    ];
    let [one, other] = cpus;
    let racers = Racers::new(program, &second, before, one, tsc_hz)?;
    let creator = &racers.ready.process;
    let child = child_in(creator, A)?;
    let space = creator.memory()?;
    aim(creator, &space)?;
    drop(space);
    racers.go(other, tsc_hz)?;
    let gone = racers.gone(tsc_hz);

    let answers = racers.answers();
    let mapped = || {
        child.ending().is_none()
            && has_page(&child, CHILD_STACK, Allow::ReadWrite)
            && has_page(&child, BESIDE_AT, Allow::ReadWrite)
            && is_its_creators(&child)
    };
    let way = match refusal(&answers, 3) {
        // Only the map can be refused so: the start's own right is there until a start is done.
        Some(e) if e == Error::AccessDenied.raw() => has_run(&child, tsc_hz).then_some(0),
        Some(e) if e == Error::InvalidArgs.raw() && mapped() => Some(1),
        // Not the start's answer, then: a child that has run was started.
        Some(e) if e == Error::InvalidArgs.raw() => has_run(&child, tsc_hz).then_some(3),
        // The start came while the map was being made.
        Some(e) if e == Error::ShouldWait.raw() => mapped().then_some(2),
        _ => None,
    };
    Some(Round {
        way: way.filter(|_| gone),
        answers,
    })
}

/// What [`moving_holder`] found.
struct Moving {
    /// Every start was refused while the handle moved, and every move was done.
    refused: bool,
    /// Once the handle was closed, the same start was done, and the child ran. `None` if the last step of the
    /// thread that moves it was not seen: then nothing was closed or started after it.
    ran: Option<bool>,
}

/// One thread starts the child [`MOVES`] times. The other passes the last handle to the stack's object on as
/// often: it copies it and closes the first one, and sends the copy to itself. So the object always has a
/// second holder, which is a handle or a message, and never the same one for long.
fn moving_holder(cpus: [CpuIndex; 2], tsc_hz: u64) -> Option<Moving> {
    let mut program = creator(Launches::Start, CHILD, 1)?;
    let s = &mut program.script;
    s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
    s.call(create_object(OBJECT_1, O, OK));
    s.call(map_object(h(A), h(O), INTO_CHILD, out(MAPPED), OK));
    s.call(create(KEPT));
    let before = s.reported();
    s.call(readable(h(GO)));
    for _ in 0..MOVES {
        s.call(start_bare(h(A), Error::InvalidArgs.raw()));
    }
    s.call(readable(h(AFTER)));
    s.call(close("", h(O), OK));
    s.call(start_bare(h(A), OK));
    s.call(wait("", h(A), signals::TERMINATED, DEADLINE_INFINITE, OK));

    let one_move: [Step; MOVE] = [
        dup("", h(O), rights::MEMORY_OBJECT, O_2, OK),
        close("", h(O), OK),
        copy_handle(slot_addr(O_2), LIST),
        send("", h(KEPT), 1, OK),
        read_handles("", h(KEPT_2), OK),
        copy_handle(RECV, slot_addr(O)),
    ];
    let mut second = alloc::vec![readable(h(GO))];
    for _ in 0..MOVES {
        second.extend(one_move);
    }

    let [one, other] = cpus;
    let racers = Racers::new(program, &second, before, one, tsc_hz)?;
    let creator = &racers.ready.process;
    let (after_holder, after) = kernel_channel(&racers.ready, AFTER)?;
    let child = child_in(creator, A)?;
    let space = creator.memory()?;
    aim(creator, &space)?;
    drop(space);
    racers.go(other, tsc_hz)?;

    // Two waits, the starts, and four calls for each move: two of its steps are the program's own.
    let done = 2 + 4 * MOVES;
    let raced = before + done + MOVES;
    let over = reached(creator, raced, tsc_hz);
    let answers = racers.answers();
    let (moved, starts) = answers.split_at_checked(done)?;
    let invalid = Error::InvalidArgs.raw() as u64;
    let refused = starts.len() == MOVES
        && moved.iter().all(|&answer| answer == OK as u64)
        && starts.iter().all(|&answer| answer == invalid);

    // The last step of all the moves makes no report: it puts the handle that came last where the first
    // thread finds it. Until then the closed one is there, whose value is another.
    let put_down = || {
        creator.memory().is_some_and(|space| {
            let last = space.read_u64(RECV);
            last.is_some() && space.read_u64(slot_addr(O)) == last
        })
    };
    if over {
        sched::yield_until(put_down, tsc_hz, sched::OTHERS_PATIENCE);
    }
    if !(over && put_down()) {
        return Some(Moving {
            refused: over && refused,
            ran: None,
        });
    }

    let told = tell(&after_holder, after);
    let gone = racers.gone(tsc_hz);
    let reports = creator.reports();
    let rest = reports.get(raced..).unwrap_or(&[]);
    let done = rest.len() == 4 && rest.iter().all(|&answer| answer == OK as u64);
    Some(Moving {
        refused,
        ran: Some(told && gone && done && has_run(&child, tsc_hz)),
    })
}

/// The processors of a program's two threads: two others than the boot processor where there are as many, so
/// that the kernel's own part in a round holds neither of them up.
fn two_of(cpus: &[CpuIndex], bsp: CpuIndex) -> [CpuIndex; 2] {
    let mut others = cpus.iter().copied().filter(|&cpu| cpu != bsp);
    let other = others.next().unwrap_or(bsp);
    [others.next().unwrap_or(bsp), other]
}

/// Prints what each part found and returns whether all of it is right.
pub(super) fn parts(com1: &mut Console, cpus: &[CpuIndex], bsp: CpuIndex, tsc_hz: u64) -> bool {
    let Some(still) = held_still(com1, bsp, tsc_hz) else {
        return not_set_up(com1, "creator that finds another start halfway");
    };
    let HeldStill {
        closed,
        open,
        busy,
        ran,
    } = still;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: while a child's memory was closed for a start, its creator could not start it a second time (invalid_args), nor map, unmap or protect anything there (access_denied): {closed}; once it was open again it could: {open}{}",
        verdict(closed && open)
    );
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: while a mapping of the child was being changed, it could not be started (should_wait): {busy}; after that it was, and it ran: {ran}{}",
        verdict(busy && ran)
    );

    let cpus = two_of(cpus, bsp);
    let (Some(same), Some(place), Some(map)) = (
        Tally::of(|| same_child(cpus, tsc_hz)),
        Tally::of(|| one_place(cpus, tsc_hz)),
        Tally::of(|| map_and_start(cpus, tsc_hz)),
    ) else {
        return not_set_up(com1, "program with two threads");
    };
    let one_start = same.right(com1, "two starts of one child");
    let [invalid, denied, ..] = same.ways;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: two threads started one child at the same time, {ROUNDS} times: each time one start was done and the child ran once: {one_start} (the other start was refused with invalid_args in {invalid} rounds and with access_denied in {denied}){}",
        verdict(one_start)
    );
    let one_ready = place.right(com1, "two children for one place");
    let [first, second, ..] = place.ways;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: two threads each started a child where the kernel waits for one, {ROUNDS} times: each time one child was ready, and the other was refused (access_denied) and still its creator's to change: {one_ready} (the first thread's child was ready in {first} rounds and the second's in {second}){}",
        verdict(one_ready)
    );
    let apart = map.right(com1, "a start and a map");
    let [no_map, shared, changing, ended] = map.ways;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: one thread started a child while another mapped an object into it that a handle still reached, {ROUNDS} times: each time one of the two was refused and the other done: {apart} (the map was refused with access_denied in {no_map} rounds, the start with invalid_args in {shared} and with should_wait in {changing}, and the map with invalid_args in {ended}, where the child was found to have run and ended){}",
        verdict(apart)
    );

    let Some(moving) = moving_holder(cpus, tsc_hz) else {
        return not_set_up(com1, "program that passes a handle on");
    };
    let refused = moving.refused;
    let Some(at_last) = moving.ran else {
        let _ = writeln!(
            com1,
            "intuence-kernel: launch: while one thread passed the last handle to the stack's object on {MOVES} times, by a copy and in a message, none of {MOVES} starts by another was done (invalid_args): {refused}; the last step of the thread that passed it on was not seen, so the handle was not closed and no start was tried after that{}",
            verdict(false)
        );
        return false;
    };
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: while one thread passed the last handle to the stack's object on {MOVES} times, by a copy and in a message, none of {MOVES} starts by another was done (invalid_args): {refused}; once the handle was closed the start was done, and the child ran: {at_last}{}",
        verdict(refused && at_last)
    );
    let held = closed && open && busy && ran;
    held && one_start && one_ready && apart && refused && at_last
}
