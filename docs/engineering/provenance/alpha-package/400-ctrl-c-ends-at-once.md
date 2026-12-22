# TASKS item 400: after Ctrl+C and an answer of N, a start on Windows without a window ends at once

- **Files:**
  - `src/start.cmd`:
    - the half that watches the record leaves once this start's QEMU has ended: its number file was there and is gone, and the file of its errors, which Windows opens for writing once, can be opened again. It looks before it reads the record, and only where no file of an earlier start is left (`may_end`);
    - two rows, after the one that names Ctrl+C, say what Windows may then ask.
  - `src/START-HERE.txt`: three rows say the same.
  - `src/launcher.rs`: host tests alone, each with planted copies that it must catch:
    - `the_end_s_half_leaves_once_qemu_has_ended`, with five plants;
    - `both_texts_say_what_windows_may_ask_after_ctrl_c`, with one;
    - `only_a_start_with_a_window_waits_for_a_key`, with five: the file's one `pause` stands on the line that asks for a window, and there is no `set /p`, `choice` or `timeout`.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-22. The rows' words are the HCI Architect's, and the owner approved them on 2026-12-22.
- **Applicable specifications:** none. What `cmd.exe` does after Ctrl+C is shown by CI's Windows runs. What Microsoft's pages do not say about it is recorded as shown by CI, and not from memory.
- **Architecture decision:** none. Lane C2's plan of the fix (`t400-start2-fix-plan-v1.md`, `d1a1f94b…`), accepted with the Chief Security Architect's condition S1, which is `may_end`; the HCI Architect's words (`t400-ctrl-c-words-final.md`, `d3e2bbd7…`); the Chief Security Architect's LC2, which is the third host test. The Founder session's rulings are under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - On the development Mac, Rust 1.100.1, 2026-12-22: alpha-package's tests with the first two host tests, 111 passed, 0 failed (summary `87dec47a…`). `start.cmd` does not run there.
  - On CI, a control branch that is never merged, at `64fa3f4630337fdec6d384e2c925d4b1c4822508`: run 51016801894, two jobs on Windows Server 2025 with QEMU 11.1.0. Its `start.cmd` is this one byte for byte, git blob `d80adf48`. The narrative has the results.
  - The third host test's result stands in TASKS item 400's entry, since it is newer than that run.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** A start without a window has two halves joined by a pipe: one runs QEMU, and one watches the record. The watching half learned only from QEMU's status file that QEMU had ended. After Ctrl+C the other half stands at a question of Windows' own and writes no status until the watching half has ended. So after an answer of N the start went on for more than two minutes, as if QEMU still ran. It then said "QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.", which was not true: QEMU had ended.

**What it does now.** The watching half also looks for QEMU's own end. The number file alone would not do, since a QEMU that hangs may have taken it away already. So the half also asks Windows to open the file of QEMU's errors for writing, which Windows refuses while that file is open. Each condition only makes leaving rarer. Where one fails, the start behaves as before.

**What the run showed,** from the first answer to the end of the start, in the two jobs:

| Start | Time | What it said |
|---|---|---|
| N, on the file without the change | 139.9 s and 140.6 s | the row that was not true |
| N, on this file | 1.1 s and 1.2 s | "Stopped.", then "It had not finished." with the record's name, and status 130 |
| N, with a planted wait of about 10 s before QEMU's status is written | 10.2 s and 10.3 s | the same |

Nothing of a start still ran 5 seconds after it had ended.

**Both jobs were red, for one start alone.** In start 3 the probe counted one question where the round before had counted two. The terminal showed a second question that had lost its first letter: `Terminate batch job (Y/N)? erminate batch job (Y/N)? ^C`. No cursor movement stands before the short word. The cause is not known, and the changed file's timing cannot be ruled out. The Founder session accepted the round with this explained, and no job was run again to make it green.

**Limits:**
- No test in the tree types Ctrl+C into a Windows console yet. TASKS item 416 brings one.
- The run was on a server Windows, on GitHub's machines, in a console that a program held. No person has tried it in a window of their own.
- That the file of QEMU's errors stays closed to others while QEMU runs was shown on a local disk, not in a network folder. It is not known whether QEMU or the `cmd.exe` that started it keeps the file closed.
- A QEMU that is killed may leave its number file behind. Then the start behaves as before this change. That was judged by reading, and not tested.
- After Ctrl+C in the 15 seconds after "quit", the row that is not true can still come. TASKS item 415 has it.
