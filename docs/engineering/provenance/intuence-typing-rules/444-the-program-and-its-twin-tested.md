# TASKS item 444: since when the question stands, and the tests of the program and its twin

- **Files:** new: `tests/program.rs`. Changed: `src/lib.rs` (`Page::question_since`), `src/probe.rs`
  (the same call), `src/tests.rs` (one test) and `Cargo.toml`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-26
- **Applicable specifications:** none from outside. The tests know the check value of the strip's
  check sum for the nine digits from 1 to 9, which is 0x29B1
- **Architecture decision:** ADR-0024 T12 with its additions
- **Source dependencies:** `intuence-directory` is new, for the tests alone: it has the types of the
  kernel's interface on every computer. The tests compile `program.rs`, `shape.rs` and `strip.rs`
  of `typing-program`, by their paths
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  change, the tests and the planted faults before their first run, 2026-12-26
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** the three runs of the entry `typing-program/444-the-program-and-its-twin.md`.
  In each, 28 host tests of this crate passed, one of them new. Four more need the release's font
  and were left out. Clippy passed on the host and, for the library, on `x86_64-unknown-none`, with
  warnings as errors. In the first two runs all 14 tests of `tests/program.rs` passed. Of the
  planted faults, 14 were caught there and one by the new test of the rules, each by the tests
  named for it beforehand. In the third, all 16 tests that there are now passed, and five more
  planted faults were caught there. Four of them are in `shape.rs`, and the test of the screen's
  format caught them. A run before the third, 2026-12-26, 16:18:51Z to 16:23:34Z, had stopped
  before that test ran: Clippy found a type in it too complex. The test was written more simply and
  asks the same
- **Known external firmware/data dependencies:** none. The font of these tests is made up
- **Open-source references consulted (§3):** none

## Narrative

**`Page::question_since`** says since when the question after Esc has been on the screen. The
program has no use for it. Its twin shows it to a test, because the time for an answer counts from
there.

**`tests/program.rs` runs the program and its twin from their start to their end,** with a stand-in
for the kernel. Both can be built for Intuence Operating System alone. So the test compiles the
files of them that make no call of the kernel, and gives them a machine of its own.

**One test is about a screen whose format has no name** (TASKS item 462). It makes the kernel's
answer byte by byte and reads it as the program's client does. With five numbers that have no name,
the program and its twin end with the code for a screen that they can't draw on.

**The test reads the twin's strip as a tool would:** from the picture alone, by the words in
`strip.rs`, and with a check of the check sum that works in another way than the twin's.

**One test holds two files together:** the typing program and `first-frame` map the screen by the
same two functions, each in a file of its own. The test compares the files' text.
