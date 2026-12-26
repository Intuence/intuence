# TASKS item 425: alpha-qa types through QEMU's own monitor

- **Files:** `src/keys.rs` (new); `src/lib.rs`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** the USB HID Usage Tables' keyboard page, for each key's number
- **Architecture decision:** ADR-0022, I3, for the numbers that a program gets
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in a throwaway
  copy of this tree that had the search for typed text and the two changes of TASKS item 425's next commits too, on the code as it is
  here. It started no machine
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 191 unit tests pass, 15 of them for the keys
  - **Its conditions:** 26 changes, one at a time. Each makes the test fail that is for it, with the words that were written down
    before
  - **Not tried:** a real machine. Every answer of the monitor in these tests is made up, since no kept file has a real one to
    `sendkey`. If the real one looks different, every key is "not run", and never a pass
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none. QEMU's source was not read

## Narrative

**What it is for.** The tests of the typing program need keys that come the same way each time. `sendkey` presses a key of the
machine's own keyboard. QEMU's window, the computer's keyboard and its layout have no part in it, so a result says "typed through
QEMU's control line". The tests of those three stay with a person.

**A key counts as taken only if QEMU says nothing about it.** Any word back means that it was refused. No answer in time means that
nobody knows. In both cases the test is "not run", and no later key is sent, since a text with a hole in it would be judged as if it
were whole.

**"Taken" is not "arrived".** QEMU may drop a key without a word. So no test passes on this count alone.

**The first key's time is from before it was sent,** and not from QEMU's answer. The search for typed text holds its first look at the
folder against that time, and a key that got no answer may still have been pressed.

**What was typed is private.** A result names a key by its number. The names stand in the key log, which is never written into the
package's folder: the search for typed text would find the tool's own file there.

**What this does not show:**
- That QEMU's name for a key belongs to that key. The names are from the author's own knowledge. QEMU refuses one that it doesn't
  have, but one that belongs to another key shows only where a program tells what arrived.
- After an answer that didn't come, the same connection can't be used for a judgment. Whoever joins this with a start has to connect
  anew.
- The key with the menu on it is left out.
