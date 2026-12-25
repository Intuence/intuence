# TASKS item 421: two boot proofs ask again if a processor answers late, and keep their pages if none does

- **Files:** `framekernel/src/tlb.rs`: `until_answered`, `unmap`, `end` and `prove`; `framekernel/src/aspace.rs`:
  `prove_kernel_half`; `framekernel/src/silent_cpu.rs`, new, which only `cargo xtask boot-silent-cpu` compiles;
  `framekernel/src/sched.rs`: the calls around the two proofs; `framekernel/src/lib.rs`: the new module's declaration
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23, from its plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's notes of 2026-12-24 under TASKS item 421
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 850 host tests passed on a trial commit with the same code, 2026-12-24, and so did
  `cargo xtask boot-silent-cpu`, `boot-test` (20 boots) and `boot-matrix` (313 boots). The controls are in TASKS item 421's
  entry, planted in copies of `5067f416`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**`until_answered`** serves both proofs. It asks again once the processor that did not answer has served something since, and it
gives up after `sched::OTHERS_PATIENCE`. Only an unmap that succeeds is a pass.

**The TLB proof** always ends the same way, whatever came of its requests: its threads read the pages, the proof waits for them,
and then it gives the pages up. If a thread has not finished, all three pages are kept.

**`silent_cpu.rs`** makes the last processor take no interrupt while each of the two proofs runs. Once a proof has given up, the
module asks for its page again, and after the TLB proof twice for two pages of its own. It counts how many of these requests come
back as an error, and all of them must. It then gives its own two pages up and counts how many of their slots of addresses are
kept, and both must be. The next proof begins only once that processor is back. The module forbids `unsafe`.
