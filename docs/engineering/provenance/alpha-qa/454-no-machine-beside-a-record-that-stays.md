# TASKS items 425 and 454: no machine starts beside a record that can't be renamed

- **Files:** `src/renamed.rs`, new: the row's words, what stands in the folder, the judgement of a refused start, and the control;
  `src/locked.rs`, new and for macOS alone: the two locks, and how they come off; `src/groups.rs`: row S19 and the group `record`;
  `src/start.rs`: another start file beside the package's own; `src/system.rs`: a program's first line; `src/options.rs`, `src/status.rs`,
  `src/leftover.rs`, `src/lib.rs`; `README.md`; `tests/fixtures/start-alpha-1.sh`, new
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged. The fixture is Alpha 1's published `start.sh`, byte for byte, this project's own file. Its SHA-256 is
  the one in Alpha 1's `MANIFEST.txt`
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on a draft of this
  change with the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 332 tests, 323 of the library and 9 of `tests/`, and Clippy had no
    complaint. One more is ignored: it is the program that the tests of a killed tool start.
  - **Planted faults:** 44, each caught as forecast, from 08:53:29Z to 08:57:08Z. 12 are in how a lock comes off, one in the reading of the
    helper's line, 8 in what can be locked, 11 in the judgement and its words, 6 in the control, and 6 in the look at the folder, the tool's
    own rename and the row's outcome. The library's 323 tests were green before and after.
  - **Those faults left five small folders,** since three tests take theirs away as their last step. None was locked. A folder that a
    failing test leaves shows what was in it.
  - **Real starts:** the group `record` with a package of `main`'s system, from 08:58:44Z to 09:01:01Z: seven starts, and S19 passed. The
    control told the old result as its own at the first try, with status 0.
  - **A package with the old mistake,** made for this test alone with Alpha 1's start file in it, from 09:03:02Z to 09:03:43Z: S19 was
    FAILED in (a), with "it told the last finished start's result, with status 0" and "That is the fault of TASKS item 454". The row on the
    start's status was FAILED beside it. The lock came off by itself, though the row had failed.
  - **Not run:** the row on Linux, and with a package whose record ends its checks with TASKS item 444's line
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What the row asks.** Before each start `start.sh` renames the last start's record. Alpha 1's didn't look whether that had worked, and
could then tell the last start's result as its own (TASKS item 454). Row S19 makes the rename fail in three ways: the record is locked, the
one before it is locked, or a folder is in the way. Each time the start file must refuse in its own words, with status 1, start no
machine, change nothing, and tell nothing of the last result. Once each is out of the way, the package must start again.

**The control is Alpha 1's own start file** beside the same record. It must go on. With a record of today's packages it can tell the old
result, and is made up to four times until it does. From TASKS item 444 on a record ends its checks with another line, which that file
doesn't know. Then it has to begin a machine, and the tool knows by the record which of the two holds.

**A start that ran is known by its own record,** and that is looked at first. Its result has rows that the last one had, too, so its
terminal alone would have blamed the fault of TASKS item 454.

**No file outside the row's folder can be locked.** One function locks. It takes a folder that this tool has just unpacked in its results,
and one of two names. A link is refused, and so is a file with a second name, since a lock on one name locks the other. The folder is held
by its device and inode before each step.

**A lock comes off in three ways,** each for what the one before can't do. The lock takes itself off when it goes out of scope. A helper, a
small `sh` in a process group of its own, unlocks once its pipe closes, after Control and C or a kill of the tool. A note in the results'
folder lets the next run do it. The lock goes on only once the helper has said that it waits. That waiting has no planted fault of its own,
only a reading.

**The first form of the tests' own clean-up left three small files locked on the development Mac,** with every test green: it called
`chflags` with two options that the system refuses together, and nobody looked at the answer. Now each name is unlocked by itself, links
too, and a test that passes but leaves its folder behind is red. The tool itself never used those two options together.

**On Linux** nothing is locked, since that needs an administrator there. The folder in the way stands for the locks, and the row says so. On
Windows the row doesn't run.

**Limits.** The start of the control and the row's own steps are shown by real starts alone, since the stand-in for QEMU is the tool's own
program and no test of the library can be it. And a Mac that loses its power while a lock is on keeps it until the next run with the same
results' folder, or until a person runs the one line that the tool names.
