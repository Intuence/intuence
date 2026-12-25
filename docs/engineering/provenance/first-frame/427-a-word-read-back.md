# TASKS item 427: a word of the display can be read back

- **Files:** `tests/kernel/first-frame/src/mapped.rs`: `Screen::read`, new, and the comments, which now speak of two programs
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0021's Amendment 1, for the display's memory; ADR-0022's Amendment 2, for the program that uses it
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read it before its run, 2026-12-25. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask boot-typed-keys`, in which `typed-keys` reads back what it drew
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`typed-keys` compiles this file too, for the display's mapping alone. So there is one copy of its `unsafe`, and one file to review.
The gate's list goes by file, so it needs no new line; its reason now names both programs.

**`unsafe`:** one new block, a volatile read of one word of the display. Its place is checked against the mapping's length first, as the
write's is, the mapping was asked for with reading, and the read gives out no reference. Once the display is taken back, the access ends
the program with a page fault, and nothing else lies there, since neither program maps anything after the display.

`first-frame` itself reads nothing back and calls nothing new.
