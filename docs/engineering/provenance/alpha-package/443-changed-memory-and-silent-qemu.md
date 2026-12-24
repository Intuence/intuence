# TASKS item 443: the start files say a changed memory in MiB, also after an error, and tell of a QEMU without a word

- **Files:**
  - `src/start.sh` and `src/start.cmd`:
    - a memory that somebody changed is read as QEMU reads it: a number alone or with M is MiB, and one with G is GiB. It is said in MiB. Anything else counts as not known, and then the two rows on it do not come;
    - those two rows come after an error of QEMU's too;
    - a QEMU that ended with an error and wrote nothing is said not to have told why.
  - `src/start.sh`: the rows on an earlier start's QEMU speak of this folder or a copy of it, since `ps` shows the same words for both.
  - `src/start.cmd`: it reads the memory from the words that it gives QEMU, and no longer from its own file, by a path. And a package that was changed is not asked for a report after an error. The mend of 2026-12-24 asks for the letter M on one line and takes it off on the next, and corrects a comment on its searches.
  - `src/launcher.rs`:
    - the tests that hold `start.cmd`'s text have the new lines, with two planted copies more and a control for the memory's place;
    - the list of the lines in which `start.sh` may name the file of QEMU's words (SF-47) has one more, whole: the question whether that file is empty, which prints nothing. Its control is the same line, changed so that it prints the file. The Chief Security Architect said yes to this line and its control before the run.
    - with the mend, one new test: on no line of `start.cmd` is anything filled in behind a value that is taken apart, except on one that is named with its reason. It has six planted copies.
  - `tests/start_script.rs`: two new tests, and a copy of the folder in the one on an earlier start.
  - `docs/design/ALPHA_SCREENS.md`: these rows. The page and `package_test.rs` change in the same commit.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23, and the mend on 2026-12-24. The rows are the HCI Architect's. The mend's three lines are the Founder session's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's points on the start files, and the HCI Architect's rows (`t443-start-sh-three-rows.md`, `89acc826…`), accepted by that session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place, and `start.cmd` by its text:
  - The crate's 153 tests passed on this commit's code (`f8378885…`).
  - A run before it (`e7b8adf6…`) had failed there: SF-47's list did not have the new question on the file of QEMU's words yet.
  - Five planted faults in `start.sh`, one at a time on the last of the four commits, each caught by the tests and the lines that were named before the run: the letter stays behind the number; words that are no number count as an amount; the two rows do not come after an error; a QEMU without a word is said to have spoken; and a copy's QEMU is said to run from this folder.
  - The mend, on 2026-12-24: the crate's 155 tests passed (`2ebd08c2…`). With the old line put back, in the start file and in the test that holds its text, the new test alone failed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** A start file that was changed to give 1G said "1G MiB". Where QEMU refused the changed memory, nothing said that the change could be the reason. And where something else ended QEMU, the person read "It said:" with nothing under it.

**Why `start.cmd` reads the words that it gives QEMU.** It looked for its own line with a program that got the file's whole path. A folder's name can have letters that the console's code page does not know. The words are in a variable already, and they are what QEMU got.

**"Did not say why" is decided on QEMU's own text,** before the filter that takes out what a terminal would act on. An empty row is a word of QEMU's too.

**A fault that no test on a Mac could see.** The Founder session, an AI session, read the whole change after the full check had passed, and found one line of `start.cmd` that took the letter M off. It filled in the amount twice. `cmd.exe` fills in a whole line before it carries out any of it, so `if defined` in front does not help. Where the amount was empty, as after `-m 1T`, what is left of that line is no command, and `cmd.exe` would have ended the start file there, without the rows on QEMU's error. On a Mac `start.cmd` is held by its text alone, and the test had the faulty line in it. Now the letter is asked for on one line and taken off on the next. The new test goes through every line of the packaged file for this form, and `package-test` starts the package with `1T` on every system.

**Limits:**
- `start.cmd` runs on Windows alone. Until CI's first run there, its rows for a memory of 1G and its ending with 1T rest on reading.
- What `cmd.exe` does with an empty value that is taken apart comes from general knowledge. Nobody has looked it up or seen the old line fail.
- That `start.cmd` takes "1M5" and "G1" for no amount is held by its text alone, also in CI.
- A number of GiB that is too large for `set /a` was not looked at.
