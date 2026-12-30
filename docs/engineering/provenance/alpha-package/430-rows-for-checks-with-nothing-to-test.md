# TASKS item 430: the start files say which checks had nothing to test

- **Files:** `developer-tools/alpha-package/src/start.sh`, `start.cmd`, `launcher.rs`; `START-HERE.txt`: one sentence; `contents.rs`: its
  tests' texts; `tests/start_script.rs` and `tests/download_lines.rs`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-30. The words are the HCI Architect's (an AI session)
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, E3
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests; and `cargo xtask package-test`, which runs `start.sh` alone
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Both start files read a row for each such check from the end of the record and say "Nothing to test: " with its name and its reason. They
judge as before: only "all checks passed", and a result that ends with "as expected here.", count as good. What is expected is the kernel's
to say.

`start.cmd` keeps each row in a variable that is named by its line in the record, and reads it with delayed expansion off. So nothing that a
record holds can become a command there.

**`START-HERE.txt` says what a dash is:** "A dash is a check that had nothing to test, which is no fault." Since this change
the first page shows one for each such check, and the text named only the dot and the X.

**The host tests** passed on 2026-12-30, on the last draft that changes code: 166 of this crate. This crate's code in that draft is the same
as in this commit. `package-test` passed on it on the same day, and on an earlier draft. None of this crate's files changed between the two.
The sentence in `START-HERE.txt` came after them. The runs with it are named in the pull request.

**One planted fault,** on the earlier draft: `start.sh` names only the first of these checks. Two host tests failed, and the second says that the whole
list of five is missing.

`start.sh` runs in the host tests and in `cargo xtask package-test`. `start.cmd` is read by the host tests, and no start of it with this
change was run on Windows before the pull request. What CI's Windows job runs of it is named there.
