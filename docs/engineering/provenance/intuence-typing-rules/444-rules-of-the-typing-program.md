# TASKS item 444: the rules of the first typing program

- **Files:** new: `Cargo.toml`, `src/lib.rs`, `src/probe.rs`, `src/tests.rs` and `src/tests/model.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6, 2026-12-23
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T12 with its two additions of 2026-12-23
- **Source dependencies:** `intuence-controls` and `intuence-keys`. The tests also use `intuence-rendering`. They read two
  files of other crates' tests from where those lie: the made-up text engines (`ui/controls/src/tests/engines.rs`), and the
  search for public types (`ui/typography/src/tests/public_types.rs`)
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the rules, the model and
  the tests before their first run, and held the rules and the model against each point of T12, 2026-12-23. It read the join with
  `main` and the test of the public types before their run, 2026-12-24
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** two turns on a Mac. The first, 2026-12-23, 23:36Z to 23:47Z, was on the rules before the join with
  `main`. All 21 host tests passed. All 48 planted faults were caught, each by the tests named for it beforehand. The test
  that runs the model caught 34 of them. Clippy passed on the host and for `x86_64-unknown-none`, with warnings as errors.
  The same turn read the compiled library. It holds the five entry points of a page. Outside of itself and of the project's
  crates for controls and keys it calls `memcpy`, `memset`, `memcmp` and `Formatter::write_str`, and nothing else. A call
  that can panic, planted in the rules, was named, and so was an entry point that the probe left out. After that turn, a
  comment and a test case's name were reworded. The second turn, 2026-12-24, 15:50Z to 16:02Z, was on the code as it lands.
  It had one test more, which names every public type, and one planted fault for it, a type that nobody judged. All 22 host
  tests and Clippy, twice as before, passed, and all 49 planted faults were caught. The model's test caught 34 of them
  again. The look at the compiled library found the same calls as the first one, and named both of its planted faults.
  On 2027-01-01, 06:46Z to 06:50Z, six faults of ADR-0024's X12 were planted anew, and all six were caught (the table below)
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

This crate holds what the program says and what it does with each key. It is not the program: nothing here asks the kernel
for keys or for the screen, and no image links it yet. *(Since 2026-12-31 the program does:
[its entry](../typing-program/444-the-program-and-its-twin.md).)*

The words on the page are the record's own. No other system's screen, wording or program was read or copied.

**Written twice, and compared.** `src/tests/model.rs` says what the program must do in the simplest way that the record's
tables allow: it looks back over everything that has happened, each time anew. It was written before the rules in
`src/lib.rs` and without looking at them, and one test runs both beside each other 10,000 times. The same session wrote
both. So a sentence of the record that this session misread would be wrong in both, and the test would not show it.

**The times are first figures.** 300 ms before an Esc can answer the question, and two seconds for the line on lost keys:
nobody has tried either with people.

**What these tests can't show.** The text engine is made up, and the picture is in memory. So they say nothing about real
letters, about QEMU, or about how long a key takes.

**X12's faults that no start in CI plants for Alpha 2 (2027-01-01).** ADR-0024 asks for a held Esc, X12 (a) and X12 (b) in
QEMU, in CI. Those starts come with TASKS item 485. Until then host tests hold these points, those of this crate and of
`intuence-controls`, and QA runs them in QEMU on the package itself before it goes out (TASKS item 425). Each fault was
planted on the code as it lands, and each test stopped at the assertion, and with the words, that were named for it
beforehand. Without a fault all 107 tests and five examples of the two crates passed.

| X12's point | The planted fault | Caught by |
|---|---|---|
| A held Esc | A repeat counts as a press | `esc_with_words_asks_first`, in its case "held"; `esc_ends_an_empty_page_at_once` |
| (a) | The view stays at the first line | `the_line_with_the_cursor_is_in_view_and_no_row_is_wasted`; `drawing_what_changed_gives_the_whole_picture`; `the_row_above_says_that_there_is_more` |
| (a) | The label "There is more above" is left out | `the_row_above_says_that_there_is_more`; `every_word_is_whole_and_the_field_has_three_lines` |
| (a) | Half a line is shown | `a_picture_that_is_too_small_is_refused`; `the_line_with_the_cursor_is_in_view_and_no_row_is_wasted` |
| (b) | A row runs past the right edge | `every_word_is_whole_and_the_field_has_three_lines`; `the_page_fits_on_each_screen` |
| (b) | A row runs past the lower edge | The same two |

Both tests of (b) stopped at 640 by 400 pixels, the second of them with the release's font. **What that can't show:** whether
a repeat of a real keyboard, or of QEMU's, reaches the program as one, and what stands on the screen of a machine. The
pictures of these tests are in memory.

**The same three points in QEMU, one start each (2027-01-01, 07:33Z to 07:37Z).** The coordinating session, an AI session, built
the package from the code as it lands and started it with its own start file, unchanged, under QEMU 11.2.0 on a Mac. The keys
went in over QEMU's control line. Each page was compared pixel for pixel with the one that this library draws for the same
keys.

- **A held Esc:** with a word on the page, Esc went down and was repeated 60 times within 2.5 s. The kernel read 62 bytes from
  the keyboard's controller. The question came and stood, in each of six looks and after the release. The next Esc ended the
  program.
- **(a):** 26 lines were typed, where 23 have room, and taken back to three. All 51 pages were the library's. In the pictures the
  line with the cursor is in view. Once a line stands above, the label says so, and it's gone when all lines fit again.
- **(b):** all four pages at 640 by 400 pixels were the library's. In the pictures every word is whole, and the field shows six
  lines.

Each time the program ended by itself, and the kernel said that all its memory is free again.

**What these starts don't show.** QEMU's firmware has no screen of 640 by 400 pixels for the package's graphics device. So that
start had a loader that was changed for it alone: it told the kernel of the upper left part of a larger screen. A first try had
changed the wrong place, the program drew for the whole screen, and the comparison stopped. No person pressed a key, and no
fault was planted in these three starts.

The random numbers of the tests come from Marsaglia's xorshift generator, written from general knowledge, with fixed
starts.

**One file of `cargo xtask` was seen.** After the code was finished and tested, the authoring session searched
`developer-tools/xtask/src/probe_names.rs`, which it had not been given to read. The file lists the names that a library's
probe must bring. Nothing here comes from it.
