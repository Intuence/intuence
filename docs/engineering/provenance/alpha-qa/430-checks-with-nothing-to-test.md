# TASKS item 430: a check that had nothing to test is no pass

- **Files:** `src/empty.rs` (new): the tool's own list, and what it asks of a record; `src/record.rs`: the verdict's new part, the
  record's new line and the reason for D9 above 1280 by 800; `src/screens.rs`: the dash, the last page's new rows and a result of two
  rows; `src/status.rs`: the good results; `src/groups.rs`: "D4, nothing to test", D4, page 1's marks, and the last page of E1, E2 and
  the timer's starts; `src/lib.rs`; `tests/real_run.rs`; `README.md`; and new in `tests/fixtures/`: `alpha-1-screens.txt`,
  `item-430-page1.txt` and `item-430-page2.txt`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, N5: QA's tool keeps a list of its own
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-30 (macOS, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on drafts of this
  change. The last draft's code is this commit's. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 293 tests, 284 of the library and 9 of `tests/`, and Clippy had no
    complaint. Before this change 6 tests failed on the kernel's new pages.
  - **Planted faults:** 40, each caught by the test forecast for it, and one of them a second time by the tests that read the saved
    pages. 8 of these 41 runs were on the last draft, and 33 on the one before the review's change to the row for a time. In an earlier
    run one of the 8 was caught with other words than forecast, and got a new forecast.
  - **Starts of a development build's package with TASKS item 430 in it:** the group with the pages gave 39 passed, 0 FAILED, 3 not run
    and 8 for a person, before that change. The pages in `tests/fixtures/` are from there. The group `machine` ran on the last draft, with
    33 passed, 1 FAILED, 2 not run and 8 for a person. Its failure and a test that failed at times are told under "What failed"
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What changes.** Until this change a check that ran and had nothing to test was counted as passed, and nobody could see it. The kernel
now names such checks apart, on both pages, in the result and in the record. The tool reads all four, and refuses a start in which they
don't agree with one another or with its own list.

**The list is the tool's own.** It has five names, each with its reason in the tool's own words. One stays for good: the check of IBPB,
a guard that QEMU's software processor doesn't have. Four are there for a time: two until TASKS item 444, and two until TASKS item 275.
A package for testers with one of those four is refused. The list was written from the plan of the change, the package's machine and the
screens' page. Neither the kernel's list nor xtask's was opened for it, so that a wrong name on one of the three shows.

**What is refused:** a check that isn't on the list, one of the list that is missing, one that is counted as passed too, one without its
line or with another reason, a row or a dash that the screens' page doesn't have, a row that the record doesn't bear out, a check that
no row names although the page has room for it, a row for those that are there for a time that names only some of them, and names folded
into a number where all of them need no more than two rows. A record without any list is refused wherever the screens' page has a word
for such checks.

**On a machine that lacks a part** more checks have nothing to test, and that is a fault to report. The tool then asks for one of the two
reasons that the screens' page has for it, and for a verdict that says "degraded". Only the list's own reason makes a check of the list
an expected one. With any other it is treated as one that is not on the list, so a boot can't be called clean beside it.

**The saved pages of Alpha 1's day** are not changed. They are held against the screens' page of their own day, which is a copy of
`docs/design/ALPHA_SCREENS.md` at Alpha 1's commit, byte for byte. A test shows that they don't pass for pages of today.

**The saved pages of a development build** stand beside them, as the tool read them, with no row changed by hand. They are held against
the repository's screens' page. Their last page names only IBPB's check of the five, because the row for the four that are there for a
time gives way on it. So no saved page shows that row, and only made-up pages test it.

**What failed, and isn't mended here.** Both were there before this change, and it touches neither:

- **One row of the group `machine`,** "S, a start that fits no case": the start without a QEMU, which starts no machine and so writes no
  record. The tool read the record that an older start had left in the same folder, and judged this start by it. The tool has done so
  since TASKS item 428. All 22 starts of that run in which a machine ran had a record of their own. The mend is TASKS item 474.
- **One older test,** `a_planted_start_sh_under_script_is_found_and_signalled_alone`: it failed in two of the runs of all tests after
  planted faults, and in the same way in a run of `main` without this change. TASKS item 473 looks for the cause.

**What it can't tell.** Under KVM the processor is the computer's own, which may have IBPB. The tool doesn't read the kernel's line on the
processor's guards for this, so there it takes the record's word on whether that one check had anything to test.
