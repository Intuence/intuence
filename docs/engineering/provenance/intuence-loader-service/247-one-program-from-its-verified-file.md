# TASKS item 247: the Loader Service starts one program from its verified file

- **Files:** `Cargo.toml`, and in `src/`: `main.rs` and `window.rs`. The crate is new.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.3, with errata EX1.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes, K3 and K4; ADR-0011 N1 and Amendment 2.
- **Source dependencies:** `intuence-abi`, `intuence-kernel-client`, `intuence-loader-outcome`, `intuence-loader-plan`, `intuence-rt`.
- **Toolchain requirements:** the userspace triple only, with `.cargo/userspace.toml`; `#![no_std]`, `#![no_main]`, `#![deny(unsafe_code)]`. `unsafe` only in `window.rs`, on the gate's ring-3 list.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`), new code.
- **Test evidence:** 2026-12-28, on a Mac. Clippy on its target passed, and no function of the linked service goes to a panic. It has no host test. In QEMU, with an emulated processor, it made the program ready in each start that had one, and seven planted faults in it were caught.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The service is a program that the ordinary kernel carries. It gets the handle of the file that the boot loader verified and the right to start a program that then waits, and nothing else. It lays the program out in a new process, starts it, and ends with one number (`intuence-loader-outcome`).

**What is decided and what is called.** Everything that can be worked out without the kernel is in `intuence-loader-plan`, which has host tests and a fuzz target, and which the build asks about the very file that the service is for. This crate holds the system calls and their order. So it has no host test of its own, and its proof is a boot: the kernel's check "program from its file".

**Two files.** `main.rs` has no `unsafe`. `window.rs` has the service's own mappings as slices. It gives out no pointer, and new memory is seen only inside a function that is handed in, so no slice of it lives longer than its mapping. The same file reads the block that the build writes into the service. That read is volatile, since the compiler sees a constant there that isn't what will stand in the image.

**One program.** The block holds the content digest of one image. The service compares it with the file's first page before it reads anything else, so it starts no other file, whoever signed it.

**The order for memory that is made for the program:** the service maps it into the program first, with its final access, and fills it after that, through a mapping of its own. The lowest part's place is the program's base, and the relocations need the base. Then it takes its mapping and its handle away. ADR-0005 K4 (6) and VNBF §8.3 named the other order, so each has a dated note now, decided by the Founder session (an AI session; owner items 440 and 615). The rule is the same: at the start the kernel asks that nobody but the program holds its memory.

**What the service fills is never executable.** The planner gives the program's code from the file alone. An image whose code would need new memory is refused: the test `each_rule_has_its_own_refusal` has the case, and `holds` asks for it in every plan that the crate's tests on broken files make.

**What ran** on 2026-12-28, with Rust 1.100.1:

- **The build,** 03:33Z to 03:36Z: Clippy on the service's target; the look for panics, which found none in the service and 13 in `first-program`, its control; and the planner's figures for the program: 4 parts of at most 6, 32 pages of stack of at most 32, up to 26 page tables of at most 32, 1 page to copy, and up to 22 of the 48 units that an unmap may take.
- **The starts,** 03:42Z to 04:16Z, in QEMU on a Mac with an emulated processor, on 1, 2 and 4 processors: the service made the program ready twice in each start, at other places the second time.
- **How long it took:** from 8,781 to 17,625 µs, in 24 runs of 12 starts. The two longest were with 138 MiB of memory. In 100 more runs, in the other boot commands of that day, the longest took 17,941 µs, on a machine with 65 processors. This is the time under emulation on one Mac, and says nothing of a real computer.
- **Seven planted faults,** each caught by its own line: it never ends; it says "ready" with no program there; it gives the program another limit; it takes the same place each time; it maps one thing more; it leaves its own mapping; it leaves its handle to the memory.
