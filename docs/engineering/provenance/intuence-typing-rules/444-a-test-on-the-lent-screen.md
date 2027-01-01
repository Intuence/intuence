# TASKS item 444: one test of the typing rules on the layer of a lent screen

- **Files:** new: `src/tests/lent.rs`. Changed: `Cargo.toml` (the layer, for tests only) and
  `src/tests.rs` (one line)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T12 with its additions
- **Source dependencies:** `intuence-lent-screen`, for the tests only
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading, with the layer's drafts.
  No person has reviewed it
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** the two runs of the entry
  `intuence-lent-screen/444-the-layer-of-a-lent-screen.md`: all 22 host tests passed in each, this
  one among them
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The rules say that a second Esc counts from 300 ms after the question was drawn. That holds only if
a key's time and the clock have one unit, and the kernel gives them in two: microseconds and
nanoseconds. The layer turns one into the other. This test runs the rules on the real layer: an Esc
one microsecond too early doesn't end the program, and one at 300 ms does.
