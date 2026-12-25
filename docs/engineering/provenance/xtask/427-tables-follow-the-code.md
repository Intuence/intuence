# TASKS items 313 and 427: the tables of the kernel's stops follow the code

- **Files:** `developer-tools/xtask/src/kernel_stops.tsv`, `developer-tools/xtask/src/kernel_stops_sites.tsv` and
  `developer-tools/xtask/src/kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS items 313 and 427 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** lane B and the coordinating session, both AI sessions, each read a part of the tables' changes, 2026-12-25. No person
  has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask check` passed on 2026-12-25, on a trial commit with the same code and tables
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds against these three tables. The tables change in a commit after the code of both
items, and `cargo xtask check` passes from that commit on. Where the change adds or takes away a caller that a row's reason names, the
row has new words.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
