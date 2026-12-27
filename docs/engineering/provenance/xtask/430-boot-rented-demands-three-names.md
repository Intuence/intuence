# TASKS item 430, first half: `boot-rented` demands the three checks that have to fail

- **Files:** `developer-tools/xtask/src/main.rs`, the coordinating session's change
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-27
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, E4
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** none yet beyond its own author. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two host tests: one holds the demand against a real verdict line from before this change, with the three names put in
  by hand; the other runs this machine's whole check over a record with the three new failure lines. What the boots showed is written with
  the records' commit of this pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

On the last machine of `boot-rented` the kernel can read no firmware table. Three checks have to fail there now: `NUMA affinities`,
`NUMA distances` and `I/O APIC routing`. The command demands each of the three names in the verdict's list of failed checks, and fails
without it. Before this change it had only the names that may be there.

The three lines that these checks print there end with "numa failed", "slit failed" and "I/O APIC failed". On that machine they no longer
count as a failed boot.

How the planted fault was caught is written with the records' commit of this pull request.
