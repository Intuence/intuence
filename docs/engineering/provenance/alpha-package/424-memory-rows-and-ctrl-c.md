# TASKS item 424: start.sh names too little memory in two forms, and Ctrl+C in a window tells of the start

- **Files:**
  - `src/start.sh`:
    - the rows for too little memory come in two forms, for a system that stopped before it knew what it had and for one that stopped as its checks began. Each figure is said only where it has 1 to 4 digits;
    - where the start file gave all the memory it came with, the rows say that this should be enough, and ask for a report;
    - a start in a window is run and ended as a full screen is: QEMU runs behind the start file, which waits for it. After Ctrl+C or Ctrl+\ it ends QEMU, and gives the result with status 0, or "Stopped." and the reason with status 130. A second signal takes nothing away;
    - Ctrl+\ is caught without a window too.
  - `src/launcher.rs`: the two forms' words among the texts that both start files take from one place.
  - `src/contents.rs` and `tests/download_lines.rs`: the two new fields, in the tests' made-up texts.
  - `tests/start_script.rs`: the tests below, and a terminal of the tests' own, at which a control character is typed.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rows' words are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The HCI Architect's words (`t424-memory-and-ctrl-c-words.md`, `d516aae8…`), lane C2's plan (`t424-alpha2-start-files-plan-v2.md`, `e93df1c6…`) and its tables of tests (`t424-test-tables-v1.md`, `39ffb4b4…`), all accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, with a small program in QEMU's place. Most of the tests run in each of `/bin/sh`, `/bin/dash` and `/bin/bash` that the computer has, and some in `/bin/sh` alone:
  - The crate's 120 tests passed on this commit's code, four more than before it, and xtask's 1355 (main log `c85975f7…`).
  - Thirteen planted faults, one at a time, each caught by the test and the line that were named before the run (main log `010dddb4…`): one form's branch taken out, twice; a figure of any length, twice; another unit; the row on enough memory taken out, and put under a memory map that could not be used; the map's rows first; a window as it was before; a second signal that ends the start; Ctrl+\ not caught in a window, and without one; and the tests' own terminal without a shell in it.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.**

- **Too little memory had one form.** A system that stopped before its checks began named a memory map that it could not use. The start file then asked for a report on that, and never said that memory was short.
- **A start with 512 MiB that was short of memory** got the same rows as one whose start file a tester had changed, with nothing to do.
- **Ctrl+C in a window ended the start in silence.** The terminal had no word on the result or on the record. Ctrl+\ in a full screen, and without a window, left QEMU running.

**What it does now** is in `docs/design/ALPHA_SCREENS.md`, with every row.

**"Stopped." needs no mark of its own.** One was asked for with TASKS item 415, so that a test could tell the start file's word from the same word in the record. It isn't needed here: the tests look for a row that is "Stopped." and nothing else, and `start.sh` prints no line of the record without two spaces before it.

**Limits:**
- The tests have no real QEMU. `package-test` has one, in a later commit of the same pull request.
- No test opens a window. How a real window of GTK or SDL on Linux behaves after Ctrl+C is not shown.
- Nobody has tried the words with people.
