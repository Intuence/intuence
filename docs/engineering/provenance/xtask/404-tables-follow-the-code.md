# TASKS items 402 and 404: the tables of the kernel's stops follow the code

- **Files:** `developer-tools/xtask/src/kernel_stops.tsv`, `developer-tools/xtask/src/kernel_stops_sites.tsv` and
  `developer-tools/xtask/src/kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-26, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS items 402 and 404 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the tables' changes, 2026-12-26; the changed rows and the kernel source behind them were read by the Chief Security Architect's session (one AI review). No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the whole `cargo xtask check` passed with these tables and both items on the tree of `main` at `86070713`, on 2026-12-26 by 09:13 UTC
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds against these three tables. The tables change in a commit after the code of both
items, and `cargo xtask check` passes from that commit on. Where the change touches what a row's reason says, the row has new words.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
