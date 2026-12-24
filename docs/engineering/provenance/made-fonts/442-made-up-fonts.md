# TASKS item 442: made-up fonts for the font reader's tests

- **Files:** `Cargo.toml` and `src/lib.rs`. The crate is new, and never ships.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** the pages that `intuence-font`'s entry of TASKS item 442 lists.
- **Architecture decision:** ADR-0024 X3 and X4.
- **Source dependencies:** none.
- **Toolchain requirements:** Rust 1.100.1, edition 2024, the host.
- **Code review:** the coordinating session's, one AI review, by reading, with drafts 3 to 5; drafts 6 to 9 don't change the crate. No person has reviewed it.
- **Licensing status:** MIT OR Apache-2.0, new code.
- **Test evidence:** the tests of `intuence-font` and of the fuzz harness's module `font`, whose fonts it writes. It has no tests of its own.
- **Known external firmware/data dependencies:** none. No drawing of a real font is in it.
- **Open-source references consulted (§3):** none.

## Narrative

The crate writes one small good font of nine drawings, and the parts from which the tests build their faulty ones. It writes the format and the reader reads it, and one session wrote both from the same pages. So a mistake in reading the pages could be in both, and no test here would show it. The release's own font, made by others, and the second reader of TASKS item 447 are what can show that. On 2026-12-23 this crate's fonts were the only ones that the reader had read. On 2026-12-24 it read the release's font too, outside the tree, and the second reader printed the same lines. A misreading that both share would still not show.

**It forbids `unsafe`.** The coordinating session added that line when the crate was made ready to land, on 2026-12-24. The crate held no `unsafe` before it either.
