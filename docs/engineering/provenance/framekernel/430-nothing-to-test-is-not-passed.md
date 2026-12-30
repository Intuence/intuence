# TASKS item 430: a boot check that had nothing to test no longer counts as passed, second half

- **Files:** `framekernel/src/bootproof.rs`: the two lists, the count and the verdict's line; `alpha_page.rs` and `alpha_page/known.rs`: the
  pages and the record's rows; `alpha_page/first.txt` and `alpha_page/last.txt`: the two pages as the tests hold them; `picture.rs` and
  `frame_proof.rs`: when the picture is tried; `ipc_proof/sealed_image.rs`: its line; `first_file/run.rs`: its answer in the alpha's kernel;
  the tests of `alpha_page`, `picture` and `aml_proof`; and comments in `affinity_proof.rs`, `alpha.rs`, `aml_proof.rs`, `balance_proof.rs`,
  `classes_proof.rs` and `migration_proof.rs`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-30. The words on the screens are the HCI Architect's (an AI session)
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, E2 and E3, with its dated notes of 2026-12-30
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, and the boots that the narrative names
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What changes.** The verdict counts what passed, and names what had nothing to test in a list of its own, right before the failures. A
check stands there for one of two reasons, which the first half gave it: something that it needs is missing, or did not work. Alpha 1's "86
of 87 checks passed" counted four such checks as passed.

**Two lists say what is expected.** Each entry has the check, the one reason that it takes, and the words for the page. For any other reason
the check is as little expected as one that no list names.

- **Every build's list has one entry:** `IBPB at each change of process`, where every processor's own record says that it has no such guard.
- **The alpha's kernel has four more for a time,** with the words "not in this package yet":
  - `i8042` and `keyboard`: the package starts QEMU without that controller, until TASKS item 444.
  - `sealed image`: the package has no program file, until TASKS item 275. Its reason is "did not work", since the kernel can't tell a missing
    program from one that was refused.
  - `program from its file`: the alpha's kernel is built without the Loader Service, until the same item.

**An expected one changes no result.** The boot isn't "degraded" by it alone, and the page asks for no report. One that isn't expected does
both, and it takes the mark "expected here" away from the failures beside it.

**The pages.** Page 1 shows such a check as a dash, and as a question mark where it was not expected. The last page says how many had nothing
to test, and names them with their reasons. Where a machine lacks nearly everything, the names fold into a count, so that the rows on
leaving and on real data stay. The record always names every one.

**The line of the sealed images' check is another one.** It said that the boot loader verified no program. Where the kernel refused a program
that the boot loader had verified, that wasn't true. Now it names both.

**What the host tests hold:** both lists by their exact names, reasons and items; for every check and each reason what the tally, the
verdict, the pages and the record say; and the last page of every boot with such checks, by its number of rows.

**The two drafts.** Everything below ran on 2026-12-30, on the development Mac. Some of it ran on the last draft that changes code, and this
crate's source in that draft is the same as in this commit. The rest ran on an earlier draft. Between the two this crate has two changed
comments and no changed code. The kernels of the two drafts, the release build's and the alpha's, are the same, byte for byte, by their
SHA-256.

**Built and tested without a machine** on the last draft, in turn `second-whole-4`. rustfmt, the names gate, the limits gate and Clippy had nothing
to say. The host tests passed: 1,002 of this crate, with 2 marked as not run by default.

**In boots,** in QEMU's software processor:

- **On the last draft,** in turn `second-boots-5`: `package-test` and `boot-alpha` passed. The names with nothing to test and their reasons were
  those that were written down before, in all eight starts that are judged by their verdict.
- **On the earlier draft,** in turn `second-boots-3`: `boot-test`, `package-test` and `boot-alpha` passed. In turn `second-boots-4`: `boot-matrix`
  passed. In each of its 57 starts that are judged by their verdict, the names with nothing to test and their reasons were those that were
  written down before. In four of them, on machines with 65 and 67 processors, `scheduler fairness` failed as well, which this decision
  forgives by name on such machines (Amendment 2).

**Planted faults,** each caught by the test or the start that was named for it before:

- **On the earlier draft,** in turn `second-faults-1`: twelve in this crate, by its host tests. With nothing planted, all of them passed before the
  first fault and after the last.
- **On the last draft,** with a real start, in turn `second-real-faults-2`: three changes to this crate, in seven faults. `NUMA affinities` said that
  it had nothing to test where it had passed, and `package-test` and `boot-test` failed. The branch barrier's check gave the wrong reason,
  and the first page showed it, or the last page where the look at the first was loosened. The record alone gave the wrong reason, and
  `boot-alpha` and `package-test` refused it.

**Boots show more reasons than in the first half.** The start of `package-test` whose parts are missing has no NVMe controller and no IOMMU.
So it shows what the five checks that need one of them say then.

**What no boot has shown.** No start of ours lacks an I/O APIC, an SRAT, an SLIT or QEMU's own DSDT. None has a screen larger than the first
frame's check is made for, a processor that left no record of the branch barrier, or an NVMe controller that is there and that the IOMMU's
checks can't use. Host tests and reading hold what the checks say then. No physical computer has run this.
