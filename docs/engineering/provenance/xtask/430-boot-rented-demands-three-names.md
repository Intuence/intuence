# TASKS item 430: `boot-rented` demands the three checks that have to fail, first half

- **Files:** `developer-tools/xtask/src/main.rs`, the coordinating session's change
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-27
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, E4
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** lane B, an AI session, read it, 2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two host tests: one holds the demand against a real verdict line from before this change, with the three names put in
  by hand; the other runs this machine's whole check over a record with the three new failure lines. And `cargo xtask boot-rented`, with the
  planted fault that the narrative names
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

On the last machine of `boot-rented` the kernel can read no firmware table. Three checks have to fail there now: `NUMA affinities`,
`NUMA distances` and `I/O APIC routing`. The command demands each of the three names in the verdict's list of failed checks, and fails
without it. Before this change it had only the names that may be there.

The three lines that these checks print there end with "numa failed", "slit failed" and "I/O APIC failed". On that machine they no longer
count as a failed boot.

**The planted fault,** on 2026-12-27, in turn `faults-1`, on the development Mac, in QEMU's software processor, with the change on `main`'s
commit 50ed3f86: the three checks ask as they did before. The three machines before the last one passed. On the last one the command failed
with "the verdict does not name ["I/O APIC routing", "NUMA affinities", "NUMA distances"] as failed, though the kernel can read no ACPI
table on this machine". With nothing planted, all four passed after it.
