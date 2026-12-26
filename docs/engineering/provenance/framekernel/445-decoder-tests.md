# TASKS item 445: the keyboard decoder's tests type through the layout machine

- **Files:** `src/ps2/tests.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6, 2026-12-23
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0024 T11
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read every file of the change before its
  first run, and each later difference before the run that tested it, 2026-12-23
- **Licensing status:** unchanged
- **Test evidence:** one turn on a Mac, 2026-12-23, 21:12Z to 21:21Z: the decoder's 12 tests passed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The tests used `to_char` of `intuence-keys`, which is gone, so they now type through that crate's `Keyboard`. No code of the
kernel itself changed.
