//! Boot proof of `process_create` and `process_start` (ADR-0005 K1 to K4; TASKS item 246): a ring-3
//! program, the launcher, makes a child with the two calls and starts it, and the kernel looks at what each
//! of them left. Here it is the form in which the child runs at once. The one in which the child waits for
//! the kernel is in [`ready_child`], what happens when calls meet is in [`races`], and what a start costs
//! is in [`cost`].
//!
//! - **A child that can't be handed over:** through the kernel's own call, since ring 3 can't make the
//!   write of a result fail at will. A `process_create` whose handle can't be told, and one whose caller
//!   has no free slot for it, leave nothing: the purse, the heap and the frames are as before.
//! - **A child without room:** its table can't hold what it would be given. Two starts of it in a row are
//!   refused for that reason, so the first one has given its address space back.
//! - **Alone with its memory** (K4 (6)): the launcher maps an object into its child as the stack. While
//!   its own handle, a message that nobody has read, or a mapping in its own space still reaches that
//!   object, the start is refused. An unmap that a processor never confirms is in the panic boot alone
//!   (`unconfirmed`).
//! - **A start that comes to nothing:** the kernel fills the queue of the launcher's processor, and
//!   [`STARTS`] starts in a row are refused at their very last step. Each of them has set the handles
//!   aside, filled the child's table and mapped its record by then. After them each handle still names
//!   its own channel, with its binding still armed; the child's space is still its creator's to change;
//!   and the money for the record's page is still the child's, so the purse can't pay for a second one.
//! - **Registers that no thread starts with** ([`WRONG`]), while the queue is full: each such start is
//!   refused for its register. If nobody looked at it, the start would come to the queue and be refused
//!   there, with another answer.
//! - **The same start with room in the queue:** the child's first instruction is `system.core`'s stub of
//!   `thread_exit`, so its exit code is what it was started with in RDI: where its record is. That is the
//!   place that the first refused start drew. The kernel reads the record there. The creator has lost
//!   the handles that it gave, the binding made through one of them is cancelled, and its handle to the
//!   child can wait and nothing else: it can't map into the child, unmap or protect there, or start it.
//! - **What can't be started:** a process that runs, one that has ended, and the caller itself.
//!
//! **What this doesn't show.** The child only ends, so nothing shows which of its handles names which
//! channel. That both were given to it is seen at their other ends, which its end closes, and that each
//! role stands beside the right handle is seen by the rights, which the two don't have alike.
//!
//! **The full queue** (ADR-0013 R1 (b)). It has to stay full while the starts are made, or a correct
//! kernel would fail here. So the contexts that fill it are pinned and wait for the boot flow, and the
//! other processes of this proof are on the boot processor or gone. The queue is counted again after the
//! starts, and the line says so if it had room by then.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::cell::Cell;
use core::convert::Infallible;
use core::fmt::Write;
use core::ops::{Deref, Range};
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use intuence_abi::limits::DEADLINE_INFINITE;
use intuence_abi::{
    Error, Handle, OK, ObjectType, packet_kind, port_packet, process_limits, rights, signals,
    start, start_request, syscall as sys,
};
use intuence_frame::objref::ObjectRef;
use intuence_frame::proof_programs::{self, DATA, SCRIPT, STACK};
use intuence_frame::sync::stage;
use intuence_frame::usercopy::USER_END;
use intuence_frame::userspace::UserSpace;

use super::events_ports::{bind, port_create, take};
use super::memory_objects::{
    FIXED, OBJECT_1, PLENTY, Program, READ, READ_WRITE, create_object, limits, map_object,
    map_pages, object_pages, out, protect_mapping, request_at, told, unmap_mapping,
};
use super::ready::{Ready, kernel_channel, tell};
use super::{
    Arg, CODE, Image, Imm, LIMITS, LIST, MSG, PRINCIPAL_A, RBUF, RECV, Script, Step, TEXT,
    await_end, close, copy_handle, create, dup, h, read, read_handles, readable, send, slot_addr,
    step, value_at, wait, write, write_slot, write_word,
};
use crate::console::Console;
use crate::cpu::{CpuIndex, without_interrupts};
use crate::handles::Need;
use crate::ipc::{self, Object};
use crate::launch::by_a_program;
use crate::launch::ready_child::wait_over;
use crate::mapping::{Allow, PAGE, PLACEMENT_TRIES, Request};
use crate::memory_object::{self, process_of};
use crate::process::{self, Ending, Launches, Limits, MemoryLimits, ObjectLimits, Process};
use crate::runqueue::CAPACITY;
use crate::start_request::paid_ahead;
use crate::wait::WaitQueue;
use crate::{core_image, memory, sched, time};

mod cost;
mod races;
mod ready_child;
#[cfg(intuence_panic_boot)]
pub(crate) mod unconfirmed;

/// How many starts in a row are refused: more than the child's table has slots and more than the places that
/// one start may draw, so that a start which leaves something behind each time runs out of it. And an odd
/// number, since a start that exchanged the two handles' objects would put them right again every second
/// time.
const STARTS: usize = 13;
const _: () = assert!(
    STARTS % 2 == 1 && STARTS > CHILD.handles && STARTS > PLACEMENT_TRIES as usize,
    "enough starts, and an odd number of them"
);

/// What the child may hold: its handles to itself and to its first thread, the two that it is given, and
/// the one mapping that is its stack.
const CHILD: Limits = Limits {
    handles: 4,
    channels: 0,
    message_bytes: 0,
    debug_calls: false,
    memory: MemoryLimits {
        mappings: 1,
        ..MemoryLimits::NONE
    },
    objects: ObjectLimits::NONE,
    threads: 1,
    children: 0,
};

/// Where the child's stack is mapped, and where the launcher maps an object of its own: each its own
/// gigabyte of the user half.
const CHILD_STACK: u64 = 0x0000_0001_0000_0000;
const OWN_AT: u64 = 0x0000_0002_0000_0000;
/// An address of the user half where nothing is mapped.
const NOWHERE: u64 = 0x10_0000;

/// The launcher's map requests: the stack, into the child, and an object into its own space.
const INTO_CHILD: u64 = 0;
const INTO_OWN: u64 = 1;
/// Where the kernel tells the launcher its child's `system.core`, and the addresses of its mappings.
const CORE: u64 = 0;
const MAPPED: u64 = 1;

/// In the launcher's scratch memory, above everything that the memory proof's helpers place there: what
/// the two calls read, and the packet that a port gives.
const ASKED_LIMITS: u64 = DATA + 0x1900;
const ASKED_START: u64 = DATA + 0x1940;
const GIVEN: u64 = DATA + 0x1960;
const GRANTS: u64 = DATA + 0x1970;
const PACKET: u64 = DATA + 0x1980;
/// The limits of the child without room: a handle fewer than it would be given.
const ASKED_NARROW: u64 = DATA + 0x19A0;
const _: () = assert!(
    ASKED_LIMITS >= out(31) + 8
        && ASKED_LIMITS + process_limits::SIZE as u64 <= ASKED_START
        && ASKED_START + start_request::SIZE as u64 <= GIVEN
        && PACKET + port_packet::SIZE as u64 <= ASKED_NARROW
        && ASKED_NARROW + process_limits::SIZE as u64 <= DATA + 0x2000
);

/// An address that no processor takes: the bits above its 48th are not copies of that one.
const NON_CANONICAL: u64 = 0x0000_8000_0000_0000;

/// Starts with one wrong register each, which is where in the request, with the value and the answer.
/// First an entry point, then a stack pointer that isn't aligned and one behind the program's addresses,
/// then a thread pointer. The last one is a good thread pointer, and this version takes none.
const WRONG: [(usize, u64, Error); 5] = [
    (start_request::ENTRY_AT, NON_CANONICAL, Error::InvalidArgs),
    (
        start_request::STACK_AT,
        CHILD_STACK + PAGE - 8,
        Error::InvalidArgs,
    ),
    (start_request::STACK_AT, USER_END, Error::InvalidArgs),
    (
        start_request::THREAD_POINTER_AT,
        NON_CANONICAL,
        Error::InvalidArgs,
    ),
    (
        start_request::THREAD_POINTER_AT,
        CHILD_STACK,
        Error::NotSupported,
    ),
];

/// Where the launcher keeps the `k`th of them: behind its map requests.
const fn wrong_at(k: usize) -> u64 {
    request_at(INTO_OWN + 1) + (k * start_request::SIZE as usize) as u64
}
const _: () = assert!(wrong_at(WRONG.len()) <= out(0));

/// The launcher's handles, by slot. Slot 0 is its handle to itself.
const ITSELF: u64 = 0;
/// The child.
const A: u64 = 1;
/// The object that is the child's stack.
const O: u64 = 2;
/// The two channel ends that it gives, and their other ends. The first is made with more rights than it
/// is given with, in slot `X`.
const GIVEN_X: u64 = 3;
const X: u64 = 4;
const OTHER_X: u64 = 5;
const GIVEN_Y: u64 = 6;
const OTHER_Y: u64 = 7;
/// A channel whose two ends it keeps, for the message that nobody has read and for the starts of what
/// can't be started.
const KEPT: u64 = 8;
const KEPT_2: u64 = 9;
const PORT: u64 = 10;
/// The kernel's channel to it.
const GO: u64 = 11;
/// A process that runs, and one that has ended.
const RUNS: u64 = 12;
const ENDED: u64 = 13;
/// The child without room, which it closes again, and later the one that its purse can't pay for.
const SECOND: u64 = 14;
/// An object that it maps in its own space at the end.
const O_2: u64 = 15;

/// The rights with which the first of the two handles is given. The second has all of a channel's, so an
/// object that comes back into the other's slot, or a role beside the other's handle, shows.
const RIGHTS_X: u32 = rights::READ | rights::TRANSFER | rights::WAIT;
const RIGHTS_Y: u32 = rights::CHANNEL;

/// The keys of the two bindings made through the first handle.
const SIGNALS: u64 = 1;
const CANCELED: u64 = 2;

/// Writes `bytes` into `to` from `at` on.
fn put(to: &mut [u8], at: usize, bytes: &[u8]) {
    for (to, &byte) in to.iter_mut().skip(at).zip(bytes) {
        *to = byte;
    }
}

/// [`CHILD`], as a program asks for it, but with `handles` handles.
fn asked_limits(handles: usize) -> Vec<u8> {
    use process_limits as at;
    let mut asked = alloc::vec![0; at::SIZE as usize];
    put(&mut asked, at::SIZE_AT, &at::SIZE.to_le_bytes());
    let changes = CHILD.memory.changes;
    for (place, value) in [
        (at::HANDLES_AT, handles as u32),
        (at::MAPPINGS_AT, CHILD.memory.mappings as u32),
        (at::CHANGE_BURST_AT, changes.burst),
        (at::CHANGES_PER_SECOND_AT, changes.per_second),
        (at::THREADS_AT, CHILD.threads as u32),
    ] {
        put(&mut asked, place, &value.to_le_bytes());
    }
    asked
}

/// The start of a child whose stack is at [`CHILD_STACK`]. Its entry point comes later, once the kernel has
/// placed `system.core`. Until then it is an address in the stack, where nothing can run.
fn asked_start() -> Vec<u8> {
    use start_request as at;
    let mut asked = alloc::vec![0; at::SIZE as usize];
    put(&mut asked, at::SIZE_AT, &at::SIZE.to_le_bytes());
    put(&mut asked, at::ENTRY_AT, &CHILD_STACK.to_le_bytes());
    let top = CHILD_STACK + PAGE;
    put(&mut asked, at::STACK_AT, &top.to_le_bytes());
    asked
}

/// What a child under `limits` costs its creator, and what the page of its record is worth of that.
fn costs(limits: Limits) -> Option<(u64, u64)> {
    let costs = process::costs()?;
    let pages = paid_ahead(core_image::image().span / PAGE);
    Some((limits.child_cost(pages, &costs)?.total, costs.page))
}

fn verdict(ok: bool) -> &'static str {
    if ok { "" } else { ": launch failed" }
}

// ------------------------------------------------------------------ a child that can't be handed over

/// What [`handed_over`] found.
struct HandedOver {
    /// Nothing is left of a child whose handle couldn't be told, nor of one that got no handle.
    untold: bool,
    no_slot: bool,
    /// A purse of exactly one child's cost paid for one, was empty then, and is whole once it is closed.
    exact: bool,
}

/// Whether a `process_create` of `creator`'s, whose result is told to `told`, is refused with `refused` and
/// leaves the creator's purse and handles, the heap and the frames as they were.
fn leaves_nothing(
    creator: &Process,
    refused: Error,
    told: &dyn Fn(Handle, u64) -> Result<(), Error>,
    tsc_hz: u64,
) -> bool {
    let own = || (creator.account.children().left(), creator.handle_count());
    let own_before = own();
    let settled_before = sched::settle(tsc_hz);
    let before = memory::stats();
    let answer = by_a_program::create(creator, CHILD, told);
    let same = || {
        memory::stats().map(|(h, f)| (h.bytes_in_use, f))
            == before.map(|(h, f)| (h.bytes_in_use, f))
    };
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    sched::yield_until(same, tsc_hz, 2);
    let back = same() && settled_before.is_ok() && settled_after.is_ok();
    answer == Err(refused) && back && own() == own_before
}

/// `process_create` by the kernel's own calls, for a creator that has one slot in its table and money for
/// one child.
fn handed_over(tsc_hz: u64) -> Option<HandedOver> {
    let (cost, _) = costs(CHILD)?;
    let bound = Limits {
        handles: 1,
        children: cost,
        ..LIMITS
    };
    let creator = Image::new(bound, proof_programs::script())?.finish()?;
    let other = Image::new(LIMITS, proof_programs::script())?.finish()?;
    let fill = || creator.grant(Object::Process(other.clone()), rights::CHILD_PROCESS);
    let empty = |handle| ipc::handle_close(&creator, handle, Need::NOTHING).is_ok();
    // The table has its slot before anything is counted.
    let first = fill().is_ok_and(empty);

    let untold = leaves_nothing(&creator, Error::Fault, &|_, _| Err(Error::Fault), tsc_hz);
    let made = Cell::new(None);
    let told = |child: Handle, _: u64| -> Result<(), Error> {
        made.set(Some(child));
        Ok(())
    };
    let filled = fill();
    let no_slot = filled.is_ok()
        && leaves_nothing(&creator, Error::Limit, &told, tsc_hz)
        && made.get().is_none();
    let emptied = filled.is_ok_and(empty);
    let left = || creator.account.children().left();
    let paid = by_a_program::create(&creator, CHILD, &told).is_ok() && left() == 0;
    let closed = made.get().is_some_and(empty);
    sched::yield_until(|| left() == cost, tsc_hz, 2);
    Some(HandedOver {
        untold: first && untold,
        no_slot,
        exact: emptied && paid && closed && left() == cost,
    })
}

// ------------------------------------------------------------------ a queue without room

/// What the contexts that fill the queue wait for, and how many of them have ended.
static GATE: WaitQueue = WaitQueue::new();
static OPEN: AtomicBool = AtomicBool::new(false);
static GONE: AtomicU64 = AtomicU64::new(0);

/// Takes a place in its processor's queue until the boot flow opens the gate.
extern "sysv64" fn parked(_: u64) -> ! {
    GATE.wait_until(|| OPEN.load(Ordering::Acquire));
    // AcqRel, read with Acquire: a waiter that settles after seeing it is ordered after `finish`'s count
    // of this thread as ending (TASKS item 79).
    sched::finish(|| {
        GONE.fetch_add(1, Ordering::AcqRel);
    })
}

/// How many contexts `cpu`'s queue holds.
fn contexts(cpu: CpuIndex) -> usize {
    sched::QUEUES
        .get(cpu.get())
        .map_or(0, |queue| without_interrupts(|| queue.lock().live()))
}

/// A queue that this proof has filled.
struct Filled {
    cpu: CpuIndex,
    /// How many contexts it held before, how many were added, and how many it held then.
    before: usize,
    added: u64,
    then: usize,
}

impl Filled {
    /// Fills `cpu`'s queue. It is full if [`Self::then`] says so. One filling at a time: the contexts of
    /// the one before have ended ([`Self::release`]).
    fn new(cpu: CpuIndex) -> Self {
        OPEN.store(false, Ordering::Release);
        GONE.store(0, Ordering::Release);
        let before = contexts(cpu);
        let mut added = 0u64;
        for _ in before..CAPACITY {
            if sched::spawn(cpu, parked, 0).is_ok() {
                added = added.saturating_add(1);
            }
        }
        Self {
            cpu,
            before,
            added,
            then: contexts(cpu),
        }
    }

    /// Lets the contexts end, and returns whether all of them have.
    fn release(&self, tsc_hz: u64) -> bool {
        OPEN.store(true, Ordering::Release);
        GATE.wake_all();
        let done = || GONE.load(Ordering::Acquire) == self.added;
        sched::yield_until(done, tsc_hz, sched::OTHERS_PATIENCE);
        done()
    }

    /// As [`Self::release`], and whether the queue then holds what it held before.
    fn empty(&self, tsc_hz: u64) -> bool {
        let released = self.release(tsc_hz);
        let as_before = || contexts(self.cpu) == self.before;
        sched::yield_until(as_before, tsc_hz, sched::OTHERS_PATIENCE);
        released && as_before()
    }
}

// ------------------------------------------------------------------ the launcher

/// Where the parts of the launcher's script are among its reports.
struct Parts {
    /// The starts of a child without room.
    narrow: Range<usize>,
    /// The child is made and has its stack. Then it waits for the kernel.
    made: Range<usize>,
    /// The starts refused while something else reaches the stack's object, up to its next wait.
    shared: Range<usize>,
    /// The starts with a wrong register, while the queue is full.
    registers: Range<usize>,
    /// The starts refused by the full queue.
    refused: Range<usize>,
    /// What those left as it was, up to its last wait.
    intact: Range<usize>,
    /// The start that is done, and what it took from the launcher.
    done: Range<usize>,
    /// What can't be started.
    others: Range<usize>,
}

/// A child under the limits at `asked`, whose handle goes to `slot` and the place of its `system.core` to
/// `core`.
fn process_create(asked: u64, slot: u64, core: u64, want: i64) -> Step {
    step(
        "",
        sys::PROCESS_CREATE,
        &[Imm(asked), Imm(slot_addr(slot)), Imm(core)],
        want,
    )
}

/// A start of `process` with the two handles at [`GIVEN`].
fn process_start(process: Arg, want: i64) -> Step {
    start_as(ASKED_START, process, want)
}

/// As [`process_start`], by the request at `asked`.
fn start_as(asked: u64, process: Arg, want: i64) -> Step {
    step(
        "",
        sys::PROCESS_START,
        &[process, Imm(asked), Imm(GIVEN), Imm(2), Imm(GRANTS), Imm(2)],
        want,
    )
}

/// The `k`th `u32` of a test message.
fn word(k: usize) -> u64 {
    let word = TEXT.as_chunks::<4>().0.get(k).copied().unwrap_or_default();
    u64::from(u32::from_le_bytes(word))
}

/// A program with the right to launch in the form `how`, a principal of its own and the limits `bound`, and
/// what its two calls read: limits for a child with `handles` handles and for one with a handle fewer, and
/// a start with the two roles. It has no script yet.
fn outfit(bound: Limits, how: Launches, handles: usize) -> Option<Program> {
    let program = Program::acting_for(bound, PRINCIPAL_A)?;
    let image = &program.image;
    image.process.let_launch(how).then_some(())?;
    image.write(OBJECT_1, &object_pages(1))?;
    let into_child = map_pages(READ_WRITE, FIXED, 0, 1, CHILD_STACK);
    image.write(request_at(INTO_CHILD), &into_child)?;
    let into_own = map_pages(READ_WRITE, FIXED, 0, 1, OWN_AT);
    image.write(request_at(INTO_OWN), &into_own)?;
    image.write(ASKED_LIMITS, &asked_limits(handles))?;
    let narrow = handles.checked_sub(1)?;
    image.write(ASKED_NARROW, &asked_limits(narrow))?;
    image.write(ASKED_START, &asked_start())?;
    for (k, (register, value, _)) in WRONG.into_iter().enumerate() {
        let mut wrong = asked_start();
        put(&mut wrong, register, &value.to_le_bytes());
        image.write(wrong_at(k), &wrong)?;
    }
    image.write(GRANTS, &start::role::BOOTSTRAP.to_le_bytes())?;
    image.write(GRANTS + 4, &start::role::DIRECTORY.to_le_bytes())?;
    Some(program)
}

/// Makes the two channels, and puts the ends that the child is to get where a start reads them.
fn offer(s: &mut Script) {
    s.call(create(X));
    s.call(dup("", h(X), RIGHTS_X, GIVEN_X, OK));
    s.call(close("", h(X), OK));
    s.call(create(GIVEN_Y));
    s.call(copy_handle(slot_addr(GIVEN_X), GIVEN));
    s.call(copy_handle(slot_addr(GIVEN_Y), GIVEN + 8));
}

/// The launcher, with its script: its purse pays for two children less one page.
fn launcher(cost: u64, page: u64) -> Option<(Program, Parts)> {
    let bound = Limits {
        objects: ObjectLimits {
            events: 0,
            ports: 1,
            bindings: 2,
            bindings_per_port: 2,
        },
        children: cost.checked_mul(2)?.checked_sub(page)?,
        ..limits(2, 1, PLENTY)
    };
    let mut program = outfit(bound, Launches::Start, CHILD.handles)?;
    let s = &mut program.script;
    let (invalid, bad) = (Error::InvalidArgs.raw(), Error::BadHandle.raw());
    let (limit, fault) = (Error::Limit.raw(), Error::Fault.raw());

    offer(s);
    s.call(create(KEPT));
    s.call(port_create(slot_addr(PORT), OK));
    s.call(process_create(ASKED_NARROW, SECOND, out(CORE), OK));
    s.call(process_start(h(SECOND), limit));
    s.call(process_start(h(SECOND), limit));
    s.call(close("", h(SECOND), OK));
    let narrow = 0..s.reported();

    // An address that can't be told is refused before anything is paid for.
    s.call(process_create(ASKED_LIMITS, A, NOWHERE, fault));
    s.call(close("", h(A), bad));
    s.call(process_create(ASKED_LIMITS, A, out(CORE), OK));
    s.call(create_object(OBJECT_1, O, OK));
    s.call(map_object(h(A), h(O), INTO_CHILD, out(MAPPED), OK));
    let made = narrow.end..s.reported();
    until_told(s);

    // Its own handle to the object is open; the handle is in a message that nobody has read; the object is
    // mapped in its own space.
    s.call(process_start(h(A), invalid));
    s.call(copy_handle(slot_addr(O), LIST));
    s.call(send("", h(KEPT), 1, OK));
    s.call(process_start(h(A), invalid));
    s.call(read_handles("", h(KEPT_2), OK));
    s.call(copy_handle(RECV, slot_addr(O)));
    s.call(map_object(h(ITSELF), h(O), INTO_OWN, out(MAPPED), OK));
    s.call(close("", h(O), OK));
    s.call(process_start(h(A), invalid));
    s.call(unmap_mapping(h(ITSELF), OWN_AT, PAGE, OK));
    s.call(bind(h(PORT), h(GIVEN_X), SIGNALS, signals::READABLE, OK));
    let shared = made.end..s.reported();
    until_told(s);

    // The queue is full.
    let from = s.reported();
    for (k, (.., refused)) in WRONG.into_iter().enumerate() {
        s.call(start_as(wrong_at(k), h(A), refused.raw()));
    }
    let registers = from..s.reported();
    for _ in 0..STARTS {
        s.call(process_start(h(A), limit));
    }
    let refused = registers.end..s.reported();
    each_its_own(s);
    packet(s, SIGNALS, packet_kind::SIGNAL);
    s.call(process_create(ASKED_LIMITS, SECOND, out(CORE), limit));
    // `memory_protect` only reduces (D3), so the smaller access comes last.
    for access in [READ_WRITE, READ] {
        s.call(protect_mapping(h(A), CHILD_STACK, PAGE, access, OK));
    }
    let intact = refused.end..s.reported();
    until_told(s);

    // The queue has room again.
    let from = s.reported();
    s.call(bind(h(PORT), h(GIVEN_X), CANCELED, signals::READABLE, OK));
    s.call(process_start(h(A), OK));
    s.call(close("", h(GIVEN_X), bad));
    s.call(close("", h(GIVEN_Y), bad));
    // Without `manage`.
    let denied = Error::AccessDenied.raw();
    s.call(process_start(h(A), denied));
    no_changes(s);
    packet(s, CANCELED, packet_kind::CANCELED);
    for (slot, signal) in [
        (A, signals::TERMINATED),
        (OTHER_X, signals::PEER_CLOSED),
        (OTHER_Y, signals::PEER_CLOSED),
    ] {
        s.call(wait("", h(slot), signal, DEADLINE_INFINITE, OK));
    }
    // Without `write`. That is asked of a child that has ended: one that runs is closed to its creator with
    // the same answer, whatever the handle allows.
    s.call(protect_mapping(h(A), CHILD_STACK, PAGE, READ, denied));
    s.call(close("", h(A), OK));
    let done = from..s.reported();

    s.call(copy_handle(slot_addr(KEPT), GIVEN));
    s.call(copy_handle(slot_addr(KEPT_2), GIVEN + 8));
    for process in [RUNS, ENDED, ITSELF] {
        s.call(process_start(h(process), invalid));
    }
    s.call(create_object(OBJECT_1, O_2, OK));
    s.call(map_object(h(ITSELF), h(O_2), INTO_OWN, out(MAPPED), OK));
    s.call(unmap_mapping(h(ITSELF), OWN_AT, PAGE, OK));
    let others = done.end..s.reported();
    let parts = Parts {
        narrow,
        made,
        shared,
        registers,
        refused,
        intact,
        done,
        others,
    };
    Some((program, parts))
}

/// Through its handle to the child, which has no `write` any more, the launcher can neither map into it nor
/// unmap there (ADR-0005 K9 (10)). A call asks for the right before it looks at anything else. So neither
/// answer depends on whether the child still runs, and with the right it would be another one: the handle
/// to the object is closed, and no mapping is 0 bytes long.
fn no_changes(s: &mut Script) {
    let denied = Error::AccessDenied.raw();
    s.call(map_object(h(A), h(O), INTO_CHILD, out(MAPPED), denied));
    s.call(unmap_mapping(h(A), CHILD_STACK, 0, denied));
}

/// The launcher goes on only once the kernel has told it to.
fn until_told(s: &mut Script) {
    s.call(readable(h(GO)));
    s.call(read("", h(GO), RBUF, 16, OK));
}

/// Each of the two handles still names its own channel: what goes in at the other end comes out here.
fn each_its_own(s: &mut Script) {
    s.call(write("", h(OTHER_X), MSG, 4, OK));
    s.call(write("", h(OTHER_Y), MSG + 4, 4, OK));
    s.call(read("", h(GIVEN_X), RBUF, 16, OK));
    s.call(value_at("", RBUF, word(0)));
    s.call(read("", h(GIVEN_Y), RBUF, 16, OK));
    s.call(value_at("", RBUF, word(1)));
}

/// A packet of `kind` must be queued at the launcher's port, under `key`.
fn packet(s: &mut Script, key: u64, kind: u32) {
    s.call(take(h(PORT), 0, PACKET, OK));
    s.call(value_at("", PACKET + port_packet::KEY_AT as u64, key));
    let at = PACKET + port_packet::KIND_AT as u64;
    s.call(value_at("", at, u64::from(kind)));
}

// ------------------------------------------------------------------ a program that goes with its holder

/// A program of this proof, from the moment it has a handle to itself. When the proof lets go of it, by
/// whatever way it comes back, the program gives back all that it has:
///
/// - **The kernel's wait for its child is over,** if it has a place for one. A child that is in it is given
///   up. No other call ends what a child at rest can hold on to (`launch::ready_child`, "The net").
/// - **Its handles close.** If it has never run, nothing else closes its handle to itself. If it waits for the
///   kernel's message, it asks for nothing but a message, so it would sleep on when the kernel's end of the
///   channel closes. Without its own end the wait is canceled. Every call after that is refused, and its
///   script comes to its end. A call that it is in the middle of finds its handles gone, as if another of
///   its threads had closed them.
/// - **Its end is waited for,** if it was started ([`Guarded::start`], [`pinned`]), for as long as the parts
///   wait for one. What its threads ran on, and the money that it was paid for with, come back only some time
///   after its handles have closed. The next part may need that money. And the proof's last look at the heap
///   and the frames waits only for ends that have begun (`sched::settle`). A program that was never started
///   doesn't say that it is gone, so nobody waits for it.
///
/// This goes past what `Process::abandon` and `ipc::close_table` are written for, a process in which nothing
/// runs: here a thread may sleep or run. It is right all the same. The table is out of the process before
/// anything in it closes, so the thread finds none of its handles any more. And a wait doesn't keep the
/// channel's end open, so that end closes with its last handle, which wakes the thread.
///
/// All of this is for the early ways out. A part that passes has asked that each of its programs which ran
/// ended by itself, before the holder goes. Then the first two steps find nothing left to do, and the last one
/// waits at the most until the kernel has cleared up after the program's last thread. Whoever adds a part to
/// this proof asks the same there. Only the creator in the part on costs never runs, so its handle to itself
/// closes here on every way.
///
/// The end of another process, which a script can wait for as well, isn't brought about by this. No early way
/// out of the proof leaves a program that waits for one. Where a wrong kernel leaves one, its part has failed,
/// and the wait here runs to its limit too, in a boot that is red already.
struct Guarded {
    ready: Ready,
    /// Whether it was started.
    started: Cell<bool>,
}

impl Guarded {
    fn new(program: Program) -> Option<Self> {
        let ready = Ready::new(program)?;
        let started = Cell::new(false);
        Some(Self { ready, started })
    }

    /// As [`Ready::start`], whose place it takes here, so that the holder knows of it.
    fn start(&self, cpu: CpuIndex) -> Option<()> {
        self.ready.start(cpu)?;
        self.started.set(true);
        Some(())
    }
}

impl Deref for Guarded {
    type Target = Ready;

    fn deref(&self) -> &Ready {
        &self.ready
    }
}

impl Drop for Guarded {
    fn drop(&mut self) {
        let process = &self.ready.process;
        if let Some(Launches::Ready(place)) = process.launches() {
            drop(wait_over(place));
        }
        process.abandon();
        if self.started.get() {
            let _ = self.gone(time::tsc_hz(), sched::OTHERS_PATIENCE);
        }
    }
}

// ------------------------------------------------------------------ the run

/// What the kernel saw of the launcher and of its child.
struct Seen {
    launcher: Guarded,
    parts: Parts,
    /// The purse had paid for one child, before the first start and after the last refused one.
    paid: bool,
    filled: Filled,
    /// How many contexts the queue held after the refused starts, and whether it was emptied then.
    after: usize,
    emptied: bool,
    /// The child ended with the address of its record, which the first refused start had drawn.
    ran: bool,
    /// Its record, and the page it is on, are right.
    record: bool,
    /// It has its creator's principal, and no right to launch.
    child: bool,
    /// It has neither the right to the keyboard nor the developer's calls.
    bare: bool,
    /// Nothing of it is paid for any more.
    whole: bool,
    /// The launcher ended by itself, and so did the process that ran beside it.
    ended: bool,
}

/// Whether the record at `at` in `space` is the child's: on a page that it can read and neither write nor
/// execute, with its four handles and without arguments or environment.
fn record_right(space: &UserSpace, at: u64) -> bool {
    let Ok(size) = start::size_of(CHILD.handles, &[], &[]) else {
        return false;
    };
    let mut bytes = Vec::new();
    let mut next = at;
    while bytes.len() < size {
        let Some(word) = space.read_u64(next) else {
            return false;
        };
        bytes.extend_from_slice(&word.to_le_bytes());
        next = next.saturating_add(8);
    }
    let Ok(record) = start::decode(&bytes) else {
        return false;
    };
    let entries: Vec<_> = record
        .entries()
        .map(|entry| (entry.object_type, entry.rights, entry.role))
        .collect();
    let channel = ObjectType::Channel as u32;
    let process = ObjectType::Process as u32;
    let thread = ObjectType::Thread as u32;
    let wanted = [
        (process, rights::PROCESS, start::role::SELF_PROCESS),
        (thread, rights::THREAD, start::role::SELF_THREAD),
        (channel, RIGHTS_X, start::role::BOOTSTRAP),
        (channel, RIGHTS_Y, start::role::DIRECTORY),
    ];
    space
        .translate(at)
        .is_some_and(|page| page.user && !page.writable && !page.executable)
        && entries == wanted
        && record.args.count() == 0
        && record.env.count() == 0
}

/// What a creator can ask of a child's memory, made by the kernel's own calls in `caller`'s name: a protect
/// and an unmap of the page at `at`, and a map of the stack's object there, in this order. So each answer is
/// the one of the child's address space, and no handle's rights have a say in it. Where all three are done,
/// `child` has its mapping as before. `None` if it has no stack.
fn changes(caller: &Process, child: &Process, at: u64) -> Option<[Result<(), Error>; 3]> {
    let object = without_interrupts(|| child.mappings.lock().object(CHILD_STACK).cloned())?;
    let request = Request {
        access: READ_WRITE,
        flags: FIXED,
        offset: 0,
        length: PAGE,
        address: at,
    };
    let all = rights::MEMORY_OBJECT;
    Some([
        memory_object::protect(caller, child, at, PAGE, READ),
        memory_object::unmap(caller, child, at, PAGE),
        memory_object::map(caller, child, &object, all, &request, &told).map(|_| ()),
    ])
}

/// Whether `child` is still its creator's to change and to start.
fn is_its_creators(child: &ObjectRef<Process>) -> bool {
    let closed = stage::close(&**child, || Ok::<(), Infallible>(())).is_ok();
    if closed {
        stage::open(&**child, || {});
    }
    closed
}

/// Whether the mapping of one page at `at` is there in `child`, allows `allow`, and isn't being changed.
fn has_page(child: &Process, at: u64, allow: Allow) -> bool {
    without_interrupts(|| child.mappings.lock().get(at)) == Some((1, allow, false))
}

/// Waits until `process` has made `reports` reports or has ended, and returns whether it has made them.
fn reached(process: &Process, reports: usize, tsc_hz: u64) -> bool {
    let there = || process.reports().len() >= reports;
    let over = || there() || process.ending().is_some();
    sched::yield_until(over, tsc_hz, sched::OTHERS_PATIENCE);
    there()
}

/// Runs the launcher. `None` if something of it could not be set up. Then every program that was made gives
/// back what it has ([`Guarded`]).
fn run(cpus: &[CpuIndex], bsp: CpuIndex, tsc_hz: u64) -> Option<Seen> {
    let far = cpus.iter().copied().find(|&c| c != bsp).unwrap_or(bsp);
    let (cost, page) = costs(CHILD)?;

    // Gone from its processor before any queue is filled.
    let ended = Guarded::new(Program::bare(LIMITS)?)?;
    ended.start(bsp)?;
    ended.gone(tsc_hz, sched::OTHERS_PATIENCE).then_some(())?;
    let mut waits = Program::bare(LIMITS)?;
    waits.script.call(readable(h(GO)));
    let runs = Guarded::new(waits)?;
    let (runs_holder, runs_go) = kernel_channel(&runs, GO)?;
    // Pinned, so that it never comes to the queue that is filled.
    pinned(&runs, bsp)?;

    let (program, parts) = launcher(cost, page)?;
    let launcher = Guarded::new(program)?;
    for (slot, process) in [(RUNS, &runs.process), (ENDED, &ended.process)] {
        let object = Object::Process(process.clone());
        let handle = launcher.process.grant(object, rights::CHILD_PROCESS).ok()?;
        write_slot(&launcher.process, slot, handle).then_some(())?;
    }
    let (holder, go) = kernel_channel(&launcher, GO)?;
    let l = &launcher.process;
    let space = l.memory()?;
    // Pinned: its own processor's queue is the one that a start of its asks for a place.
    pinned(&launcher, far)?;
    let reached = |report| reached(l, report, tsc_hz);
    let purse = l.account.children();
    let paid = || purse.left() == purse.size().saturating_sub(cost);

    reached(parts.made.end).then_some(())?;
    let handle = space.read_u64(slot_addr(A))?;
    let child = process_of(l, handle, Need::NOTHING).ok()?;
    let its_space = child.memory()?;
    aim(l, &space)?;
    let first = paid();
    tell(&holder, go).then_some(())?;

    let armed = reached(parts.shared.end);
    let filled = Filled::new(far);
    let told = tell(&holder, go);
    let tried = reached(parts.intact.end);
    let after = contexts(far);
    let place = without_interrupts(|| *child.record_at.lock());
    let last = paid();
    let emptied = filled.empty(tsc_hz);

    let told = tell(&holder, go) && told && armed && tried;
    let over = await_end(l, tsc_hz, sched::OTHERS_PATIENCE);
    let ran = place.is_some() && child.ending() == place.map(Ending::Exited);
    let record = place.is_some_and(|at| record_right(&its_space, at));
    let same_principal = child.identity().principal == PRINCIPAL_A;
    let its_own = same_principal && child.launches().is_none();
    let bare = !child.may_hold_keyboard() && !child.debug_calls();
    drop((child, its_space));
    sched::yield_until(|| purse.left() == purse.size(), tsc_hz, 2);
    let whole = purse.left() == purse.size();

    let runs_told = tell(&runs_holder, runs_go);
    let exited = |ready: &Ready| {
        await_end(&ready.process, tsc_hz, sched::OTHERS_PATIENCE)
            && ready.process.ending() == Some(Ending::Exited(0))
    };
    let runs_ended = exited(&runs) && runs.right();
    let launcher_ended = over && exited(&launcher);
    Some(Seen {
        launcher,
        parts,
        paid: first && last,
        filled,
        after,
        emptied,
        ran,
        record,
        child: its_own,
        bare,
        whole,
        ended: told && runs_told && runs_ended && launcher_ended,
    })
}

/// Starts `program` on `cpu`, where it stays.
fn pinned(program: &Guarded, cpu: CpuIndex) -> Option<()> {
    Process::start_thread_pinned(&program.process, cpu, CODE, STACK + PAGE, SCRIPT).ok()?;
    program.started.set(true);
    Some(())
}

/// The entry point of a child whose `system.core` is at `core`: its stub of `thread_exit`, a program of one
/// call.
fn only_ends(core: u64) -> Option<u64> {
    let mut exports = core_image::image().exports.iter();
    let stub = exports.find(|export| export.name == "system_kernel_thread_exit")?;
    core.checked_add(stub.offset)
}

/// Writes the entry point of `launcher`'s child ([`only_ends`]), whose `system.core` has its place by now,
/// into the start that it asks for, and returns it. `space` is the launcher's.
fn aim(launcher: &Process, space: &UserSpace) -> Option<u64> {
    let entry = only_ends(space.read_u64(out(CORE))?)?;
    let entry_at = ASKED_START + start_request::ENTRY_AT as u64;
    write_word(launcher, entry_at, entry).then_some(entry)
}

fn parts(com1: &mut Console, cpus: &[CpuIndex], bsp: CpuIndex, tsc_hz: u64) -> bool {
    // First, while nothing else of the proof runs: it counts the heap and the frames.
    let Some(handed) = handed_over(tsc_hz) else {
        return not_set_up(com1, "creator");
    };
    let HandedOver {
        untold,
        no_slot,
        exact,
    } = handed;
    let handed = untold && no_slot && exact;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a process_create leaves nothing of a child whose handle can't be told (fault): {untold}, nor of one that gets no handle (limit): {no_slot}; and a purse of one child's cost pays for exactly one: {exact}{}",
        verdict(handed)
    );
    let Some(seen) = run(cpus, bsp, tsc_hz) else {
        return not_set_up(com1, "launcher");
    };
    let started = report(com1, &seen);
    drop(seen);
    let ready = ready_child::parts(com1, cpus, bsp, tsc_hz);
    let met = races::parts(com1, cpus, bsp, tsc_hz);
    let timed = cost::parts(com1, tsc_hz);
    handed && started && ready && met && timed
}

fn not_set_up(com1: &mut Console, who: &str) -> bool {
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: the {who} could not be set up{}",
        verdict(false)
    );
    false
}

/// Prints what was `seen` and returns whether all of it is right.
fn report(com1: &mut Console, seen: &Seen) -> bool {
    let Seen {
        launcher,
        parts,
        paid,
        filled,
        after,
        emptied,
        ran,
        record,
        child,
        bare,
        whole,
        ended,
    } = seen;
    launcher.explain(com1, "launch", "process.launch");

    let narrow = launcher.right_in(&parts.narrow);
    let shared = launcher.right_in(&parts.made) && launcher.right_in(&parts.shared);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: two starts in a row of a child without room for its handles were refused for that (limit): {narrow}; and a program could not start the child whose stack it had mapped (invalid_args) while its own handle, an unread message or its own mapping still reached the stack's object: {shared}{}",
        verdict(narrow && shared)
    );

    let registers = launcher.right_in(&parts.registers);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a start was refused for one register: an entry point, a stack or a thread pointer outside the program's addresses, or a stack that isn't aligned (invalid_args), and a good thread pointer, which this version doesn't take (not_supported): {registers}{}",
        verdict(registers)
    );

    let full = filled.then == CAPACITY && *after == CAPACITY;
    let refused = launcher.right_in(&parts.refused);
    let intact = launcher.right_in(&parts.intact) && *paid;
    let room = if full {
        ""
    } else {
        " (the queue had room, so this says nothing about the calls)"
    };
    let undone = full && refused && intact && *emptied;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: with {} of {CAPACITY} contexts in CPU {}'s queue, and {after} after them, {STARTS} starts in a row were refused (limit): {refused}{room}; each handle still named its own channel, the binding was still armed, and the child was still its creator's to change and paid for as before: {intact}; the queue was emptied: {emptied}{}",
        filled.then,
        filled.cpu.get(),
        verdict(undone)
    );

    let started = *ran && *record && *child && *bare;
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: with room in the queue the child ran, its record at the place that the first of those starts had drawn: {ran}; the record is read-only and names the child, its thread and both channels, each with its own rights: {record}; and it acts for its creator's principal, without the right to launch: {child}, nor to the keyboard, nor to the developer's calls: {bare}{}",
        verdict(started)
    );

    let done = launcher.right_in(&parts.done);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: the creator lost the handles that it gave, the binding made through one of them was canceled, and its handle to the child could wait and nothing else: {done}; once the child was gone the purse was whole: {whole}{}",
        verdict(done && *whole)
    );

    let others = launcher.right_in(&parts.others);
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: a process that runs, one that has ended and the caller itself can't be started (invalid_args), and the caller's memory stayed its own: {others}; every program of the proof ended by itself: {ended}{}",
        verdict(others && *ended)
    );
    let refusals = narrow && shared && registers && undone;
    let right = refusals && started && done && *whole && others && *ended;
    right && launcher.right()
}

/// The proof of a process that a program makes and starts, with a leak check of its own. Called from the
/// boot flow with every scheduler running, after [`super::prove_memory`], and only on a machine with a
/// random-number generator: without one no place can be drawn for `system.core` or for a record.
pub(crate) fn prove_process_launch(
    com1: &mut Console,
    cpus: &[CpuIndex],
    bsp: CpuIndex,
    tsc_hz: u64,
) -> bool {
    // Settled first, so that only this proof moves the counts (TASKS item 67).
    let settled_before = sched::settle(tsc_hz);
    let before = memory::stats();
    let ok = parts(com1, cpus, bsp, tsc_hz);
    let same = || {
        memory::stats().map(|(h, f)| (h.bytes_in_use, f))
            == before.map(|(h, f)| (h.bytes_in_use, f))
    };
    ipc::reap_closed();
    let settled_after = sched::settle(tsc_hz);
    sched::yield_until(same, tsc_hz, 2);
    let back = same() && settled_before.is_ok() && settled_after.is_ok();
    let (heap_now, frames_now) = memory::stats().map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
    // After the counts are read, so that the words' own allocation is not in them.
    let unsettled = sched::not_settled(settled_before, settled_after);
    let (heap_before, frames_before) = before.map_or((0, 0), |(h, f)| (h.bytes_in_use, f));
    let _ = writeln!(
        com1,
        "intuence-kernel: launch: every process and object of the proof is gone: heap {heap_now} bytes (was {heap_before}), {frames_now} free frames (was {frames_before}){unsettled}{}",
        verdict(back)
    );
    ok && back
}
