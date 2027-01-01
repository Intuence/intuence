# TASKS item 444: an empty line that a program can keep in a static

- **Files:** changed: `src/layout.rs` (`Line::EMPTY`) and `src/layout/tests.rs` (one test)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T5
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  change before its first run, 2026-12-26
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** the two runs of the entry `typing-program/444-the-program-and-its-twin.md`. All
  99 host tests of this crate passed in each, the new one among them, and it caught the one planted
  fault: an empty line that isn't all zeros. Clippy passed on the host and for
  `x86_64-unknown-none`, with warnings as errors
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The typing program keeps the lines of its text in its own data. What stands there has to be known
when the program is built, and `Line::default()` can't be called at that time. `Line::EMPTY` is the
same line as a constant. All of it is zero, so the program's file doesn't carry it. A test holds
both.
