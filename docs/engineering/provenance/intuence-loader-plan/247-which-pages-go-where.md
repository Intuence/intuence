# TASKS item 247: the part of the Loader Service that makes no system call

- **Files:** `Cargo.toml`, and in `src/`: `lib.rs`, `known.rs`, `plan.rs`, `parts.rs`, `place.rs`, `fill.rs`, `tables.rs`, `units.rs`, `tests.rs` and `testing.rs`. The crate is new.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** `docs/spec/VNBF.md` §4.1, §4.2, §4.5 and §8.3, with errata EX1, EX3 and EX5; `docs/spec/VNBF-manifest-keys.md` for an EXE's manifest.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes and K4 (6); ADR-0005 D4; ADR-0001. The refusal of a program that costs more than the service's budget is the Founder session's decision of 2026-12-26, under owner items 440 and 615.
- **Source dependencies:** `intuence-loader-outcome` and `vnbf-format`; for its tests alone, `intuence-crypto`.
- **Toolchain requirements:** Rust 1.100.1, edition 2024; the host and the two freestanding targets; `no_std` outside its tests; `#![forbid(unsafe_code)]`; nine Clippy lints denied.
- **Code review:** the coordinating session's, one AI review, by reading: the whole crate, its tests and its planted faults. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`), new code.
- **Test evidence:** one turn on a Mac, 2026-12-27, 01:29Z to 01:33Z: the 28 host tests passed, the 42 planted faults were caught, and the fuzz target `loader_plan` ran for 60 s and found nothing.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The service is built for one program. The crate takes that program's file and says which pages go where, or gives one reason why the program isn't started. It then chooses places among those that the kernel draws, and writes the contents of each part. It makes no system call: its caller hands it the calls that map and unmap.

**What it knows of its program** is a block of 632 bytes that the build writes into the service: the content digest of the file, the fingerprint of the `system.core` that the imports were bound against, and up to 32 import slots. An EXE has no section for its imports yet (EX3), so the slots stand there.

**The order of the checks.** The digest field is compared first, before anything else of the file is read. The container, the manifest, the ABI, the processor's features, `system.core`, the code's pages, the relocations and the import slots follow, and the limits come last. Each check has a refusal of its own. Nothing is hashed again: the boot loader verified the file, and the kernel checks each page of it when it is first touched (EX5).

**What it works out a program can need at the most:**
- **Page tables,** wherever the pieces come to lie. Places that were drawn and dropped aren't counted, and the head of `src/tables.rs` says why and how rare they are.
- **Units for unmapping,** with the dropped places. A program above the service's 48 is refused, and the refusal has the sum and its largest item.

**What it doesn't check.** It refuses an import whose place isn't inside `system.core`'s page. That the named export starts at that place is for the build tool to check. That a page is filled as the kernel fills one of its carried programs is not shown here either. That comparison needs a crate that may link both, so it is a test of `vnbf-pack`, and that crate's entry has it.

**On 2026-12-26,** while this part was being written, a search that was started with a wrong place ran outside this part's own folders until it was stopped. It showed names of compiled files, and nothing of a file that is closed to this part's author. The rest of its output was never opened.

**What ran** in that turn, with Rust 1.100.1:

- The crate's 28 tests passed. Clippy passed for the host and for both freestanding targets.
- **Calls that could panic:** none was found, neither in the crate's object file nor in a trial that calls each public function once, the generic ones too. The trial isn't committed. Two controls each put one such call back, one in plain code and one in generic code, and the look found both.
- **Planted faults:** each of the 42, planted alone, turned the test red that was named for it beforehand. Three of them went to the fuzz harness as well, and its judge caught all three.
- **Fuzzing:** 240,582 executions in 60 s, from the 8 seeds, on an Apple processor.

**Not shown by it:** a program that a real build made, any kernel and any boot.

**Shown on 2026-12-28,** on a Mac: the crate's 29 tests passed, and one more planted fault was caught. The planner takes the medium's program as the build makes it, with 4 parts, 32 pages of stack and 1 page to copy. It needs at most 26 page tables and 22 units for unmapping. In QEMU, with an emulated processor, the program had 13 page tables, and the mappings that the plan says.
