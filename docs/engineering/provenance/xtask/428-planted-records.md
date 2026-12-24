# TASKS item 428: package-test plants a second result, a stop after the checks, and two refusals

- **Files:**
  - `src/package_test.rs`:
    - five planted records more: a stop after the checks' last line; a second result after that line, each way round; a refusal of the loader's that has no rows of its own; and one that found no kernel. The last two must end by the closing line, long before the record's quiet would end them;
    - a real start that finished may have none of the lines that end a start in its record;
    - two tests of these rules.
  - `docs/design/ALPHA_SCREENS.md`: the status, the rows of TASKS item 428, and the loader's closing lines.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's rule for the status under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1366 tests passed on this commit's code (main log `dfce9dc9…`).
  - One planted fault, caught by the test and the lines that were named before the run: any status is taken for any result.
  - `cargo xtask package-test` passed on this commit's code with QEMU 11.2.0, in 346 s, with each of the five records (main log `73f14789…`). The two refusals ended after 3.4 s.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why a finished record may have no stop line.** The start files say no result where one stands after the checks' last line. If a good start wrote a line that only looks like one, its result would be gone. So every real start in `package-test` is held to that.

**Limit:** on Windows the five records run in CI alone.
