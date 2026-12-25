# TASKS item 390: package-test judges every byte that a start said, and a real QEMU that fails

- **Files:**
  - `src/package_test.rs`:
    - whatever a planted record has, what the start said may hold no byte but printable ASCII and line ends;
    - every planted line now has the characters that a terminal could act on, on macOS and Linux as on Windows, and two more: ESC with a window's title, and U+009B;
    - the real QEMU is made to fail, with ESC in its words, and three controls;
    - the copy of QEMU's firmware may hold the name of another computer's home folder, and no other file may.
  - `src/package.rs`: the test that every mark which a start file looks for is printable ASCII, and the test that no text of the package has a person print the record or QEMU's words.
  - `docs/design/ALPHA_SCREENS.md`: the rows of a QEMU that fails.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Chief Security Architect's answer on SF-47 (`csa-t390-sf47-qemu-text-answer-2026-12-23.md`, `f092e27e…`, section 5), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1362 tests passed on this commit's code, four more than before it (main log `d5698d41…`).
  - `cargo xtask package-test` passed with QEMU 11.2.0 (343 s, with the build; main log `b79cd207…`), with its controls: without the filter ESC came through, in QEMU's words and in the record's last line; and a firmware file in the home folder was found in QEMU's words.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**How the real QEMU fails.** The start file is given a firmware file that is not there. QEMU ends at once, and its error repeats that name. So a name with ESC in it plants the byte, and no program has to stand in for QEMU on Windows.

**Why the firmware's copy is let off one mark.** `package-test` looks in every file of `run` for a folder of people's homes. QEMU's firmware file holds such a folder of whoever built it. It is QEMU's file byte for byte, so only that mark is left out, and only for that file. This computer's own folders are still looked for there.

**Limits:**
- On Windows the rows of a failing QEMU and their controls run in CI alone.
- The byte 0x9B alone is not planted here, since a planted record is text.
- **Added on 2026-12-24:** the characters stand at the end of each planted line, and a row doesn't always say that end. On Windows no stop's row does: it says what comes before the first backquote, or the first 73 characters. So there these starts pass whether the filter works or not. In `start.sh` four of the stops' starts say them here, and those of a panic, an exception and a memory map are cut before them; its own tests plant them there too. TASKS item 390 has the mend.
