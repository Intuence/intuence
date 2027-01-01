# TASKS item 444: the tables of the kernel's stops follow the code

- **Files:** `developer-tools/xtask/src/kernel_stops.tsv`, `kernel_stops_sites.tsv` and `kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31 and 2027-01-01, with `cargo xtask kernel-stops` (TASKS
  item 413)
- **Applicable specifications:** none
- **Architecture decision:** none; TASKS items 350 and 413 for the tables and the tool, TASKS item 444 for the code
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the changed rows in the source, and wrote down what it found before it
  saw lane A's reasons. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** both kernels were held against these tables on 2027-01-01; the whole `cargo xtask check` on the commit that lands,
  named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`cargo xtask check` holds both kernels that it builds, the ordinary one and the package's, against these three tables. They land with the
code.

**The kernel whose record stays open has no such list.** It is the package's kernel with one flag more, for our own starts
(`boot-open-record`), and it has code that the package's kernel lacks. No package holds it, and the build refuses a package that has its
words.

What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.
