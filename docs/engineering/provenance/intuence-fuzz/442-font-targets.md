# TASKS item 442: the fuzz targets font and outline

- **Files:** `targets/font.rs`, `targets/font_finds.rs` and `targets/outline.rs`, new; `Cargo.toml`; `Cargo.lock`; the seeds in `seeds/font/` (4) and `seeds/outline/` (12).
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23. The seeds are written by the harness's example `seeds_fonts`.
- **Applicable specifications:** none beyond the harness's.
- **Architecture decision:** ADR-0024 X4.
- **Source dependencies:** unchanged; `Cargo.lock` names `intuence-font`, `intuence-outline` and `made-fonts`, which the harness brings.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: the three targets, on 2026-12-23. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** the first runs of both targets, and the control `font_finds`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Each target is one call into the harness, and each begins by showing that its build stops on an overflow. The control `font_finds` has a planted failure behind a kerning rule, so that the fuzzer has to get past the directory, the fixed tables, the list of characters, and the scripts, features and rules.

**What ran,** in the turn that `intuence-font`'s entry of TASKS item 442 names, with `cargo fuzz` and no sanitizer. `font_finds` found its planted failure within 16 s, its build included, and nothing else. `font` ran 358,088 inputs and `outline` 202,041, each in 61 s and without a find. With draft 6 `font` had run 645,561 in the same time. The likely reason is its new rule T5, which sets up to four more lines for each font that opens; nobody has measured that.
