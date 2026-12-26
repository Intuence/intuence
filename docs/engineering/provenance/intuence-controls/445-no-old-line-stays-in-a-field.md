# TASKS item 445: no record of an old line stays in a field's memory

- **Files:** changed: `src/field.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024, its threats, and T9
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  draft before its first run, 2026-12-24
- **Licensing status:** unchanged
- **Test evidence:** a run on a Mac, 2026-12-24, 16:08Z to 16:32Z. All 38 host tests passed, and so
  did the 5 examples in the documentation, and Clippy on the host and for `x86_64-unknown-none`, with
  warnings as errors. Three planted faults were caught: an old record that stays when the text gets
  shorter, one that stays when the box changes, and memory that isn't wiped when a field is made
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

A field keeps a record of each of its lines, in memory that the program gives. When words were
removed, or the box got longer, the text had fewer lines, and the records of the others stayed as they
were. A field never reads a record behind its last line, so nothing wrong was shown. But the record of
the text engine says where a line ends and how wide it is, and that can tell which words were in it.
The field now wipes what it no longer uses, and all of the memory when it is made.
