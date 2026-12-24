# TASKS items 385, 392 and 399: package-test's table of planted records, every start ending by its own rules, and the Windows cases of a QEMU that does not quit

- **Files:**
  - `src/package_test.rs`:
    - the table (`planted_records`, `PlantedRecord` with `quits` and `pid`, `fault_cut`, `images`, `begin_with`, `says_as_text`), every start of it bounded by `ends_within` and `ends_within_looking` at 120 s, its rows checked in their order, run's flags printed for each start, and the starts the start file made quit counted apart;
    - for 385: start 15, with ESC[2J, TAB, a section sign and DEL; `special_every`, `code_page`, `as_said` and `hex`, and the code page printed on Windows;
    - for 399, on Windows only: `ends_a_qemu_that_does_not_quit` (W1, beside a QEMU of another's whose number the start is given, which must still run after) and `takes_the_number_file_as_data` (the packaged `start.cmd`'s own lines, cut at their marks by `number_lines`, `number_step` and `shipping_lines_in`, run on sixteen planted number files by `number_taken`, with a copy one byte off that its check must catch); `qemu_the_start_file_takes`;
    - `quiet_record` with its second parameter, and `kept_record` (TASKS item 378) calling it;
    - in `nobody_who_is_asked_to_report_hears_that_nothing_is_wrong`, the pin of the guard in its `!` form and the check `calm_only_behind_the_result`, with two planted copies it must catch.
  - `src/package.rs`: `what_start_cmd_says_under_delayed_expansion_has_no_exclamation_mark`, with a planted row.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20, from lane C's plans for 385 and 392.
- **Applicable specifications:** none.
- **Architecture decision:** none; as in alpha-package's entry for these items (`392-record-text-and-qemu-end.md`).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** as in alpha-package's entry for these items: xtask's host tests in each of lane C2's turns, 1,320 passed at C2 `b68d2f82` (turn c2-test v4, summary `2bc2c098…`); package-test on the development Mac and on CI's Windows job, with control PRs 549 and 550.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The table plants a record for each kind of line the start files say from the guest: a finished start's result, verdict, failures, parts and checks not measured; each kind of stop; the quiet ending's last line, whole and cut; and too little memory. Each line holds the special characters of `sh` and `cmd.exe`, and, on Windows, ESC, TAB, a section sign and DEL as well. Each must be said literally, as computed in Rust by the start file's own cuts and filter; no program named for a letter may run, and no file may appear. Case 12, the quiet ending's whole line, runs ten times in all on Windows (12 and 12a.1 to 12a.9), as TASKS item 392's added acceptance asks.

**Corrected on 2026-12-24:** on Windows, ESC, TAB, the section sign and DEL are in each planted line, but not in the part of it that a stop's row says (TASKS item 385; `SECURITY_FINDINGS.md`, SF-47).

Every start of the table now ends within 120 s or fails, where only 12 and 12a had that bound before. So a stall like W1's fails in 120 s rather than in 600 s, and names run's flags.

The two Windows cases of TASKS item 399 run the start file's own lines, not a copy of them. The W1 case starts the packaged `start.cmd` with a QEMU that does not quit when asked, beside a QEMU of another's, and the number-file case cuts the packaged file's lines at their marks and runs them on each planted file. On the development Mac, both print that they were not run, and why.
