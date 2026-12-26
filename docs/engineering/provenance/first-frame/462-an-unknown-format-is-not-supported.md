# TASKS item 462: a pixel format that the program doesn't know is a display that it doesn't support

- **Files:** `tests/kernel/first-frame/src/main.rs`: how `known` reads the display's format
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** `docs/spec/VIDL.md` §4.2, changed with it; ADR-0021 G3
- **Architecture decision:** owner item 583; the Founder session's rulings of 2026-12-26 under owner items 440 and 615
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** its boot in `cargo xtask boot-test`, in which the kernel names one of the two formats
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The client now hands over a format without a name as unknown, where it refused the whole answer before. The program takes the two
formats that it knows, and ends with its code for a screen that it doesn't know for anything else.

No boot shows an unknown format, since the kernel has none to give. `vidl`'s host tests show what the client makes of one.
