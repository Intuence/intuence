# TASKS item 482: the fuzz targets text_lines and keys_layout

- **Files:** `targets/text_lines.rs`, `targets/text_lines_finds.rs`, `targets/keys_layout.rs` and
  `targets/keys_layout_finds.rs`, new; `Cargo.toml` (the four programs, and five crates compiled
  with `opt-level = 2` in tests); `Cargo.lock`; 23 seeds in `seeds/text_lines/` and 15 in
  `seeds/keys_layout/`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-31 and 2027-01-01. The seeds are written by the harness's example `seeds_text`
- **Applicable specifications:** none beyond the harness's
- **Architecture decision:** ADR-0024 X4: any bytes as a text, laid out and drawn, and any keys into
  any layout
- **Source dependencies:** unchanged; `Cargo.lock` names `intuence-controls` and `intuence-keys`,
  which the harness brings
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the whole change. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the runs below, on the files as this commit has them. `cargo xtask check`
  passed whole on that Mac on the last commit of this pull request, before it was pushed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each target is one call into the harness, and begins by showing that its build stops on an overflow.
Each has a control of its own, which stays: the same target with a planted failure, which the fuzzer
has to find within the limit of `cargo xtask fuzz`.

**What ran,** on a Mac on 2027-01-01, with `cargo fuzz` 0.13.2, no sanitizer, and CI's limits for
time and memory. Neither target found anything.

| Target | Inputs in 62 s | A second |
|---|---|---|
| `text_lines` | 2,941 | 47.4 |
| `keys_layout` | 2,605 | 42.0 |

Each control was found in all three starts. `cargo xtask fuzz` starts a control with `-seed=1` and
gives it 120 s.

| Control | `-seed=1` | `-seed=2` | `-seed=3` |
|---|---|---|---|
| `text_lines_finds` | 3 s | 2 s | 3 s |
| `keys_layout_finds` | 22 s | 12 s | 8 s |

**How far this reaches, honestly:** these are few inputs. In CI's 180 s for each target, this Mac
would try about 8,500 and 7,600 of them. How many GitHub's computers try, their first run will say.
So such a run finds a fault that lies near a seed, and shows little about one that needs several
rare things at once. And these runs speak of the engine, the layouts and the controls as they stand
at this commit alone: whatever changes one of them needs both targets again.

**The planted failure of `keys_layout` is close to a seed, and that was a choice.** Before, the
control took 80 s with `-seed=1` on this Mac, which is too near to 120 s for a slower computer. Now
one seed fills a field to its last byte with an accent and two letters, and the failure is one
change away from it. No seed reaches the failure itself. What the control shows is that a broken
promise is found and told. It doesn't show that the fuzzer finds its way from far off.

**For whoever makes them faster, a task of its own after Alpha 2.** Nobody has measured yet where
the time of an input goes, and that comes first. Each figure here is one run of 62 s.

- `keys_layout` made 35.1 inputs a second at first. A picture of 240 pixels in place of 400, and two
  dozen keys into a full page in place of a hundred, made it 47.7 in one run and 42.0 in the last.
  Both are in, and one bit of an input asks for the larger form. The seeds show that it is still
  reached.
- `text_lines` made 53.1 at first. With the lower picture it made 59.6, too little to be worth one
  more choice in an input, so that is out again. It makes 47.4 now, with more rules than at first.
  The idea that is left is the widest of its four pictures, 1,280 pixels, which could come more
  seldom.
