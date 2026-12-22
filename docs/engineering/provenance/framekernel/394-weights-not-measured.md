# TASKS item 394: the scheduler's weights may be "not measured" on a slow host under a hypervisor

- **Files:** `framekernel/src/slow_host.rs`, new: the outcome of the weights proof and its two lines, with their tests;
  `framekernel/src/sched.rs`: `prove_weights` and its call; `framekernel/src/lib.rs`: the module's declaration
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from its plan of 2026-12-20
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's note of 2026-12-22 under TASKS item 278; decision item 576
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the plan and the ADR's note were accepted under owner item 440. The coordinating session, an AI session,
  read the whole change on 2026-12-22 (diff `24334704…`, six files). In lane A's words, which it accepted: the change adds
  no `unsafe`, no assembly and no atomic ordering. It changes no limit of the scheduler's weights; a third run that is
  wrong and disturbed is now `not measured`, where it failed before, only under a hypervisor, on a host shown to be slow,
  and if every worker ran and exited. Read whole by the Founder session, by reading only, the same AI model; no person has
  reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 849 passed and 1 ignored, and its doc tests, 3 passed; the planted faults W1 to
  W4 through `boot-test` on the development Mac (QEMU 11.1.3 under TCG). TASKS item 394's entry has each with its run
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The weights proof shares one processor between three workers for two seconds. A host that takes the processor away skews the
shares with nothing wrong in the scheduler, so a wrong and disturbed run is measured again, up to three runs. GitHub's macOS
runner failed the proof once after a stalled run.

**What changed.** If the third run is still wrong and still disturbed, the proof is `not measured`, never passed, where both
signs hold: a hypervisor, and a boot that had shown a slow host before the proof began. That is TASKS item 278's rule for
the timed waits. No bound of the proof is looser: a run that was not disturbed, a worker that did not exit, and a worker
that never ran each fail it, whatever the host did.

**`slow_host.rs`** holds the decision as functions without hardware, so that the host tests cover every combination. It is
`#![forbid(unsafe_code)]`.

**One new line on every boot** says which run decided, the ticks its processor took and how long its workers ran. Until now
a failure's record did not say whether the deciding run was disturbed, which is why it is not known whether this rule would
have covered the failure that led to it.
