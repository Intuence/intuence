# TASKS item 275: the package's kernel starts the signed program, once

- **Files:** `src/program.rs`, `src/first_file.rs`, `src/first_file/run.rs` and `src/bootproof.rs`; the tests in `src/alpha_page/tests.rs`.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30.
- **Applicable specifications:** `docs/spec/VNBF.md` §7.1 and §8.3.
- **Architecture decision:** ADR-0013, the row "Program from its file" and Amendment 6, E2 and N4 with their dated notes; ADR-0005 Amendment 13.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** 2026-12-30, on a Mac: the crate's 1,006 host tests passed, and a planted fault was caught there. `boot-test`, `boot-alpha` and `package-test` passed in QEMU, with an emulated processor. Four more planted faults were caught, two by the build of the package and two by its start.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Every build of the kernel carries the Loader Service now.** Until this item the alpha's did not, because its package had no program file. The constant that decided it is still the one place where a kernel says that it has the service, and no build leaves it out.

**The package's kernel runs the service once.** That run looks at the program before anything has run in it, starts it, and waits for its end. The second run, which looks at a program at other addresses, and the three runs with a file that has one thing wrong are left out when that kernel is built. For this the check's work was taken apart into `first_run` and `second_run`. In our own kernel it does the same as before, in the same order.

**One place counts what is left.** `leaving_nothing` settles the machine, counts, lets the runs happen, settles again and compares. Our own boots call it twice, for the two good runs and for the three others, and the package's kernel calls it once. No caller can leave a part of it out.

**The list of checks that are expected to have nothing to test is shorter by two.** `sealed image` and `program from its file` stood on the alpha's list until this item, because its package had no program. They left it in the same change that put the file into the package. So a package without its program, or with one that the kernel refuses, is not expected any more: its page names the check in capitals and asks for a report. `i8042` and `keyboard` stay on the list until TASKS item 444.

**What a start shows about the program.** The program is signed with a test key. Anyone can make such a signature, so it shows nothing about who made the program. What a start does show: the boot loader accepted the file's signature, the Loader Service found in it the content digest that the build had written into the service, and each page of the file that the service or the program used was compared with its hash before its first use. A page that changes after that is not found (T44, open). All of this counts for our own kernel. That is signed with a test key too, so for a downloaded package it rests on the SHA-256 of the file.

**On a tester's machine** the package's kernel starts that program once in each start. It has no code for the three runs with a wrong file. The check "sealed image" is in it, and has an image to test there.

**What ran** on 2026-12-30, with Rust 1.100.1. The starts were in QEMU 11.2.0 on a Mac with an emulated processor.

- **The host tests:** the crate's 1,006 passed, and two more run only when they are asked for. With `sealed image` left on the alpha's list, `each_build_s_list_of_expected_empty_proofs_is_exactly_this` failed.
- **`boot-test`:** 29 of 29 scenarios. The kernel's own boot ran on 1 and on 4 processors too. On all three machines both good runs and the three with a wrong file ended as they have to.
- **`boot-alpha`:** its seven boots passed. In both records that it keeps of the package's kernel, the program was verified once, ran once and ended with its own number, and all that the run made was gone.
- **`package-test`:** passed. The package was unpacked and started by its own start file, with the program in it. On a machine with one processor, and without the disk and the device protection, neither check on the program was among those with nothing to test.
- **The verdict's line** in those two records, and in the package's starts from its empty store of the firmware's layout: "degraded: 85 of 89 proofs passed; nothing to test: IBPB at each change of process, i8042, keyboard; failed: speculation controls". QEMU's emulated processor has none of those controls.
- **Two packages that a start has to refuse:** without the program's file, the boot loader said that it was absent. With one bit of its signature changed, it said that the Ed25519 signature didn't verify. Both starts failed at the line that "sealed image" had no image.
- **Two kernels that the build has to refuse:** with our own second run built into the package's kernel, and with the three wrong files built into it. The build named the words of each run that it found, and nothing was started.

**What is not shown.** No physical computer has run any of this (§74). No start of the unchanged package shows how a wrong file is refused, since its kernel has no code for those runs. The check "sealed image" shows there how the kernel refuses a page whose hash is another.
