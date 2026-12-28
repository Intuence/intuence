//! What a start that a program asks for costs (ADR-0018 V3, cost ledger row CL67; TASKS item 246): the
//! comparison that it makes for each mapping of the child (ADR-0005 K4 (6)), and the whole of it.
//!
//! For each number of mappings in [`COUNTS`] the kernel makes [`STARTED`] children with as many mappings of
//! one page, all within one range of 2 MiB. In the first one it makes the comparison [`COMPARED`] times, with
//! the space closed as a start has it. Then it starts each of them once. No handle is given. Each child only
//! ends.
//!
//! **What the figures leave out:** the entry of the system call and the copies of what it reads, since the
//! kernel calls `by_a_program::start` itself. The comparison is part of the start's figure.
//!
//! **Nobody judges them.** They are trends (ADR-0018), and the line says of a machine only what it did in
//! this boot. What is judged is that each comparison said yes and that each child ran.
//!
//! The comparison's steps grow with the square of the number of mappings. The creator pays for each
//! mapping, and [`COUNTS`]' last number needs a purse larger than the Loader Service's.
#![forbid(unsafe_code)]

use core::cell::Cell;
use core::fmt::Write;

use intuence_abi::{Error, Handle, rights};
use intuence_frame::objref::ObjectRef;
use intuence_frame::sync::stage;

use super::super::memory_objects::{FIXED, PLENTY, READ_WRITE, limits, told};
use super::races::has_run;
use super::{CHILD, CHILD_STACK, Guarded, costs, not_set_up, only_ends, outfit};
use crate::console::Console;
use crate::cpu;
use crate::handles::Need;
use crate::launch::by_a_program::{self, Asked};
use crate::mapping::{self, PAGE, Request};
use crate::memory_object::{self, MemoryObject, process_of};
use crate::process::{Launches, Limits, MemoryLimits, Process};

/// How many mappings the child has.
const COUNTS: [usize; 3] = [1, 9, 64];
/// How often the comparison alone is made.
const COMPARED: usize = 16;
/// How many children are started.
const STARTED: usize = 5;
/// From one mapping to the next, with a page between them where nothing is mapped.
const STRIDE: u64 = 2 * PAGE;
const _: () = assert!(
    CHILD_STACK.is_multiple_of(2 << 20) && 64 * STRIDE <= 2 << 20,
    "all of a child's mappings are within one range of 2 MiB"
);

/// The least and the middle of what was measured, in nanoseconds. Of an even number the middle is the upper
/// one of the two.
#[derive(Clone, Copy, Default)]
struct Figures {
    least: u64,
    middle: u64,
}

impl Figures {
    fn of<const N: usize>(mut ticks: [u64; N], tsc_hz: u64) -> Self {
        ticks.sort_unstable();
        let per_micro = (tsc_hz / 1_000_000).max(1);
        let nanos = |at: usize| {
            let ticks = ticks.get(at).copied().unwrap_or_default();
            ticks.saturating_mul(1000) / per_micro
        };
        Self {
            least: nanos(0),
            middle: nanos(N / 2),
        }
    }
}

/// What a child with some number of mappings took.
#[derive(Clone, Copy, Default)]
struct Cost {
    /// The comparison alone.
    compared: Figures,
    /// The whole start.
    started: Figures,
}

/// How long `f` takes, in ticks, and what it says.
fn timed<T>(f: impl FnOnce() -> T) -> (u64, T) {
    let from = cpu::rdtsc();
    let said = f();
    (cpu::rdtsc().saturating_sub(from), said)
}

/// A child of `creator`'s under `limits`, with `count` mappings to which nothing else leads: its handle, and
/// where its `system.core` is.
fn filled(creator: &Process, limits: Limits, count: usize) -> Option<(Handle, u64)> {
    let made = Cell::new(None);
    let tell = |child: Handle, core: u64| -> Result<(), Error> {
        made.set(Some((child, core)));
        Ok(())
    };
    by_a_program::create(creator, limits, &tell).ok()?;
    let (handle, core) = made.get()?;
    let child = process_of(creator, handle, Need::NOTHING).ok()?;
    let mut at = CHILD_STACK;
    for _ in 0..count {
        let object = MemoryObject::create(&creator.account, PAGE).ok()?;
        let object = ObjectRef::try_new(object).ok()?;
        let request = Request {
            access: READ_WRITE,
            flags: FIXED,
            offset: 0,
            length: PAGE,
            address: at,
        };
        memory_object::map(
            creator,
            &child,
            &object,
            rights::MEMORY_OBJECT,
            &request,
            &told,
        )
        .ok()?;
        at = at.checked_add(STRIDE)?;
    }
    Some((handle, core))
}

/// The comparison alone, [`COMPARED`] times, as a start of `child` makes it: with its space closed. The space
/// is its creator's again afterwards. `None` if the comparison ever says no.
fn compared(child: &ObjectRef<Process>) -> Option<[u64; COMPARED]> {
    let mut ticks = [0; COMPARED];
    let compare = || mapping::compare(&**child, ObjectRef::same, memory_object::alone);
    let closed = stage::close(&**child, || {
        for took in &mut ticks {
            let (now, said) = timed(compare);
            said?;
            *took = now;
        }
        Ok::<(), Error>(())
    });
    closed.ok()?;
    stage::open(&**child, || {});
    Some(ticks)
}

/// The figures for children with `count` mappings. `None` if a child could not be made, if the comparison
/// said no, or if a child didn't run.
fn cost(count: usize, tsc_hz: u64) -> Option<Cost> {
    let child_limits = Limits {
        memory: MemoryLimits {
            mappings: count,
            ..CHILD.memory
        },
        ..CHILD
    };
    let (one, _) = costs(child_limits)?;
    let bound = Limits {
        children: one.checked_mul(STARTED as u64)?,
        ..limits(count, 1, PLENTY)
    };
    // It never runs: the kernel makes its calls.
    let program = Guarded::new(outfit(bound, Launches::Start, CHILD.handles)?)?;
    let creator = &program.process;

    let mut compared_ticks = None;
    let mut started_ticks = [0; STARTED];
    for took in &mut started_ticks {
        let (handle, core) = filled(creator, child_limits, count)?;
        let child = process_of(creator, handle, Need::NOTHING).ok()?;
        if compared_ticks.is_none() {
            compared_ticks = Some(compared(&child)?);
        }
        let asked = Asked {
            process: handle,
            process_need: Need::NOTHING,
            entry: only_ends(core)?,
            stack: CHILD_STACK + PAGE,
            thread_pointer: 0,
            handles: &[],
            handles_need: Need::NOTHING,
            roles: &[],
        };
        let (now, said) = timed(|| by_a_program::start(creator, &asked));
        said.ok()?;
        *took = now;
        // The next child's pages are paid from what this one gives back at its end.
        has_run(&child, tsc_hz).then_some(())?;
    }
    Some(Cost {
        compared: Figures::of(compared_ticks?, tsc_hz),
        started: Figures::of(started_ticks, tsc_hz),
    })
}

/// Prints the figures. Returns whether there are any, and judges nothing else.
pub(super) fn parts(com1: &mut Console, tsc_hz: u64) -> bool {
    let mut all = [Cost::default(); COUNTS.len()];
    for (figures, count) in all.iter_mut().zip(COUNTS) {
        let Some(cost) = cost(count, tsc_hz) else {
            return not_set_up(com1, "child whose start is timed");
        };
        *figures = cost;
    }
    let [one, some, many] = all;
    let [first, second, third] = COUNTS;
    for (what, times, [a, b, c]) in [
        (
            "the comparison of a child's mappings",
            COMPARED,
            [one.compared, some.compared, many.compared],
        ),
        (
            "a whole start of the child",
            STARTED,
            [one.started, some.started, many.started],
        ),
    ] {
        let _ = writeln!(
            com1,
            "intuence-kernel: launch: {what} with {first}, {second} and {third} mappings took {}, {} and {} ns at the least and {}, {} and {} ns in the middle of {times} (no budget; the kernel's own calls, without the system call's entry)",
            a.least, b.least, c.least, a.middle, b.middle, c.middle
        );
    }
    true
}
