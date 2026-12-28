# TASKS item 247: the kernel's part of the program that is started from its file

- **Files:** `src/first_file.rs` and `src/first_file/run.rs`, both new; `src/cit.rs`, `src/program.rs`, `src/bootproof.rs`, `src/kernel.rs`, `src/lib.rs` and `Cargo.toml`; `src/launch.rs`, `src/launch/by_a_program.rs` and `src/launch/ready_child.rs`; `src/process.rs`, `src/mapping.rs`, `src/quota.rs` and `src/memory_object.rs`; `src/ipc_proof/sealed_image.rs` and `src/ipc_proof/process_launch/ready_child.rs`; `src/alpha_page/tests.rs`; and one field more where the other proofs start a program: `src/ipc_proof.rs`, `src/ipc_proof/core_pin.rs`, `src/ipc_proof/directory.rs`, `src/ipc_proof/kernel_bound.rs`, `src/examples_proof.rs`, `src/frame_proof.rs`, `src/keyboard_proof.rs` and `src/program_proof.rs`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26 to 2026-12-28.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.3.
- **Architecture decision:** ADR-0005 Amendment 13, K1 to K6; ADR-0013, the rows "Sealed image", "Programs started by programs" and "Program from its file"; ADR-0016 R8.
- **Source dependencies:** `intuence-loader-outcome`.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`), new code.
- **Test evidence:** 2026-12-28, on a Mac. 9 new host tests, 8 in `src/first_file.rs` and 1 in `src/cit.rs`, passed with the crate's 981, and six planted faults were caught there. In QEMU, with an emulated processor, the check "program from its file" passed on 1, 2 and 4 processors, `boot-test` passed its 25 scenarios, and seven more planted faults were caught, two of them by the proof "programs started by programs". The build caught another, and the compiler one more. The proof "sealed image" passed, and refused its control, a medium whose program has one page of code.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What the check does.** The kernel starts the Loader Service with the one file that the boot loader verified. The service makes that program ready and ends. The kernel looks at the program, and then lets it run. It does this twice, and gives the second program up before anything has run in it, to see that it lies at other addresses. Afterwards heap, frames, stacks and the money for processes are what they were before.

**The decision is a plain function.** A program runs in one case alone: the service has ended by itself, in time, with "ready", and a program lies in the place that was made for it. `judge` says that, and the host tests ask it for every way a run can end, with and without a program. A program that is there in any other case is given up.

**What the kernel compares before anything runs.** For the service and for the program alike: that nothing has run in it, each of its limits by the counter or the budget that really holds it, whether it may start programs, and each handle with its object and its rights. For the program also every page that it has: what the page tables allow there, that its code is the file's listed pages once and in order, and that beside its mappings it has `system.core` and its start record alone.

**The launch path has two steps now.** `launch::prepare` does all but the start of the first thread, and `Prepared::begin` does that. Without this the kernel could not look at the service before it runs. A child that is prepared and dropped is ended. The other callers still use both steps in one.

**The money is exact.** The service gets as much for its program as that program costs, by the function that `process_create` charges with. One byte less, and the call is refused.

**What the kernel can't know.** It has no second description of the program. It writes down how many mappings and pages allow what, and `cargo xtask` compares that line with the plan that the build made from the same file.

**The check decides on the kernel's own table.** If the table holds no program the check fails, whatever the reason. The reason only picks the sentence: the boot loader handed over none, the kernel refused the one it was given, or the kernel refused the boot loader's whole list.

**Which kernels carry the service.** The ordinary one does. The alpha's does not, until its package has the program's file (TASKS item 275), and its check says so in one line. One constant of the build decides both, so a kernel with the service and without a file fails. The build refuses an alpha's kernel that holds the service's block. Between this item's landing and the second half of TASKS item 430 the alpha counts this check as passed, as it does its other checks that have nothing to test. No package for testers is built in that time.

**Where a computer has a processor that is enabled and doesn't come online,** the kernel can't keep the boot loader's memory, so it refuses the file, and the check fails with that reason. That rule is older than this item.

**The proof "sealed image" asks for two pages of code.** It uses the program that the boot loader verified, whatever program that is. It takes the right to execute away once from a page that is in, and once from pages that a program touches afterwards. With one page of code there are none of the second kind, and its line would say the same as if there were. Until this item the medium had `first-program`, with three pages of code, so nobody could meet this. The new one is smaller. So a program with fewer than two makes the proof fail now, and doesn't pass it with less shown.

**One more number rests on that program.** The build's list of lines wants eight pages unmapped while they are compared, so the file has eight pages or more. A shorter one makes every boot fail there.

**A service or a program that isn't done in time** makes the check fail, and isn't ended. The kernel has no way yet to end a running process from outside. So it runs on until it ends by itself, and it holds no more than its limits. The place for a program is closed then, so a service that is late makes nothing ready any more.

**A creator that its own child holds.** A program can send a handle to itself into a channel whose other end its child gets, make the child ready and end. Nobody has read the message, so the child holds its creator, the creator holds the place for the child, and the place holds the child. None of them goes by itself. The kernel ends its wait, which takes the child out of the place, and gives the child up. The launch proof has a new part for this. It asks for the creator's money back, and the proof's closing count asks for the heap and the frames.

**How long it takes to give a program up.** The check's second run says it. The boot flow does it with interrupts off, and the work grows with the program's handles, mappings, pages and page tables. The figure is this one program's. The kernel's stack in that call isn't measured: the boot flow can measure one only before any thread exists. TASKS item 471 is to measure it.

**What is not shown.** Six ways in which the wait for the service ends had no run: the service can't be loaded; it can't get the right to start a program; there is no place for its start record; it can't be given what it is to have; its first thread can't be started; the kernel stops it. All of them go through the one call that ends the wait. The bound of ten seconds for each wait comes from no measurement on a real computer. No boot shows a list of programs that the kernel refuses whole: a host test holds the words. One planted fault isn't shown by a boot: a service that may hold one handle more, in a kernel that doesn't compare that limit. The boot passes, since the service never asks for that handle. The same service in the kernel as it is was refused.

**What ran** on 2026-12-28, with Rust 1.100.1. The starts were in QEMU on a Mac with an emulated processor, 03:42Z to 04:16Z. All of them, and all the faults that need a start, are of the kernel as this entry describes it: 3,078,272 bytes as a file and 786 pages in memory, with the launch proof's new part and the time of giving a program up.

- **The host tests:** the crate's 981 passed, and six planted faults were caught by the tests that name them. The 981 passed again in the whole `cargo xtask check`, with those last two additions in place. The faults ran before them. Both are in files that only the kernel's own target compiles.
- **The starts:** on 2, 1 and 4 processors the check had its seven lines and passed. 88 of 89 proofs passed. The one that failed, "speculation controls", reports what the emulated processor lacks, and does so without this item too.
- **`boot-test`:** 25 of 25 scenarios. The other boot commands passed later that day, and xtask's entry for this item lists them.
- **How long the service took:** 17,625 µs at the most, in 24 runs of 12 starts. The other boot commands had 100 runs more, and the longest took 17,941 µs, on a machine with 65 processors. The bound of ten seconds is 557 times that.
- **How long giving the program up took:** 83 µs in the middle of 11 starts, 71 at the least and 89 at the most, for a program with 2 handles, 41 pages in 5 mappings, and 13 page tables. In the 50 starts of the other boot commands it was 96 at the most. That is on an emulated processor, and no bound.
- **What the check adds to a start:** 0.70 s. The middle one of five starts took 31.20 s without it and 31.90 s with it.
- **Memory with 138 MiB:** the least free memory while the service ran was 107,624 KiB, 464 KiB less than before it and 1,128 KiB more than 104 MiB. What is left to pay for processes went from 42,864 to 30,775 KiB. That is 12,089 KiB, and 12,427 had been the forecast's highest. `boot-little-memory` passed.
- **Too little of each thing,** in a kernel made for that trial: no mapping, one mapping, one unit for unmapping, two of them, 32 pages of memory, one handle less, and one byte less for a program. Each time the service named the step and the kernel's answer, no program was left and the money was back.
- **Six planted faults in the kernel's part,** each caught by its own line: the kernel looks after the start and not before it; the service may hold one handle more; the service may hold the keyboard; nobody waits for the service; another check fails behind this one; the alpha's kernel carries the service.
- **Two planted faults for a creator that its own child holds.** With `the-wait-for-a-held-launcher-is-not-ended` the new part doesn't end the kernel's wait. Its line said that the money was not back, and the closing count was right, since the end of the part empties the place after all. With `nobody-ends-the-wait-for-a-held-launcher` that end does nothing either. The line said the same, and the closing count failed too, with 67,856 bytes of heap where 56,240 had been and 16 frames fewer.
- **One planted fault for the compiler.** `the-place-is-let-go-before-the-service-ends` lets the kernel's reference to the place go before its wait is over. The compiler refuses it: the place is used after it was moved.
