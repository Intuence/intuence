# TASKS item 444: the start files tell what became of the program that a person types into

- **Files:** `src/start.sh` and `src/start.cmd`: the rows on that program, the rows on lines that the record lacks, the row on
  Ctrl+C, and the rows on when to press a key; `src/launcher.rs`: `Program`, new, `Texts::program` and `Texts::lost`, and two tests that hold the rows of both files;
  `src/START-HERE.txt`: the program, and the row for `--headless`; `src/contents.rs`; `tests/start_script.rs`: four tests, new; and
  `tests/download_lines.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), and lane C2 (Claude Opus 5.6) for `start.cmd` and its two tests,
  2026-12-31. The words are the HCI Architect's (an AI session)
- **Applicable specifications:** none
- **Architecture decision:** ADR-0021 Amendment 2, P5, with the notes of 2026-12-31; TASKS items 444 and 475
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's (an AI session), on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** (macOS, 2026-12-31) the package's tests on the joined draft, 96, 4 and 85, all green. Twenty-eight planted faults
  in `start.sh`, each alone, all caught as forecast: twenty-two on the rows about the program, three on what a start with a window says
  while it runs, and three on lines of the record that only look like the program's
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Behind the record's last line about the checks stand the lines about the program that a person types into. In a start with a window,
the start files read them after their result, and say a row of their own for each end that isn't good, with what to do under it.
None of these rows has anything from the record in it.

**The status is 1 where the start asks for something:** the program did not start, an error ended it, it had not started yet, or its
memory was not shown to be free or not counted in time. For a program that was still running when the window closed, the status
stays the result's.

**Under a result that asks for something itself,** its own request stands, and nobody is told that nothing is wrong. After Ctrl+C no
row of `start.sh` tells of a running program, since the person knows. That the program had not started yet is said, and nothing is
asked.

**On Windows, two rows name both ways to leave a running program.** Windows asks a question of its own after Ctrl+C. Whoever answers
it with N comes back to `start.cmd`, which can't tell that from a window that was closed.

**Where the console says that lines of the record were lost,** the start says so. Before the last line the result is right all the
same. Behind it, one of the missing lines could be the one on an error, so the start asks for a report.

**Without a window** the start file ends the machine at the last line. Behind it only a stop of the system counts, and none of these
rows comes there. The kernel can't tell that nobody sees its screen, so it does begin the program.

**No row rests on the order of the kernel's lines,** though the kernel promises one.

**Each start with a window says two things before the window opens:** to press no key until the typing program comes, and that Esc, once,
leads on if a blue list of boot devices comes. An early Esc opens that list ([the machine's entry](444-the-machine-keeps-its-keyboard.md)),
and while it stands, nothing else is said. The row on how to make the window larger waits for the typing program too, since its keys would
come early otherwise. The row on how to free the pointer holds at any time. The HCI Architect wrote these rows. One test holds the words in
both start files, and the tests that run `start.sh` ask for them in what it says. No test had held `start.cmd`'s rows on the size and on the
pointer before. *(2027-01-02: the row on that list has other words, [for either page that can come](425-one-row-for-either-page-of-the-firmware.md).)*

**`START-HERE.txt` tells of pictures too.** A picture of the window shows what somebody typed, so the rows on what to take out of a report
name it. They are the Chief Security Architect's words (an AI session).

**Older tests:** seven groups of made-up records have the program's three good lines now, as the new kernel writes them. They ask for
what they asked before.

**What this does not show.** The records are made up. That the kernel writes these lines, and when, is shown by starts, in [the kernel's
entry](../framekernel/444-the-package-starts-the-typing-program.md). No start file has run with a program that ends wrongly: those programs
were throwaway ones that never left the tests' folder, and the small program that would do so on purpose is still owed.
