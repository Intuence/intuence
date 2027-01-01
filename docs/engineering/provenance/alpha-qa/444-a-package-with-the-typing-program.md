# TASKS item 444: alpha-qa judges a package that goes on into the typing program

- **Files:** `src/program_lines.rs` (new), `src/record.rs`, `src/start.rs`, `src/start_sh.rs`, `src/status.rs`, `src/typed_start.rs`,
  `src/groups.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024, T12, for the program; the Founder session's rule on the status (TASKS item 428)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read the commit whole on 2027-01-01, by reading alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2027-01-01 on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`,
  on drafts of the commit, of which the last has its code. What ran on the commit itself stands in its pull request
  - **15:05Z to 15:07Z:** format and Clippy with `-D warnings` clean; 349 tests of the library and 9 in `tests/` passed
  - **15:30Z to 15:33Z:** 34 planted faults, one at a time. 33 were caught, each by the test named beforehand and with words that no other
    fault left. The 34th did not compile: its planted text was wrong, and not the code under test. With that text mended it ran by itself,
    15:40Z to 15:41Z, and was caught. The 349 tests passed before and after both turns
  - **15:42Z to 15:45Z, four real starts** of a development package from a draft of TASKS item 444, one without a window and
    three with QEMU's window left out: 41 rows passed, none failed, 4 were not run, and 9 are for a person. In each of the three, the
    program's page, its end after one Esc, the last page and the line on its memory came in that order
  - **Two finds of that run:** without a window the program starts for a moment too, as ADR-0024 says and the tool's author had not
    expected. And the four rows on that start's last page were not run. The tool's first words for that were wrong: they spoke of a page
    that no reading had caught. By the screens' page the last page comes only behind the program, so there is none in such a start. A
    reading every 50 ms was tried for it, missed it too, and was taken out again. Then the rows got their right reason, with one test more
  - **16:48Z to 17:10Z, in the last form:** format and Clippy clean and 350 tests of the library; then all planted faults and nine real
    starts on the seven commits together. `444-three-things-without-a-window.md` has those turns
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** Until TASKS item 444 nothing could follow the checks but a stop. From then on a start with a window goes on into a
program that a person types into, and the checks end with another line. The tool knew the old line alone. So no start of a new package had
an end for it, and the program's own lines would have counted as a stop.

**Where the words come from.** The record's lines are from the coordinating session's answers of 2026-12-31. It held all of them against
the kernel's sources on 2027-01-01. The start file's rows are from `docs/design/ALPHA_SCREENS.md`, "How the typing program ended". The
tool's author read neither the kernel nor the start files for them, so the list in the tool is a second one and not a copy. A test holds
the seven rows against `start.sh`.

**What it does:**

- **The package's own start file says which line ends the checks.** So a kernel and a start file that don't fit each other fail.
- **Behind that line each thing has its place:** that the program started or did not, how it ended, and what became of its memory. Any other
  line, order or count is a stop.
- **Four new cases of the status,** all with 1: the program did not start or a fault ended it; its memory isn't shown to be free again; the
  record lost lines at its end; and the window was gone before the program began.
- **Each ending has its own row in the terminal,** and the tool asks for that one and none of the others.
- **One Esc in each start with a window** where nothing else is typed. The last page comes only behind the program, and until the program
  draws, page 1 is back on the screen.
- **A start without a window has no last page,** since the start file ends it before. The rows on it were "not run" there at first.
  `444-three-things-without-a-window.md` has what such a start is asked in their place.
- **The line on the memory is waited for,** 180 s at most. The kernel's own waits can take about 150 s together, by its constants.
- **A record with a hole shows nothing.** The console has two notices that lines were lost. With either of them the start fails, and nothing
  after it in its group passes, since a line that isn't there may be a lost one.

**What is stricter than the start file:** a tester's start with no line on the memory is right, since a window can be closed at that moment.
In the tool's own starts the line has to come.

**What it doesn't do yet.** It doesn't read the row "Typing" on the last page, which only a program that failed brings. Such a page fails
as one with an unknown row. The rows that need a program built to fail (groups K and L of QA's list) come later.
