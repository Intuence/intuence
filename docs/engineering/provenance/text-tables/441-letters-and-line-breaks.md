# TASKS item 441: the tool that writes the text engine's tables

- **Files:** new: `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/sources.rs`, `src/ucd.rs`,
  `src/table.rs`, `src/heading.rs`, `src/letters.rs`, `src/lines.rs`, `tests/tree.rs`, and
  Unicode's files in `data/ucd-18.0.0/`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-23 and 2026-12-24
- **Applicable specifications:** UAX #29 revision 49 and UAX #14 revision 57 (Unicode 18.0.0),
  both read on 2026-12-23
- **Architecture decision:** ADR-0024 T4, and T9 for the two bits that drawing asks for
- **Source dependencies:** `intuence-crypto`, for the SHA-256 of each source
- **Toolchain requirements:** unchanged; the host only
- **Code review:** the coordinating session's, one AI review, by reading: draft 4 whole, held
  against Unicode's own files, and every difference up to draft 10. The Chief Security Architect,
  also an AI session, read the plan and not the code, and set five points before the first commit.
  It did not check the two annexes or Unicode's files. No person has reviewed it
- **Licensing status:** the crate is MIT OR Apache-2.0. Unicode's files keep Unicode License v3
- **Test evidence:** one run on a Mac, 2026-12-24, 01:23Z to 01:28Z, on the crate's files as they
  land. All 18 tests of its own passed, and both tests on the tables in the tree. So did Clippy,
  with warnings as errors. Seven planted faults stand in the tool or in a table, and all were
  caught. For three of them the tool wrote its tables again first. Two of those are a range that is
  one too short, in the tool and in the tables alike: only the engine's second reading of Unicode's
  files sees them. Of three earlier runs, the first two stopped at Clippy, at a constant that was
  open wider than needed and at a tab in a comment
- **Known external firmware/data dependencies:** six of Unicode 18.0.0's data files, two of its test
  files, and its licence, all listed in `docs/engineering/DATA_AND_FONT_INVENTORY.md`
- **Open-source references consulted (§3):** none

## Narrative

The tool reads Unicode's property files, and writes one table for letters and one for line breaks.
It takes a file only if its size and SHA-256 are the listed ones. It refuses a line, a value or a
default that it does not know, and names the place.

The table for line breaks holds each character's class after rule LB1, and five sets that the rules
name by another property. One bit in each table is for drawing alone: in the letters' table the
accents, whose general category is `Mn` or `Me`, and in the other the spaces, `Zs`. Both come from
`UnicodeData.txt`.

**One place where Unicode's data disagrees with itself.** `LineBreak.txt` of version 18.0.0 says two
things about 85 code points between U+1F80C and U+1F8FF that are kept free for emoji. By the words
at its head, U+1F000 to U+1FAFF default to the class `ID`. By its one `@missing` line everything
that it doesn't list has the class `XX`, which rule LB1 turns into `AL`, and it lists none of the 85.
The tool goes by the `@missing` line, and Unicode's test file does the same with U+1F8FF. The 85 have
a set of their own in the table, because that file breaks no line between U+1F8FF and a skin tone.

The table for letters takes 32,768 bytes and the one for line breaks 41,472, each with its index. A
block holds 256 code points. Counted on these two tables, blocks of 128 would take 29,824 and 36,224
bytes, and leave less room for new blocks in a later version of the standard.

**Unicode's files stay as they came.** Three of them have blanks at the end of a line, six in all,
so `git diff --check` names them. A checkout on Windows that changes the ends of lines changes the
files' bytes. The tool then refuses them, as it should.
