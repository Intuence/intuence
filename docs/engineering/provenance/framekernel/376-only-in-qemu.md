# TASKS item 376: page 1's second limit says "Use it only in QEMU."

- **Files:** `framekernel/src/alpha_limits.txt` (line 16), `framekernel/src/alpha_page/first.txt` (row 5)
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none. The words are the HCI Architect session's (`t376-line16.md`, SHA-256 `5ebbba84…`), accepted by the Founder session under owner item 440.
- **Architecture decision:** none; TASKS item 376, through `docs/design/ALPHA_SCREENS.md` as its header requires.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, 2026-12-17:
  - `cargo xtask limits-gate`: the pages' five blocks of text are as `ALPHA_SCREENS.md` shows them;
  - alpha-qa's tests passed (98), among them `both_real_pages_read_as_the_screens_page_has_them`, with lane D's fixture (`e61e4d20`, merged in `3eab3d29`);
  - the product-name gate passed;
  - `cargo xtask check` passed (`369b8a80`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Page 1's second limit said "Use it only in a virtual machine.", where START-HERE.txt and the alpha test guide say QEMU since TASKS item 334. It now says "Use it only in QEMU. It has never fully started elsewhere.", which is word for word the guide's first rule. The second sentence stays: no start outside QEMU has fully started. The requirement rows S74-18 and S76-13 stay as they are. `ALPHA_SCREENS.md`'s page 1 changes with it, and gains a note saying why. The package's bytes change.
