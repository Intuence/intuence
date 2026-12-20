# TASKS item 391: START-HERE asks a tester to take their user name and anything else about them out of a report

- **Files:** `src/START-HERE.txt`: in "If something goes wrong", under the address of the project's issues on GitHub, three rows in place of one.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20.
- **Applicable specifications:** none. The words are the HCI Architect session's (`t391-report-privacy-words.md`, `bab8fb1f…`), asked by the Founder session and accepted under TASKS item 391.
- **Architecture decision:** none; the second pull request's plan (`t-pr2-plan-lane-c.md`, `281848b6…`, section 4), accepted by the Founder session under owner item 440. The rest of TASKS item 391, the start files' rows at 79 columns, is a pull request of its own after this one.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-20: lane C2's turn c4-test at C4 `b008338b` (summary `f1b891c5…`). xtask's `start_here_asks_for_personal_details_out_before_a_report` and `start_here_as_the_package_fills_it_is_at_most_80_wide` each ran and passed, by name (xtask's entry for this item); alpha-package's tests, 109 passed, 0 failed; package-test and the product-name gate passed. No usability test has been run with the words.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

START-HERE's "If something goes wrong" ended, under the issues' address, with "A report there is public. Please look through the file before you add it." That line gives way to the HCI Architect's three rows, word for word, at 75, 75 and 78 columns: "A report there is public. Before you add the file, or anything you copied from the terminal, please look in it for your user name and anything else about you, and take them out. Your user name can be part of a folder's name."

A person who reports often pastes what the terminal showed as well as the record, and QEMU's words or a refusal can name a folder under their home (TASKS items 389 and 390), so the rows say where a user name hides and what to do with it. The old line stood nowhere else: not in the guide, `ALPHA_SCREENS.md` or lane D's tool, as the HCI Architect checked and lane C2's search of xtask's source confirmed.
