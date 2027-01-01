# TASKS item 444: the tests with the release's font are in every run

- **Files:** changed: `src/tests/release_font.rs` and `tests/program.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-31
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T2 (a) and (h), T9 and T12
- **Source dependencies:** unchanged. The tests read
  `assets/fonts/noto-sans/NotoSans-Regular.ttf` (TASKS item 442)
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  change and its planted faults before their first run, 2026-12-31
- **Licensing status:** unchanged
- **Test evidence:** one turn on a Mac, 2026-12-31, 19:45Z to 19:47Z, on a draft of this change
  whose files of this crate, of the program, of the controls and of the text engine are the ones
  that land. The formatter passed, and Clippy on the host and, for the library, on
  `x86_64-unknown-none`, with warnings as errors. All 50 host tests passed, 32 of the library and
  18 in `tests/program.rs`. Three planted faults were caught, each by the tests named for it
  beforehand: the program has another file as its font, the program lays its page out from the
  right, and the tests have another file. On 2027-01-01 all 50 passed once more, on the code as it
  lands. The whole `cargo xtask check` ran on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** Noto Sans Regular, version 2.015, for the tests
  alone. They know it by its SHA-256
- **Open-source references consulted (§3):** none

## Narrative

**Four tests that an ordinary run left out are in every run now.** They ask whether every letter
that can be typed is whole and leaves nothing behind, whether every word of the page is whole,
whether the page fits on each screen, and whether the most costly line takes no more than half of
the steps that the engine allows. They waited for the font, and it lies in the tree since TASKS
item 442. With any other file they fail.

**Two tests are new,** both in `tests/program.rs`:

- The program's font is the release's, by its SHA-256.
- The program runs with its own font from its start until a second Esc ends it, on three screens.
  Each of its three pictures is compared, pixel for pixel, with one that is drawn without the
  program: by the page's own calls, into a picture in memory. A tool that compares the real screen
  with what it should be can draw its pictures in the same way.

**What the second one can't show:** a fault in the page, in the controls or in the text engine,
since both pictures come from them. It shows that the program adds nothing and leaves nothing out.

One test of a start that fails used the program's font as a bad one, while it was empty. It has an
empty file of its own now.
