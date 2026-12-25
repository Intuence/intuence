# TASKS item 421: `cargo xtask boot-silent-cpu`

- **Files:** `developer-tools/xtask/src/silent_cpu.rs`, new; xtask's main file: the command, its help and its place in
  `boot-matrix`; `developer-tools/xtask/src/toolchain.rs`: `silent_cpu_config`; `developer-tools/xtask/src/bench.rs` and
  `developer-tools/xtask/src/reproducible.rs`: the two gates' entries; `developer-tools/xtask/src/settings/tests.rs`: the
  command's name; and the workspace's `Cargo.toml`: the flag's declaration
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013 R4 and R5; TASKS item 421
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. It did not open xtask's main file. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 1,455 host tests passed on a trial commit with the same code, 2026-12-24. The ten new ones are in
  `silent_cpu::tests`. The boot passed there in 96 s, with Clippy and the build, on an Apple M1 Max. Its controls are in TASKS
  item 421's entry, planted in copies of `5067f416`, where the five files named here in full are the same
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The command builds the kernel with one more flag into a target folder of its own and boots it once on two processors. It looks for
the boot's lines in order, counts the lines on which each of the two proofs fails, and compares the refusal whole, so that a
third proof in it fails the boot. It lets pass three of the words that fail every other boot, and a test holds that number.

The boot may take 240 s, unless the person sets a limit. About 36 s of it are waits that are the same on every computer.

Under KVM it says "not run".
