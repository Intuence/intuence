# TASKS item 444: the program asks and draws by the shared library for a lent screen

- **Files:** changed: `Cargo.toml`, `src/main.rs` (`draw`; `known` is gone, and `shape` is declared)
  and `src/mapped.rs` (`map` and `screen`; its own `Screen` is gone)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-26
- **Applicable specifications:** unchanged
- **Architecture decision:** unchanged, and ADR-0024 T10
- **Source dependencies:** `intuence-lent-screen` is new. The program compiles the typing program's
  `desktop/typing-program/src/shape.rs`, by its path. `map` and `screen` stand word for word in
  `desktop/typing-program/src/mapped.rs` too
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  whole change before its first build, 2026-12-26
- **Licensing status:** unchanged
- **Test evidence:** two runs on a Mac, 2026-12-26, which passed. In each, Clippy passed for the
  userspace triple, with warnings as errors, and the program was built as a release. All tests of
  `desktop/typing/tests/program.rs` passed, the one that compares the two files among them, and it
  caught the one planted fault for this program: a mapping of another part of the screen. The
  first, 04:59:27Z to 05:00:07Z, came before the change met TASKS item 462 on `main` and before
  `shape.rs`; there were 15 tests then. The second, 18:41:05Z to 18:50:16Z, came after both, at
  commit 7ff916bf, with 16 tests. No routine of the compiler that ends a program is in the file
  that it built. Three of xtask's tests fail with this change until it lands, since `package.yml`
  gets its lines for what the program is built from then. The whole second run is in the entry
  `typing-program/444-the-program-and-its-twin.md`. **Not booted with this change yet.** Its boot
  proof "first frame" has to pass before the change lands. *(2027-01-01: it has passed since, in
  `boot-alpha` on the change that lands.)*
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Whether a program can draw on a screen, the order of its colours, the copy and the fence after it
were first written here. They are in `intuence-lent-screen` now, with tests on the development
computer, and this program uses them. So its boot proof tests what the programs use that a person
sees.

**A format that the program doesn't know** still ends it with the code for such a screen, as TASKS
item 462 made it. Both this program and the typing program read the kernel's answer by the same
file, `shape.rs`. A test in `desktop/typing/tests/program.rs` holds that such a format comes out of
that file as a screen that nothing can be drawn on. The test goes that far and no further: it
doesn't run this program. The line that makes the exit code of it here,
`Form::of(…).ok_or(UNKNOWN_SCREEN)`, was read and not tested. No planted fault is owed for it.

**One more screen is refused:** one without width or height. It was refused before as well, a few
steps later and with the same exit code.

**`unsafe`** stays in `src/mapped.rs`, in two blocks in place of four: the frame's memory, and the
mapped display, which goes to `intuence-lent-screen` there. A test in
`desktop/typing/tests/program.rs` holds that `map` and `screen` are the typing program's, word for
word.

`typed-keys` compiled this program's `src/mapped.rs` until now. It has a file of its own instead.
