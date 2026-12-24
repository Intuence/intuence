# TASKS item 441: the fuzz target text_engine on xtask's lists

- **Files:** `src/fuzz.rs`: `text_engine` in `TARGETS`, their number, and one line of its head. `src/merge_rule/shapes.rs`:
  `text_engine` in the list of the job `fuzz`. Outside the crate: the same line in `.github/workflows/ci.yml`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-24. The HCI Architect session put
  the lines for `fuzz.rs` and `ci.yml` into the target's own commit, and mended one figure in a comment
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 X4; TASKS item 437 for the list in `shapes.rs`
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session's, one AI review, by reading: the lines in `fuzz.rs`, `ci.yml` and `shapes.rs`. No
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** in the join of this item's parts, by the host tests that hold these lists to each other and
  `merge-rule-gate`, inside `cargo xtask check`, which the pull request names
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Four lists name the target, and tests hold them to each other.** `the_fuzz_workspace_is_its_own_and_lists_every_target` holds
`TARGETS` to `tests/fuzz/Cargo.toml` and to the files in `targets/`. `ci_fuzzes_every_target_and_nothing_else` holds CI's list to
`TARGETS`, in the same order. Since TASKS item 437 `merge-rule-gate` holds each job of `ci.yml` step by step, so `shapes.rs` has the
line as well.

**The commits before this one are red at `merge-rule-gate`,** from the target's own on. It was built before TASKS item 437
landed, so its commit has the line in `ci.yml` and not in `shapes.rs`.

**The target was called `text` at first,** and `host-tools-gate` refused that in the joined parts: it counts the name of every
first-party program as one that a command line of ours may not use, and two of them have a variable `text`. The name was too
common, and the gate stays as it is.

**The largest input is 4,096 bytes,** and `every_seed_fits_its_target_s_largest_input` holds the seeds to it. The largest seed has
2,011.
