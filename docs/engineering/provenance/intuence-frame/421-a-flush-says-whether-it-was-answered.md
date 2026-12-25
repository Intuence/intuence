# TASKS item 421: a flush says whether every processor answered, and addresses for registers are given out once

- **Files:** `framekernel/frame/src/tlb.rs`: `shootdown_all` and `shootdown_kernel_pages`; `framekernel/frame/src/vm.rs`:
  `UnmapError`, `unmap`, `make_guards`, `make_start_up_space`, `KernelProbe` and `map_mmio`;
  `framekernel/frame/src/stack.rs`: `GuardablePage`; `framekernel/frame/src/early.rs`: the user page of the
  page-protection check; `framekernel/frame/src/window.rs`, new: `Window` and three tests; `framekernel/frame/src/lib.rs`:
  the module's declaration
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23, from its plan of the same day
- **Applicable specifications:** for leaving out a flush: Intel SDM Vol. 3A, 325384-093, §5.10.4.4 and §14.3; AMD APM Vol. 2,
  24593 revision 3.46, §5.5.3 and §7.4
- **Architecture decision:** ADR-0013's notes of 2026-12-24 under TASKS item 421
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 516 host tests passed on a trial commit with this item's code alone, 2026-12-24. New:
  `a_mapping_that_fails_halfway_spends_its_addresses_and_the_next_gets_others`,
  `a_refusal_for_want_of_room_changes_nothing` and `mappings_that_succeed_follow_each_other`. The boots and the controls are
  in TASKS item 421's entry; the controls were planted in copies of `5067f416`, where this crate's changed files are the same
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Both requests return `Result<Completed, Stalled>`. After an error the caller keeps the memory and the addresses, because the
processor that did not answer may still reach them.

- **`vm::unmap`** has an error of its own: either the tables refused, or a processor did not answer.
- **`GuardablePage` and `KernelProbe`** hold their frame until a request has completed. A `GuardablePage` that is dropped before
  that keeps its slot in the stacks' region, and a `KernelProbe` keeps the probe page, so no second one is made.
- **`Window`** moves its next free address before it maps. Its comment gives the three reasons why a mapping that failed
  halfway needs no flush. If one of them stops being true, it needs one.
- **`unsafe`:** `vm::take_out` is new, a private part of `vm::unmap` with the same contract. No file is new on the list of
  those that may hold `unsafe`, and `window.rs` forbids it.
