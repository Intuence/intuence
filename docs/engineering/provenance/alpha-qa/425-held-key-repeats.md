# TASKS item 425: alpha-qa can make a held key repeat

- **Files:** `src/typed_repeats.rs` (new); `src/typed_held.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** the USB HID Usage Tables' keyboard page, for the three keys' numbers
- **Architecture decision:** ADR-0022, for what the kernel makes of a key that repeats; ADR-0024, for what the program does with it
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two turns of `cargo xtask exclusive` on 2026-12-24 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in throwaway copies of
  this tree, on the code as it is here
  - **The crate:** format and Clippy with `-D warnings` clean; 238 unit tests pass, 9 of them new
  - **Its conditions:** 182 changes, one at a time. 126 are those of the change before this one, as they were. 56 are new: 12 to the steps
    and their times, 32 to how the two starts are judged, 10 to how far a start came, and 2 in a whole start with a made-up QEMU. Each
    makes the test fail that is for it, with the words that were written down before
  - **What went wrong before that:** Clippy refused one long type in a test. Then one of the new tests failed, and its own expectation was
    wrong: it had the sentence on counting the letters in one case too few. The test was mended, one more change was added for that case,
    and the code outside the tests stayed as it was
  - **Not tried:** a real QEMU with a key from this code
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none. QEMU's source was not read

## Narrative

**What it is for.** Three rows of Alpha 2's list hold a key until it repeats: Backspace over a line of letters (J5), Esc after a word (J9),
and a digit of the number pad while Num Lock is off (J26 (d)). A keyboard sends such a key's code again and again. QEMU repeats no key that
this tool holds, so the tool sends the further presses itself: one press, half a second later twenty more, 33 ms apart, and then one
release.

**What was seen first.** In a look at QEMU 11.2.0 on 2026-12-24, by its own trace and without our system, a second press without a release
arrived as a press of its own, 21 times out of 21 (macOS 27.0.1, Apple M1 Max, the software processor, no window). A program made for that
look sent them, and not this code.

**The published program can't show that they were repeats.** It would look the same if the kernel had taken each for a new press. So these
rows are judged from two starts, one with the package's own program and one with a program built for tests that shows each key event. The
second is looked at while the key is still down, since it shows only the last event.

**New presses in place of repeats are a failure, and the row's words name the kernel.** That holds also if that start was cut short. It
needs a strip that says that no key was lost.

**One press alone shows nothing about our system:** no repeat came, and by itself that is "not run". If the package's page then has other
letters left than it should, the repeats may not have come there either. This tool compares pages and counts no letters, so the row asks
somebody to do it. Every other fault of the package stays a failure, and so does an end of either program under the held key.

**The number pad's row needs a person at best.** Its page has a line on Num Lock, and somebody has to read it.

**What this does not show:**
- That a real QEMU takes a key from this tool. The published Alpha 1 has no program to type into.
- That our kernel takes the later presses for repeats. The program built for tests has to show that, and it doesn't exist yet. Nothing
  reads its key events from a picture yet either.
- The three rows themselves. No group runs these steps yet.
- That the line on Num Lock comes with the first press. The tool looks only after the last repeat.
- That a real keyboard's repeats come through QEMU's own window. A person tries that.
