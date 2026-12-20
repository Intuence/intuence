# TASKS item 387: full screen keeps the machine's shape, so a wider screen shows black bands at the sides

- **Files:**
  - `src/start.sh`: one row in the cocoa case, between "To see it fill your screen, …" and the green button's row.
  - `src/START-HERE.txt`: step 3, the same sentence, reflowed, its widest line 78 columns.
  - `tests/start_script.rs`: the Mac's rows, with the new one.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20, from lane C's plan.
- **Applicable specifications:** none. The words are the HCI Architect session's: the bands (`t387-bands-words.md`, `3f6095ea…`, its (A)), accepted by the Founder session.
- **Architecture decision:** none; TASKS item 387, on lane C's plan `t385-t387-plan-lane-c.md` (`44cb9a22…`), (a) on its four questions and 387's words (A), under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-20: lane C2's turn c3-test at C3 `364f9161` (summary `252487ef…`), alpha-package's tests, 109 passed, 0 failed, `start_script.rs`'s Mac rows among them; package-test and the product-name gate passed. No usability test has been run with the words.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

In the owner's step 3 (TASKS item 258), full screen on a 16:9 display left black bands at the left and right: the picture is 1280 by 800, 16:10, and QEMU zooms it to fit. The three places that say how to fill a Mac's screen now say so, in the HCI Architect's words: "It keeps its shape, so a wider screen, such as 16:9, shows black bands at the sides." Those are `start.sh`'s rows in a window on a Mac, START-HERE's step 3, and `docs/ALPHA_TEST_GUIDE.md`. `docs/design/ALPHA_SCREENS.md` records the row with the others. "Press Enter, and it fills your screen." and the usage line "on a Mac, over the whole screen" stay as they are, as the HCI Architect ruled: full screen covers the whole screen, bands included.

The guide also gains the HCI Architect's block on three results from a slow computer, or from one that is itself a virtual machine (`t387-slow-computer-words.md`, `02820852…`), word for word. That is a document change only, outside this crate.
