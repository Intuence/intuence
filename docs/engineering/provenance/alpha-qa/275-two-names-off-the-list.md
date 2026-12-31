# TASKS items 275 and 248: two names leave the list of checks that may have nothing to test

- **Files:** `src/empty.rs`: the tool's own list, and its tests; `src/groups.rs` and `src/screens.rs`: tests alone; `tests/real_run.rs`:
  words alone; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, N5: QA's tool keeps a list of its own
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-30 (macOS, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, on a draft of this change with
  the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 295 tests, 286 of the library and 9 of `tests/`, and Clippy had no
    complaint.
  - **Planted faults:** 5, in 7 runs, each caught as forecast. Each of the two names that left stays on the list, and two tests catch that.
    Each of the three names that stay is taken out, and one test catches that by the name.
  - **No start of a package** has been judged by this list here
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What changes.** TASKS item 275 gives the package its first program's file. The checks "sealed image" and "program from its file" had
nothing to test for want of such a file, so they were on the tool's list for a time. They aren't any more. A start in which one of them
has nothing to test is a fault since then, in every package, and for whatever reason the record gives. Three names stay: IBPB's check for
good, and "i8042" and "keyboard" until TASKS item 444.

**The list is still the tool's own.** The three names and the numbers in the tests come from the screens' page and from what the package
holds. Neither the kernel's list nor xtask's was opened for it.

**No rule changes.** Every reader of a record or a page goes by the list, so the list is the one change outside the tests. The tests that
went through all names of the list go through three. For the two that left there is a new test of the record and a new one of the two
pages, and the test of the last page's row refuses them there.

**A row in two parts.** The row of the last page for those that are there for a time had four names and took two rows. With two names it
takes one. The tool can still read such a row in two parts, and the tests keep that with a row made up for it.

**The saved pages of TASKS item 430's day are not changed.** They count five checks with nothing to test, as that day's kernel had them.
The rows that they show are still those of the screens' page, so they are held against it as before. `tests/real_run.rs` says that their
numbers are of that day.

**TASKS item 248** landed in the same commit. It changes nothing of its own in this crate, so this entry answers for both items.
