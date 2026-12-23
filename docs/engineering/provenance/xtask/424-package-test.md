# TASKS item 424: package-test tries the new endings with the real QEMU

- **Files:**
  - `src/package_test.rs`:
    - eight planted records: too little memory at most, in another form, and with a figure of 5 digits (16, 17 and 18); the loader without memory, twice (19 and 20); the firmware's lines alone (21); an empty record (22); and record 14 in its new rows;
    - no planted record may bring the words on memory where they don't belong, beside a memory map that could not be used, or with a line of the firmware's;
    - on macOS and Linux, two starts in a window that Ctrl+C's signal ends, with the real QEMU: one at the system's last line, and one that the loader refused;
    - the ending of the start with 64 MiB is printed: early, later, or another.
  - `src/package.rs`: the test `the_words_on_memory_are_the_kernel_s_and_the_loader_s`: both finished start files have the words, and the kernel's and the loader's sources write them.
  - In the commits before, of the same pull request: `src/package.rs` puts the kernel's two constants into the start files' texts, and `src/package_test.rs` expects the new line breaks. For two of those commits only `start.sh` had them, so the rows expected of the two files differed.
  - `docs/design/ALPHA_SCREENS.md`: every new row, and when it comes. `docs/toolchain/QEMU_BUILD.md`: what is compared before the pinned QEMU moves.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. Lane C2's plan (`t424-alpha2-start-files-plan-v2.md`, `e93df1c6…`) and its tables of tests (`t424-test-tables-v1.md`, `39ffb4b4…`), accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1357 host tests passed, two more than before this commit, and `alpha-package`'s 129; three of xtask's are left out unless they are asked for (main log `c85975f7…`).
  - Three planted faults, one at a time: a word changed in the package's text, in the kernel's and in the loader's. The new test in `src/package.rs` named the file and the words each time.
  - `cargo xtask package-test` passed with QEMU 11.2.0, on the second commit of the pull request (294 s, with the build) and on this one (323 s; main log `f55d994a…`). On this one, records 14 and 16 to 22 each gave their rows within 3.4 s, and both starts that the signal ended left no QEMU. The start with 64 MiB ended without the system's last word on its memory: its record had neither form of it. The first form comes with the item's kernel part.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What shows that the signal arrived.** Sending it can't show that: a process that has gone meanwhile is no error there. So the start must first go on by itself for 5 seconds, with QEMU beneath it, and must then end within 30, with no QEMU left. The signal goes to the start file alone, so QEMU ends only because the start file ends it. The host tests are the ones that type Ctrl+C at a terminal, where it reaches both.

**A script that begins `package-test` with `&` makes this fail.** A shell starts such a program with that signal ignored, and the start file then never sees it. So the test fails there, and doesn't pass by accident.

**What CI's Windows job runs of `start.cmd`:** the planted records 14 and 16 to 22, each with its rows. The rows for a changed start file are run there with 64 MiB alone, in the one ending that QEMU gives it. All its other endings are held by `start.cmd`'s text.

**Limits:**
- Ctrl+C in a window is not run on Windows. `package-test` says so there by name, "not run". Its stand-in for QEMU is a POSIX shell script.
- The window is that stand-in's: QEMU runs, and draws nothing on a screen. A real window of GTK or SDL on Linux stays unshown.
- Which ending 64 MiB gives depends on QEMU's memory map, so it is printed and not required.
