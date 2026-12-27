# TASKS item 246: who may give the right to launch, and the proof's controls

- **Files:** `developer-tools/xtask/src/listed_names.rs` with `listed_names/tests.rs`, `corestubs/tests.rs`, `kani.rs`, `loom.rs`,
  `panic_boot.rs`, `main.rs`, and the three tables of the kernel stops' list, `kernel_stops.tsv`, `kernel_stops_sites.tsv` and
  `kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27, the tables with `cargo xtask kernel-stops`;
  the coordinating session (an AI session), 2026-12-27, for `main.rs`
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23, 2026-12-26 and 2026-12-27
  (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit of lane A's, 2026-12-25 to 2026-12-27. An AI
  agent that had no part in the work read these changes on 2026-12-27, but for `main.rs` and the tables of the kernel's stops. The
  changes to `main.rs`: written by the coordinating session, read by lane A's (both AI sessions). No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask check` whole on the landing's last code commit (2026-12-27): 5,447 tests passed, none failed, 36 ignored.
  On the same commit (2026-12-27): `package-test`; `boot-matrix` with 324 starts; `boot-panic` with 7; `boot-typed-keys` with 5;
  `boot-stack-overflow` with 2; `boot-legacy-free` with 1. `boot-little-memory` passed with 96, 112 and 138 MiB (2026-12-27) on a
  draft of that commit. The two differ in the tables of the kernel's stops and in one comment, and their kernels are the same byte
  for byte. A later commit corrects comments and the interface's text, and no code; TASKS item 246 says how it was compared
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The gate on names holds which files may give a program the right to launch: the kernel's own process module and the boot proof's. A later
step that needs another place adds its row there. It holds the same for the right to be lent the keyboard.

The controls of Kani and Loom for the changed handle table and for the new models are listed in `kani.rs` and `loom.rs`: each plants one
fault, and has to be found by the words that it names. Kani's first run on the landed commits found a control which named two proofs that
couldn't see its fault. It names only those that can now. `panic_boot.rs` wants the two new lines of the panic boot, and lets one more
file name its flag.

The list of a boot's lines names the number of the kernel's calls in two of them: how many `system.core` has stubs for, and how many the
test program makes. Both numbers were typed in as 22 and are 24 now. The first boot of the step was refused for the old one. For the
later steps every number and line that they change was held against the list before their first boot.

The list also has the lines of the new check, and three older texts follow the kernel's: a thread that can't start for want of memory has
an answer of its own, a boot without randomness leaves out one check more, and its line names that check.

**`boot-little-memory` changed twice.**
- **Its first machine** has less memory than the checks need, and the kernel has to refuse to go on there. The list of what may fail on it
  named the memory objects' check alone. It names the new check too, and only for "could not be set up". Any other failing line of that
  check still fails the boot. A host test holds both.
- **Its second machine** has to pass every check and say nothing of memory. It has 138 MiB now, in place of 136: the kernel's image grew by
  160 KiB, and no check asks for more memory than before.

The tables of the kernel stops' list follow the code, by the tool's own procedure.
