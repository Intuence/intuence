# TASKS item 428: a start's status is its result's, and a window that closed early says so

- **Files:**
  - `src/start.sh` and `src/start.cmd`:
    - the status is 0 only for a whole result that asks for nothing, 130 exactly where the start file says "Stopped." and there is no result, and 1 for everything else;
    - `start.sh` says "Stopped." and that the system was not started wherever it is stopped before its machine runs, and not only at the full screen's question;
    - the result, and each line under it, is the first in the record that begins so, before the checks' last line;
    - a window that is gone before the result has rows of its own, which say first that nothing is wrong if the person only wanted to leave; `start.sh` has a second set for Ctrl+C there;
    - a start without a window that is stopped before it has written anything says that there is no record yet, and not that its record says how far it came;
    - a system that stopped after its checks had finished has no result, and rows that say so.
  - `src/launcher.rs`: three tests that hold `start.cmd`'s text to the same, with planted copies.
  - `tests/start_script.rs`: seven new tests, and the status in every older one that ends without a result.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rule for the status is the Founder session's, and the rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's rule, and the HCI Architect's rows (`t424-window-closed-early-rows.md`, `f4bb1eee…`, and `t425-program-end-rows.md`, `b8eb1c67…`, number 3), accepted by that session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place, and `start.cmd` by its text:
  - The crate's 145 tests passed on this commit's code (main log `dfce9dc9…`).
  - Nine planted faults in `start.sh`, one at a time on the last of the five commits, each caught by the tests and the lines that were named before the run: 0 for every whole result; 0 in a window without one; 1 for a failure that was expected; 1 for a late timer; 130 also after a result; 130 without a word before the machine runs; the last result counts; a stop after the checks is not looked for; and one kind of stop has no rows.
  - The sixth of these faults failed at each of the three places where a start is stopped before its machine: while its files are checked, while QEMU says its version, and right before the machine. Each place has a test of its own, so one run shows all three. In each it shows the first way to stop, in the first shell, since a test ends at its first failure.
  - One more planted fault, the sixteenth of this item, alone and on this commit's code: `start.sh`'s old row for an empty record. The case for it in `ctrl_c_without_a_window_says_why_if_the_record_does` failed at the line that was named before the run, in each of the three shells, with the old row. Without the fault the test passed there (main log `ceae1848…`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** A start gave 0 for a result that asks for a report, and for a window that closed before any result. A script, or a person who looks at the status, took either for a good start.

**The start files know what is good, and not what is bad.** Two results are good. So one that is cut, one that a later system brings, and none at all give 1 without a change here.

**Why the first result.** A program of the person's can run after the checks' last line, and can write to the record. Before, the last line that looked like a result counted.

**"Nothing is wrong" stands only where the record gives no reason.** The HCI Architect asked for this test above all others. It gives a start each line after which the system or its loader doesn't go on, in a window that is gone.

**A start that is stopped before its machine.** One function says so, from the first lines of `start.sh` on, in place of two traps that gave 130 without a word. The traps after the machine's start are as they were: each of the two ways to run it sets its own before QEMU begins, and ignores a second signal once QEMU has ended.

**Limits:**
- When the terminal closes, or another program ends the start, nobody may be there to read the words. What counts there is the status.
- Those two signals are tried while QEMU says its version, and the second also right before the machine. While the files are checked, only the two keys are.
- The case of the empty record stops the start with SIGTERM, not with the keys. Both go through the same trap.
- A signal in the moment before `start.sh` has set its first trap ends the shell itself, without a word.
- On Windows, `cmd.exe` asks its own question after Ctrl+C. If the person answers Yes, it ends the file with a status of its own.
- `start.cmd` runs on Windows alone, so here it is held by its text. `package-test` runs it in CI, but does not look for its row for an empty record. That row is held by its text alone.
- A window that a person sees was not part of these tests.
