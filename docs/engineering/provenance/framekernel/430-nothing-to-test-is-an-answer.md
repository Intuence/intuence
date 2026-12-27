# TASKS item 430, first half: a boot check says itself that it had nothing to test

- **Files:** `framekernel/src/bootproof.rs`: the answer, its two reasons, the table of the checks that can be empty, and the tally;
  `framekernel/src/kernel.rs`: `kernel_main`, `prove_ibpb`, `prove_numa`, `prove_slit`; `framekernel/src/keyboard_rules.rs`: what the tally
  records of the keyboard's check; and the checks that hand the answer back: `affinity_proof.rs`, `aml_proof.rs`, `balance_proof.rs`,
  `classes_proof.rs`, `frame_proof.rs`, `i8042.rs`, `ipc_proof/display.rs`, `ipc_proof/sealed_image.rs`, `irq.rs`, `keyboard_proof.rs`,
  `migration_proof.rs`, `pcie.rs`, `storage.rs` and `virtionet.rs`; with the tests in `aml_proof/tests.rs` and `keyboard_rules/tests.rs`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-27
- **Applicable specifications:** ACPI 6.6, for the FADT's word on the i8042 controller
- **Architecture decision:** ADR-0013's Amendment 6, E1 and E4
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, eight of them new. The narrative says what they hold
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What changes.** A check that ran and had nothing to test hands that back as a value, with one of two reasons: something it needs is
missing, or something it needs did not work. Until now it said so on its own line alone, and handed back "passed".

**It still counts as passed.** The tally keeps the reason, and no boot prints it yet. Where every firmware table can be read, no count, no
page and no line of the verdict is another one. Amendment 6's second half takes these checks out of the count.

**Three checks fail now where they passed before.** `NUMA affinities`, `NUMA distances` and `I/O APIC routing` tell a table that isn't
there from one that can't be read. A table counts as missing only if the kernel could read every entry of the list of tables and none names
it. Where the SRAT, the SLIT or the MADT is there and can't be read, or an entry of the list can't be read, its check fails. The table
might have been behind that entry. The kernel reports such a failure and goes on.

**"Missing" is said only where the kernel has read that the thing is not there.** Wherever it can't know, the reason is that something did
not work. The boot loader, for example, hands over no program both for a missing file and for one that it refused.

**One table names the 21 checks that can be empty,** with the words for each reason that a check can give. An answer from a check that is
not in the table, or with a reason that the table doesn't have for it, is recorded as a failure. No machine can cause that, only a mistake
in the kernel's own code, and it shows at the first boot.

**Two new lines** say that the i8042 controller is tried although the firmware's table does not say whether there is one, or could not be
read.

**A reason can come from another check.** The keyboard's check needs the controller, the IOMMU's checks through the disk need the NVMe
controller, and the remapped pin needs the I/O APIC's. The boot flow hands them what the first check came to. No check looks at another
one's line.

**What the host tests hold:** the table's 21 rows, each once and in the checks' order; for every check and both reasons, what the tally
records; the reasons of the five checks that need two processors, of those that need an IOMMU, and of the keyboard's check, for each
combination.

**Built and tested without a machine** on 2026-12-27, in turn `compile-2`, on the development Mac, over the last code commit of TASKS
item 420. rustfmt, the names gate and Clippy, on the host and on the kernel's own target, had nothing to say. The host tests passed: 932 of
this crate, with 2 marked as not run by default, and 531 of `intuence-frame`, with 1. The release kernel's file grew by 280 bytes and the
alpha's by 4,376, with the alignment of their pages and their symbols.

How each planted fault was caught is written with the records' commit of this pull request.
