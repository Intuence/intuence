# TASKS item 444: alpha-qa judges five starts without a window (row K8)

- **Files:** `src/no_window.rs` (new); `src/program_lines.rs`, `src/options.rs`, `src/start.rs`, `src/groups.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024, T12. The row's words are the Founder session's, of 2027-01-01, under owner items 440 and 615
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read the commit whole on 2027-01-01, by reading alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2027-01-01 on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`,
  on a draft with the same judge. What ran on the commit itself stands in its pull request
  - **16:07Z to 16:08Z:** format and Clippy with `-D warnings` clean; 373 tests of the library and 9 in `tests/` passed
  - **16:09Z to 16:11Z:** 8 planted faults, one at a time, each caught by the test named beforehand, with words that no other fault left.
    The first five are those that the Founder session named. The 373 tests passed before and after them
  - **16:11Z to 16:17Z, a real package** from the head of pull request 716 (021217f5): K8 passed. Each of the five starts ended by itself
    with status 0, and all said the same. In all five the program had started, and no record ended in the middle of a line
  - **16:48Z to 17:10Z, in the last form:** 374 tests of the library, the 8 faults once more, and K8 passed again on the same package.
    `444-three-things-without-a-window.md` has those turns
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** The kernel doesn't know whether a start has a window. So it starts the typing program behind the checks' last line in
each of them, and the start file ends one without a window at that line. The program can begin there for a moment.

**What the row asks.** Five starts without a window, in the tool's group `nowindow`. Each has to end by itself with status 0, and all five
have to say the same in the terminal, letter for letter. Behind the checks' last line stands either nothing or the one line that the
program started: nothing on its end, and nothing else. The tool ends none of them before its limit. What stands there is never quoted.

**What it doesn't do yet.** K8 has two other parts: starts whose record was written by hand, and a package without the program's file. Both
are rows of their own, and say "not run".

**Limits.** The start file ends the machine in the very moment in which that line may be written. So a record could end in the middle of
it. The row fails then, and somebody reads the record's last bytes before anything else is concluded. The tool doesn't guess there.
