# TASKS item 420: the tables of the kernel's stops follow the code

- **Files:** `developer-tools/xtask/src/kernel_stops.tsv` and `developer-tools/xtask/src/kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS item 420 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the tables' changes, 2026-12-26. The changed rows and the
  kernel source behind them were read by the Chief Security Architect's session (one AI review). No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the whole `cargo xtask check` on the commit that lands, named in its pull request, holds both kernels against these
  tables
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds against the tables. They change in a commit after the code of the item, and
`cargo xtask check` passes from that commit on. The table of the indirect calls stays as it was.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
