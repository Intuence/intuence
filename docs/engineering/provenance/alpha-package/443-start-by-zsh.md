# TASKS item 443: start.sh runs in zsh, which keeps the name "status" for itself

- **Files:**
  - `src/start.sh`: its variable for how a start ended is `outcome`, and no longer `status`.
  - `src/launcher.rs`: the test that holds the lines of the two good results has the new name.
  - `tests/start_script.rs`: one new test, which runs each kind of end in zsh.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's points on the start files, under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place:
  - The crate's 148 tests passed on this commit's code (`f8378885…`).
  - Two planted faults, one at a time on the last of the four commits, each caught by the new test and the line that was named before the run: the old name beside the new one, in a window and without one.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** zsh is the shell that a Mac opens. Whoever typed `zsh start.sh` got a start that died of the name `status`, which zsh keeps for itself. Without a window its QEMU ran on.

**What the test runs in zsh:** a whole result, each of the five ways to stop a start, in a window and without one, an error of QEMU's, and an option that the start file does not know.

**Limits:**
- zsh gives a program that runs behind it a lower priority, and `sh`, bash and dash do not. That stays as it is, by the coordinating session's decision. What it does to a start's speed was not measured.
- A host without zsh tries nothing, and the test says so. CI's Linux may be one.
- `start.sh` names `/bin/sh` as its shell, so a start by `./start.sh` never came to zsh.
