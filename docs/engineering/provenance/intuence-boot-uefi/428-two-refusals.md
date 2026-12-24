# TASKS item 428: two of the loader's refusals say what they are

- **Files:** `src/main.rs`, two lines:
  - a kernel's file whose length cannot be right, or that is cut short: `the kernel file cannot be used: ` and the error, where it was `cannot read ` with the file's path;
  - a kernel without a part to load: `the kernel has no part to load: ` before the error, which stood alone.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The words are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The HCI Architect's rows (`t428-loader-refusal-rows.md`, `f648be12…`), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - Clippy on the host, and for `x86_64-unknown-uefi` without a feature and with each of the two; the crate's 198 tests (main log `dfce9dc9…`).
  - `cargo xtask boot-test` passed with QEMU 11.2.0: 20 of 20 scenarios, in 217 s (main log `73f14789…`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** The start files tell a loader without memory by `cannot read ` and the firmware's word for it, in one line. A file that is no kernel is another thing for the person to act on: unpack the ZIP file again. Now "cannot read" is the firmware's answer alone.

**Limits:** no test here makes the loader write either line. By `TASKS.md`, no kernel that the loader has parsed can reach the second. `cargo xtask check` holds the first line's words to the start files' (`every_refusal_of_the_loader_has_rows`).
