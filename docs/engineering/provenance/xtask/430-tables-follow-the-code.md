# TASKS item 430, first half: the tables of the kernel's stops follow the code

- **Files:** `developer-tools/xtask/src/kernel_stops.tsv`, `developer-tools/xtask/src/kernel_stops_sites.tsv` and
  `developer-tools/xtask/src/kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-27, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS item 430 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the tables' changes, 2026-12-27. The Chief Security Architect, an AI session,
  read lane B's account of the changed rows and held it against the change to the kernel's source, without the file of the sealed images'
  check. It opened neither the tables nor the listings. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the whole `cargo xtask check` on the commit that lands, named in its pull request, holds both kernels against these
  tables
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds against the tables. They change in a commit after the code of the item, and
`cargo xtask check` passes from that commit on.

The tool made the proposal twice. The second one, with the rules for the indirect calls in it, changed nothing more.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
