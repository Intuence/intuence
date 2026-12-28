# TASKS item 247: the program on the boot medium looks at itself and ends with a number

- **Files:** `Cargo.toml` and `src/main.rs`. The crate is new.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** none beyond the kernel's own interface and the start record of `intuence-abi`.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes; ADR-0011 N1 and Amendment 2.
- **Source dependencies:** `intuence-abi`, `intuence-kernel-client`, `intuence-rt`.
- **Toolchain requirements:** the userspace triple only, with `.cargo/userspace.toml`; `#![no_std]`, `#![no_main]`, `#![deny(unsafe_code)]`, and no `unsafe`.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`), new code.
- **Test evidence:** 2026-12-28, on a Mac. Clippy on its target passed, and the Loader Service's planner takes its file. In QEMU, with an emulated processor, it ended with its own number in each start that ran it, and two planted faults in it were caught.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The Loader Service maps a program's parts, and nobody can see from outside whether each byte is where it belongs. This program sees it from inside. It has no channel, no argument and no developer's call. It looks at nine things, each with a bit of its own, and ends with one number if all are right and with another that names the wrong ones: its start record, its constants, an address in relocated data, data with contents, the zeros behind them, that it can write there, its stack down to 28 of its 32 pages, an import that it calls, and its code over the edge of a page.

**The look at its code** is a chain of 256 steps, written out one after another. Each has a constant of its own, which the compiler works out from the step's number, and the compiler works out the end of the chain as well. In a trial with the build's flags the chain had 4,912 bytes and each of its 256 constants, so it's longer than a page and goes over an edge wherever it lies. Without it the program had 3,881 bytes of code, which is one page.

**It takes the place of `first-program` on the boot medium.** That one asks for 256 pages of stack, and the service maps 32 at the most. The boot loader and the kernel read the image as before. One proof asks something of it: "sealed image" wants two pages of code and eight pages in all. The signed file has 47,921 bytes on 12 pages. Three of them are its code, 8,777 bytes, from page 3.

**What ran** on 2026-12-28, with Rust 1.100.1:

- **The build,** 02:17Z to 02:20Z: Clippy on the program's target, and the plan that the build makes for its file. The file before signing has 43,040 bytes.
- **The starts,** 02:24Z to 02:57Z, in QEMU on a Mac with an emulated processor, on 1, 2 and 4 processors: the program ended with its own number each time.
- **Two planted faults:** with one step of the chain changed the program ended with the number that names its code, and the check failed. With a write to a constant the kernel stopped the program with a page fault, and the check failed.
- **The control:** the program as it was before the chain has one page of code. The start with it ended with "sealed image failed".
