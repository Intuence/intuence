# TASKS item 441: letters as a reader sees them, and where a line may break

- **Files:** new: `Cargo.toml`, `src/lib.rs`, `src/chars.rs`, `src/letters.rs`,
  `src/letters/slow.rs`, `src/letters/tests.rs`, `src/lines.rs`, `src/lines/rules.rs`,
  `src/lines/slow.rs`, `src/lines/tests.rs`, `src/second_reading.rs`, `src/sequences.rs`,
  `src/tables.rs`, `src/tests.rs`, `src/unicode_tests.rs`; and written by `text-tables`,
  `src/tables/letters.rs` and `src/tables/lines.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-23 and 2026-12-24
- **Applicable specifications:** UAX #29 revision 49, section 3.1.1, and UAX #14 revision 57,
  section 6 (Unicode 18.0.0), both read on 2026-12-23; the Unicode Standard, chapter 3, through
  what `core` states of its own UTF-8 reader
- **Architecture decision:** ADR-0024 T4, T5 and T9
- **Source dependencies:** `core` alone
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: draft 4 whole, held
  against Unicode's own files, every difference up to draft 10, and the later change to what the
  types print. The Chief Security Architect, also an AI session, read the plan and set five points
  before the first commit. Later it read some of the crate's files for the step that comes next, and
  said in which two types the change to what they print has to sit. It has not seen that change
  itself, and it did not check the two annexes or Unicode's files. No person has reviewed it
- **Licensing status:** (MIT OR Apache-2.0) AND Unicode-3.0, for the data in the written tables
- **Test evidence:** two runs that passed, on a Mac. The first, 2026-12-24, 01:23Z to 01:28Z, was on
  draft 10. All 34 host tests that there were passed. Among them: Unicode's two test files whole,
  853 lines on letters and 19,346 on line breaks; one example for each rule; the second form of the
  rules, over every text of up to four characters for letters and three for line breaks, with one
  character of each kind that the tables tell apart (21 and 64), and over 50,000 longer texts for
  each; and the second reading of the source files for every code point. Clippy passed on the host
  and for `x86_64-unknown-none`, with warnings as errors. The run also read the compiled library: it
  calls two functions outside of itself, `from_utf8` and `memcpy`, and neither can stop a program.
  That look doesn't see a short function that the compiler hands on to whoever calls the library
  (TASKS item 448). Two calls planted there were named. All 114 planted faults, the tool's seven
  among them, were caught, each by the tests named for it beforehand. In an earlier run, one of
  them, on rule LB5, was not caught by the test that its script named, but by three others. That
  test asks the public call, which leaves out a wrong place inside a letter. The script was mended,
  and the engine was not changed. The second run, 2026-12-24, 03:56:08Z to 03:56:27Z, was on the
  crate's files as they land, after the change to what the types print. All 36 host tests passed,
  with the first run's 34 among them, and so did Clippy, twice as before. The look at the compiled
  library found one call more, `Formatter::write_str`, which hands on the name that a type prints.
  It was on the list of allowed calls in the first run already. The look named what was planted for
  it, in three controls. Four new planted faults were caught, each by the test named for it
  beforehand. The first run's 114 were not repeated: the change touches no rule and no table
- **Known external firmware/data dependencies:** Unicode 18.0.0's data, through the written tables
- **Open-source references consulted (§3):** none

## Narrative

The rules were written from the two annexes, which were read once each, in memory, on 2026-12-23.
No other text engine's source was opened.

Two rules changed in Unicode 18.0, and the code has them as the annexes now give them:

- **GB9c, in UAX #29 revision 49, section 3.1.1:** a consonant after a sign that joins consonants
  belongs to the same letter, whatever stands before that sign. The rule no longer asks for a
  consonant there.
- **LB12a, in UAX #14 revision 57, section 6:** a line may break before a no-break space (class GL)
  only after a space or a hyphen (classes SP, HY and HH). The class BA is no longer an exception.

Both algorithms read a text once, with a state of fixed size. The rules on line breaks look three
units ahead, where a unit is a character with its marks.

The tests hold both sets of rules a second time (`slow.rs`), one rule after the other and with
nothing carried from one place to the next. The same session wrote both forms from the same
reading. So they show a mistake in the state that the engine carries, and not a wrong reading of
the annexes. Unicode's own files are what stands against that.

The tables have a second reading too (`second_reading.rs`). It reads Unicode's six source files by
code that shares nothing with the tool, and compares all 1,114,112 values. The same session wrote
both readings. So it finds a slip in either, such as a range that is one too short, and not a file
that both understand wrongly. The Chief Security Architect session asked for it.

**No type can print what somebody typed,** as the threats of ADR-0024 ask. In the draft that had
been accepted, `Letters` and `LinePlaces` still could: Rust wrote their text for debugging, and
that text held the bytes. The authoring session found it after the draft was accepted, and mended
it before the landing. The two innermost types, `Characters` and `Placed`, now print their name
alone, and so do these two. The other private types have no such text at all, so a type that holds
one of them can't be given one by Rust. One test asks each of the four at every step through a
text. Another reads the crate's source files, and fails when there is a public type that nobody has
judged.

Every call reads a text through one function (`characters`), where the signs for hidden characters
of ADR-0024 T3 (d) come in later. Until then the calls stand in a module called `raw`, and no
control uses them. The long texts come from Marsaglia's xorshift generator, written from general
knowledge, with a fixed start.

One thing differs from UAX #14, and the crate's documentation says so, as the annex asks: a line
never ends inside a letter, so places that the rules give there are left out. In the annex's test
file that is 1,381 places.
