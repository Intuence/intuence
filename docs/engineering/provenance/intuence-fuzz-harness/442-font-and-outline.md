# TASKS item 442: the harness for the font's reader and the filler

- **Files:** `src/font.rs` and `examples/seeds_fonts.rs`, new; `src/lib.rs` (the module and its line in the head); `Cargo.toml`.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** the pages that `intuence-font`'s entry of TASKS item 442 lists.
- **Architecture decision:** ADR-0024 X4.
- **Source dependencies:** `intuence-font`, `intuence-outline` and `made-fonts` are added.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading, with drafts 3 to 5; draft 6 doesn't change these files. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** four host tests, with six controls on the judges.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Any bytes are opened as a font, a fixed text is set in it, and its drawings are filled. Any lines and curves are filled by themselves. The head of `src/font.rs` names what each run is judged by, T1 to T4 and O1 to O3.

**What ran,** in the turn that `intuence-font`'s entry of TASKS item 442 names. The four tests passed, with all others of the harness, and the six controls were each caught by the test named for it, with the words named for it.
