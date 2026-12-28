//! A proof program that has its script and can be started, the kernel's channel to it, and what its
//! script reported: what the proofs of the display and of sealed images share. And the start of a
//! process that another one made ([`start_child`]), which the proof of memory objects has too.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::convert::Infallible;
use core::fmt::Write;
use core::ops::Range;

use intuence_abi::{Handle, OK, rights, syscall as sys};
use intuence_frame::objref::ObjectRef;
use intuence_frame::proof_programs;
use intuence_frame::sync::stage;

use super::memory_objects::{Program, out};
use super::{CODE, Imm, STACK, Step, Want, step, write_slot};
use crate::console::Console;
use crate::cpu::CpuIndex;
use crate::handles::Need;
use crate::ipc::{self, Object};
use crate::mapping::PAGE;
use crate::process::{Ending, Limits, MemoryLimits, ObjectLimits, Process};
use crate::sched;

/// Where a program keeps the clock's values: eight places at most.
pub(super) const CLOCKS: u64 = 4;

/// A step of the interpreter's own, reporting as `want` says.
pub(super) const fn pseudo(number: u64, args: [u64; 4], want: Want) -> Step {
    let [a, b, c, d] = args;
    Step {
        name: "",
        number,
        args: [Imm(a), Imm(b), Imm(c), Imm(d), Imm(0), Imm(0)],
        want,
    }
}

/// Reads the clock into the proof's `k`th place for it.
pub(super) fn clock(k: u64) -> Step {
    step("", sys::CLOCK_READ, &[Imm(out(CLOCKS + k))], OK)
}

/// A process with its script, not started.
pub(super) struct Ready {
    pub(super) process: ObjectRef<Process>,
    steps: Vec<Step>,
}

impl Ready {
    pub(super) fn new(program: Program) -> Option<Self> {
        let (process, steps) = program.finish()?;
        Some(Self { process, steps })
    }

    /// Starts it on `cpu`. It may run anywhere after that.
    pub(super) fn start(&self, cpu: CpuIndex) -> Option<()> {
        Process::start_thread(
            &self.process,
            cpu,
            CODE,
            STACK + PAGE,
            proof_programs::SCRIPT,
        )
        .ok()
        .map(drop)
    }

    /// Starts it on `cpu` if another program made it ([`start_child`]).
    pub(super) fn start_as_a_child(&self, cpu: CpuIndex) -> Option<()> {
        start_child(&self.process, cpu)
    }

    /// Every call returned, and every report was, what its script says.
    pub(super) fn right(&self) -> bool {
        self.first_wrong().is_none()
    }

    /// The first of the script's reports that is not what it must be, or is missing: which it is,
    /// and what came.
    fn first_wrong(&self) -> Option<(usize, Option<u64>)> {
        let reports = self.process.reports();
        let wanted = self
            .steps
            .iter()
            .filter(|s| !matches!(s.want, Want::Nothing));
        let mut count = 0;
        for (at, s) in wanted.enumerate() {
            let got = reports.get(at).copied();
            if !got.is_some_and(|got| s.is_right(got)) {
                return Some((at, got));
            }
            count = at + 1;
        }
        (reports.len() > count).then(|| (count, reports.get(count).copied()))
    }

    /// As [`Self::right`], for one part of the script: its reports in `part`, all of which came.
    pub(super) fn right_in(&self, part: &Range<usize>) -> bool {
        let reports = self.process.reports();
        self.steps
            .iter()
            .filter(|s| !matches!(s.want, Want::Nothing))
            .enumerate()
            .skip(part.start)
            .take(part.len())
            .all(|(at, s)| reports.get(at).is_some_and(|&got| s.is_right(got)))
    }

    /// Says which report was wrong, if one was: the line after it only says that one was.
    pub(super) fn explain(&self, com1: &mut Console, proof: &str, who: &str) {
        if let Some((at, got)) = self.first_wrong() {
            let _ = writeln!(
                com1,
                "intuence-kernel: {proof}: the {who} holder's report {at} is not what its script says: {got:x?}: {proof} failed"
            );
        }
    }

    /// Its last thread ended on a page fault at one of the addresses `at`, with the bits `error` in
    /// its error code and none of `clear`.
    pub(super) fn faulted(&self, at: &Range<u64>, error: u64, clear: u64) -> bool {
        matches!(
            self.process.ending(),
            Some(Ending::Faulted { vector: 14, error: got, address })
                if at.contains(&address)
                    && got & error == error
                    && got & clear == 0
        )
    }

    /// `TERMINATED` is raised, within `seconds`: everything it held is back where it was.
    pub(super) fn gone(&self, tsc_hz: u64, seconds: u64) -> bool {
        let raised = || self.process.termination().raised();
        sched::yield_until(raised, tsc_hz, seconds);
        raised()
    }
}

impl Step {
    /// Whether `got`, which it reported, is what it must be.
    fn is_right(&self, got: u64) -> bool {
        match self.want {
            Want::Status(want) => got == want as u64,
            // A clock's value is reported as two words the script cannot know.
            Want::Value(want) => got == want || self.reports_a_clock(),
            Want::Nothing => true,
        }
    }

    /// Whether it reports half of a clock's value.
    fn reports_a_clock(&self) -> bool {
        matches!(self.args.first(), Some(&Imm(at)) if (out(CLOCKS)..out(CLOCKS + 8)).contains(&at))
    }
}

/// Starts `child`, which another process made and filled, on `cpu`, in the order in which every start
/// goes (ADR-0005 K4 (5) and (6)): its address space is closed to its creator and handed over to
/// itself, and only then is its first thread queued. `None` if a change to its memory was in
/// progress, or without room for the thread: then it is its creator's to fill again.
///
/// Two things that a start asked for by a program does are not done here. It compares how many hold
/// each object of the image between the close and the hand-over, and this close is told that all is
/// well. And it takes `write` away from the handles to the child, which stay here as they were, so
/// that a proof sees the stage alone refuse.
pub(super) fn start_child(child: &ObjectRef<Process>, cpu: CpuIndex) -> Option<()> {
    let space: &Process = child;
    stage::close(space, || Ok::<(), Infallible>(())).ok()?;
    let own = stage::hand_over(space)?;
    let stack = STACK + PAGE;
    if Process::start_thread(child, cpu, CODE, stack, proof_programs::SCRIPT).is_ok() {
        own.runs();
        Some(())
    } else {
        own.back(|| {});
        None
    }
}

/// Page-fault error code bits (Intel SDM Vol. 3A, 4.7): the page was present, a write, an
/// instruction fetch.
pub(super) const PRESENT: u64 = 1 << 0;
pub(super) const WRITE: u64 = 1 << 1;
pub(super) const FETCH: u64 = 1 << 4;

/// What the process with the kernel's end of a channel may hold: that end, its channel, and a page of
/// messages that nobody has read yet, of which [`tell`] sends four bytes at a time. It never starts. Its
/// limits are paid for in full, beside the programs of a proof, and a small machine has room for few of those.
const KERNEL_END: Limits = Limits {
    handles: 1,
    channels: 1,
    message_bytes: PAGE as usize,
    debug_calls: false,
    memory: MemoryLimits::NONE,
    objects: ObjectLimits::NONE,
    threads: 0,
    children: 0,
};

/// A channel from the kernel to `ready`, whose end goes into its `slot`: the process that
/// holds the kernel's end, never started, and that end's handle.
pub(super) fn kernel_channel(ready: &Ready, slot: u64) -> Option<(Process, Handle)> {
    let holder = Process::proof(KERNEL_END, (CODE, CODE + PAGE), 0)?;
    let (ours, theirs) = ipc::create_channel(&holder.account).ok()?;
    let theirs = ready
        .process
        .grant(Object::Channel(theirs), rights::CHANNEL)
        .ok()?;
    let ours = holder.grant(Object::Channel(ours), rights::CHANNEL).ok()?;
    write_slot(&ready.process, slot, theirs).then_some((holder, ours))
}

/// Sends a message from the kernel's end `go` of a [`kernel_channel`], which `kernel` holds.
pub(super) fn tell(kernel: &Process, go: Handle) -> bool {
    ipc::channel_write(
        &kernel.handles,
        &kernel.account,
        kernel.identity(),
        go,
        Need::NOTHING,
        alloc::vec![0; 4],
        &[],
        Need::NOTHING,
    )
    .is_ok()
}
