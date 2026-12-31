# TASKS item 448: file-program numbers its variables by a range that ends

- **Files:** `src/main.rs`: `writable`, `zip(1..=2 * NUMBERS as u64)` in place of `zip(1u64..)`, and `stack`,
  `wrapping_add(1)` in place of `+ 1`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 448, on the Founder session's word (owner items 440 and 615): a place where a
  program can panic is mended in the code, before anybody thinks of a list of allowed ones
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** none by another session yet. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** 2026-12-30, on one Mac with Rust 1.100.1: the check of TASKS item 448 found two places before the
  change and none after it. With the old lines put back it refused both
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The program came with TASKS item 247, after the check had been written and before it was on `main`. So the check met it for
the first time when it moved to the newest `main`.

**The first place** was `core`'s own. The program writes a number into each of its variables and reads it back, and it
numbered them with `1u64..`, a count that has no end. `core` checks that such a count doesn't overflow. Now the range ends
with the last variable. It has exactly one number for each, 1,536 in all, so no variable is left out. With a shorter one
`zip` would stop early, and the look at the rest would be gone without a word.

**The second** was the program's own: it counts the pages of stack that it has written to. The count can't come near the end
of 64 bits, so it wraps now where it would have stopped the program. What it is compared with is the same.

**What it changes elsewhere:** the program's file, so its signature and its hashes too, and with them both kernels, which
know the file by its content.
