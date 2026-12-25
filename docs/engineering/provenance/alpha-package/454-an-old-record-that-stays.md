# TASKS item 454: a start whose earlier record can't be renamed starts no machine

- **Files:**
  - `src/start.sh`: `mv` is a function for the one line that renames the record. It says yes only if the record is gone afterwards. If not, the start ends with four rows and the status 1.
  - `src/start.cmd`: the line that moves the record then looks whether it is still there. If it is, the start ends with the same rows and the status 1.
  - `src/launcher.rs`: host tests alone. One new test holds the text of `start.cmd`, with three planted copies that it must catch, and the rows of both files.
  - `tests/start_script.rs`: one new test, which runs `start.sh`.
  - Outside the crate: `docs/design/ALPHA_SCREENS.md`, with these rows as one block more and one assumption more.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-24. The rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session made it an item of its own, under owner items 440 and 615, and said yes to the four rows (`t454-words-1.md`, `65e44b75…`).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it. Two AI sessions read the change whole: the coordinating session and the Chief Security Architect.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - On the development Mac, Rust 1.100.1 (main log `75a1b941…`):
    - the crate's 157 tests pass, two of them new, and so do 149 of `alpha-qa` and 1,421 of xtask. rustfmt and Clippy find nothing;
    - three planted faults in `start.sh` were each caught by the new test, with the line that was named before the run: the line as it was, a function that believes what `mv` says, and an `mv` that speaks the person's language;
    - the fault, and its end, were seen on the Mac, with a record locked by `chflags uchg` and the tests' stand-in in QEMU's place, in three shells. The narrative says how.
  - On Windows Server 2025, with TASKS items 415 and 416 on top, in their second control round (run 51583750057, on a branch that is never merged, 2026-12-24), once each: beside a record that another program held open, so that nobody could rename it, `start.cmd` said the four rows, started no QEMU and ended with the status 1 (G8). Without the new look, QEMU started beside the same record (H16).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** Before it starts its machine, a start renames the last start's `intuence-log.txt` to `intuence-log-before.txt`. Where that failed, both start files went on. If the record was locked, QEMU couldn't write its own, and a start without a window read the old one and told that start's result as its own. In `start.cmd` it took more than that to go wrong; TASKS item 454 says what.

It was found by reading, and then seen on the Mac: beside a finished start's locked record, `start.sh` as it was ended with the status 0 and told that old result, in `/bin/sh`, `/bin/dash` and `/bin/bash`. `mv`'s own error stood there too, on the error output.

**What it does now.** The record has to be gone, whatever the program that renames it says. If it is still there, no machine is started, and four rows say what to do. Beside the same locked record the new `start.sh` ended with the status 1 and the four rows, told no result, and started nothing in QEMU's place, in the same three shells.

**Why `mv` is a function in `start.sh`.** `package-test` replaces the beginning of that one line, to keep a record of its own. A look behind the line would then end each of those starts. Inside the function it goes with what is replaced. The function also makes `mv` speak English, so that its own error, which stands above the rows, is plain ASCII. In `start.cmd` that error is Windows' own, in Windows' language. On the Windows machine of the control round it was in English: "The process cannot access the file because it is being used by another process."

**The test's three ways to fail:** a program in the place of `mv` that says no; one that says yes and does nothing; and the system's own `mv`, with a folder in the way.

**Two runs before the last one stopped at a test that was wrong itself.** The first asked that each of the four rows stands in `start.sh` once, and one of them also ends an older refusal. The second was the look at the locked record, which is no part of the change. The start files stayed as they were both times.

**Limits:**
- A start that ends here says so with the status 1 and leaves the old record where it was.
- The rows were shown to nobody. No person has tried them.
- The looks at a locked record were without a window and with a stand-in for QEMU. A QEMU that fails before the start file's first look at it was not tried.
- **An old result told as the new start's was not seen on Windows.** The program that held the old record there let others write to it. So without the new look QEMU wrote its own record into that file, and the start told nothing old.
- On Windows, a record that QEMU can't write to was not tried, for example one that is read-only. Neither was a folder without the right to rename.
