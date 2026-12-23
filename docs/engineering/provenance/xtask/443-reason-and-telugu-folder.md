# TASKS item 443: package-test asks for the reason, and starts from a folder in Telugu

- **Files:**
  - `src/package_test.rs`:
    - the start with 64 MiB has to say the row for how it ended, and not only how much memory it was started with;
    - one planted record more, which has the loader's lines and none of the system's. The start file has to say the loader's last line, and never that the firmware did not start it;
    - the start with the changed memory runs a second time, from a folder whose name is in Telugu;
    - the count of the starts whose QEMU was made to quit takes `start.sh`'s row too. Only `start.cmd` leaves a file for it, so on macOS and Linux it would have said 0 whatever happened;
    - one new test, on the reason of the start with 64 MiB.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's points on the start files, under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1367 tests passed on this commit's code (`f8378885…`).
  - One planted fault, caught by the new test and the line that was named before the run: any words count as a reason.
  - `cargo xtask package-test` passed with QEMU 11.2.0, with the record and the second folder (`3584d596…`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was missing.** Nearly every ending of a changed start file says how much memory it was started with. So the start with 64 MiB passed also where it said no reason at all.

**Why a folder in Telugu.** `start.cmd` found its own line by the file's whole path, and a console of CI's Windows has no code page with these letters. It does not use that path any more, and this start holds it to that.

**Limits:**
- On macOS and Linux this folder's name was never a problem, so there the start shows only that it still is none.
- On Windows the record and the folder run in CI alone.
- No test makes the count find a row of `start.sh`'s, since the real QEMU has ended each time when it was asked to.
- What the old line of `start.cmd` did in such a folder was read and never run.
