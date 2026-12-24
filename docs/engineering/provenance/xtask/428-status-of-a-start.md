# TASKS item 428: package-test holds a start's status to its record's result

- **Files:** `src/package_test.rs`:
  - a start that finished must end with the status of the result in its record, and not with 0 in every case;
  - after the loader's refusal in a window that is closed, the status is 1, and the start never says that nothing is wrong;
  - two planted records whose result is none of the system's good ones give 1;
  - the test of who hears that nothing is wrong names the new rows, each as a whole line.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rule for the status is the Founder session's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's rule under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1362 tests passed on this commit's code (main log `dfce9dc9…`).
  - `cargo xtask package-test` passed on this commit's code with QEMU 11.2.0, in 366 s (main log `73f14789…`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why not 0 for every start that finished.** On a slow computer a check can end as "not measured", and its result asks for a report. That start is right to end with 1, so the test asks the record.

**Limit:** what the result has to be is held elsewhere in this file, as before.
