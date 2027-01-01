# TASKS item 307: the build tool knows the fuzz target of the keyboard's bytes

- **Files:** `src/fuzz.rs`, the list of targets, with one more: `ps2`, its longest input (4 KiB) and its control `ps2_finds`.
  `src/merge_rule/shapes.rs`, the fuzz job's shape, with the same name in its matrix
- **Authoring agent or contributor:** the coordinating session and lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** ADR-0022 KB11, which asks for the target
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask check`, whole, passed on the last commit but one of pull request 715, and CI's run of it on `main`
  (53126628264) passed with this target among its 31 fuzz jobs. The tool's own tests hold the list against `tests/fuzz` and
  against CI's matrix
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** `cargo xtask fuzz` starts only what its list names, and the merge rule holds the fuzz job's whole matrix. So a target that is missing in
either would not run, or not count.

**This entry was written after the landing,** with the next records. The change came with pull request 715, and the gate on this table asks for the
entry once the item is closed. What the target does, and what it found, is in `intuence-fuzz-harness/307-judge-of-the-keyboard-s-bytes.md` and
`intuence-fuzz/307-fuzz-targets-ps2-and-ps2-finds.md`.
