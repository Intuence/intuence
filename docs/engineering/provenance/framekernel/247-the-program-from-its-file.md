# TASKS item 247: the kernel's part of the program that is started from its file

- **Files:** `src/first_file.rs` and `src/first_file/run.rs`, both new; `src/cit.rs`, `src/program.rs`, `src/bootproof.rs`, `src/kernel.rs`, `src/lib.rs` and `Cargo.toml`; `src/launch.rs`, `src/launch/by_a_program.rs` and `src/launch/ready_child.rs`; `src/process.rs`, `src/mapping.rs`, `src/quota.rs` and `src/memory_object.rs`; `src/ipc_proof/sealed_image.rs`; `src/alpha_page/tests.rs`; and one field more where the other proofs start a program: `src/ipc_proof.rs`, `src/ipc_proof/core_pin.rs`, `src/ipc_proof/directory.rs`, `src/ipc_proof/kernel_bound.rs`, `src/examples_proof.rs`, `src/frame_proof.rs`, `src/keyboard_proof.rs` and `src/program_proof.rs`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26 and 2026-12-27.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.3.
- **Architecture decision:** ADR-0005 Amendment 13, K1 to K6; ADR-0013, the rows "Sealed image" and "Program from its file"; ADR-0016 R8.
- **Source dependencies:** `intuence-loader-outcome`.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`), new code.
- **Test evidence:** 9 new host tests, 8 in `src/first_file.rs` and 1 in `src/cit.rs`: not run yet. The check "program from its file" in every boot: not run yet. The proof "sealed image" in every start of `boot-test`, and its control, a medium whose program has one page of code: not run yet.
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

**What is not shown.** The bound of ten seconds for each wait is not measured. No boot shows a list of programs that the kernel refuses whole: a host test holds the words.

**What ran:** not run yet.
