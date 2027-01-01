# TASKS item 316: a table of the kernel's stops follows the code (finding E-11)

- **Files:** `developer-tools/xtask/src/kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-01, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS item 316 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) compared the tables with those before, on 2027-01-01. No person has
  reviewed it
- **Licensing status:** unchanged
- **Test evidence:** both kernels were held against the tables on 2027-01-01; the whole `cargo xtask check` on the commit that
  lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds, the ordinary one and the package's, against three tables. Finding E-11
changes the kernel's code in `prove_topology`, so the table of digests changes with it, in the same commit.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
