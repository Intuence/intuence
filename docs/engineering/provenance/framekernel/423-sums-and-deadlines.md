# TASKS item 423: sums in proofs and waits keep to their highest value

- **Files:** `framekernel/src/storage.rs`, `framekernel/src/wait.rs`, `framekernel/src/kernel.rs`, `framekernel/src/sched.rs`,
  `framekernel/src/stacks.rs`, `framekernel/src/console.rs`, `framekernel/src/ipc_proof.rs`, and
  `framekernel/src/ipc_proof/`: `events_ports.rs`, `memory_objects.rs`, `sealed_image.rs`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23, from its plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 423
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 850 host tests passed on a trial commit with the same code, 2026-12-24, and so did
  `cargo xtask boot-test` (20 boots) and `boot-matrix` (313 boots, the alpha's kernel among them). The normal kernel's lines were
  compared with those of `main` on 2026-12-23, on copies of `5067f416` with and without both items, with 1, 2 and 4 processors
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each changed line adds, subtracts or multiplies measured times or counts. The three waits of the storage driver also compare
through `clock::reached` (`intuence-frame`). No fixed word of a printed line changed.

These lines are built for the kernel's target only, so no host test reaches them. They were read. On copies of `5067f416`,
a normal start printed the same lines with TASKS items 421 and 423 as without them, apart from its figures and a few lines that
also change from one start to the next.
