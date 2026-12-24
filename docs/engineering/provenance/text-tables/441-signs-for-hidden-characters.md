# TASKS item 441: the list of hidden characters, the second step

- **Files:** new: `src/hidden.rs`. Changed: `src/letters.rs` and `src/lib.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** Unicode 18.0.0's general categories, the property
  Default_Ignorable_Code_Point and the value Prepend, as the data files state them
- **Architecture decision:** ADR-0024 T3 (d) with its notes of 2026-12-24, and T9 for what an accent
  is
- **Source dependencies:** as before
- **Toolchain requirements:** unchanged; the host only
- **Code review:** the coordinating session's, one AI review, by reading: the first draft whole. It
  found one fault in a test's made-up data, which was mended before the first run. The Chief
  Security Architect's, also an AI session: `src/hidden.rs` whole and the two changes, by reading.
  With a program of its own it worked out the list and the accents from the same files, and both
  came out the same. The Founder session's, also an AI session: the whole change, by reading, but
  for the data lines of `tables/letters.rs`. With a small program of its own it worked the list out
  from the commit's copies of Unicode's files, and got the same 22 ranges and 4,276 code points. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two runs on a Mac, 2026-12-24, both on the files as they land, to the byte. The
  first, 04:08:18Z to 04:35:56Z, had every test, and 21 planted faults in the tool. All 20 host
  tests of the crate passed, and the 2 that hold the tables in the tree to what the tool writes. The
  three tables had been worked out ahead by another program, and the tool wrote the same bytes. For
  14 of the faults the tool wrote its tables again first, so that tool and tables were wrong alike;
  the engine's second reading of Unicode's files then had to find it. 20 of the 21 were caught as
  planned. The script had planted the last one wrongly: its test caught it, but its range stands in
  two of Unicode's files, so that it changed a second table as well. The second run, 04:43:13Z to
  04:44:14Z, planted it with a range that stands in one, and it was caught as planned
- **Known external firmware/data dependencies:** none new: the six data files of the first step
- **Open-source references consulted (§3):** none

## Narrative

The tool writes a third table: 22 ranges with 4,276 code points that nobody sees. It takes the
control characters, the ends of lines and paragraphs, every space but the ordinary one, the format
characters, what has the property Default_Ignorable_Code_Point, and the block Tags.

**13 format characters are visible, and get no sign.** They stand in the tool by number. It stops
unless two of Unicode's files name the same 13, each in its own way. So a later version of Unicode
can't add one without anybody deciding it.

An accent now has to be visible as well. That takes 263 characters off the accents, which is why the
letters' table changes. Both come from the one list.
