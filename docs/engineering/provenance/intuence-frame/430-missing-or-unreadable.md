# TASKS item 430: a table that is missing, and one that can't be read, first half

- **Files:** `framekernel/frame/src/acpi.rs`: `if_listed`, new, with a host test; `framekernel/frame/src/iommu.rs`: `acpi_table_if_listed`,
  which calls it
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-27
- **Applicable specifications:** ACPI 6.6, for the XSDT and the tables' checksums
- **Architecture decision:** ADR-0013's Amendment 6, E4
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, one of them new
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The search for a firmware table has three answers: the table, "not listed", and why it could not be used. `acpi_table_if_listed` told them
apart already, for the IOMMU and for PCIe. That step is a function of its own now, so that a host test can reach it. What it does is
unchanged.

The kernel's checks of the NUMA tables and of the I/O APIC use it now as well. A table counts as missing only if every entry of the XSDT
could be read and none names it.

The new test holds that for the SRAT, the SLIT and the MADT, over tables in memory: a whole table, none, one with a wrong checksum, and an
entry that points to memory that the kernel may not read, alone and beside each of the others.

**Two planted faults,** on 2026-12-27, in turn `faults-1`, on the development Mac, with the change on `main`'s commit 50ed3f86. In the
first, an entry that can't be read counted as "not listed". In the second, a wrong checksum did. Each was planted alone. Each time the new
test, `a_table_is_absent_only_if_every_entry_was_read_and_none_names_it`, failed, and no other test of the crate did.
