# TASKS item 482: the judges of text_lines and keys_layout

- **Files:** `src/lines.rs` and `src/keys.rs`, new; `src/lib.rs` (the two modules, and their lines
  in the head); `src/text.rs` (the lock of the engine's counters is a function of its own, and the
  other two modules can use it and three more); `examples/seeds_text.rs` (writes the seeds of all
  three targets); `Cargo.toml`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-31 and 2027-01-01
- **Applicable specifications:** none; the judges hold the engine, the layouts and the controls to
  ADR-0024 and to what they say of themselves
- **Architecture decision:** ADR-0024 X4; for the promises T3 (d), T7, T9, T10 and T11
- **Source dependencies:** `intuence-controls` and `intuence-keys` are added
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the whole change, each
  difference before the run that tested it. The Chief Security Architect's, also an AI session: both
  judges whole, twice, by reading, and none of it run. It said yes, with one line of L3 to mend, and
  the coordinating session read that mend. Lane D, an AI session, read the second form of the
  keyboard's rules. The R&D Lead, an AI session, read the made-up font. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on a Mac, 2027-01-01, on the files as this commit has them: the formatter,
  Clippy with warnings as errors, and the 22 tests of the three modules passed. 40 faults were
  planted in the engine, the layouts and the controls, one at a time, and the tests of the two new
  modules caught every one. 38 were caught by the rule that was named for them beforehand. For one
  the forecast had named a neighbour of the right rule. And one planted fault read characters, so
  the rule on reading caught it; made anew, it was caught by the rule that it was made for.
  All tests of the harness passed on that Mac on the last commit of this pull request, before it was
  pushed. `cargo xtask check`, which builds the harness and doesn't run its tests, passed there on
  the commit before that one. The last commit changes one test and this entry (see the end)
- **Known external firmware/data dependencies:** the release's font in `assets/fonts/noto-sans/`,
  which is in the tree
- **Open-source references consulted (§3):** none

## Narrative

ADR-0024 X4 asks for fuzzing of any bytes as a text, laid out and drawn, and of any keys into any
layout. TASKS item 441 brought the part for letters and for the places where a line may end. This is
the rest. The heads of the two files name what each judge holds: L1 to L12 for a text, and K1 to K7
and F1 to F5 for keys.

**`lines.rs`** lays any bytes out in lines and draws up to eight of them, first by the engine's own
calls and then in a window's field. It takes the release's font, or a made-up one with letters that
cost so much that T9's limits are reached. No letter of the release's font comes near them.

**`keys.rs`** puts any keys into the US layout, or into a made-up one that holds all that a layout
can hold, beside a second form of the rules. Then the same keys go into a window with a text field,
as a program hands them on. In the end the picture and the field's memory have to be those
of a new window that got the words at once.

**No run has found a fault in the engine, the layouts or the controls.** Holding the judges against
the library by reading showed one gap in the layouts, which `intuence-keys`'s entry of the same item
describes.

**Two rules of the first drafts asked for more than ADR-0024 does,** and were mended. A space that
is wider than its line is a sign as well. And an accent that stands alone has a sign in front of it,
so such a letter shows one thing more than it has characters.

**The Chief Security Architect then named rules that nobody asked for,** and they are in the judges
now. Among them: a letter with a hidden character shows a sign, past the line's steps too; a letter
of more than 64 characters is one sign; no letter runs over the end of its line with any of its
pieces; no row of a field is empty while lines are out of view; and the window is told of each key
once, with the mark for lost keys.

**What isn't asked,** each with what holds it in its place:

- Whether the drawing memory is empty after a line, what the memory for laying out still holds, how
  full a line is, and the 32 steps of placing for each byte: the engine's own tests. The head of
  `lines.rs` names them.
- Where the cursor is drawn: `the_cursor_stands_at_the_end_of_the_words`, in the controls.
- A wrong letter in the US table: the tests of `intuence-keys`. Both forms read the same table.
- That no letter of the US layout becomes a box is asked only of a line that holds nothing else. A
  line from outside with many accents may run out of steps, and then an ASCII letter in it is a box.
- Nobody asks yet whether the picture stays as it was once the screen is gone (T10), nor for the
  rows of a line whose place is any three numbers.
- Where ADR-0024 is silent, both forms of the keyboard's rules follow one reading, since one session
  wrote both.

**A wrong answer of the keyboard can get a neighbour's name.** Right after something has cleared a
character that waited, words from Esc or Backspace are called K4 and not K2. If a lock is pressed in
between, a character that still waits is called K5 and not K4. Nothing passes by either.

**The judges' messages hold the promise's name, numbers and counts,** and nothing of a text, of a
key or of a picture. No type that holds any of it can be printed. That is true of them alone: the
fuzzer itself prints a failing input, as for every target.

**The five tests of `text.rs` are unchanged.** Its lock alone is a function now, since the engine
counts for the whole process and three modules ask it.

**One test didn't take that lock, and GitHub's first run found it (2027-01-01).** Each fuzz job there
runs all tests of the harness before its target. In 2 of the 31 jobs the test
`a_page_is_filled_and_one_byte_more_is_refused` was red: laying out 4,096 characters had read 24,717
of them in one job and 24,707 in the other, and 24,576 are allowed. The fault was in
`each_broken_promise_is_named`. It asks the engine for the letters of six short texts, 141
characters together, and it held no lock. In those jobs both tests ran at the same moment, and 141 or
131 of its characters were counted with the page's. It takes the lock now. No limit was raised, and
the engine, the judges and the targets are the same. Reading showed no other test that asks the
engine without the lock.

- **The runs on the development Mac hadn't shown it.** The two tests had never met there.
- **The control:** in two copies that test asked for its texts for five seconds without a pause.
  Without the lock the page's test was red in each of three runs, by the same rule. With the lock
  both were green in each of three.
- All 178 tests of the harness then passed 20 times in a row there, with four threads.
