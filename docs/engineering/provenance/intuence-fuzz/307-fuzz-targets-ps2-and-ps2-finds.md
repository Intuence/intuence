# TASKS item 307: the fuzz targets ps2 and ps2_finds

- **Files:** `targets/ps2.rs` and `targets/ps2_finds.rs`, new; the 5 seeds in `seeds/ps2/`. The tables in `Cargo.toml` are the coordinating session's.
- **Authoring agent or contributor:** lane D, a Claude Code session (Claude Opus 5.6), 2026-12-31 and 2027-01-01. The seeds are what the harness's `ps2::seeds` gives.
- **Applicable specifications:** none beyond the harness's.
- **Architecture decision:** ADR-0022 KB11; coverage-guided fuzzing is TASKS item 144's (owner item 359).
- **Source dependencies:** unchanged, `Cargo.lock` too.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the whole of it, by reading alone, and ran none of it. The Chief Security Architect's session, an AI session, read the judges, both targets and the turn's log against ADR-0022 (I4 to I7, KB5, KB11 and Amendment 2) and against the kernel's decoder, step and core, on 2027-01-01. It read only, and ran none of it. It found that the first judge asks all that the ADR says of the decoder, but for which key a code names, and that the control is what KB11 asks for. It named four small points. All four were taken the same day, and it read the changed lines and the new turn's log as well. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** the turn of the harness's entry, with cargo-fuzz 0.13.2 and no sanitizer
  - **`ps2`, 61 seconds from its 5 seeds:** 872,613 inputs, and no promise broke.
  - **The control `ps2_finds`:** found within about a second, by a new input of 19 bytes and no seed, with the promise that was named
    beforehand. `ps2` passes the same input.
  - **Not shown:** the targets in CI, and a longer run.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Each target is one call into the harness, and begins by showing that its build stops on an overflow. The harness's entry of TASKS item 307
says what each run is judged by.

**`ps2_finds` is the control C289-3** that ADR-0022 KB11 asks for: a planted fault past the decoder's first state. The kernel's decoder is
the same in it, and the fault is in the first judge's second reading, which forgets one rule that counts only for the third byte of Pause. So
the fuzzer has to come through two right bytes before the third can show it. No seed brings it along. `cargo xtask fuzz ps2` runs it before the target, and it must be found.
