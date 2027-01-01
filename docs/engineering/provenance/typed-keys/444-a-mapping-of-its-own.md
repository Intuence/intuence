# TASKS item 444: the program has a file of its own for the mapped display

- **Files:** new: `src/mapped.rs`. Changed: `src/main.rs` (the declaration of `mapped`, two steps of
  `Step` that nothing used, and the two calls of `write` in `alone`)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-26. The file is most of `tests/kernel/first-frame/src/mapped.rs` as it was, by Claude Code
  sessions (lanes A and B)
- **Applicable specifications:** unchanged
- **Architecture decision:** unchanged
- **Source dependencies:** none beyond the crate's own. `first-frame`'s file isn't compiled here any
  more
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  whole change before its first build, 2026-12-26
- **Licensing status:** unchanged
- **Test evidence:** two runs on a Mac, 2026-12-26, which passed. In each, Clippy passed for the
  userspace triple, with warnings as errors, and the program was built as a release. The first,
  04:59:27Z to 05:00:07Z, came before the change met TASKS item 462 on `main`. The second,
  18:41:05Z to 18:50:16Z, came after it, at commit 7ff916bf. Three routines of the compiler that
  end a program are in the file that it built. They belong to one sum of the program that is
  checked for running over, and the program had that sum before this change. The whole second run is
  in the entry `typing-program/444-the-program-and-its-twin.md`. **Not booted with this change
  yet.** Its boot proof has to pass before the change lands. *(2027-01-01: it has passed since, in
  `boot-alpha` on the change that lands.)* `cargo xtask unsafe-gate` gets its row
  for `src/mapped.rs` when the change lands. Until then the gate and one of xtask's tests name that
  file
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

This program and `first-frame` shared one file for the mapped display. `first-frame` uses
`intuence-lent-screen` now, and that library never reads the screen. This program has to read back
what it drew, to show that the screen was still its own. So the shared file stays with the one
program that needs it.

**It lost what only `first-frame` used:** the memory for a frame, and the change of red and blue.

**`unsafe` stands in `src/mapped.rs` alone,** in three blocks: the write, the read and the fence.
The program compiled all of them before as well, from the shared file.
