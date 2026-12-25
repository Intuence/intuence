# TASKS item 391: a test finds every row of the start files and holds its width

- **Files:**
  - `src/package.rs`: the test `every_row_of_the_start_files_fits_a_window_of_80_columns`, and what it reads the rows with.
  - `src/package_test.rs`: the rows that `package-test` expects, where they end now.
  - `docs/design/ALPHA_SCREENS.md`: the same rows, and the rule for their width.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. Lane C2's plan (`t424-alpha2-start-files-plan-v2.md`, `e93df1c6…`, section 4), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1358 tests passed on this commit's code, one more than before it (main log `d5698d41…`).
  - Three planted faults, one at a time, each caught by the new test with the line that was named before the run: a row of 80 characters and more in `start.sh`, one in `start.cmd`, and a phrase that must stay whole on two rows.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**The test finds the rows by itself.** It reads both start files as the package fills them, with the real name and version. In `start.cmd` a row is what an `echo` says. In `start.sh` it is each word after `say`, `stop`, `advice` and `unfinished`, read as a shell reads it. So a row that somebody adds later is held too.

**Each value counts with the longest that it can have.** A value without a limit may stand only in the rows that a list in the test names. A file in which hardly a row is found fails, so the test cannot pass by reading nothing.

**Limits:** the test reads the forms that the two files use today, and no other way of a shell to print a row. START-HERE.txt has a test of its own.
