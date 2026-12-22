# TASKS item 394: the APIC timer's proof may pass on an earlier good run, on a slow host under a hypervisor

- **Files:** `framekernel/frame/src/apic.rs`: `SHORT_RUN_LEAST`, `SlowHost`, `GoodRun`, `LaterRun`,
  `good_run_stands`, `after_run`, `answered`, `within`, `too_early`, and the lines `EarlierLine`, `ChangedLine` and
  `StartedAgainLine`, with their tests; `framekernel/frame/src/timer.rs`: `init`'s kept good run, its reading of the slow
  host's sign, and the one interrupt more
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from its plan of 2026-12-20
- **Applicable specifications:** none new; the local APIC timer and CPUID leaf 1 (Intel SDM), as TASKS item 266's entry in
  `SOURCE_PROVENANCE.md` cites them
- **Architecture decision:** ADR-0013's note of 2026-12-22 under TASKS item 266, which amends decision item 471's
  sentences; decision item 576
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the plan and the ADR's note were accepted under owner item 440. The coordinating session, an AI session,
  read the whole change on 2026-12-22 (diff `24334704…`, six files). In lane A's words, which it accepted: the change adds
  no `unsafe`, no assembly and no atomic ordering. For the timer, only under a hypervisor, on a host shown to be slow and
  after a good run, it waives for a later run one of two things, all 50 interrupts within 2 s (25 are then enough) or a
  decided rate, and with it the limit on that run's median gap. It never lets through a rate out of bounds, interrupts
  that come too early, a run that misses both, or a timer programmed otherwise than in the good run. Read whole by the
  Founder session, by reading only, the same AI model; no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 503 passed and 1 ignored, the new ones each by name; the planted faults A1 to
  A7, A4U and C2 through `boot-test` and `package-test` on the development Mac (QEMU 11.1.3 under TCG). TASKS item 394's
  entry has each with its run
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The proof takes 50 timer interrupts in a run and has at most 4 runs. Since TASKS item 266, a run whose rate is right and
whose interrupts came late is measured again, and only the last of the 4 passed with it. GitHub's macOS runner refused two
boots at that last run: it was one interrupt short in one, and no pair of reads decided its rate in the other, after three
good runs each.

**The rule** is one function, `good_run_stands`, over the figures of the run being judged. It holds only under a hypervisor,
on a boot that has shown a slow host, and where a good run of the same proof was kept. The run may then be short, with 25
to 49 of its 50 interrupts and its rate in bounds, or undecided, with all 50. `after_run` decides from it whether the timer
is measured again, or the boot passes on the kept run.

**What it waives:** the one thing that the run missed, and with it the limit on the run's median gap, 150 % of the period.
That limit is what ended the two boots, and it would have ended them at any run.

**What it never waives:** a rate out of bounds, interrupts that come too early, a run that misses both, and a timer whose
registers differ from the kept run's.

**One interrupt more.** Before the boot passes on an earlier run, `init` starts the timer again and waits up to 2 s for one
interrupt; one that comes too soon after the start is left over from the run before, and does not count. Without this, a
timer that died in the last run would pass: control C2 (b) planted that, and the boot then stopped without a verdict.

**What the kernel uses afterwards** is the kept run's: its registers as the programming that every processor must read
back, and its figures in the proof's line. The timer's count stays the calibrated one.

Every line of the rule but the one before a refusal holds `late under a hypervisor`, so the boots that `cargo xtask` judges
by its list of failures still fail on them.
