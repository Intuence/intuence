# TASKS item 425: alpha-qa knows Alpha 2's first row

- **Files:** `src/screens.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31 and 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** none. The rule is TASKS item 403's: a package's pages must have the one first row of its own version
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, by reading. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** four turns on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1): two on the first part alone, and two on the code as
  it is here
  - **2027-01-01, 00:05Z to 00:06Z:** format and Clippy with `-D warnings` clean; 335 tests of the library and 9 in `tests/` passed
  - **2027-01-01, 01:31Z to 01:32Z:** two planted faults, one at a time, each caught by
    `the_first_row_is_the_one_of_the_packages_version` at the row that was named beforehand: Alpha 2 with Alpha 1's row, and Alpha 3 with a
    row that nobody gave it. The 335 tests passed before and after them
  - **2027-01-01, 02:01Z to 02:02Z, the second part:** format and Clippy clean; 336 tests of the library and 9 in `tests/` passed
  - **2027-01-01, 03:04Z to 03:06Z, the second part:** six planted faults, one at a time, each caught by
    `the_tables_first_rows_are_known_by_their_own_words` with words that no other fault left. Five in the tool: the first row of the table
    counts, the last one counts, the page's row isn't held, a second row is no fault, and a page without Alpha 2's row gives one. One in the
    page: a letter of its row for Alpha 2. The 336 tests passed before and after them, and with the page's two rows in the other order
  - **Not shown:** a page of Alpha 2 itself, since no package of that version exists yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** The tool wants the first row that belongs to a package's version, letter for letter, and knew Alpha 1's alone. Every
page of Alpha 2 would have failed, as TASKS item 403 meant it: until somebody gives that build its row.

**What it does.** For `0.1.0-alpha.2` the row is the screens' page's own for Alpha 1 with a 2 in place of the 1, at 76 signs like that
one. It is taken from the page and not written a second time, so a changed page changes both.

**What stays refused:** Alpha 1's row on Alpha 2 and the other way round, every row for Alpha 3 or any later alpha, for a release, and
for a package that names no version.

**A second part, 2027-01-01: how the page's table is read.** The HCI Architect put Alpha 2's row into the table of the screens' page, in
front of the one of a build that is no alpha. The tool took the first row there with the system's name for that one. So two of its tests
went red as soon as both changes stood in one draft. Each had passed alone.

- **Each row is known by its own words,** wherever it stands. The one of a build that is no alpha must be there once.
- **Alpha 2's row in the table must be the tool's,** letter for letter. Before, nobody would have noticed a change of the page alone.
- **Any other row with a page's margin is refused,** and the refusal names it. So one changed letter in either row is told.
- **A page without Alpha 2's row is still read,** since the pages of the time before have none. For Alpha 2 no first row is right then.
