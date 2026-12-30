# TASKS item 461: the tables of the kernel's stops follow the code

- **Files:** `developer-tools/xtask/src/kernel_stops.tsv` and `kernel_stops_digests.tsv`; `kernel_stops_sites.tsv` beside them came out of the tool as it was
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-30, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS item 461 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the changed rows and the loop in the source; the Chief Security Architect's session (an AI session) reads them before the merge. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** both kernels were held against these tables on 2026-12-30; the whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds against these three tables. They land with the code. What changed is in the proof of preemptive multitasking, `sched::prove`: the line on a window that is thrown away goes through the processors that the window was measured on, and the compiler puts that loop into the proof's own body.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
