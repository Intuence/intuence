# TASKS item 391: package.rs holds START-HERE's three rows on a report's privacy, as the package fills it

- **Files:** `src/package.rs`: `REPORT_ROWS`, `OLD_REPORT_ROW`, the check `asks_for_personal_details_out` and the test `start_here_asks_for_personal_details_out_before_a_report`, beside `start_here_as_the_package_fills_it_is_at_most_80_wide`.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20.
- **Applicable specifications:** none.
- **Architecture decision:** none; the second pull request's plan (`t-pr2-plan-lane-c.md`, `281848b6…`, section 4), accepted by the Founder session under owner item 440, and the coordinating session's word on the test's shape: a check returning a result, called on both texts.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-20: lane C2's turn c4-test at C4 `b008338b` (summary `f1b891c5…`), xtask's tests, 1,321 passed, 0 failed, 3 ignored, with `start_here_asks_for_personal_details_out_before_a_report` and `start_here_as_the_package_fills_it_is_at_most_80_wide` each passing once, by name. Clippy with `-D warnings` was clean on both crates in turn c4-compile (summary `abd2c554…`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The test fills START-HERE.txt as the package does, and holds the three rows whole and in order right after the line of the issues' address, and the old line nowhere. Its control is inside it: the same check, given the text with the old line put back in place of the three rows, must refuse it. The text's line ends are made LF before the control's replacement, so that the control cannot pass by changing nothing.
