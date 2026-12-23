# TASKS item 428: every refusal of the loader has rows, and ends a start without a window

- **Files:**
  - `src/launcher.rs`: the words by which the start files know the loader's refusals, and the parts of its two closing lines, which now end a start without a window as every stop line does; and a test that holds `start.cmd`'s text to them.
  - `src/start.sh` and `src/start.cmd`:
    - a processor without NX has the processor's rows;
    - a kernel that was refused, is missing or is not whole has one set of rows: unpack the ZIP file again;
    - any other refusal has rows that quote the loader's last own line.
  - `tests/start_script.rs`: each kind of refusal without a window, one whose reason no start file knows, and a processor without NX under KVM.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rows and their order are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The HCI Architect's rows (`t428-loader-refusal-rows.md`, `f648be12…`), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place, and `start.cmd` by its text:
  - The crate's 147 tests passed on this commit's code (main log `dfce9dc9…`).
  - Two planted faults, one at a time on the last of the five commits, each caught by the tests and the lines that were named before the run: the closing lines don't end a start without a window; and the rows for any other refusal are asked for before those on memory.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** The loader can refuse for 35 reasons, and the start files knew 9 of them by their words. After any other, a start without a window waited 2 minutes, and then said that nothing new had come.

**One line tells of them all.** The loader writes a closing line under every refusal. The start files look for that last, once they have looked for everything that has rows of its own. So a refusal that a later loader brings is told of from its first day.

**Limits:**
- Where the loader could not write its reason, the closing line has none above it, and the rows would quote an earlier line of the loader's. By reading, that needs a console that refuses one line and takes the next.
- A loader that is built for a real computer has other closing lines. No start file ever runs it.
- `start.cmd` runs on Windows alone, so here it is held by its text. `package-test` runs it in CI.
