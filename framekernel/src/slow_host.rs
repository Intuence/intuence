//! What the scheduler's weights proof comes to on a slow host (TASKS item 394; ADR-0013), apart from the
//! proof, which runs in the kernel alone (`sched::prove_weights`), so that the host tests it.
//!
//! The proof shares one processor between three workers for two seconds. A host that takes that processor
//! away skews the shares with nothing wrong in the scheduler, so a wrong result from a run that its own
//! measure shows disturbed is measured again, up to three runs. Where the third is still wrong and still
//! disturbed, the proof has said nothing of the scheduler: under a hypervisor, in a boot that had shown
//! before the proof began that its host was slow, it is not measured. That is TASKS item 278's rule for the
//! timed waits (`runqueue::timed_outcome`), and as there it is never a pass.
#![forbid(unsafe_code)]

use core::fmt;

use crate::bootproof::{NOT_MEASURED, Proof};

/// What one run of the weights proof showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightsRun {
    /// Every worker exited when told to.
    pub exited: bool,
    /// Every worker ran at all. One that did not was starved, which no host does to a thread the scheduler
    /// runs, whatever it does to the processor.
    pub all_ran: bool,
    /// Each worker's share of the time they ran was near its weight's.
    pub near: bool,
    /// The run's own measure shows that the processor was away: it lost ticks, or its workers saw themselves
    /// run for less than nine tenths of the window.
    pub disturbed: bool,
}

impl WeightsRun {
    /// Whether the run shows the scheduler sharing by weight.
    #[must_use]
    pub const fn passes(self) -> bool {
        self.exited && self.all_ran && self.near
    }

    /// Whether the proof measures again after this run, its `attempt`th (from 1) of at most `budget`: only a
    /// disturbed one that did not pass, whose workers have all left the processor.
    #[must_use]
    pub const fn again(self, attempt: u32, budget: u32) -> bool {
        !self.passes() && self.exited && self.disturbed && attempt < budget
    }
}

/// What the weights proof came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightsOutcome {
    /// Its last run passed.
    Passed,
    /// Its last run did not, and nothing says that the host was why.
    Failed,
    /// Its last run did not and was disturbed, on a slow host under a hypervisor: it says nothing either
    /// way, and is never counted as passed.
    NotMeasured,
}

/// What the weights proof came to from its last run, `last`: whether that was the last the budget allowed
/// (`spent`), whether a hypervisor runs this processor (`hosted`, CPUID.01H:ECX\[31\]) and whether the boot
/// had shown before the proof began that its host was slow (`slow_host`, `timer::slow_host_seen`).
///
/// It loosens no bound. A run is judged as before, and one that was not disturbed, whose workers did not
/// exit, or in which a worker never ran, fails whatever the host did.
#[must_use]
pub const fn weights_outcome(
    last: WeightsRun,
    spent: bool,
    hosted: bool,
    slow_host: bool,
) -> WeightsOutcome {
    if last.passes() {
        WeightsOutcome::Passed
    } else if last.exited && last.all_ran && last.disturbed && spent && hosted && slow_host {
        WeightsOutcome::NotMeasured
    } else {
        WeightsOutcome::Failed
    }
}

/// The margins of the run that decided, on every boot, on the line before the proof's own: which run it was,
/// the ticks its processor took of the window's, and how long its workers saw themselves run.
///
/// The workers can run for longer than the window, as "ran 2030 of 2000 ms": they go on until the boot flow,
/// which shares the processor with them or runs on another, gets its turn after the window's end and tells
/// them to stop.
#[derive(Clone, Copy, Debug)]
pub struct MarginsLine {
    pub run: u32,
    pub of: u32,
    pub ticks: u64,
    pub window_ticks: u64,
    pub ran_ms: u64,
    pub window_ms: u64,
}

impl fmt::Display for MarginsLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            run,
            of,
            ticks,
            window_ticks,
            ran_ms,
            window_ms,
        } = self;
        write!(
            f,
            "intuence-kernel: scheduler: weights: run {run} of {of}, {ticks} of {window_ticks} ticks, ran {ran_ms} of {window_ms} ms"
        )
    }
}

/// The proof's own line where it was not measured. It leaves out the processor and the time that the other
/// form gives: with them it would pass the 160 bytes that the console sends at a time, and the verdict would
/// be in the second piece. [`MarginsLine`] before it has the time. `cargo xtask`'s gating boots fail on its
/// last words.
#[derive(Clone, Copy, Debug)]
pub struct NotMeasuredLine {
    pub shares: [u64; 3],
    pub run: u32,
    pub of: u32,
}

impl fmt::Display for NotMeasuredLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            shares: [light, middle, heavy],
            run,
            of,
        } = self;
        write!(
            f,
            "intuence-kernel: scheduler: weights 1, 4 and 16: shares {light}, {middle} and {heavy} per mille (ideal 47, 190 and 761), run {run} of {of}: {} {NOT_MEASURED}",
            Proof::Weights.name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUDGET: u32 = 3;

    /// Every run there can be.
    fn runs() -> impl Iterator<Item = WeightsRun> {
        (0..16u8).map(|bits| WeightsRun {
            exited: bits & 1 != 0,
            all_ran: bits & 2 != 0,
            near: bits & 4 != 0,
            disturbed: bits & 8 != 0,
        })
    }

    #[test]
    fn only_a_disturbed_wrong_run_is_measured_again() {
        for run in runs() {
            for attempt in 1..=BUDGET {
                assert_eq!(
                    run.again(attempt, BUDGET),
                    run.exited && run.disturbed && !(run.all_ran && run.near) && attempt < BUDGET,
                    "{run:?}, run {attempt}"
                );
            }
        }
    }

    #[test]
    fn the_outcome_over_every_combination() {
        use WeightsOutcome as W;
        for run in runs() {
            for bits in 0..8u8 {
                let (spent, hosted, slow_host) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
                let outcome = weights_outcome(run, spent, hosted, slow_host);
                let wanted = if run.exited && run.all_ran && run.near {
                    W::Passed
                } else if bits == 7 && run.exited && run.all_ran && run.disturbed {
                    W::NotMeasured
                } else {
                    W::Failed
                };
                assert_eq!(
                    outcome, wanted,
                    "{run:?}: {spent}, {hosted} and {slow_host}"
                );
            }
        }
    }

    /// The case the rule is for, and what each part of it stops, one at a time.
    #[test]
    fn a_wrong_result_is_not_measured_only_with_every_part() {
        use WeightsOutcome as W;
        let run = WeightsRun {
            exited: true,
            all_ran: true,
            near: false,
            disturbed: true,
        };
        assert_eq!(weights_outcome(run, true, true, true), W::NotMeasured);
        let undisturbed = WeightsRun {
            disturbed: false,
            ..run
        };
        let starved = WeightsRun {
            all_ran: false,
            ..run
        };
        let stuck = WeightsRun {
            exited: false,
            ..run
        };
        for (last, spent, hosted, slow_host) in [
            (undisturbed, true, true, true),
            // A worker that never ran, whatever the host did, and one that did not leave.
            (starved, true, true, true),
            (stuck, true, true, true),
            // The budget is not spent, no hypervisor's bit, and no sign before the proof.
            (run, false, true, true),
            (run, true, false, true),
            (run, true, true, false),
        ] {
            assert_eq!(weights_outcome(last, spent, hosted, slow_host), W::Failed);
        }
        // And a starved worker is still measured again before that, as before.
        assert!(starved.again(1, BUDGET));
    }

    /// The left-over checker of TASKS item 394's turn accepts the margins' line in this form alone, and the
    /// start files and the record's readers know the other.
    #[test]
    fn the_lines_are_pinned_and_fit_the_console() {
        let margins = |run, ticks, ran_ms| {
            alloc::format!(
                "{}",
                MarginsLine {
                    run,
                    of: BUDGET,
                    ticks,
                    window_ticks: 200,
                    ran_ms,
                    window_ms: 2000,
                }
            )
        };
        assert_eq!(
            margins(2, 188, 2030),
            "intuence-kernel: scheduler: weights: run 2 of 3, 188 of 200 ticks, ran 2030 of 2000 ms"
        );
        let line = |shares| {
            alloc::format!(
                "{}",
                NotMeasuredLine {
                    shares,
                    run: BUDGET,
                    of: BUDGET,
                }
            )
        };
        assert_eq!(
            line([47, 190, 761]),
            "intuence-kernel: scheduler: weights 1, 4 and 16: shares 47, 190 and 761 per mille \
             (ideal 47, 190 and 761), run 3 of 3: scheduler weights not measured"
        );
        // At their widest: a share is at most 1000, and a run lasts seconds.
        for said in [margins(BUDGET, 99_999, 99_999), line([1000, 1000, 1000])] {
            assert!(said.len() < 160, "{} bytes: {said}", said.len());
            for word in ["fail", "FAIL", "WRONG", "wrong", "refused", "panic", "0x"] {
                assert!(!said.contains(word), "{word:?} in {said}");
            }
        }
        // The gating boots fail on these words, so only the second line may hold them.
        assert!(line([0, 0, 1000]).ends_with(NOT_MEASURED));
        assert!(!margins(BUDGET, 0, 0).contains(NOT_MEASURED));
    }
}
