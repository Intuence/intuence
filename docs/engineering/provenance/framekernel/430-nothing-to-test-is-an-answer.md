# TASKS item 430: a boot check says itself that it had nothing to test, first half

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
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-27. For the tables of the kernel's stops: the Chief
  Security Architect, an AI session, read lane B's account of the changed rows and held it against the change to the kernel's source,
  without the file of the sealed images' check. It opened neither the tables nor the listings. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, eight of them new, and `cargo xtask boot-rented`. The narrative says what each shows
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

**Built and tested without a machine** on 2026-12-27, in turn `compile-2`, on the development Mac, over the last code commit of
TASKS item 420. rustfmt, the names gate and Clippy, on the host and on the kernel's own target, had nothing to say. The host tests passed:
932 of this crate, with 2 marked as not run by default, and 531 of `intuence-frame`, with 1. The release kernel's file grew by 280 bytes
and the alpha's by 4,376, with the alignment of their pages and their symbols.

**In boots,** on 2026-12-27, in turn `faults-1`, on the development Mac, in QEMU's software processor, with the change on `main`'s commit
50ed3f86. A commit that is not part of the change prints the list of the empty checks behind the verdict, each with its reason. It ran in
22 starts. Seventeen of them left a verdict and a list in their record, and each list was the one that was written down before the run.
The other five leave neither there: three stop on purpose, one has no UART, and one has a UART that stops taking bytes. `IBPB at each
change of process` stands in every list, as "missing", since that processor does not offer it. Besides it:

- **`boot-test`'s kernel boot and the two of its boots with typed keys that do not stop on purpose, the first three machines of
  `boot-rented`, and seven starts of `boot-console`:** no other check.
- **`boot-test`'s kernel boot with one processor:** the five checks that need two processors, as "missing".
- **`boot-legacy-free`:** `i8042` and `keyboard`, as "missing"; `I/O APIC routing` and `remapped I/O APIC`, as "did not work".
- **`boot-console` without a display:** `display`, `first frame` and `keyboard`, as "did not work".
- **The last machine of `boot-rented`,** where the kernel can read no firmware table: `sealed image`, the five checks that need two
  processors, and `keyboard`, as "did not work".

**On that last machine the three checks fail,** and the verdict names them: 67 of its 80 proofs passed, where 70 did before this change. The
commit of the change itself was started on the four machines of `boot-rented` as well, and all four passed.

**Planted faults,** in the same turn. Eight were planted, each alone, and each was caught by what was named for it before. Two are in
`intuence-frame`'s entry. The six in this crate:

- **An empty check outside the table is taken:** the host test `a_proof_with_nothing_to_test_counts_as_passed_and_keeps_its_reason` failed.
- **A reason that the table does not have is taken:** the same test failed.
- **An empty check counts as failed:** that test failed, and `a_proof_not_run_not_measured_or_not_checked_has_no_reason_for_being_empty`.
- **The five checks that need two processors always say "missing":** the host test `only_a_machine_with_one_processor_lacks_the_second`
  failed. In a boot the last machine of `boot-rented` printed the five as "missing", and not as "did not work".
- **The controller's check hands back "passed" where there is no controller:** no host test reaches that place. In a boot of
  `boot-legacy-free` the list did not have `i8042`, and it had `keyboard` as "did not work", and not as "missing".
- **The three checks of the firmware's tables ask as they did before:** no host test reaches these places. `boot-rented` failed on its last
  machine, by the message that `xtask`'s entry gives, and the three machines before it passed.

The boots of the fourth and the fifth of these fail no command of `cargo xtask` in this half, since no boot prints the reasons yet. The list
of the commit that is not part of the change shows them. With nothing planted the host tests of both crates passed before the first fault,
and again after the last one that was planted for them. The four machines of `boot-rented` passed after the last fault of all.

**What no boot has shown.** No start of ours lacks an I/O APIC, an IOMMU, an SRAT, an SLIT, QEMU's own DSDT or an NVMe controller, so what
those checks say then is held by host tests and by reading. The same goes for a screen larger than the first frame's check is made for, and
for a processor that left no record of the branch barrier. No start has a table with a wrong checksum: a host test of `intuence-frame` holds
that case. No physical computer has run it.
