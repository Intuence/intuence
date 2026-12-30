# TASKS item 430: every machine that xtask starts names the checks that have nothing to test there

- **Files:** `developer-tools/xtask/src/empty_checks.rs`, new; `alpha.rs`, `begins.rs`, `package.rs`, `package_test.rs`; and, the coordinating
  session's, `main.rs` and `first_program.rs`; and the three tables of the kernel's stops, `kernel_stops.tsv`, `kernel_stops_digests.tsv` and
  `kernel_stops_sites.tsv`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6) and the coordinating session (Claude Opus 5.6), 2026-12-30; the tables by
  lane B, with `cargo xtask kernel-stops` (TASKS item 413)
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 6, N1 to N3; TASKS items 350 and 413 for the tables
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** each of the two sessions read the other's part, 2026-12-30. Both are AI sessions. The Chief Security Architect, an AI
  session, read lane B's account of the changed rows and held it against the kernel's source, without the file of the sealed images' check.
  For the calls that changed, it also read the release kernel's machine code. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all of xtask's host tests, 1,588 passed and 3 marked as not run by default; the boots and the planted faults that the
  narrative names; both kernels held against the three tables; and the whole `cargo xtask check` on the commit that lands, named in its pull
  request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**One function gives a machine's list from its settings,** with the reason for each name. After each start the verdict's list is held
against it. One name more, one fewer, or another reason fails the run, and no switch turns that off. Whether a processor has the branch
barrier is read from the kernel's own line in the same record.

**The package's record is held to its reasons too.** Each row has to give the reason that the list has, and there have to be as many rows as
the list has checks.

**The start of `package-test` whose parts are missing** has no test disk, no IOMMU and one processor. Beside the checks that are expected in
this kernel, those that need one of the three have nothing to test there. It is the one start of the package with checks that aren't
expected. So its result has to ask for a report, and has to name the three parts.

**The last page may come late, and is judged after the boot.** While the boot goes on, xtask only waits for that page. This look has no
list, takes the reasons from the record, and drops what it finds wrong. Once the boot is over, the page is drawn again with the reasons of
the machine's list, and the one from the screen has to be the same. Then the record's own reasons are held against the list. So neither a
wrong page nor a wrong record passes because the other agrees with it.

**What isn't judged:** a start that ends before its verdict's line is whole, and a start that is read from the screen alone, since it leaves
no record. A start that needs a verdict asks for the line by its own markers, as before.

**Two starts of the package are compared only beside their list.** The type that says a record was accepted can be made outside the tests by
that check alone.

**No package for testers is built while the alpha's list has a name that is there for a time.** The command refuses before anything is
compiled. A development package is still built.

**The version of QEMU isn't known to any start.** So the kernel's word on the branch barrier is held against the host processor's flags as
if QEMU could pass it on. That comparison only prints a line, and it refuses nothing.

**The tables of the kernel's stops land with the code,** since `cargo xtask check` holds both kernels that it builds against them. The rows
whose lines or calls moved with this change were brought up to it. What changed is in the verdict, the alpha's pages and the checks that
hand back their answer. What the gate holds is in the head of `developer-tools/xtask/src/kernel_stops.rs`.

**The two drafts.** Everything below ran on 2026-12-30, on the development Mac, in QEMU's software processor where it is a boot. Some of it ran
on the last draft that changes code, and this crate's source in that draft is the same as in this commit. The rest ran on an earlier draft.
Between the two xtask got the two questions on the package's record: its reasons, and the number of its rows. Three of its files changed for
them, `alpha.rs`, `empty_checks.rs` and `package_test.rs`, and the tables of the kernel's stops.

- **On the last draft:** all host tests, in turn `second-whole-4`. Both kernels were built and held against the three tables, in turn `stops-3`,
  and both hold the list. `package-test` and `boot-alpha`, the two commands that call what changed, passed in turn `second-boots-5`.
- **On the earlier draft:** `boot-test`, `package-test` and `boot-alpha`, in turn `second-boots-3`, and `boot-matrix`, in turn `second-boots-4`. The
  framekernel's entry says what `boot-matrix` showed. `boot-test` and `boot-matrix` don't call what changed afterwards, and they weren't run
  again.

**Planted faults,** each caught by the test or the start that was named for it before:

- **On the earlier draft,** in turn `second-faults-1`: ten in xtask, by its host tests. One more doesn't compile, as planned: without the check that
  accepts a record, two places have no list to go by.
- **The coordinating session's four in `main.rs`:** by one host test each, on another draft whose `main.rs` is the same. One of them ran
  on the earlier draft in a boot as well: `boot-random` failed on the machine without random numbers, whose verdict named `keyboard` and whose wrong
  list didn't.
- **On the last draft,** with a real start, in turn `second-real-faults-2`: nine. Each stopped its command in the start that was named before, with
  the words that were written down before, and no later start ran.
  - A check says that it had nothing to test where it had passed: the machine's list names it, in `package-test` and in `boot-test`.
  - The boot loader takes the program file without its last byte: `boot-alpha` misses the line of the verified program. With the
    start's own markers loosened, the machine's list names `sealed image`.
  - The branch barrier's check gives the wrong reason: the first page shows it. With the look at that page loosened, the last page does.
  - The record alone gives the wrong reason: `boot-alpha` and `package-test` refuse it. Where the check of `boot-alpha`'s first two
    starts doesn't ask for the record's reasons, its start on the large screen refuses it.
