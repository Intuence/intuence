# TASKS item 444: the build tool types into the package's program, and reads what the kernel does behind its checks

- **Files:** new are `src/typed_start.rs`, `src/typed_start/page.rs`, `src/typed_start/tests.rs`, `src/open_record.rs`,
  `src/package_test/typing_records.rs` and `src/package_test/typing_records/tests.rs`. Changed are `src/alpha.rs`,
  `src/package_test.rs`, `src/first_program.rs`, `src/empty_checks.rs`, `src/settings.rs`, `src/toolchain.rs`, `src/bench.rs`,
  `src/reproducible.rs`, `src/package.rs`, `src/listed_names.rs`, `src/settle.rs`, the step in the run loop and two commands'
  lines in `src/main.rs`, and `Cargo.toml`. In `src/product_name/table.rs` one entry is gone, the hand fix for the kernel's halt line
  cut at 40 bytes: `src/package_test.rs` has no such line any more, since a package's record ends with the checks' last line and is
  compared whole. `src/product_name/tests.rs`: that line is gone from one made-up text too
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none for the build tool. QEMU's manual, for `sendkey`, `screendump` and `-monitor`
- **Architecture decision:** ADR-0021 Amendment 2, ADR-0022 and ADR-0024 T12
- **Source dependencies:** five first-party libraries more, for the pages that a typed start waits for: `intuence-typing-rules`,
  `intuence-controls`, `intuence-keys`, `intuence-typography` and `intuence-font`. The release's font is read from the
  repository. No third-party crate
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. Another AI agent of the coordinating session's own, which had not seen the
  code before, read the build tool's part on 2026-12-31 and named twelve points. All twelve were mended the same evening. One of
  them was that the typed start could never have passed on Windows, since QEMU would have got the picture's path wrong
- **Licensing status:** unchanged
- **Test evidence:** on a Mac, 2027-01-01 (macOS 27.3.1, Apple M1 Max, QEMU 11.2.0 with its software processor), on one build of
  this change: xtask's 1,697 host tests, `boot-alpha`, `boot-open-record` and `package-test` passed. 81 faults were planted in
  these files, one at a time, and the host tests caught each. 79 were caught as forecast. One was caught in the forecast's test,
  one line further on. And one was caught by the three tests that were named and by a fourth. What the typed starts showed of the
  kernel, with 64 starts in which something was changed, is in [the kernel's
  entry](../framekernel/444-the-package-starts-the-typing-program.md). What ran on GitHub, on Linux, macOS and Windows, stands in the
  pull request
- **Known external firmware/data dependencies:** the font, as `docs/engineering/DATA_AND_FONT_INVENTORY.md` has it
- **Open-source references consulted (§3):** none

## Narrative

**What was missing.** The package's kernel starts a program behind its checks, and a person types into it. The build tool knew
the kernel's record up to the checks' last line, and could press keys at a line of the record. Between "started" and the
program's end there is no line, on purpose: nothing that a person types may come into the record. So no line can say when a key
is due.

**A typed start goes by pictures.** The build tool draws the program's three pages itself: the empty field, the field with one
word, and the question behind Esc. It waits until QEMU's screen is that page, pixel for pixel, and only then presses the next
key. A fixed time would be wrong on a slow computer. The program's page has no timer and no blinking mark, so a picture stays.
The steps are one function, and they know nothing of who gave them the machine. `boot-alpha` gives them its own QEMU, and
`package-test` the one that the package's start file started.

**What this shows, and what it doesn't.** It shows the loans of the screen and the keyboard, the way of the keys, and that the
program's memory is free again. The pages come from the program's own library, so a wrong letter there isn't found: that is what
the library's tests are for.

**There are three kinds of start.** In the first the word is typed and two Escs end the program: behind the checks' last line
stand three lines, that it was started, that it ended by itself, and that its memory is free again. In the second the secure
attention key takes the screen back from it. Then there are two lines, and nothing is said of its end or its memory, since it may
go on without its screen. In the third the machine has no keyboard's controller. So the check that the program rests on had
nothing to test, the kernel keeps the program from starting, and nothing stands there. The last page has to be right in all three.

**Which pointing device QEMU uses is asked in each typed start,** at the first page and at the question. With any device but one
that says where on the screen it is, a click in QEMU's window takes the pointer of the person who sits there. QEMU's manual
doesn't promise which one it uses. The keyboard's controller brings a mouse, and with some firmware QEMU takes that by itself.
With Ubuntu's it doesn't, so a machine with the fault would pass there. For that the test tells QEMU by hand to use the mouse,
the same look has to refuse it by its name, and the tablet gets its place back.

**Two kernels.** The package's kernel closes its record at the checks' last line. A line that breaks that rule isn't in the
record, and no test of that kernel could see it. So the build tool builds it once more with one flag more, and its record stays
open. Each line behind the checks' last line must be of a form on a list, with numbers at fixed places alone. The list was
written from the kernel's source, before the first boot. That kernel has a text of its own: the package refuses it, and so
does the gate that reads the ordinary images.

**The list was wrong at first, in two places.** The first start with the open record was refused for a line that the list
lacked: the screen's own, which says that the console has the screen again. It stands in the kernel's source, says nothing of what
was typed, and comes a fixed number of times. The Chief Security Architect's session allowed it for a start whose program ended
by itself: once, with a decimal number at the process, and every other byte as the kernel's source has it. The list also asked
for the line on how deep giving a program up went, which in a good start comes before the last line. Each kind of start has a list
of its own now, and none allows another one's lines.

**The whole record is searched for the typed word too,** as letters and as the numbers of its letters. Two host tests are the control of
that search by itself. `what_was_typed_is_found_in_every_form` puts the word into a record that is right otherwise, in twenty forms, and
each is refused. `a_kernel_s_own_lines_are_left_out_behind_the_last_line_alone` has the word in a line that the rule on whole lines lets
through, and the search still refuses it.

**A limit:** the kernel has lines that it writes only on a slow computer, on a wait that took long and on a processor that
answered late. No list has them, so a start with one of them is red here, whatever else it did. None has come so far.

**The package has a keyboard now.** Its machine was made without one, so the program that needs it never started. The first
start of the joined draft showed that, and no plan had it. The machine's list of checks with nothing to test has one name now,
and a package that loses its keyboard is refused by name.

**The package around the program's twin.** The twin is the same program with its record open, and is for tests alone. It can be
packed too, and that package says in four places whom it is for. A package for testers is refused if it holds the twin's text.

**Windows.** `start.cmd` tells what became of the program, as `start.sh` does. A real `cmd.exe` is on Windows alone, so there
each of 61 made-up records gets a start of its own, and what the start says is judged whole: a row too many fails as well as one
that is missing. The test's own copy of `start.cmd` gives QEMU a named pipe in the place of its window, and the typed start goes
through that ([the pipe's entry](444-qemu-s-control-line-on-windows.md)).

**It ran three times on GitHub's Windows on 2027-01-01,** on a branch that is never merged, before this landed. The first two runs were
red, and both times the fault was in the test: `cmd.exe` writes the empty row before its last question with one space in it, and two places
here had wanted none. One function knows that row now. The third run passed whole: the typed start, 61 of 61 records, and every older case
(run 53149171582).

**One text besides.** The gate that holds each build's flag to a list of files prints what it has held. Its line named every flag
but the silent processor's, which it has held since TASKS item 421. It names that one now too, and the open record's.
