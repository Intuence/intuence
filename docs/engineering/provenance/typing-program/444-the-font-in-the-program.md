# TASKS item 444: the release's font in the typing program

- **Files:** changed: `src/program.rs` (`FONT`)
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-31
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T2 (a) and (h), and its note of 2026-12-30 on where the font
  lies
- **Source dependencies:** unchanged. The program's file takes in
  `assets/fonts/noto-sans/NotoSans-Regular.ttf` (TASKS item 442) when it is compiled
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged for the source. The built program holds the font, which is under
  the SIL Open Font License 1.1. Its licence lies beside it, as `OFL.txt`
- **Test evidence:** its tests are in the entry `intuence-typing-rules/444-tests-with-the-program-font.md`.
  In the typed starts of 2026-12-31 and 2027-01-01 the page on QEMU's screen was, pixel for pixel, the
  one that the program's own library draws with this font (the entry
  `xtask/444-a-typed-start-and-the-open-record.md`). And a person read the page on one Mac on
  2027-01-01 and found the letters clear
- **Known external firmware/data dependencies:** Noto Sans Regular, version 2.015, unchanged, with
  the SHA-256 that `docs/engineering/DATA_AND_FONT_INVENTORY.md` has
- **Open-source references consulted (§3):** none

## Narrative

Until this change the program had no font, so it ended at once with the code for a page that it
can't build. Now the font's file is a part of the program's own file, byte for byte. So the
program's signature covers it, and nobody has to find a font when the program starts.

**The program reads its font before it asks what the screen is.** With a font that it can't use it
ends with code 4: it has not asked for the screen's shape, not mapped it and drawn nothing on it.
The kernel takes the screen and the keyboard back as after any end, and its line says "ended by a
fault: an error of its own".

The twin for tests has the same font, by the same line.
