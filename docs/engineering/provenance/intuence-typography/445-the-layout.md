# TASKS item 445: the layout, which says where each letter of a text stands

- **Files:** new: `src/layout.rs`, `src/layout/row.rs`, `src/layout/breaks.rs`,
  `src/layout/tests.rs`, `src/layout/tests/stand_in.rs`, `src/layout/tests/slow.rs`. Changed:
  `Cargo.toml`, `src/chars.rs`, `src/cost.rs`, `src/letters.rs`, `src/lib.rs`, `src/lines.rs`,
  `src/tables.rs`, `src/tests.rs`, `src/words.rs`; and both lock files, the workspace's and that of
  `tests/fuzz`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none beyond those of the two steps before it
- **Architecture decision:** ADR-0024 T4, T5, T8 and T9
- **Source dependencies:** `intuence-font`. For the tests, `made-fonts` as well
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  whole draft before its first run, and each change after that, 2026-12-24. The Founder session, also an AI
  session: read the code, all tests and the ends of the first two runs' logs, decided the plan's new
  words for the test that failed, and asked for the test that came last
- **Licensing status:** unchanged
- **Test evidence:** three runs that passed, on a Mac, 2026-12-24. The first, 16:08Z to 16:32Z: all 76
  host tests passed, 29 of them the layout's own, and so did the 5 tests of the fuzz target
  `text_engine`. Clippy passed on the host and for `x86_64-unknown-none`, with warnings as errors.
  All 119 planted faults for this crate were caught, each by the tests named for it beforehand, and
  46 of them are faults of TASKS item 441, planted again. The compiled library held each name that
  was asked for. Outside it calls three functions of `intuence-font`, and `memcpy`,
  `Formatter::write_str` and the check for UTF-8, and nothing else. Five planted calls of other kinds
  were each named. The second, 16:32Z to 16:33Z, came after a change to one comment: the same tests
  and Clippy again, and two faults, one of them new. The third, 16:56Z to 16:57Z, came with one more
  test, for a font with a measure below 0: all 77 host tests and Clippy again, and two faults, one
  of them new. Two runs before these stopped: one at a line that didn't compile, one at the test
  that the narrative tells of
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

The layout was written from ADR-0024 and from a plan of this session, which the Chief Security
Architect, the coordinating session and the Founder session read before any code was written. All of
them are AI sessions. No other system's text engine was opened, neither its source nor its documents.

**Two forms of the same rules.** `src/layout/tests/slow.rs` was written from the plan's tables, after
the code beside it and by the same session. It keeps everything in lists and asks the stand-in's
numbers directly. So it finds slips in the code. It doesn't find a rule that the session understood
wrongly, since both forms would have it. For letters and for places to break it takes the engine's
own answers, which Unicode's test files check.

**The font in the tests is a stand-in,** whose widths and distances are round numbers. One test holds
it against `intuence-font` and a made-up font file. A real font has not been laid out here yet.

**What was found by reading, before the first run.** The first draft looked for each paragraph's line
feed from that paragraph's start. A text is checked for good UTF-8 as a whole before its first
character is given, so a text of many empty paragraphs would have been checked again and again, and
twice the text would have cost four times as much. Now one pass finds all line feeds. The tests' count
of characters did not show that fault, so they count the bytes that are looked at as well.

**What the first run of the tests found.** The plan said that a font which calls its letters accents
changes nothing. That was too much, and its test failed. Such a font doesn't change which character is
an accent, what makes one letter, or where an accent stands on its letter. But it can lose its own
rules for pairs, since a rule that passes over accents then passes over all of them. So its lines can
be wider and can break elsewhere. The code stayed as it was, and the Founder session changed the plan
under owner items 440 and 615. The test compares such a font with one that has no pairs.

**One rule had no test at first.** The font's reader doesn't check the signs of the three measures
that make a line's height, and the layout counts one that is below 0 as 0. No test held that, since
no test could change the stand-in's measures. Now one test sets each of the three below 0 in turn,
and then all three. With the rule taken out it fails, and it is the only one that does.

**Two small functions are not in the compiled library:** `Layout::new` and how a `Room` prints
itself. Both depend on how many places the program gives, so the compiler makes them in the program.
Neither has an index, a sum or a loop. The look at the compiled library doesn't see them.
