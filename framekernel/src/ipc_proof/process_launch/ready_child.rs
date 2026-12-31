//! The boot proof's part on a start in the form `Ready` (ADR-0005 K1 and the notes of 2026-12-23): the
//! launcher makes its child ready, and the kernel alone starts it or gives it up.
//!
//! - **Room for the loans:** a child whose table holds all that it is given, but not the kernel's two loans
//!   besides, is refused by the call, and is still its creator's to change.
//! - **At rest:** the launcher makes a child ready and ends. Nothing has run in the child then, no thread
//!   starts in it, no start closes it again, and the page of its record is empty. Then the kernel starts
//!   it. Its first instruction ends it, with the address of its record, and the record has its four
//!   handles and nothing after them.
//! - **What the launcher has lost** by then: the handles that it gave, `write` and `manage` on its handle
//!   to the child, and the right to launch. It has a second child, over which it still has its full say.
//!   So the refused start of that one shows the missing right alone, and leaves that child as it was.
//! - **Closed to its creator:** a map, an unmap and a protect in the ready child, by the kernel's own calls
//!   in the launcher's name ([`changes`]). The launcher's handle has no `write` any more and would be
//!   refused for that, which hides whether the address space refuses too. Before the start the same three
//!   calls are done. They are refused at the page of the record as well, which no program is told of.
//! - **A frame that held something else:** the frame of the record held a pattern until just before
//!   ([`patterned`]), so the empty page is one that the kernel has cleared. A record on another frame shows
//!   less and is no fault, and then the launcher and its child are made again, a few times at most
//!   ([`rested`]).
//! - **Each launcher has its own place:** while one's child is ready, the end of the kernel's wait for
//!   another finds nothing.
//! - **Given up:** the launcher waits for its child, and the kernel doesn't start it. It gives it up by
//!   name, or it tries to start it and a loan fails or the queue has no room for the first thread, or the
//!   child is dropped. Each time the launcher sees the child end and the other ends of the channels
//!   closed, and has its money back. No thread starts in it afterwards ([`has_ended`]).
//! - **Given up by a kernel thread,** with interrupts on as the call begins and at its last step: a child that is
//!   never to be started, by a thread on another processor if there is one; one whose loan failed, and whose last
//!   look isn't asked then; one that the last look before its start refused, with its own handles and an empty
//!   record; and one whose first thread found the queue full. That queue would refuse the kernel thread too, so it
//!   has room again first. After a failed try the child is handed back and still waits, and a second try is refused
//!   ([`still_waits`]). The launcher sees the same as above.
//! - **No thread takes it:** with a full queue no thread is made, and the child comes back to its caller as it was.
//!   Once there is room it goes to a thread. While it waits for that one, another child comes back as well. Then a
//!   thread gives up each of the two ([`no_thread_takes_it`]).
//! - **Too late:** the kernel has stopped waiting, and then a start comes to its last step. The program's own
//!   calls don't get that far any more, since they ask for the right first, so the kernel makes this one
//!   for the launcher. It is undone in full. Then the launcher makes both calls itself.
//! - **Held by its own child:** a launcher sends a handle to itself to an end that its child gets, makes the
//!   child ready and ends. Nobody reads the message. So the child holds its launcher, the launcher the place,
//!   and the place the child, and none of them goes by itself. The kernel ends its wait and gives the child
//!   up, and all of it is back ([`held_by_its_child`]).
//!
//! **What this doesn't show.** That the kernel's reference alone keeps a ready child once its launcher is
//! gone: the proof has a reference of its own, to look at the child. And from "ready" on the child's own
//! table has a handle to the child (`Attempt::fill` in `launch::by_a_program`), so it would stand without the
//! kernel's reference, too, and no boot can show that one by itself. No loan that succeeds is made here
//! either: the first program that gets one brings that. And the child only ends, so no program has tried to
//! write to its record here.
//!
//! Of the kernel thread it doesn't show three things. Interrupts are looked at twice, before the call and inside it
//! at its last step, and not in between. Too little memory for the thread is another reason than the full queue, and
//! has no boot. And that a child's handles close before whoever waits for it is told (`Process::give_up`) could be the
//! other way round here, and nobody would see it.
#![forbid(unsafe_code)]

use core::convert::Infallible;
use core::fmt::{self, Write};
use core::ops::Range;

use intuence_abi::limits::DEADLINE_INFINITE;
use intuence_abi::{Error, Handle, OK, ObjectType, rights, signals, start};
use intuence_frame::objref::ObjectRef;
use intuence_frame::proof_programs::STACK;
use intuence_frame::sync::stage::{self, Place};
use intuence_frame::userspace::{SharedFrame, UserSpace};

use super::super::memory_objects::{
    OBJECT_1, PLENTY, READ, READ_WRITE, create_object, limits, map_object, out, protect_mapping,
};
use super::super::ready::{kernel_channel, tell};
use super::super::{CODE, LIST, Script, close, copy_handle, h, send, slot_addr, wait};
use super::{
    A, ASKED_LIMITS, ASKED_NARROW, CHILD_STACK, CORE, Filled, GIVEN, GIVEN_X, GIVEN_Y, GO, Guarded,
    INTO_CHILD, ITSELF, MAPPED, O, O_2, OTHER_X, OTHER_Y, SECOND, X, aim, changes, costs,
    each_its_own, has_page, is_its_creators, no_changes, not_set_up, offer, outfit, pinned,
    process_create, process_start, reached, record_right, until_told, verdict,
};
use crate::console::Console;
use crate::cpu::{CpuIndex, without_interrupts};
use crate::handles::Need;
use crate::launch;
use crate::launch::by_a_program::{self, Asked};
use crate::launch::ready_child::{self, ReadyChild, Tried};
use crate::mapping::{Allow, PAGE};
use crate::memory_object::process_of;
use crate::process::{Ending, Launches, Limits, Process};
use crate::runqueue::{CAPACITY, QueueError};
use crate::sched;

/// What the child may hold: as in the other form, and the kernel's two loans besides.
const CHILD: Limits = Limits {
    handles: super::CHILD.handles + 2,
    ..super::CHILD
};

/// A launcher that has made its child, with a stack in it, and that now waits for the kernel.
struct Launcher {
    program: Guarded,
    /// Where it puts its child.
    place: ObjectRef<Place<ReadyChild>>,
    /// The kernel's channel to it: the process that has the kernel's end, and that end.
    holder: Process,
    go: Handle,
    child: ObjectRef<Process>,
    /// The child's entry point.
    entry: u64,
    /// Its reports up to its wait, and all those from there on. The first `told` have come once it has been
    /// told to go on.
    before: Range<usize>,
    told: usize,
    after: Range<usize>,
}

impl Launcher {
    /// Its script makes the calls of `first`, then its child, and those of `then` once it has been told to
    /// go on. Its purse pays for two children. `None` if it has no child then. If a call of its script is
    /// why, a line says which.
    fn new(
        com1: &mut Console,
        first: impl FnOnce(&mut Script),
        then: impl FnOnce(&mut Script),
        bsp: CpuIndex,
        tsc_hz: u64,
    ) -> Option<Self> {
        let (cost, _) = costs(CHILD)?;
        let bound = Limits {
            children: cost.checked_mul(2)?,
            ..limits(2, 1, PLENTY)
        };
        let place = ready_child::open_place().ok()?;
        let how = Launches::Ready(place.clone());
        let mut program = outfit(bound, how, CHILD.handles)?;
        let s = &mut program.script;
        offer(s);
        first(s);
        s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
        stack_into(s, A, O);
        let before = 0..s.reported();
        until_told(s);
        let told = s.reported();
        then(s);
        let after = before.end..s.reported();

        let program = Guarded::new(program)?;
        let (holder, go) = kernel_channel(&program, GO)?;
        // Pinned, so that it doesn't leave the queue that one of the parts fills.
        pinned(&program, bsp)?;
        let made = || {
            reached(&program.process, before.end, tsc_hz).then_some(())?;
            let space = program.process.memory()?;
            let entry = aim(&program.process, &space)?;
            let handle = space.read_u64(slot_addr(A))?;
            let child = process_of(&program.process, handle, Need::NOTHING).ok()?;
            Some((child, entry))
        };
        let Some((child, entry)) = made() else {
            program.explain(com1, "launch", "process.launch");
            return None;
        };
        Some(Self {
            program,
            place,
            holder,
            go,
            child,
            entry,
            before,
            told,
            after,
        })
    }

    /// Lets it go on.
    fn tell(&self) -> bool {
        tell(&self.holder, self.go)
    }

    /// It has ended by itself, and all that it held is back.
    fn gone(&self, tsc_hz: u64) -> bool {
        self.program.gone(tsc_hz, sched::OTHERS_PATIENCE)
            && self.program.process.ending() == Some(Ending::Exited(0))
    }

    /// Whether each of its calls returned what its script says, before its wait and after it.
    fn right(&self) -> (bool, bool) {
        let program = &self.program;
        (
            program.right_in(&self.before),
            program.right_in(&self.after),
        )
    }

    /// Says what was wrong with its script, if anything was, and returns whether its purse is whole once
    /// nobody has its child any more.
    fn repaid(self, com1: &mut Console, tsc_hz: u64) -> bool {
        let Self { program, child, .. } = self;
        drop(child);
        program.explain(com1, "launch", "process.launch");
        let purse = program.process.account.children();
        let whole = || purse.left() == purse.size();
        sched::yield_until(whole, tsc_hz, 2);
        whole()
    }
}

/// Maps a new object as the stack into the child in `slot`, and closes its handle, which goes to `object`.
pub(super) fn stack_into(s: &mut Script, slot: u64, object: u64) {
    s.call(create_object(OBJECT_1, object, OK));
    s.call(map_object(h(slot), h(object), INTO_CHILD, out(MAPPED), OK));
    s.call(close("", h(object), OK));
}

/// Whether every word of `space` from `from` to `to` is zero.
fn empty(space: &UserSpace, from: u64, to: u64) -> bool {
    (from..to)
        .step_by(8)
        .all(|at| space.read_u64(at) == Some(0))
}

/// Where the kernel keeps the place of `child`'s record.
pub(super) fn record_of(child: &Process) -> Option<u64> {
    without_interrupts(|| *child.record_at.lock())
}

/// How many frames get a pattern: far more than a start takes before the one for its record, and few enough
/// to lie in one word of the allocator's map.
const PATTERNED: usize = 24;
const PATTERN: u64 = 0xA5A5_5A5A_C3C3_3C3C;
/// What one word of the allocator's map covers.
const WORD: u64 = 64 * PAGE;

/// Fills [`PATTERNED`] frames with a pattern and gives them back. Returns where they are, and one frame more,
/// which has to be held for as long as the next frames should be some of them.
///
/// The next frame that anybody takes is one of them. The allocator begins at the word of its map that has
/// the place behind the last frame it gave out, and takes the lowest free frame there. All of these lie in
/// that word, and a lower one that was free would have been taken before them. The heap can come between:
/// each of these frames has a small object on it, for which it may have taken a page from the same word, and
/// it gives a page back once that is empty. The frame that is held has its object there too, so that page
/// stays. If the word had no room for all, the next try begins in the word after it. `None` without the
/// memory, or if no word had room.
fn patterned() -> Option<([u64; PATTERNED], SharedFrame)> {
    for _ in 0..4 {
        let mut places = [0; PATTERNED];
        let mut frames: [Option<SharedFrame>; PATTERNED] = [const { None }; PATTERNED];
        for (place, kept) in places.iter_mut().zip(&mut frames) {
            let frame = SharedFrame::new()?;
            let full = (0..PAGE as usize)
                .step_by(8)
                .all(|at| frame.write_u64(at, PATTERN));
            full.then_some(())?;
            *place = frame.phys().raw();
            *kept = Some(frame);
        }
        let held = SharedFrame::new()?;
        let next = held.phys().raw().checked_add(PAGE)?;
        let together = places.iter().all(|at| at / WORD == next / WORD);
        drop(frames);
        if together {
            return Some((places, held));
        }
    }
    None
}

/// What [`at_rest`] found.
struct AtRest {
    /// A child without room for the loans was refused, and still its creator's.
    narrow: bool,
    /// The launcher had lost all that a start takes, and the right to launch.
    lost: bool,
    /// The first child, which the launcher still had, was refused another start then, and was still its
    /// creator's to change.
    other: bool,
    /// The end of the wait for another launcher gave nothing while this one's child was ready.
    apart: bool,
    /// The kernel's own calls changed the child's memory before the start, and neither its stack nor the page
    /// of its record after it.
    closed: bool,
    /// The frame of its record had held a pattern.
    reused: bool,
    /// The child stood after its launcher had ended, and nothing could run in it.
    rests: bool,
    /// The kernel started it, and it ran with the right record.
    ran: bool,
}

impl AtRest {
    /// Whether all is as it should be, but that the record isn't on one of the frames that held a pattern.
    ///
    /// That says nothing against the kernel. A frame that somebody gives back late can lie below those in the
    /// same word of the allocator's map, and is taken before them.
    const fn missed_its_frame(&self) -> bool {
        let right = self.narrow && self.lost && self.other && self.apart && self.closed;
        right && self.rests && self.ran && !self.reused
    }
}

/// How often [`rested`] looks at a child at rest, at the most.
const TRIES: u32 = 4;

/// What [`at_rest`] found, and in which try. It is asked again if only the frame was missed, with a new
/// launcher each time. Any other wrong answer is the last one.
fn rested(
    com1: &mut Console,
    another: &Place<ReadyChild>,
    bsp: CpuIndex,
    tsc_hz: u64,
) -> Option<(AtRest, u32)> {
    let mut found = None;
    for tried in 1..=TRIES {
        let rest = at_rest(com1, another, bsp, tsc_hz)?;
        let again = rest.missed_its_frame();
        found = Some((rest, tried));
        if !again {
            break;
        }
    }
    found
}

/// A launcher that makes its child ready and ends, and a kernel that starts the child after that. `another`
/// is the place of a launcher that has made no child ready. The first look at it closes it for good, so a
/// later try finds nothing in it whatever happened, and is only made if the first one found nothing.
fn at_rest(
    com1: &mut Console,
    another: &Place<ReadyChild>,
    bsp: CpuIndex,
    tsc_hz: u64,
) -> Option<AtRest> {
    let (limit, denied) = (Error::Limit.raw(), Error::AccessDenied.raw());
    let without_room = |s: &mut Script| {
        s.call(process_create(ASKED_NARROW, SECOND, out(CORE), OK));
        s.call(process_start(h(SECOND), limit));
        stack_into(s, SECOND, O_2);
    };
    let makes_ready = |s: &mut Script| {
        s.call(process_start(h(A), OK));
        for given in [GIVEN_X, GIVEN_Y] {
            s.call(close("", h(given), Error::BadHandle.raw()));
        }
        no_changes(s);
        s.call(protect_mapping(h(A), CHILD_STACK, PAGE, READ, denied));
        s.call(process_start(h(A), denied));
        // Over this one it still has its full say.
        s.call(process_start(h(SECOND), denied));
        s.call(protect_mapping(h(SECOND), CHILD_STACK, PAGE, READ, OK));
        s.call(process_create(ASKED_LIMITS, X, out(CORE), denied));
    };
    let launcher = Launcher::new(com1, without_room, makes_ready, bsp, tsc_hz)?;
    let caller = &launcher.program.process;
    let child = &launcher.child;
    let space = child.memory()?;
    let its_second = caller.memory()?.read_u64(slot_addr(SECOND))?;
    let second = process_of(caller, its_second, Need::NOTHING).ok()?;
    let changed = changes(caller, child, CHILD_STACK)?;
    let (patterned, held) = patterned()?;
    let over = launcher.tell() && launcher.gone(tsc_hz);
    drop(held);
    let (narrow, lost) = launcher.right();
    // That its start was refused is among the launcher's answers.
    let other = lost && is_its_creators(&second) && has_page(&second, CHILD_STACK, Allow::Read);
    drop(second);

    let at = record_of(child);
    let refused = Some([Err(Error::AccessDenied); 3]);
    let closed = changed == [Ok(()); 3]
        && changes(caller, child, CHILD_STACK) == refused
        && at.is_some_and(|at| changes(caller, child, at) == refused);
    let frame = at.and_then(|at| child.frame_of(at));
    let reused = frame.is_some_and(|frame| patterned.contains(&frame.phys().raw()));
    // Before the end of the wait for this one, whose child is ready.
    let apart = ready_child::wait_over(another).is_none();
    let ready = ready_child::wait_over(&launcher.place);
    let rests = over
        && at.is_some_and(|at| empty(&space, at, at.saturating_add(PAGE)))
        && ready
            .as_ref()
            .is_some_and(|ready| ObjectRef::same(ready.process(), child) && rests(child, bsp));

    let started = ready.is_some_and(|ready| ready.start(bsp, None, None).is_ok());
    let raised = || child.termination().raised();
    sched::yield_until(raised, tsc_hz, sched::OTHERS_PATIENCE);
    // The record has the four handles of the other form's, and the page is empty after it.
    let size = start::size_of(super::CHILD.handles, &[], &[]).ok()? as u64;
    let ran = started
        && raised()
        && at.is_some_and(|at| {
            child.ending() == Some(Ending::Exited(at))
                && record_right(&space, at)
                && empty(&space, at.saturating_add(size), at.saturating_add(PAGE))
        });
    drop(space);
    let repaid = launcher.repaid(com1, tsc_hz);
    Some(AtRest {
        narrow,
        lost,
        other,
        apart,
        closed,
        reused,
        rests,
        ran: ran && repaid,
    })
}

/// Whether nothing has run in `child`, a thread is refused in it, and so is another start.
fn rests(child: &ObjectRef<Process>, cpu: CpuIndex) -> bool {
    let thread = Process::start_thread(child, cpu, CODE, STACK + PAGE, 0);
    let again = stage::close(&**child, || Ok::<(), Infallible>(()));
    thread.is_err()
        && matches!(again, Err(stage::Refused::Started))
        && child.ending().is_none()
        && !child.termination().raised()
}

/// How the kernel ends a ready child that it doesn't start.
#[derive(Clone, Copy)]
enum GivenUp {
    ByName,
    /// The loan of the display fails while the child is being started.
    LoanFails,
    /// Its processor's queue is full, so its first thread is refused. Its space is its own by then.
    QueueFull,
    /// The net: nobody ends it by name.
    Dropped,
    /// A kernel thread does it (`launch::given_up`), on another processor if the machine has one, beside the boot
    /// flow. The child was never to be started.
    InAThread,
    /// The same with a child that was handed back, since a loan failed.
    AfterALoan,
    /// The same with one that the last look before its start refused.
    AfterALook,
    /// The same with one whose first thread was refused by a full queue. Its space is its own by then.
    AfterNoRoom,
}

/// What came of one way to end a child: nothing, if all of it is right, or what wasn't. Each reason is said in one
/// place here, so that the line on it tells which one came.
type Way = Result<(), &'static str>;

/// Nothing if `right`, and `why` if not.
const fn must(right: bool, why: &'static str) -> Way {
    if right { Ok(()) } else { Err(why) }
}

/// A [`Way`] in a line of the record.
struct Said(Way);

impl fmt::Display for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Ok(()) => f.write_str("true"),
            Err(why) => write!(f, "false ({why})"),
        }
    }
}

/// Waits until a thread has given a child up, which is one more than `before`. Whether that came in time, was counted
/// once, and had interrupts on as the call began and at its last step.
fn counted_once(before: u64, tsc_hz: u64) -> Way {
    let done = || launch::given_up::so_far().count != before;
    sched::yield_until(done, tsc_hz, sched::OTHERS_PATIENCE);
    let now = launch::given_up::so_far();
    must(now.count != before, "no thread had given it up in time")?;
    must(
        now.count == before.wrapping_add(1),
        "more than one was counted",
    )?;
    must(now.on_as_it_began, "interrupts were off as the call began")?;
    must(
        now.on_at_its_last_step,
        "interrupts were off at the call's last step",
    )
}

/// Has a thread on processor `cpu` give `ready` up. The boot flow asks, on `bsp`.
///
/// On `bsp` no thread runs before the boot flow gives way. So a child that has ended there by the time the call comes
/// back was given up by its caller.
fn by_a_thread(ready: ReadyChild, cpu: CpuIndex, bsp: CpuIndex, tsc_hz: u64) -> Way {
    let child = ready.process().clone();
    let before = launch::given_up::so_far().count;
    let back = launch::given_up::by_a_thread(ready, cpu);
    must(back.is_none(), "no thread took it on")?;
    let by_its_caller = cpu == bsp && child.termination().raised();
    must(!by_its_caller, "it was given up before any thread ran")?;
    counted_once(before, tsc_hz)
}

/// The child that a try handed back, which has to have failed with `meant`.
fn refused(tried: Tried, meant: Error) -> Result<ReadyChild, &'static str> {
    match tried {
        Tried::Started(_) => Err("it was started"),
        Tried::Refused(child, why) if why == meant => Ok(child),
        Tried::Refused(..) => Err("its start failed for another reason"),
    }
}

/// `ready`, whose start has just failed, if it still waits: it hasn't ended, and it can't be tried again.
///
/// The answer to a second try doesn't show that by itself. One that went on would end with the same answer, since there
/// is no list to write a record from any more. But by then it would have lent to the child again and asked its look. So
/// the look mustn't be asked.
fn still_waits(ready: ReadyChild, cpu: CpuIndex) -> Result<ReadyChild, &'static str> {
    if ready.process().termination().raised() {
        return Err("it had ended before it was handed back");
    }
    let mut asked = false;
    let again = ready.try_start(cpu, None, None, |_, _| {
        asked = true;
        Ok(())
    });
    match again {
        Tried::Refused(ready, Error::InvalidArgs) if !asked => Ok(ready),
        _ => Err("a second try went on"),
    }
}

/// Fills `cpu`'s queue, makes `start` there, and returns whether that was refused for want of room. `over` lets go
/// of what filled the queue, and says whether it could.
///
/// The queue stays full until the start is over (ADR-0013 R1 (b)): what has ended there is reaped before it
/// is filled, what fills it is pinned and waits for the boot flow, and the launcher is pinned to it and
/// waits for its child. Once the child has been given up the launcher may leave, so the queue isn't counted
/// again then ([`Filled::release`]). While the child still waits the launcher does too, and the queue has to
/// be as it was before ([`Filled::empty`]).
fn refused_for_room(
    start: impl FnOnce() -> Option<Error>,
    over: fn(&Filled, u64) -> bool,
    cpu: CpuIndex,
    tsc_hz: u64,
) -> bool {
    let settled = sched::settle(tsc_hz).is_ok();
    let filled = Filled::new(cpu);
    let refused = start() == Some(Error::Limit);
    let over = over(&filled, tsc_hz);
    settled && filled.then == CAPACITY && refused && over
}

/// Whether `child`, which was given up, has ended for good: no thread starts in it any more, since it has
/// ended (ADR-0005 K9 (17)).
///
/// Only the child whose first thread found no room can show that. Its address space is its own by then, so
/// its stage would let a thread start. In the other ways of giving it up the stage refuses first, and with
/// the same answer. The answer has to be this one: a process that wasn't marked as ended would refuse the
/// thread too, for want of its address space, which has gone, and would answer `NoMemory`.
fn has_ended(child: &ObjectRef<Process>, cpu: CpuIndex) -> bool {
    let thread = Process::start_thread(child, cpu, CODE, STACK + PAGE, 0);
    thread.err() == Some(QueueError::Full)
}

/// A child whose loan of the display fails while it is being started: its last look isn't asked, and a thread gives it
/// up.
fn after_a_loan(ready: ReadyChild, bsp: CpuIndex, tsc_hz: u64) -> Way {
    let fails = |_: &ObjectRef<Process>| -> Result<Handle, Error> { Err(Error::NoMemory) };
    let mut asked = false;
    let tried = ready.try_start(bsp, Some(&fails), None, |_, _| {
        asked = true;
        Ok(())
    });
    must(!asked, "its last look was asked, though a loan had failed")?;
    let ready = still_waits(refused(tried, Error::NoMemory)?, bsp)?;
    by_a_thread(ready, bsp, bsp, tsc_hz)
}

/// A child that the last look before its start refuses. The look is asked while the child's record is still empty, with
/// the handles that the child had before, each with its role. Then a thread gives the child up.
fn after_a_look(ready: ReadyChild, bsp: CpuIndex, tsc_hz: u64) -> Way {
    let had = <[(Handle, u32); super::CHILD.handles]>::try_from(ready.handles()).ok();
    let mut found = None;
    let tried = ready.try_start(bsp, None, None, |child, handles| {
        let record = child.memory().zip(record_of(child));
        let is_empty = record.is_some_and(|(space, at)| {
            let end = at.saturating_add(PAGE);
            empty(&space, at, end)
        });
        found = Some((is_empty, had.is_some_and(|had| handles == had)));
        Err(Error::WrongType)
    });
    let (is_empty, the_same) = found.ok_or("its last look was not asked")?;
    must(is_empty, "its last look came once its record was written")?;
    must(the_same, "its last look was given other handles or roles")?;
    let ready = still_waits(refused(tried, Error::WrongType)?, bsp)?;
    by_a_thread(ready, bsp, bsp, tsc_hz)
}

/// A child whose first thread finds the queue full: the queue has room again, and then a thread gives the child up.
fn after_no_room(ready: ReadyChild, bsp: CpuIndex, tsc_hz: u64) -> Way {
    let child = ready.process().clone();
    let mut back = None;
    let start = || match ready.try_start(bsp, None, None, |_, _| Ok(())) {
        Tried::Started(_) => None,
        Tried::Refused(ready, why) => {
            back = Some(ready);
            Some(why)
        }
    };
    let for_room = refused_for_room(start, Filled::empty, bsp, tsc_hz);
    let ready = back.ok_or("it was started, though the queue was full")?;
    let ready = still_waits(ready, bsp)?;
    must(
        for_room,
        "it was refused for another reason than a full queue, or the queue had no room again",
    )?;
    by_a_thread(ready, bsp, bsp, tsc_hz)?;
    must(has_ended(&child, bsp), "a thread could still start in it")
}

/// A launcher that waits for its child to end, and whether it had made the child ready and waited by the time that it
/// had. `None` if it has no child.
fn waiting(com1: &mut Console, bsp: CpuIndex, tsc_hz: u64) -> Option<(Launcher, bool)> {
    let waits = |s: &mut Script| {
        s.call(process_start(h(A), OK));
        for (slot, signal) in [
            (A, signals::TERMINATED),
            (OTHER_X, signals::PEER_CLOSED),
            (OTHER_Y, signals::PEER_CLOSED),
        ] {
            s.call(wait("", h(slot), signal, DEADLINE_INFINITE, OK));
        }
        s.call(close("", h(A), OK));
    };
    let launcher = Launcher::new(com1, |_| {}, waits, bsp, tsc_hz)?;
    let started = launcher.told.saturating_add(1);
    let made = launcher.tell() && reached(&launcher.program.process, started, tsc_hz);
    Some((launcher, made))
}

/// Whether nothing had run in the child of `launcher`, and the launcher saw the child end and has its money back. `made`
/// as [`waiting`] has it.
///
/// It waits for the child's end and for the channels', so its own end says that it saw them. That is waited for whatever
/// became of the child, so that a way which failed is named in the line on it, and not by a launcher that had no time to
/// end.
fn its_creator_saw(com1: &mut Console, (launcher, made): (Launcher, bool), tsc_hz: u64) -> Way {
    let gone = launcher.gone(tsc_hz);
    let seen = made && gone && launcher.right() == (true, true);
    let child = &launcher.child;
    let never_ran = child.termination().raised() && child.ending().is_none();
    let repaid = launcher.repaid(com1, tsc_hz);
    must(never_ran, "something had run in it, or it had not ended")?;
    must(seen, "its creator did not see it end")?;
    must(repaid, "its creator did not have its money back")
}

/// Whether a launcher that waits for its child sees it end when the kernel gives it up in the way `how`,
/// before anything has run in it. `far` is another processor than `bsp`, if the machine has one.
fn given_up(
    com1: &mut Console,
    how: GivenUp,
    (bsp, far): (CpuIndex, CpuIndex),
    tsc_hz: u64,
) -> Option<Way> {
    let waiting = waiting(com1, bsp, tsc_hz)?;
    let (launcher, _) = &waiting;
    let ended = match (ready_child::wait_over(&launcher.place), how) {
        (None, _) => Err("no child was ready"),
        (Some(ready), GivenUp::ByName) => {
            ready.give_up();
            Ok(())
        }
        (Some(ready), GivenUp::LoanFails) => {
            let fails = |_: &ObjectRef<Process>| -> Result<Handle, Error> { Err(Error::NoMemory) };
            let failed = ready.start(bsp, Some(&fails), None).err();
            must(
                failed == Some(Error::NoMemory),
                "its start did not end with the loan's own error",
            )
        }
        (Some(ready), GivenUp::QueueFull) => {
            let start = || ready.start(bsp, None, None).err();
            let refused = refused_for_room(start, Filled::release, bsp, tsc_hz);
            must(
                refused && has_ended(&launcher.child, bsp),
                "its start was not refused for want of room, or a thread could still start in it",
            )
        }
        (Some(ready), GivenUp::Dropped) => {
            drop(ready);
            Ok(())
        }
        (Some(ready), GivenUp::InAThread) => by_a_thread(ready, far, bsp, tsc_hz),
        (Some(ready), GivenUp::AfterALoan) => after_a_loan(ready, bsp, tsc_hz),
        (Some(ready), GivenUp::AfterALook) => after_a_look(ready, bsp, tsc_hz),
        (Some(ready), GivenUp::AfterNoRoom) => after_no_room(ready, bsp, tsc_hz),
    };
    let seen = its_creator_saw(com1, waiting, tsc_hz);
    Some(ended.and(seen))
}

/// `ready`, which no thread can take on now: it has to come back to its caller, and to wait still.
fn comes_back(ready: ReadyChild, cpu: CpuIndex) -> Result<ReadyChild, &'static str> {
    let ready = launch::given_up::by_a_thread(ready, cpu).ok_or("it did not come back")?;
    if ready.process().termination().raised() {
        return Err("it had ended when it came back");
    }
    Ok(ready)
}

/// What [`no_thread_takes_it`] found.
struct NoThread {
    /// With no room for a thread, the child came back.
    no_room: Way,
    /// Once there was room it waited for its thread, and another child came back meanwhile.
    another_waits: Way,
    /// Then a thread gave up each of the two.
    both: Way,
}

/// Two ready children that come back to their caller, the one since the queue has no room for a thread, and the other
/// since the first one waits for its thread.
///
/// The boot flow doesn't give way between handing the first one on and the second one, so that thread hasn't run by
/// then.
fn no_thread_takes_it(com1: &mut Console, bsp: CpuIndex, tsc_hz: u64) -> Option<NoThread> {
    let first = waiting(com1, bsp, tsc_hz)?;
    let second = waiting(com1, bsp, tsc_hz)?;
    let ready = ready_child::wait_over(&first.0.place);
    let other = ready_child::wait_over(&second.0.place);
    let (Some(ready), Some(other)) = (ready, other) else {
        return None;
    };

    let settled = sched::settle(tsc_hz).is_ok();
    let filled = Filled::new(bsp);
    let full = settled && filled.then == CAPACITY;
    let ready = comes_back(ready, bsp);
    let room = filled.empty(tsc_hz);

    let before = launch::given_up::so_far().count;
    let (no_room, taken) = match ready {
        Ok(ready) => {
            let back = launch::given_up::by_a_thread(ready, bsp);
            (
                must(full, "the queue was not full"),
                must(back.is_none(), "no thread took it on once there was room"),
            )
        }
        Err(why) => (Err(why), Err("the first one was gone")),
    };
    let (came, other) = match comes_back(other, bsp) {
        Ok(other) => (Ok(()), Some(other)),
        Err(why) => (Err(why), None),
    };
    let first_went = taken.and_then(|()| counted_once(before, tsc_hz));
    let other_went = other
        .ok_or("the second one was gone")
        .and_then(|other| by_a_thread(other, bsp, bsp, tsc_hz));
    let [first, second] = [first, second].map(|waiting| its_creator_saw(com1, waiting, tsc_hz));
    Some(NoThread {
        no_room,
        another_waits: came.and(taken),
        both: first_went
            .and(other_went)
            .and(first)
            .and(second)
            .and(must(room, "the queue was not as before once it had room")),
    })
}

/// What [`too_late`] found.
struct TooLate {
    /// A start that found the place closed at its last step left everything as it was.
    undone: bool,
    /// The launcher had neither call any more, and its child was still its own.
    denied: bool,
}

/// The launcher for [`too_late`]. It is made before any other, and waits meanwhile: its place is the other
/// one for [`at_rest`].
fn late_launcher(com1: &mut Console, bsp: CpuIndex, tsc_hz: u64) -> Option<Launcher> {
    let denied = Error::AccessDenied.raw();
    let comes_late = |s: &mut Script| {
        s.call(process_start(h(A), denied));
        s.call(process_create(ASKED_LIMITS, SECOND, out(CORE), denied));
        s.call(protect_mapping(h(A), CHILD_STACK, PAGE, READ_WRITE, OK));
        each_its_own(s);
        s.call(close("", h(A), OK));
    };
    Launcher::new(com1, |_| {}, comes_late, bsp, tsc_hz)
}

/// A kernel that has stopped waiting before `launcher` has made its child ready.
fn too_late(com1: &mut Console, launcher: Launcher, tsc_hz: u64) -> Option<TooLate> {
    let (cost, _) = costs(CHILD)?;
    let caller = &launcher.program.process;
    let space = caller.memory()?;
    let purse = caller.account.children();
    let paid = || purse.left() == purse.size().saturating_sub(cost);
    let asked = Asked {
        process: space.read_u64(slot_addr(A))?,
        process_need: Need {
            rights: rights::MANAGE,
            object: ObjectType::Process as u32,
        },
        entry: launcher.entry,
        stack: CHILD_STACK + PAGE,
        thread_pointer: 0,
        handles: &[space.read_u64(GIVEN)?, space.read_u64(GIVEN + 8)?],
        handles_need: Need::rights(rights::TRANSFER),
        roles: &[start::role::BOOTSTRAP, start::role::DIRECTORY],
    };
    let its_space = launcher.child.memory()?;
    let held = caller.handle_count();
    let none = ready_child::wait_over(&launcher.place).is_none();
    let before = paid();
    let refused = by_a_program::start(caller, &asked) == Err(Error::AccessDenied);
    // It had come to its last step: a place was drawn for the record, and its page is out again.
    let drawn = record_of(&launcher.child);
    let unmapped = drawn.is_some_and(|at| its_space.translate(at).is_none());
    drop(its_space);
    let left = launcher.child.handle_count() == 0 && caller.handle_count() == held;
    let undone = none && refused && unmapped && left && before && paid();

    let over = launcher.tell() && launcher.gone(tsc_hz);
    let right = launcher.right() == (true, true);
    let repaid = launcher.repaid(com1, tsc_hz);
    Some(TooLate {
        undone,
        denied: over && right && repaid,
    })
}

/// Whether all is back of a launcher whose own child held on to it: the child gets the end of a channel in
/// whose queue lies a handle to the launcher. The launcher makes its child ready and has ended before the
/// kernel ends its wait and gives the child up.
///
/// The launcher's purse says that nothing of the child is paid for any more. That the launcher, the place, the
/// channel and the message have gone as well is for the proof's last line, which compares the heap and the
/// frames. The holder of the launcher ends the kernel's wait once more when it goes ([`Guarded`]). So without
/// the call here only the purse shows it, and the last line shows it only without both.
fn held_by_its_child(com1: &mut Console, bsp: CpuIndex, tsc_hz: u64) -> Option<bool> {
    let sends_itself = |s: &mut Script| {
        s.call(copy_handle(slot_addr(ITSELF), LIST));
        s.call(send("", h(OTHER_X), 1, OK));
    };
    let makes_it_ready = |s: &mut Script| {
        s.call(process_start(h(A), OK));
        s.call(close("", h(A), OK));
    };
    let launcher = Launcher::new(com1, sends_itself, makes_it_ready, bsp, tsc_hz)?;
    let over = launcher.tell() && launcher.gone(tsc_hz) && launcher.right() == (true, true);
    let ready = ready_child::wait_over(&launcher.place);
    let given_up = ready.map(ReadyChild::give_up).is_some();
    let repaid = launcher.repaid(com1, tsc_hz);
    Some(over && given_up && repaid)
}

/// Prints what each part found and returns whether all of it is right.
pub(super) fn parts(com1: &mut Console, cpus: &[CpuIndex], bsp: CpuIndex, tsc_hz: u64) -> bool {
    let Some(comes_late) = late_launcher(com1, bsp, tsc_hz) else {
        return not_set_up(com1, "launcher that comes too late");
    };
    let Some((rest, tried)) = rested(com1, &comes_late.place, bsp, tsc_hz) else {
        return not_set_up(com1, "launcher of a ready child");
    };
    let AtRest {
        narrow,
        lost,
        other,
        apart,
        closed,
        reused,
        rests,
        ran,
    } = rest;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: where a child waits for the kernel, one without room for the kernel's two loans was refused (limit) and was still its creator's to change: {narrow}; and the creator of a ready child had lost its handles to the channels, its say over the child and the right to launch: {lost}{}",
        verdict(narrow && lost)
    );
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: that right was for one child: a second one, over which the creator still had its full say, was refused its start (access_denied) and was still its creator's to change: {other}; and while the first was ready, the end of the kernel's wait for another creator found no child: {apart}{}",
        verdict(other && apart)
    );
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: the ready child's memory was closed to its creator: a map, an unmap and a protect by the kernel's own calls were ok before, and refused (access_denied) at its stack and at its record then: {closed}; and the record's frame had held a pattern until just before: {reused}, in try {tried} of {TRIES} at the most{}",
        verdict(closed && reused)
    );
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: the ready child was at rest, with an empty record, after its creator had ended: {rests}; then the kernel started it, and it ran with a record of its four handles: {ran}{}",
        verdict(rests && ran)
    );

    let far = cpus.iter().copied().find(|&c| c != bsp).unwrap_or(bsp);
    let mut given = |how| given_up(com1, how, (bsp, far), tsc_hz);
    let (Some(named), Some(loan), Some(room), Some(dropped)) = (
        given(GivenUp::ByName),
        given(GivenUp::LoanFails),
        given(GivenUp::QueueFull),
        given(GivenUp::Dropped),
    ) else {
        return not_set_up(com1, "launcher of a child to give up");
    };
    let given = [named, loan, room, dropped].iter().all(Result::is_ok);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a ready child ended before anything ran in it, and its creator saw that and had its money back, when the kernel gave it up: {}, when a loan failed: {}, when its first thread was refused by a full queue: {}, and when it was dropped: {}{}",
        Said(named),
        Said(loan),
        Said(room),
        Said(dropped),
        verdict(given)
    );

    let mut handed_on = |how| given_up(com1, how, (bsp, far), tsc_hz);
    let (Some(never), Some(loan), Some(look), Some(room)) = (
        handed_on(GivenUp::InAThread),
        handed_on(GivenUp::AfterALoan),
        handed_on(GivenUp::AfterALook),
        handed_on(GivenUp::AfterNoRoom),
    ) else {
        return not_set_up(com1, "launcher of a child for a thread to give up");
    };
    let threads = [never, loan, look, room].iter().all(Result::is_ok);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a kernel thread gave a ready child up, with interrupts on as the call began and at its last step, and its creator saw that and had its money back, when it was never to be started: {}, when a loan had failed: {}, when the last look before its start had refused it: {}, and when its first thread had been refused by a full queue: {}{}",
        Said(never),
        Said(loan),
        Said(look),
        Said(room),
        verdict(threads)
    );

    let Some(late) = too_late(com1, comes_late, tsc_hz) else {
        return not_set_up(com1, "start that comes too late");
    };
    let TooLate { undone, denied } = late;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: once the kernel had stopped waiting, a start was undone at its last step (access_denied): {undone}; and the program could neither make nor start a child any more (access_denied), and the one that it had made was still its own: {denied}{}",
        verdict(undone && denied)
    );

    // Two launchers at once, so not before the one for the start that comes too late has gone.
    let Some(found) = no_thread_takes_it(com1, bsp, tsc_hz) else {
        return not_set_up(com1, "launchers of two children for a thread to give up");
    };
    let NoThread {
        no_room,
        another_waits,
        both,
    } = found;
    let came_back = [no_room, another_waits, both].iter().all(Result::is_ok);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a ready child that no thread could take on came back to its caller as it was, with no room in the queue for the thread: {}, and while another child waited for its own: {}; and then a thread gave each of the two up: {}{}",
        Said(no_room),
        Said(another_waits),
        Said(both),
        verdict(came_back)
    );

    let Some(back) = held_by_its_child(com1, bsp, tsc_hz) else {
        return not_set_up(com1, "launcher that its own child holds");
    };
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a creator that had ended was held by its own ready child, through a message that nobody had read, and once the kernel had ended its wait and given the child up, its money was back: {back}{}",
        verdict(back)
    );
    let right = narrow && lost && other && apart && closed && reused;
    right && rests && ran && given && threads && undone && denied && came_back && back
}
