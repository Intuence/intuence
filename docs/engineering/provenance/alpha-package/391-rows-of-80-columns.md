# TASKS item 391: no row of the start files is broken by a window of 80 columns

- **Files:**
  - `src/start.sh` and `src/start.cmd`: each row that could be wider than 79 characters ends earlier now, at the end of a sentence where there is one and else between two words. A value without a limit, such as a path or the names of failed checks, has a row of its own or ends one.
  - `src/launcher.rs` and `tests/start_script.rs`: the rows that the tests expect.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. Where the rows end is partly the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The HCI Architect's answers (`t424-start-files-four-answers.md`, `a45d31e7…`, section 2) and lane C2's plan (`t424-alpha2-start-files-plan-v2.md`, `e93df1c6…`, section 4), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23: the crate's 129 tests passed on this commit's code (main log `d5698d41…`). The rows' width is held by a test of xtask's, whose entry names it and its planted faults.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** Many rows were wider than 80 characters. A window of 80 columns, which Terminal and Command Prompt can have, broke them inside a word.

**Two places in `start.sh` have other words,** the ones that `start.cmd` had, by the HCI Architect's word:
- Where QEMU does not say its version, its path stood inside a sentence, and a path has no limit. Now: "This does not say which version of QEMU it is:", and the path on the next row.
- Where no QEMU is found: "nor in these folders:", and the folders on the next row.

**What stays whole.** Some phrases are looked for by a person or a test, such as "Did it end by itself". Each stands on one row in both files.

**Limits:** a path that is wider than the window is still broken by it. Nobody has tried the rows with people.
