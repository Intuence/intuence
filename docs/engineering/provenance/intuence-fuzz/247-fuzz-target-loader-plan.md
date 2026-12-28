# TASKS item 247: the fuzz target loader_plan

- **Files:** `targets/loader_plan.rs`, new; `Cargo.toml`; `Cargo.lock`; the 8 seeds in `seeds/loader_plan/`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26. The seeds are written by the harness's example `seeds_programs`.
- **Applicable specifications:** none beyond the harness's.
- **Architecture decision:** ADR-0005 Amendment 13; coverage-guided fuzzing is TASKS item 144's (owner item 359).
- **Source dependencies:** unchanged; `Cargo.lock` names `intuence-loader-outcome` and `intuence-loader-plan`, which the harness brings.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: the target and the seeds. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** the target's first run, for 60 s on a Mac, 2026-12-27, ended 01:33Z: nothing was found.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The target is one call into the harness, and begins by showing that its build stops on an overflow. The harness's entry of TASKS item 247 says what each run is judged by. It has no control of its own in CI: `smoke_finds` runs first, as in every job of that kind.

**What ran:** `cargo xtask fuzz loader_plan --seconds 60`, with 240,582 executions from the 8 seeds. The control `smoke_finds` ran before it, and its planted crash was found.
