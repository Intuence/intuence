# TASKS item 376: alpha-qa's page 1 fixture says "Use it only in QEMU."

- **Files:** `developer-tools/alpha-qa/tests/fixtures/page1.txt` (row 5), `developer-tools/alpha-qa/tests/real_run.rs` (its doc comment)
- **Authoring agent or contributor:** lane D (Claude Opus 5.5), 2026-12-17, in commit `e61e4d20`, merged into lane C's branch for TASKS items 373, 374 and 376 in `3eab3d29`. Lane C wrote this entry.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 376, worded by the HCI Architect session and accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** alpha-qa's tests passed, 98, on the development Mac, Rust 1.100.0, 2026-12-17, at `ea88313f`, among them `both_real_pages_read_as_the_screens_page_has_them`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The fixture is what one real start's page 1 gave, at `2d89ec5a`. Its row 5 is changed by hand to the new limit, so that it agrees with `docs/design/ALPHA_SCREENS.md`, which `both_real_pages_read_as_the_screens_page_has_them` holds it to. `real_run.rs` says the row is hand-made, for TASKS item 376, until report 9's real run replaces the fixture. Nothing else reads the fixture: alpha-qa's runs read the screens' page when they run.
