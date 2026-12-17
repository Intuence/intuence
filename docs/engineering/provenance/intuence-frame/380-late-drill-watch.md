# TASKS item 380: the late processors' boot watches the drill's processor until it moves

- **Files:** `framekernel/frame/src/smp.rs`: `drill`, `drill_and_report` and the `late` module, under `cfg(intuence_late_ap)` alone
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17
- **Applicable specifications:** none new; the MP initialization protocol (Intel SDM Vol. 3A), as TASKS item 250's entry cites it
- **Architecture decision:** ADR-0008 C7 and its correction; TASKS items 250 and 380, the plan accepted under owner item 440 on 2026-12-17
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session and the Founder session read the plan and the evidence (owner item 441); no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** through `cargo xtask boot-late-ap` on the development Mac (QEMU 11.1.3 under TCG): C1 (a planted pause in the drill's loop) failed without the fix by CI's four parts and passed with it; C3 (a count that never moves) failed with `late::NEVER_MOVED`'s line; the clean late boot passed in 74 s. The image hashes before and after, and `cargo xtask check`, are in TASKS item 380's entry
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

In the late processors' boot the park drill sends CPU 1 no INIT, and it judged CPU 1 by a window of 1000 us. Under TCG, a window in which CPU 1's processor had no host time read as "parked", so CPU 1 was started for real (main's run at `0c567011`).

The changes, all in the late build:
- **`late::watch`:** a processor sent no INIT is watched until its count moves, for at most 10 s.
- **`late::NEVER_MOVED`:** one that never moves is given up on, and the boot fails, saying so.
- **`late::report_drill`:** the drill's line in this boot says how long the boot processor watched.

No image a normal build makes changes, by the hashes in TASKS item 380's entry. Its panic locations in this file are all at line 1328 or above, and every changed line is below them. TASKS item 380's entry has the reading and the controls.
