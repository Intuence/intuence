# TASKS item 425: alpha-qa can hold a key down while others come

- **Files:** `src/events.rs`, `src/typed_held.rs`, `tests/fixtures/sendkey-answers.txt` (new); `src/keys.rs`, `src/shim.rs`, `src/start.rs`,
  `src/typed_start.rs`, `src/typed_twin.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** QEMU 11.2.0's own help and manual, for the two control lines and their commands; the USB HID Usage Tables'
  keyboard page, for the letter's number
- **Architecture decision:** ADR-0024, for the program and for how it's left; ADR-0022, for the modifier keys that an event names
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged. The fixture holds three answers that QEMU gave to this tool's own commands
- **Test evidence:** two turns of `cargo xtask exclusive` on 2026-12-24 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in throwaway copies of
  this tree, on the code as it is here
  - **The crate:** format and Clippy with `-D warnings` clean; 229 unit tests pass, 19 of them new
  - **Its conditions:** 126 changes, one at a time. 71 are those of the change before this one, five of them in a new form. 55 are new:
    30 to how J22 (c) goes and is judged, 11 to the second control line, 6 to the keys, 5 to the steps of a typed start and 3 to QEMU's
    command line. Each makes the test fail that is for it, with the words that were written down before
  - **One real run,** on the published Alpha 1 (`22b4106f…`) with QEMU 11.2.0, in 5 starts without a window. Its counts are for no
    report. Every status and every row came out as in the last run on this file. That file has no program to type into, so its seven
    typing rows were "not run" with the missing line named, and the key log was empty
  - **What went wrong before that:** nothing in these two turns. An earlier draft held the key with `sendkey`. The look below showed
    that this can't work, so that draft was put aside before it was ever compiled
  - **Not tried:** a real QEMU with a key from this code, by either line
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none. QEMU's source was not read

## Narrative

**What it is for.** J22 (c) asks whether somebody whose Control or Alt key is stuck can still leave the program. So one key has to stay
down while others come. QEMU's `sendkey` can't do that: while it holds a key, every other one waits.

**What was seen first.** A look at QEMU 11.2.0 on 2026-12-24, by its own trace and without our system, showed how both of its control lines
behave (macOS 27.0.1, Apple M1 Max, the software processor, no window):

- `sendkey` answers at once. The answer means that the key is in a queue, and not that it was pressed.
- It lets a key go after the time that it was given, and takes the next one after the same time again.
- Without a time it held a key for about 10 ms, where its help says 100.
- The command `input-send-event` of the second line lets other keys through while one is held. QEMU doesn't let the held key go when that
  line closes.

**`sendkey` always gets a time now, and the next key waits until the queue is empty.** Nothing on the control line says when that is. So the
tool waits twice the held time after the answer, and 10 ms more. **That rule was seen with QEMU 11.2.0 alone.** If the tool is ever used
with another version, the trace is looked at again.

**A key on the second line is remembered before it goes out.** One without an answer counts as down, and one that QEMU refused doesn't.
After a lost answer the line is closed and opened anew, so a late answer can't count for the next key.

**The tool lets the key go itself.** `start` does it after the watch and before QEMU is asked to quit, whether the program ended, a step
failed or the time was over. Tests show those three with a made-up QEMU. **The way out by an error of the tool itself is shown only in
parts:** the second line's value lets its keys go when it is dropped, and a test has that. That such an error drops it before QEMU is asked
to quit is read in `start.rs`, and no test has it.

**Only a start that holds a key gets the second line.** Every other start has the command line that it had.

**J22 (c) is judged from two starts,** one with the package's own program and one with a program built for tests that shows each key event.
It passes only if both show it. In the package's program a letter that is missing looks the same whether the key was held or the letter never
came.

**`sendkey`'s made-up answers had a form that QEMU doesn't use:** steps back after the last letter. In 169 real answers there are none.
The made-up ones have the real form now, and three real answers are kept beside them.

**What this does not show:**
- That a real QEMU takes a key from this tool, by either line. The published Alpha 1 has no program to type into.
- J22 (c) itself. No group runs it yet: the test program doesn't exist, and nothing reads its key events from a picture yet.
- That both starts went at the same pace. The row gives both times, and no limit is set before good starts have been measured.
- That a key can get stuck on a real keyboard. A person tries that in QEMU's own window.
