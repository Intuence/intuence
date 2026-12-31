# TASKS item 473: the test of start.sh's own process no longer asks how long `rm` takes

- **Files:** `src/start_file.rs`: the test of a planted start file under `script`, and what it needs
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, on a draft of this change with
  the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 305 tests, 296 of the library and 9 of `tests/`, and Clippy had no
    complaint. One older test changed. It asks for more in four things and for less in one, which the narrative names.
  - **Beside a copy of the test as it was:** three rows, from 08:19:30Z to 08:28:57Z, each right after 37 newly linked test programs. The
    changed test was green in 3 of 3, and ended before the copy. The copy was red in 3 of 3: its start had not ended after 5020, 5021 and
    5004 ms. No other test was red. A plain `date` took 4 to 5 ms right after each.
  - **Planted faults:** nine, each caught with its own words. The signal goes to the whole group; the start file ends without ending its
    child, ends with 1, ignores the signal, takes 8 s for its last step, leaves its file, or writes no mark; the control does its last step;
    the stand-in for QEMU never says that it takes signals.
  - **The library whole** was green before and after, 296 tests
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** The test sends SIGINT to a stand-in for `start.sh` and gives it 5 s to end. The stand-in's last command was `rm`, as
`start.sh`'s is. On the development Mac a script of the development tools stands before `rm`. Right after many new test programs that
script took longer than the 5 s to begin, or `rm` after it did. The stand-in had done its work each time, and the test was red.

**What was measured** on 2026-12-31, in three rounds of five rows, each row right after 37 newly linked test programs. A stand-in whose
last step was one program of the system ended within 4 ms, three times. One whose last step was a script and then a program hadn't ended
after 5 s, three times, with `rm` in it or without. So nothing is special about `rm`. No cause is shown by it: why a script is slow to
begin there isn't known.

**What the test asks now.** All that it is for, within the same 5 s: the start file's own process is found by the tool's real checks,
SIGINT goes to it alone, it ends its child itself and ends with 0, and the child never gets SIGINT. Four looks are new: its last step began
with 0; `run/process` is gone at the end; its child ended on SIGTERM; and the control, which ignores SIGINT, never came to its last step.
The stand-in's last step takes the file away by `mv`, one program of the system. Nothing is deleted there: the test takes its whole folder
away at its end, as before.

**What it no longer asks:** that `rm` as the last command ends within the 5 s. It asked that only because the stand-in had the same line.
The real `start.sh` with its real `rm` is still looked at in two places. The tool notes for every real start how long its end took, and
`tests/start_script.rs` of `alpha-package` starts the real file, looks that `run/process` is gone, and gives each start 30 s.

**What can't be asked** on a computer where a script stands before `rm`, right after many new programs: that a start ends within 5 s.

**The stand-in for QEMU says when it takes signals,** by a file, and the test waits for that before it sends one. Until then a SIGTERM could
have ended it before it had its own handling, and then the new look at it would be red for no fault.
