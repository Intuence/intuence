# TASKS item 402: the package test shows the window's figures of a good start too

- **Files:** `src/package_test.rs`; and in `src/main.rs` one line and a comment of the host test for the sign of a slow host (TASKS item 404)
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** TASKS items 402 and 404
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (code, tests, tables and records) and the Founder session (design, code and records), each an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one new host test and one with a new line; with both items on the tree of `main` at `86070713`: 1,508 host tests of xtask, and `package-test` in 427 s, all passed (2026-12-26)
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The start with one processor prints its timer line, its workers' line and the kernel's new lines on the window, whether it passed or not. A host test holds that they are the kernel's own lines. The second host test shows that the new line on a processor short of its ticks is no sign of a slow host.
