# TASKS item 425: alpha-qa has the other steps of J5, J9 and J26 (d)

- **Files:** `src/typed_rows.rs` (new); `src/typed_held.rs`, `src/typed_repeats.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** the USB HID Usage Tables' keyboard page, for the keys' numbers
- **Architecture decision:** ADR-0024, T12, for what the program does with these keys and for the words of its status line; ADR-0022,
  for the key events
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two turns of `cargo xtask exclusive` on 2026-12-24 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in throwaway copies of
  this tree, on the code as it is here
  - **The crate:** format and Clippy with `-D warnings` clean; 247 unit tests pass, 9 of them new
  - **Its conditions:** 234 changes, one at a time. 182 are those of the change before this one, as they were. 52 are new: 11 to the steps,
    4 to what has to follow them, 6 to a good start and its pictures, 6 to what is a failure, 8 to what is "not run", 9 to the key events
    of the program built for tests, 4 to a row made from its parts, 2 in a whole start with a made-up QEMU, and 2 to the words of the
    older rows. Each makes the test fail that is for it, with the words that were written down before
  - **Not tried:** a real QEMU with a key from this code
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none. QEMU's source was not read

## Narrative

**What it is for.** Three rows of Alpha 2's list are about keys that take something back or change nothing: Backspace in the empty field,
after letters and over a line's end (J5), Esc with nothing typed and after a word (J9), and the number pad while Num Lock is off, on a page
with room and on a full one (J26 (d)). Their held keys came with the change before this one. This change has the other steps: six starts,
each a list of keys with what the page has to do after them.

**A page that has to come back is compared with the one that stood before, to the last pixel.** So Backspace has to bring back the page
without the letter, and not just another page.

**The tool reads no words of the program.** Where the status line has to come, the row is for a person at best, and it names the pictures.
To show that the line has gone again, the tool needs the same page without it. So a start types a sign once and takes it back before the
line comes. These steps are not in the list's own words.

**A key that must change nothing looks the same as one that never arrived.** So a start that is about such keys needs the program built for
tests as well, which shows each key event. On the full page nearly every key is of that kind, and a program that hangs would look right. So
that start ends with keys that must change the page.

**A key that brings no new page is a failure only if a key before it had changed one.** Until then nobody knows whether keys reach the
program at all, and the row is "not run".

**A row is as good as its worst part,** and a part that is missing is "not run".

**What this does not show:**
- That a real QEMU takes these keys from this tool, or what a program does with them. The published Alpha 1 has no program to type into.
- How the key events of the program built for tests are read from a picture. That program doesn't exist yet.
- The rows themselves. No group runs these steps yet.
- A time limit for the start on the full page. Its 4,096 letters take about three and a half minutes for the keys alone, so it needs a
  longer one than the other starts have.
