# TASKS item 482: the build tool knows the two fuzz targets of lines and keys

- **Files:** `src/fuzz.rs`, the list of targets, with two more: `text_lines` and `keys_layout`, each with its longest input (4 KiB) and its
  control. `src/merge_rule/shapes.rs`, the fuzz job's shape, with the same names in its matrix
- **Authoring agent or contributor:** the coordinating session and the HCI Architect session (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024, test X4
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask check`, whole, passed on the last commit but one of pull request 715, and CI's run of it on `main`
  (53126628264) passed with both targets among its 31 fuzz jobs. The tool's own tests hold the list against `tests/fuzz` and
  against CI's matrix
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** As for TASKS item 307 on the same day: `cargo xtask fuzz` starts only what its list names, and the merge rule holds the fuzz job's whole
matrix.

**This entry was written after the landing,** with the next records, since the gate on this table asks for it once the item is closed. What the
targets do is in `intuence-fuzz-harness/482-judges-of-lines-and-keys.md` and `intuence-fuzz/482-fuzz-targets-lines-and-keys.md`.
