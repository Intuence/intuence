# TASKS item 444: the package's notices name the font and the Unicode data of the program that a person types into

- **Files:** `src/notices.rs`: the opening, two entries, and `check`, new; `src/contents.rs`: `PROGRAM`, `Error` and
  `Parts::lock`, new, and `write`, which asks before it makes the ZIP file; `tests/start_script.rs` and
  `tests/download_lines.rs`: the new field of the made-up parts
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31. The opening and the two headings are the HCI
  Architect's (an AI session)
- **Applicable specifications:** the SIL Open Font License 1.1 and the Unicode License v3, for what goes with a copy
- **Architecture decision:** ADR-0024 T2 (h) and T4; TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's (an AI session), on 2026-12-31. No person has reviewed it
- **Licensing status:** the crate stays MIT OR Apache-2.0. It now takes in three files that others have made, from where they
  lie in the repository: the font Noto Sans and its licence, under the SIL Open Font License 1.1, and Unicode's licence. No
  lawyer has looked at the list
- **Test evidence:** (macOS, 2026-12-31) the package's tests on the joined draft, 96, 4 and 85, all green, five new ones among them.
  Fourteen planted faults, each alone, all caught as forecast. A package was made with the finished program: `contents::write` found the
  font in it whole and in one piece, and the package has both entries
- **Known external firmware/data dependencies:** `assets/fonts/noto-sans/` (TASKS item 442), and the licence's file in
  `developer-tools/text-tables/data/ucd-18.0.0/` (TASKS item 441). Neither is copied
- **Open-source references consulted (§3):** none

## Narrative

The package's program holds the font Noto Sans whole, and tables that our own tool makes from Unicode's files. Both licences ask
that their notice goes with every copy. So `THIRD-PARTY.txt` has an entry for each, between those of Rust's library and EDK2's,
and its opening names the program.

**There is no copy of either text that could grow old.** The library takes in the licence's file that lies beside the data.

**The entry for Rust's own tables does not cover ours.** The two texts of Unicode's licence differ in the years that they name. A
test holds each entry to its own file.

**A package that owes one of the two and lacks it is not made.** `contents::write` asks before it writes the ZIP file, in the
bytes that go in:

- **The font:** the program's file has to hold it, whole and in one piece.
- **The tables:** `Cargo.lock` is followed from the program to the text engine, over every package between. A program that links
  the engine and uses no table of it owes the notice here as well, which does no harm.
- **If the look is blind:** a program that links the reader of fonts and in which no font is found is refused as well.

**The program is found by its name in the package,** which a test holds to the path that the loader reads.

**What this does not show.** The tests' programs are made up. The finished program was looked at by one build, and each later build asks
again by itself.
