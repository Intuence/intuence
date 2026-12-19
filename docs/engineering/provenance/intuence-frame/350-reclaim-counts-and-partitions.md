# TASKS items 350 and 367: the reclaim counts in u64, a partition listed fallibly, and no String writer in the framework

- **Files:** `framekernel/frame/src/stack.rs` (`Reclaimed`'s counts, `u64`, and their bound); `framekernel/frame/src/domains.rs` (`Partition::members` fallible, `members_within`, `write_groups`, the placeholder, `Level::groups`, and a host test); `framekernel/frame/src/iommu.rs`, `iommu/amd.rs` and `smp.rs` (their reports print through `core::fmt::from_fn`, with no `String`).
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17, with three subagents that converted (e)'s files under lane A's rules and an independent read-only review of the diff.
- **Applicable specifications:** the Intel SDM's x2APIC ICR (MSR `0x830`), for the counts' bound; the pinned Rust 1.100.0 toolchain's `alloc` (`try_reserve`) and `core` (`fmt::from_fn`, stable since 1.93.0), read in the toolchain on 2026-12-17.
- **Architecture decision:** none; TASKS items 350 and 367 under the Founder session's word (owner item 440): piece 2's terms, question (b) and (e).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session and the Founder session read the plans and the hand-over (owner item 441). An independent agent reviewed (e)'s diff for changed output. No person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** at `e53a408d`, on the development Mac under `cargo xtask exclusive`, Rust 1.100.0, 2026-12-17: `cargo xtask check` passed with the crate's 488 host tests, among them `domains`' test of a partition listed without room, which prints the placeholder; `boot-test` and `package-test` passed. Boot matrices on `main` and on TASKS item 381's tip were compared boot by boot: piece 2 is cleared on a reading, after seeing the data, with the wait line still open, and `stack::reclaim`, changed here, is on that wait's path; the blind test is pending in the next kernel batch's matrices under v3. TASKS item 350's entry has the figures. On Rust 1.100.1, after `main` was merged at `34651c33` on `claude/lane-a-t350-piece2-b35`: `cargo xtask check` passed with the regenerated tables (TASKS item 350's entry).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

- **The counts.** `stack::reclaim`'s two counts grow by at most one per ICR write: each IPI is its own write of the x2APIC ICR to one destination, with no shorthand. They are now `u64`. At a generous 10 ns a write, 2^64 takes more than 5,800 years, whatever the processor count. `xtask`'s list of the kernel's stops holds the sending code by digest, so a broadcast or multicast IPI fails `check` until this bound is read again.
- **(b).** `Partition::members` lists fallibly, with `try_reserve` before each push, and returns `None` without room. A level's report prints the fixed placeholder "(groups not listed: no memory)" in its place; no allocation and no new error.
- **(e).** `iommu.rs`, `iommu/amd.rs` and `smp.rs` print their reports through `core::fmt::from_fn`, with no `String`. One subtraction that had moved into a `from_fn` closure, `report_range`'s last address, went back to where the line is made, so the walk no longer reaches it from the calls and faults.

TASKS items 350 and 367's entries have the reading and the evidence.
