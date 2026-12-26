# TASKS items 402 and 404: the preemption window says whose turns were long, and ends by its own clock

- **Files:** `framekernel/src/preemption_window.rs` (new), `framekernel/src/sched.rs`, `framekernel/src/runqueue.rs`, `framekernel/src/kernel.rs`, `framekernel/src/lib.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-26, from its plans of 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013, with the Founder session's note at R4 (owner items 440 and 615); the limits of the lines by the Founder session on 2026-12-25 (owner item 440)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (code, tests, tables and records) and the Founder session (design, code and records), each an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** 15 new host tests and 18 planted faults, each caught by the test that was named for it (2026-12-25); planted boots in QEMU with two processors, by name at TASKS items 402 and 404 (2026-12-25); with both items on the tree of `main` at `86070713`: 916 host tests of the kernel, `boot-matrix` with 313 boots and the whole `cargo xtask check`, all passed (2026-12-26). They landed on a later `main`, which has the same kernel files
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The scheduler gives contexts of equal weight equal turns and not equal time. The window's new lines show both, by the scheduler's own account and by who had each tick. Where the turns together are fewer than the ticks, a tick switched nothing. The lines judge nothing.

The boot flow polls through the window, and a worker on the boot processor gives up after 12 s of its own time. So a timer that dies in the window ends in a refusal that names it, where the boot stopped without a word before. What counts as dead, the words and the limits are in a file of their own, so that the host tests them.
