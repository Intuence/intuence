# TASKS item 474: a record that an older start left counts as none

- **Files:** `src/start.rs`: how a start's record is read at its end, the words for a missed picture, the note on a start's end, and tests;
  `src/groups.rs`: the readers of a start's record, four rows, and tests; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-30 (macOS, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, on a draft of this change with
  the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 303 tests, 294 of the library and 9 of `tests/`, and Clippy had no
    complaint. Two older tests changed: one asks for the same as before, and one for more.
  - **Planted faults:** 22, in 23 runs, each caught as forecast. Three are in how a record's date is judged and told, one in the rule on a
    start without a machine, one in the copy that is kept, and eight in the four rows: each row once too easy and once never passing. The
    nine others are in the words for a missed picture and in the note on a start's end.
  - **The closing run without a fault was red in one test,** `a_planted_start_sh_under_script_is_found_and_signalled_alone`, right after the
    23 runs, between 22:52:20Z and 22:53:00Z: "start.sh did not end with 0". The same tests had passed before the 23 runs. TASKS item 473
    looks into that test, and its cause is open. This change doesn't touch the test or the file that it is in.
  - **The closing part ran once more,** alone and in a new copy, from 23:05:49Z to 23:06:31Z. All 294 tests of the library and the 5 that
    read the saved pages passed. A green one says nothing about TASKS item 473's cause.
  - **No start of a package** has been judged by this code yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** At a start's end the tool read `intuence-log.txt` whatever its date was. A start that is refused before any machine runs
leaves the older start's record there, and was then judged by it. A right start was FAILED so in the group `machine` on 2026-12-30. The
other direction was open too: a terminal that gives the older record's result, with status 0, would have passed.

**One function reads the record now, by its date.** A record counts where it is dated at or after the moment at which the start began. That
moment is itself the date of a file in the same folder, so both dates are rounded alike. Whoever needs the record's bytes takes those that
were read then, and nobody reads the file again: the copy that is kept, E8's look at the raw bytes, and the search of the typing tests. For
an older record the results have a line with both times.

**The rule on a start without a machine stays.** The date alone isn't enough: a second start that is refused while the first one writes to
the record finds one that is newer than its own beginning.

**Four rows ask for more.** A record without a line would satisfy each of them: E9, "E2, no check failed for it", "D4, nothing to test"
with a screens' page of Alpha 1's day, and D9 on a screen without pages. The fourth would have been loosened by the date alone, from FAILED
to "not run". No row asks for less.

**A picture that could not be taken** is told of once it is known what followed: a later one could be taken, or none could until the start
ended. The words name no cause. No row changes by it.

**A note for each start says how long its end took** (TASKS items 473 and 474): from the start file's last line until `run/process` was
gone, and until the tool saw the end. It is a look without a limit, and no row reads it. The tool takes the times from the files' dates at
once, since a copy of the results has other dates.

**A limit.** If the computer's clock steps back while a start runs, its own record is dated before the start and counts as none. Every row
that asks its record for something then fails, and the line gives both times.
