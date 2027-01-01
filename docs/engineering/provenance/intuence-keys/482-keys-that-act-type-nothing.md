# TASKS item 482: Esc and Backspace type nothing in any layout

- **Files:** `src/lib.rs` (one line, and two comments); `src/tests.rs` (one test and its layout)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2027-01-01
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0024 T7: what these keys do is the same in every layout
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the whole change. Lane D,
  an AI session, had found the gap by reading. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on a Mac, 2027-01-01, on the files as this commit has them: the formatter,
  Clippy on the host and for `x86_64-unknown-none` with warnings as errors, the crate's 20 tests,
  and the 54 tests and five examples of `intuence-controls`, which uses it. With the new line taken
  out again, one of the 20 tests fails, the new one, and it names Esc. The judge of the fuzz target
  `keys_layout` catches it too. `cargo xtask check` passed whole on that Mac on the last commit of
  this pull request, before it was pushed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

A layout is a table, and a table could have words for Esc or for Backspace. Then the key would have
typed them, beside doing its own work. Tab, the arrows and the two locks typed nothing already,
whatever a table says. Now Esc and Backspace don't either.

**No layout of ours has such words,** so nothing that a person can type today changes. The US
layout's own test holds its table. The gap would have opened with a later layout that has a mistake.

The new test has a layout with words for all nine of these keys, alone, with Shift and with the
right Alt key. An ordinary key in the same layout still types.
