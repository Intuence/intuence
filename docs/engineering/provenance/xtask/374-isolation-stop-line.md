# TASKS item 374: the isolation stop line, held to the kernel, every boot's failure, and package-test's case without SMAP

- **Files:** `developer-tools/xtask/src/package.rs` (`STOP_ISOLATION`, `ISOLATION_INCOMPLETE`, `ISOLATION_FEATURES`, `STOPS`, and the stop-line tests), `developer-tools/xtask/src/package_test.rs` (`each_processor`, `ends_on_a_processor_without_smap`, and the run's sentence), `developer-tools/xtask/src/main.rs` (one entry of `boot_failures`, line 4784)
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 374, on lane C's plan `t374-lane-c-plan.md` (SHA-256 `46958ba8…`), accepted by the coordinating session on 2026-12-17 under owner item 440. The `boot_failures` entry is the coordinating session's choice, over loosening TASKS item 338's test.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, 2026-12-17, at `369b8a80`:
  - xtask's tests: 1,264 passed, 0 failed, 2 ignored, among them `the_stop_lines_are_the_ones_written`, which holds the stop line to `kernel.rs` and the line before it, with SMEP's and SMAP's words, to `early.rs`;
  - **the control:** at `5a57b61d`, without the `boot_failures` entry, `every_boot_fails_on_each_stop_line` failed, naming the line;
  - `boot-test` passed 20 of 20 scenarios, so no passing boot's log holds the line;
  - `package-test` passed, with its case that takes SMAP from QEMU's processor; it ended by itself in 5.5 s and said why;
  - Clippy with `-D warnings` is clean, and `cargo xtask check` passed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The kernel's line "intuence-kernel: supervisor protection from user pages is not in force" is now one of the start files' stop lines (TASKS item 338). Its constant is in `package.rs`, beside `STOPS`, with the ending of the line before it and the two features that line names. The tests hold each of them to the kernel's own text, so a change of the kernel's words fails here, not at a tester's start.

Every boot fails on each stop line, by TASKS item 338's rule. So `boot_failures` gains the line, beside the words it already had for this stop, ": user isolation failed" among them, which stays. The coordinating session gave lane C that one-line edit on these terms:
- one read of the window through the guarded reader;
- the Edit tool;
- no interpreter.

`package-test` gains a case: the start file's processor without SMAP (`max,smap=off`, and `host,smap=off` in `start.sh`). It must end by itself, with the stop line in its record and "needs: SMAP." among its rows. The helper that rewrites each processor's line is shared with the below-the-baseline case.
