# TASKS item 429: the start files name each check that was not checked, and ask for a new start or a report

- **Files:**
  - `src/start.sh` and `src/start.cmd`:
    - each check of the record that was not checked has a row, with the reason that the record gives;
    - under the keyboard's, two rows say what to do, if the result asks for a new start;
    - without a window the result's "Please start it again." becomes "Please report it.", and three rows under the keyboard's check say why;
  - `src/launcher.rs`: the five texts that the files are filled with, and the tests of `start.cmd`'s text;
  - `tests/start_script.rs`: `start.sh` run on records with such lines, with a window and without one;
  - `src/contents.rs` and `tests/download_lines.rs`: the made-up texts of their tests.
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26. The rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** ADR-0013's Amendment 7, F5.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** the crate's host tests, and `cargo xtask package-test`, which starts `start.sh` on planted records.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The kernel can't know whether there is a window. The start file does, so the choice between a new start and a report is made there: without
a window nobody can have pressed a key, and keys that came all the same are a fault.

**The keyboard's line is known by its whole text,** which the package's builder takes from the kernel's own words. The network card's has
nothing under it, as on the page.

**The status** stays as it was: 1 for every result but the two good ones, and neither of these is one.

**`start.cmd` has not been run on a Mac.** There its text alone is held, against `start.sh`'s and with planted copies. It runs in CI's
Windows job.
