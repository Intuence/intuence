# TASKS item 372: a test holds `verify.sh`'s `CHECK_TARGETS` to the signer overflow check's targets

- **Files:** `developer-tools/xtask/src/toolchain/check_targets.rs` (new, test-only, declared `#[cfg(test)] mod check_targets;` in `toolchain.rs`): the test `verify_sh_adds_exactly_the_targets_the_signer_overflow_check_reads` and its helpers. `developer-tools/xtask/src/signer_overflow.rs`: `target_triples()`, test-only, which maps every entry of the check's own list of targets to its triple. No line of `main.rs`.
- **Authoring agent or contributor:** the keeper (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none. The rules rest on `developer-tools/toolchain/verify.sh` as lane C left it at `0d86f11f` (TASKS item 372: its one `CHECK_TARGETS="..."` line, and `$CHECK_TARGETS` used only as an expansion elsewhere).
- **Architecture decision:** none; TASKS item 372, on the Founder session's word (owner item 440), as the coordinating session set the task and its two conditions on 2026-12-17.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session accepted the shape before the hand-over. No person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** at `0e414e15`, inside `cargo xtask exclusive`, on Rust 1.100.1:
  - `cargo test --locked -p xtask` passes in full: 1265 passed, 0 failed, 2 ignored. Clippy (`-p xtask --all-targets -D warnings`) has 0 warnings, and rustfmt is clean. The keeper's 31 quick gates (script SHA-256 `dcb6dd3b…3f92a`) all pass.
  - The test's own controls on copies of the script:
    - a triple more, a triple fewer, and another triple in one's place each fail, naming each triple;
    - thirteen forms of a second place that sets or changes the variable are refused;
    - no assignment is refused, and so are nine assignments not in the exact form;
    - comment lines, expansions and longer names pass, and so does the list reversed.
  - Controls on the real file, each restored afterwards, the tree clean:
    - an extra triple fails the test, and so does a missing one;
    - no assignment fails it, and so does a second assignment.
  - A fourth entry, `x86_64-apple-darwin`, planted in the check's list of targets on a scratch copy fails the test, which then reports that `CHECK_TARGETS` lacks it. To compile, that copy also gives the module's 25 per-target test tables a fourth value.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

`verify.sh --install` adds the host triples whose signer code `cargo xtask check` reads in its signer overflow check (TASKS item 339), so that `check` runs on a newly installed toolchain. Those triples are kept in two places: the script's `CHECK_TARGETS` and the check's own list. This test holds them to one set, so neither can change without the other. It reads no shell. The variable must be assigned once, on a line of its own, in the exact form `CHECK_TARGETS="<triple> <triple>..."`. Any other place that names it outside a comment line, and not as an expansion that leaves it unchanged, is refused as a second assignment.
