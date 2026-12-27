# TASKS item 246: the test program makes the two calls too

- **Files:** `tests/kernel/pin-program/src/calls.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23 and 2026-12-26 (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work read these changes on 2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the boot proof of the per-call pin, on the landed commits (2026-12-27): it ran in 67 starts of `boot-matrix`, among
  them machines with 1, 2, 3, 4, 5, 8, 65 and 67 processors, and no line of it failed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The program runs the proofs' scripts, and makes each call through its import of `system.core`. Each entry point is declared here a second
time, for six whole registers, since the scripts hold values that the typed client can't say. Two calls are new, so two entry points more
are declared.
