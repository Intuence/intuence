# TASKS item 390: the start files say nothing that a terminal could act on, and give QEMU only files from their folder

- **Files:**
  - `src/start.sh`:
    - one filter, `plain`, is the first step of whatever says a part of the record or of QEMU's words. A line's end stays, one CR right before it goes, and every other byte that is no printable ASCII is a "?";
    - the person's home folder in QEMU's words is "~";
    - with a window, QEMU's standard output goes into `run/qemu-said.txt` too, and not to the terminal.
  - `src/start.cmd`: QEMU's words are said only where the record has no line of the system's or its loader's. Else its rows name the file that has them.
  - Both: every file that QEMU is given comes from the package's folder, a copy of its firmware's code in `run` too.
  - `src/launcher.rs`: the copy's name, and two tests that hold both files' text with planted copies.
  - `src/START-HERE.txt`: what to take out of `qemu-said.txt` before a report.
  - `tests/start_script.rs`: three tests that judge every byte that a start said.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rules for the filter are the Chief Security Architect's, and the new rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Chief Security Architect's answer on SF-47 (`csa-t390-sf47-qemu-text-answer-2026-12-23.md`, `f092e27e…`), and the HCI Architect's rows (`t390-qemu-error-row.md`, `171ef18d…`, and `t390-start-here-paths-sentence.md`, `9f514087…`), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place, and `start.cmd` by its text:
  - The crate's 134 tests passed on this commit's code, five more than before it (main log `d5698d41…`).
  - Eight planted faults in `start.sh`, one at a time, each caught by the tests and the lines that were named before the run: the filter hands on every byte; it keeps the CR before a line's end; the result's rows, or the loader's line, are read past it; a window's QEMU writes on the terminal; the home folder's name stays; a NUL reaches `awk`; and the firmware's code is not copied.
- **Known external firmware/data dependencies:** the copy in `run` is QEMU's own firmware file, made on the person's computer at each start. The package holds none of it.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** A program in the machine can write any byte to the record, and can cause lines among QEMU's words. The start files said parts of both. A terminal acts on some bytes: it can clear its screen, change its title or hide a row. `start.sh` filtered one line only.

**QEMU's text can hold lines that the guest causes, so it counts as the guest's.**

**The filter replaces the bytes before any other program sees them.** The Chief Security Architect's first order dropped the line's CR before that. Run on this Mac by that session, it lost a CR that stood before a NUL, and this order lost none, under `sh`, `dash` and `bash`. That session agreed to the change.

**Why `start.cmd` asks a question instead.** It has a filter for one line, a slow loop. For a whole file it has none, so it doesn't say the file where a program of ours may have run. There the home folder isn't replaced either, and START-HERE.txt tells the person to look for it.

**Limits:**
- QEMU can still name its own program or its own files, and those can lie below the person's folder. On Windows START-HERE.txt's rows are what protects the person's name there.
- If the record can't be written at all, `start.cmd` says QEMU's words as before.
- A person who prints the record or `run/qemu-said.txt` in a terminal has every byte of it. No text of the package tells them to, and a test holds that.
- The tests here plant the byte 0x9B alone for `start.sh`. On Windows only the character U+009B is planted, by `package-test`.
- `start.cmd` runs on Windows alone, so here it is held by its text.
