# TASKS items 350 and 367: no String writer in the kernel, the probe at the user half's top, and the callers of a fallible partition

- **Files:** `framekernel/src/stacks.rs` (the `u64` count); `framekernel/src/balance.rs` and `framekernel/src/sched/pull.rs` (a partition listed fallibly); `framekernel/src/ipc_proof.rs` (the probe, and `check_groups`); (e)'s files, which print through `core::fmt::from_fn`: `accounting_proof.rs`, `accounting_window.rs`, `affinity_proof.rs`, `balance_proof.rs`, `block.rs`, `ipc_proof.rs`, `irq.rs`, `kernel.rs`, `migration_proof.rs`, `sched.rs`, `settled.rs`, `storage.rs`, `user.rs` and `virtionet.rs`.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17, with three subagents that converted (e)'s files under lane A's rules and an independent read-only review of the diff.
- **Applicable specifications:** the interface `sdk/interfaces/system.kernel.iface`'s `memory_map`, `memory_unmap` and `map_request`, for the probe's declared statuses; the pinned Rust 1.100.0 toolchain's `core` (`fmt::from_fn`, stable since 1.93.0), read in the toolchain on 2026-12-17.
- **Architecture decision:** none; TASKS items 350 and 367 under the Founder session's word (owner item 440): (e), the probe and question (b).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session and the Founder session read the plans and the hand-over (owner item 441). An independent agent reviewed (e)'s diff for changed output and found one difference, fixed (`prove_heap`'s allocation). No person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** at `e53a408d`, on the development Mac under `cargo xtask exclusive`, Rust 1.100.0, 2026-12-17: `cargo xtask check` passed, with the crate's 859 host tests; `cargo xtask boot-test` passed with the probe's lines ("(60 calls)"); `cargo xtask package-test` passed. The probe's planted control (the refused case expected as mapped) was refused at `88592b8b` on its own line. Boot matrices on `main` and on TASKS item 381's tip were compared boot by boot: piece 2 is cleared on a reading, after seeing the data, with the wait line still open; the blind test is pending in the next kernel batch's matrices under v3. TASKS item 350's entry has the figures. On Rust 1.100.1, after `main` was merged at `34651c33` on `claude/lane-a-t350-piece2-b35`: `cargo xtask check` passed with the regenerated tables (TASKS item 350's entry).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

TASKS item 350 found which of the kernel's located stops a program can reach, and TASKS item 367 did the same for the other panics. Four changes here follow from them.

- **(e).** The kernel formatted some of its lines into an `alloc::string::String` before printing them. That took `String`'s `Write` methods into the image, and with them edges from the system calls' reach into the allocation-error handlers. Each such line now prints through `core::fmt::from_fn` values, or a `Vec` of the values one writes, straight into a `Console`. The literals, specifiers and order are the same, and every lock, atomic load, clock read and `note()` runs where it ran, before the line. A `Console` sends a line whole at its end, under its sinks' lock, so a line written in pieces leaves as one. `kernel::prove_heap` writes its digits without `fmt`, into one allocation of their length, so the heap's figures stay as they were.
- **The probe.** In `ipc_proof`'s hostile memory run, after the unmap and protect steps:
  - a fixed two-page run from the user half's highest page, which runs one page past its end, is refused with `memory_map`'s declared status for a malformed request;
  - the highest page alone is mapped, written in ring 3, read back and unmapped.

  The first object's three handles are closed first, so the hostile process's two-page commitment has room.
- **The callers of `members()`.** `balance::shapes` and `sched::pull` refuse, with no new error, when a partition cannot be listed (TASKS item 367's (b)).
- **The `u64` count.** `stacks.rs`'s proof divides the reclaim's `u64` interrupt count, now that `stack::reclaim`'s counts are `u64`.

TASKS items 350 and 367's entries have the reading, the controls and the evidence.
