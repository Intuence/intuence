# TASKS item 445: Unicode's two test files, held by size and SHA-256

- **Files:** changed: `src/lib.rs`, `src/sources.rs`, `tests/tree.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0024 T4; that these two files are held as the tables' sources are, the
  Founder session decided under owner items 440 and 615
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  draft before its first run, 2026-12-24
- **Licensing status:** unchanged
- **Test evidence:** a run on a Mac, 2026-12-24, 16:08Z to 16:32Z. All 23 host tests passed, and so
  did Clippy, with warnings as errors. The tool found its three written tables as it would write
  them. One character was changed in each of the two files, one after the other, and the new test
  caught both
- **Known external firmware/data dependencies:** `auxiliary/GraphemeBreakTest.txt` and
  `auxiliary/LineBreakTest.txt` of Unicode 18.0.0, which were in the tree before. Nothing was fetched
- **Open-source references consulted (§3):** none

## Narrative

The tool reads neither file. The tests of `intuence-typography` do, and they pass on a shorter file
too. So a file that lost some of its lines would make them say less, and nobody would see it. Now a
test of this crate reads both and compares their size and SHA-256 with a list, `TEST_FILES`.
