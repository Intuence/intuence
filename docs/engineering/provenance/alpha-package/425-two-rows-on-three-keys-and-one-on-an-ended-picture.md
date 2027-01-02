# TASKS item 425: two rows on Ctrl, Alt and Delete, one on a picture that somebody ended, and three in the page for testers

- **Files:** `src/start.sh` and `src/start.cmd`: the three rows; `src/START-HERE.txt`: three others; `src/launcher.rs`: two more of the texts
  that fill them in, and the tests of the rows; `src/contents.rs` and `tests/download_lines.rs`: the two texts in their tests;
  `tests/start_script.rs`: the rows in the older tests, and one new test
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2027-01-01 and 2027-01-02. The words of the rows are the HCI
  Architect's (an AI session)
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's, 2027-01-01 and 2027-01-02 (owner items 440, 615 and 622)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, for the start files, 2027-01-01, 22:16Z to 22:48Z: the formatter and Clippy named nothing, and all
  190 tests of the package passed. Eight planted faults were each caught by exactly the tests named beforehand (Narrative). `cargo xtask
  package-test` passed on 2027-01-02 with QEMU 11.2.0, and each of the start files' new rows is in the two that it packaged. For the page for
  testers, which that package had without its three rows, 2027-01-02, 03:09Z to 03:14Z: the formatter and Clippy named nothing, all 191 tests
  of the package passed, and none of `alpha-qa`'s 391 and xtask's 1,708 was red. One planted fault was caught by the new test alone
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

**Ctrl, Alt and Delete.** Before the system has the keyboard, these keys can restart the simulated computer, and its window closes. The
start file doesn't tell that from a window that somebody closed, and the rows for that looked like a fault to whoever had pressed the keys. Two
rows stand behind "If you closed it to leave, nothing is wrong." now: that the keys can do this, and to start it again. The first says "can",
since the start file doesn't know.

**The second of them is advice.** So a start file that was changed to give other memory doesn't say it. There, one thing takes the place of
all advice: how much memory it gave, and to start again from the unchanged file (TASKS item 424). Both files have the question whether they were
changed between the two rows.

**The picture.** Somebody can end the test picture from the keyboard, which is no fault. The last page says so, but it comes behind the
typing program since TASKS item 444, where a person may have closed the window. So the terminal says it too, under the two results that say
that nothing is wrong, under no other, and only in a start with a window. It goes by the record's line `the picture: taken back`, whole, and
only before the checks' last line. So nothing that a program in the machine writes can bring the row.

**The page for testers, START-HERE.txt, has three rows more.** On 2027-01-02 a person looked for the window, and pressed the other Delete key.
The page said of keys that do nothing that the program has stopped answering, and asked for a report. So two rows stand before that now: that
such a Delete key is no fault, and which key takes a letter away. The third says how to bring the window on a Mac, right where the page speaks of
a window that isn't seen. A test in `launcher.rs` holds the place of all three. Its planted fault put the two behind "Then please report it.",
where they come too late.

**The tests and their planted faults.** `start_script.rs` runs `start.sh` in every shell of the host with eleven records, each with a window
and without one. No host here has `cmd.exe`, so `launcher.rs` reads `start.cmd`'s text, with seven controls for the picture's row.

| Planted fault | Caught by |
|---|---|
| `start.sh`: the picture's row without a window too | the new test of `start_script.rs` |
| a line that goes on brings it | the same |
| a line behind the checks' last one brings it | the same |
| it stands under a result that asks for a report | the same |
| it stands before a busy computer's rows | the same, and the late timer's |
| a changed file gives the advice too | both tests on a changed file, and the one that holds the rows |
| without a record the second row is missing | the test on a window without a record, and the one that holds the rows |
| `start.cmd`: a changed file gives the advice too | the two tests of its rows |

**The older tests** ask for the new rows where they asked for the ones around them. None asks for less.

**One thing went wrong on the way.** The first try didn't compile: two more test files fill in the same texts, and nobody had looked for
them.

**Limits, by name.**

- **`start.cmd` was not run.** Its own three rows are held by their text alone, until somebody starts it on Windows, presses the keys and ends the
  picture.
- **No real start here has shown one of the start files' three rows.** `package-test` starts the package without a window, or with one in which nobody
  presses a key before the typing program. What the keys do in a real QEMU isn't shown by it.
- **Nobody has tried the new words on a person,** neither the start files' nor the page's. The owner has read and accepted the two rows on Ctrl,
  Alt and Delete, the one on the picture and the page's three (owner item 668, 2027-01-02). To read them isn't to try them.
