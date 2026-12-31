//! A kernel thread that gives a ready child up, with interrupts on (TASKS item 444; that no program is given up with them
//! off outside of a boot check is TASKS item 471's rule).
//!
//! **Only a boot check uses it so far.** The first other caller will be the place that starts the program a person types
//! into (TASKS item 444).
//!
//! **Why not the boot flow.** It runs with interrupts off. A kernel thread gives the child up with them on, so the
//! timer, the devices and the other processors can be answered meanwhile, between the steps that need interrupts off. A
//! boot check may still do it itself.
//!
//! **One place, for one child.** [`by_a_thread`] puts the child there and makes a thread. The thread takes it out,
//! gives it up and ends. Nobody else can reach a child that waits there. It waits there only if a thread has been
//! made for it, and that thread frees the place.
//!
//! **If no thread has it, the child goes back to its caller,** as it was. That has one of three reasons:
//!
//! - **another child waits in the place;**
//! - **the processor's queue is full.** The same queue refuses a start with `LIMIT`. Whoever has that answer waits until
//!   the queue has room (`sched::has_room`), or names another processor;
//! - **there is too little memory.** A thread needs a stack and an area for its FPU state. So does a start, which answers
//!   `NO_MEMORY`. Then the thread is likely to be refused too, although giving the child up would have freed some.
//!
//! **The caller has to keep a child that came back, and try again.** One that is dropped is given up on the spot, by its
//! own net ([`ReadyChild`]), with interrupts as the caller has them. In the boot flow they are off, which is what this file
//! is there to avoid.
#![forbid(unsafe_code)]

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use intuence_frame::sync::SpinLock;

use super::ready_child::ReadyChild;
use crate::cpu::{self, CpuIndex, without_interrupts};
use crate::{process, sched};

/// The child that waits for its thread.
static WAITS: SpinLock<Option<ReadyChild>> = SpinLock::new(None);
/// How many children the threads have given up in this boot.
static GIVEN_UP: AtomicU64 = AtomicU64::new(0);
/// Whether interrupts were on as the last of those calls began, and at its last step.
static ON_AS_IT_BEGAN: AtomicBool = AtomicBool::new(false);
static ON_AT_ITS_LAST_STEP: AtomicBool = AtomicBool::new(false);

/// Hands `child` to a new kernel thread on processor `cpu`, which gives it up. Called with no lock held.
///
/// `None` if the thread has been made. Otherwise the child, to which nothing has been done.
#[must_use = "a child that comes back still waits, and is given up on the spot where it is dropped"]
pub(crate) fn by_a_thread(child: ReadyChild, cpu: CpuIndex) -> Option<ReadyChild> {
    let refused = without_interrupts(|| {
        let mut waits = WAITS.lock();
        if waits.is_some() {
            return Some(child);
        }
        *waits = Some(child);
        None
    });
    if refused.is_some() {
        return refused;
    }
    match sched::spawn(cpu, thread, 0) {
        Ok(_) => None,
        // Each thread is made for one child, and none was made for this one. So nobody else takes it out.
        Err(_) => without_interrupts(|| WAITS.lock().take()),
    }
}

/// Takes the child that waits, gives it up and ends.
extern "sysv64" fn thread(_: u64) -> ! {
    // There is one: it was put there before this thread was made, and only this thread takes it.
    let child = without_interrupts(|| WAITS.lock().take());
    let found = child.is_some();
    if let Some(child) = child {
        ON_AS_IT_BEGAN.store(cpu::interrupts_enabled(), Ordering::Relaxed);
        child.give_up();
        ON_AT_ITS_LAST_STEP.store(process::given_up_with_interrupts(), Ordering::Relaxed);
    }
    sched::finish(|| {
        // AcqRel, read with Acquire: a waiter that settles after seeing it is ordered after `finish`'s count of this
        // thread as ending (TASKS item 79), and it sees what is written above.
        if found {
            GIVEN_UP.fetch_add(1, Ordering::AcqRel);
        }
    })
}

/// What the threads have done in this boot ([`so_far`]).
#[derive(Clone, Copy)]
pub(crate) struct SoFar {
    /// How many children they have given up.
    pub(crate) count: u64,
    /// Whether interrupts were on as the last of those calls began.
    pub(crate) on_as_it_began: bool,
    /// Whether they were on at its last step, once the child's handles were closed and its address space was let go.
    pub(crate) on_at_its_last_step: bool,
}

/// What the threads have done in this boot: the count for whoever waits for one, and the rest for the boot check.
pub(crate) fn so_far() -> SoFar {
    let count = GIVEN_UP.load(Ordering::Acquire);
    SoFar {
        count,
        on_as_it_began: ON_AS_IT_BEGAN.load(Ordering::Relaxed),
        on_at_its_last_step: ON_AT_ITS_LAST_STEP.load(Ordering::Relaxed),
    }
}
