# TASKS item 444: the layer keeps no key that was taken, and prints no count of keys

- **Files:** `src/layer.rs` and `src/tests.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024, its threats, in the words of 2026-12-24
- **Source dependencies:** unchanged. The tests read `ui/typography/src/tests/public_types.rs` from
  that file, as those of `ui/controls` do
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  difference and the script before the run, 2026-12-24
- **Licensing status:** unchanged
- **Test evidence:** one run on a Mac, 2026-12-24, 16:37Z to 16:38Z, on this crate joined with the
  typing rules and `main`. All 22 host tests and the 3 examples in the documentation passed, and so
  did the 23 tests of `intuence-typing-rules`, one of which runs a page on this layer. Clippy passed
  on the host and for `x86_64-unknown-none`, with warnings as errors. All 56 planted faults were
  caught, each by the tests named for it beforehand, three of them new: a key that stays in the
  memory, a count that is printed, and a public type that nobody judged. The compiled library held
  each name that was asked for and its fence, and called nothing that isn't allowed. Four faults
  planted for that look were each named
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The Chief Security Architect, an AI session, read this crate again with the plan of the typing
program and found two points.

- **A key that was taken stayed in the layer's memory** until a later read wrote over its place. One
  key alone writes over the first place only. So up to 64 keys of an earlier read could stay there
  until the program ended. Now a key is taken out, and an empty one is left in its place.
- **`Read` printed how many keys one read had brought.** Its printed form was made by the compiler.
  It is written by hand now and leaves the number out.

A test names every public type of the crate, as in `ui/controls`. Whoever adds a type has to decide
what it can tell of what was typed.

**This doesn't empty everything.** The keys of the last read, up to 64, can still stay in other
places, such as the stack, until something else is written there.
