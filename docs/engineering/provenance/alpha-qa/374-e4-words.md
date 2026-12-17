# TASKS item 374: alpha-qa says the SMAP stop line ends E4 first

- **Files:**
  - `developer-tools/alpha-qa/src/groups.rs`: the comment on `E4_LIMIT`;
  - `developer-tools/alpha-qa/README.md`: the `machine` row.
- **Authoring agent or contributor:** lane D (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** `docs/engineering/QA.md` (E4), as for the crate; no other.
- **Architecture decision:** none. The coordinating session asked for it after lane D's read-only check of alpha-qa against the new endings of TASKS items 373 and 374 (owner item 440). TASKS item 374 itself is lane C's, in alpha-package and xtask.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it. The coordinating session read the diff and scanned it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - words only: no check, test or outcome changed;
  - on `001cd5e5`: `cargo test -p alpha-qa` (98 passed, 0 failed), Clippy with `-D warnings`, `cargo fmt --check` and the product-name gate (1,765 files), in one turn of the lock, 2026-12-17 11:51 to 11:53 UTC;
  - on this entry's commit: the provenance gate and the 31 quick gates.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** Since TASKS item 374 the kernel's SMAP stop has a stop line of its own, and a headless start ends about 3 s after such a line (TASKS item 338). E4's start therefore ends by itself within seconds. `E4_LIMIT`'s comment and the README's `machine` row, written for TASKS item 375, said that the start file's own 2 minutes without a new record line came first.

**What changed.** Both now say that the SMAP stop line comes first, with E4's 180 s kept as the upper bound. That bound still covers a start file without the stop line, as report 8's start by script showed when it ended after 124.9 s.

**What was checked first.** Lane D read alpha-qa's own code and README against the new behaviour. No check expects the firmware's lines after a loader refusal, or QEMU to end by itself. The loader's two closing lines carry no prefix, so they are neither the kernel's lines nor the loader's, and E3's and B5's checks hold. E4's last screen is the last reading before QEMU ends, taken every 250 ms, so a SMAP stop on the screen for about 3 s is read about a dozen times. Nothing failed, so only these words changed.
