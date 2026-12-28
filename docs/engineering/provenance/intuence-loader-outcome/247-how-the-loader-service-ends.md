# TASKS item 247: the number that the Loader Service ends with, and the fixed limits

- **Files:** `Cargo.toml`, and in `src/`: `lib.rs`, `outcome.rs` and `limits.rs`. The crate is new.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** `docs/spec/VNBF.md` §8.3, with errata EX1.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes; ADR-0005 D4 for the units that unmapping costs. The 48 units are the Founder session's decision of 2026-12-26, under owner items 440 and 615.
- **Source dependencies:** none.
- **Toolchain requirements:** Rust 1.100.1, edition 2024; the host and the two freestanding targets; `no_std` outside its tests; `#![forbid(unsafe_code)]`; nine Clippy lints denied.
- **Code review:** the coordinating session's, one AI review, by reading: the whole crate, its tests and its planted faults. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`), new code.
- **Test evidence:** one turn on a Mac, 2026-12-27, 01:29Z to 01:33Z: the 8 host tests passed, and the 4 planted faults were caught.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The Loader Service starts one program and has no channel to the kernel. It ends its one thread with a number, and the kernel prints words for it. This crate holds both sides of that: the numbers with their words, and what the service and its program may hold. It parses nothing, so the kernel can use it and still has no reader of VNBF for programs.

**The numbers.** A number says which kind of end it was, and with it one of 15 reasons why the program's file was refused, or the step that failed with the kernel's status. No kind is 0, so a service that ends with a plain 0 hasn't said "ready". Every number that isn't one of these is "another reason", and the runtime's own three are among them.

**The limits are fixed figures.** Nothing works them out from the program. The service asks for them and the kernel compares what was made against them, and both take them from here, so a wrong figure would pass both. The tests have both columns written out a second time for that reason.

**48 units for unmapping.** The first draft had 16. The coordinating session's reading found that programs which the planner takes can cost more than that, so each start of such a program would have failed. Now `intuence-loader-plan` works out what a program can cost at the most and refuses one above 48, so that the build finds it.

**On 2026-12-26,** while this part was being written, a search that was started with a wrong place ran outside this part's own folders until it was stopped. It showed names of compiled files, and nothing of a file that is closed to this part's author. The rest of its output was never opened.

**What ran** in that turn, with Rust 1.100.1:

- The crate's 8 tests passed. Clippy passed for the host and for both freestanding targets.
- The crate's object file asks for no function from outside, so it has no call that could panic.
- Four faults, each planted alone, each turned the test red that was named for it beforehand: a handle too many in the program's limits, a mapping too many in the service's, one number for two refusals, and an unused bit of a number that isn't looked at.

**Not shown by it:** that the kernel and the service use these figures. No kernel was built.

**Shown on 2026-12-28,** in QEMU on a Mac with an emulated processor: the kernel compares each of these limits before the service and its program run. It refused a service that may hold one handle more, one that may hold the keyboard, and a program with another limit for mappings. The numbers came through as words in each way of ending that was planted.
