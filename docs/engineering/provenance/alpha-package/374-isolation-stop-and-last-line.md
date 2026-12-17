# TASKS item 374: a start that stops for user isolation ends at once and says why, and a quiet one quotes its last line

- **Files:** `developer-tools/alpha-package/src/launcher.rs` (`Stops::isolation`, `isolation_incomplete`, `isolation_features`, `Stops::all`, three placeholders, `EXAMPLE_STOPS`, and four tests), `src/start.sh` (`lacking`, `refusing`, the isolation branch of `unfinished`, and the rows at the 2-minute ending), `src/start.cmd` (`:unprotected`, `:lacking`, `:checks`, `:quiet` and `:quiet_bare`), `tests/start_script.rs` and `tests/download_lines.rs`
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none. The words of the rows are TASKS item 338's, accepted by the Founder session; the row above the record's last line is the HCI Architect session's (`t374-last-line.md`, SHA-256 `c95f382e…`).
- **Architecture decision:** none; TASKS item 374, on lane C's plan `t374-lane-c-plan.md` (SHA-256 `46958ba8…`), accepted by the coordinating session on 2026-12-17 under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, 2026-12-17:
  - alpha-package's tests: 81 passed, 0 failed (commit `5a57b61d`), with these cases:
    - the start-file tests run SMAP false, SMEP false, both false, a test of the protection that failed, the stop line alone, and a line naming both true; each ends by itself with its rows, in each shell;
    - KVM's rows where SMAP is missing;
    - three quiet endings that quote the last line, and one after TASKS item 373's two closing lines;
    - `launcher.rs` holds `start.cmd`'s new labels to its text.
  - Clippy with `-D warnings` is clean.
  - `package-test` passed, and its new case, with SMAP taken from QEMU's processor, ended by itself in 5.5 s and said why (commit `369b8a80`).
  - `cargo xtask check` passed (`369b8a80`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

QA's report 8 found that a start without a window, whose kernel stopped because its processor had no SMAP, ended only after 2 minutes, with "try again" and no reason. The kernel's line after which it halts there, "intuence-kernel: supervisor protection from user pages is not in force", is now a stop line beside TASKS item 338's others, so such a start ends 3 seconds after it. Its rows are ones the start files already had, with no new words:
- where the line before names SMEP or SMAP as `false`, the processor's rows, naming it;
- where the processor has both and a test of the protection failed, the rows of a check the system cannot go on without, naming "user isolation" as the record does.

In `start.sh` those two sets of rows became the functions `lacking` and `refusing`, shared with the processor's and the refused check's own branches. `start.cmd` reaches its existing rows through `:lacks` and a new `:checks` label.

At the 2-minute ending, both files now quote the record's last line of the system's or its loader's own, two spaces in and cut to 76 characters with "...", under "The last line it wrote there was:". `start.sh` keeps that line to printable ASCII. `start.cmd` has no such filter: Windows' `findstr` ranges do not follow ASCII order, so the coordinating session has the question. Where the record has no such line, the four rows are as they were.
