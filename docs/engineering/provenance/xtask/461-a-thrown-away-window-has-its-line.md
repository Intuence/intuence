# TASKS item 461: a boot fails if a window is thrown away without its line

- **Files:** `src/thrown_windows.rs` (new); `src/package_test.rs`: `WINDOW_FIGURES` and its test; `src/main.rs`: the module and the three calls
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-26 to 2026-12-28, from its plan of 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013, with the note of TASKS item 461; the item itself (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the whole change in the kernel and in xtask on 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** ten new host tests and one with the new line in it; thirteen planted faults, each caught by the tests that were named for it (2026-12-28, and again on 2026-12-30); two planted boots that the rule refuses (2026-12-28 and 2026-12-30); on the code that landed, 1,566 host tests of xtask (2026-12-30); `package-test` and the whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The rule holds that each window that was thrown away has its line, for its own run, with both counts above zero. It reads the kernel's words from the kernel's own type in its tests, and holds the line against every word by which a boot test, a start file, the package's test or the alpha's own tool knows a failure. It judges no other figure. Three places call it: the check that the ordinary kernel boots go through, the package's own start among them where its QEMU is the tested one, and two boots that have checks of their own. The other boots with checks of their own aren't held to it: TASKS item 461 names them.
