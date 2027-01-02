# TASKS item 487: two tables of the kernel's stops follow the code, and each boot has to show the new case

- **Files:** `developer-tools/xtask/src/kernel_stops_sites.tsv` and `developer-tools/xtask/src/kernel_stops_digests.tsv`; and xtask's
  main file, in the list of the lines that "IPC and handles" has to write
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-02, with `cargo xtask kernel-stops` (TASKS item 413), for the
  tables; the coordinating session (Claude Opus 5.6), 2027-01-02, for the line
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS item 487 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) compared the tables with those before, on 2027-01-02. The Chief Security
  Architect (an AI session) read the line's words on that day, and asked for its planted fault. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** both kernels were held against the tables on 2027-01-02. On that day the kernel boot of `cargo xtask boot-test`
  passed on one Mac, on QEMU's software processor, with four processors and with one, and each record has the line once. With the
  planted fault the kernel's own verdict stayed the same, and the boot failed by the missing line alone. The whole `cargo xtask
  check` on the commit that lands is named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds, the ordinary one and the package's, against three tables. TASKS item 487
changes the kernel's code, so two of the tables change with it, in the same commit.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.

**The line.** Every boot that runs the kernel's checks has to show the new case's line, in its place among the others, with the
machine's own number of processors. So a check that quietly no longer runs is seen, though the kernel itself has nothing to say of
it. Its planted fault is such a kernel: the case's one call is taken out, and nothing else.

**One thing went wrong on the way.** The first list had the line too early, and the boot was refused though the kernel was right. The
list is held against the order of the record.
