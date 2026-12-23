# TASKS item 443: start.sh ends also where QEMU does not end when it is asked to

- **Files:**
  - `src/start.sh`:
    - once QEMU was asked to end, the wait for it has a bound: 15 seconds, the figure that `start.cmd` has too, from the same place;
    - after that the start file makes QEMU quit, once a second for 10 more at most, and only where `ps` shows that the number is a QEMU with this folder's disk;
    - "QEMU did not quit when asked" is said only once QEMU is seen to have ended. Where it is not, five rows say that it may still run, and `run/machine` keeps its number for the next start;
    - from that wait on, the start file ignores HUP, INT, QUIT and TERM, so keys that are held down neither take the result away nor use up QEMU's time;
    - what bash says on the terminal of a program that a signal ended goes where the errors of each wait go.
  - `src/launcher.rs`: the comment on the 15 seconds names both start files.
  - `tests/start_script.rs`: three new tests; and every test that stops a start now also fails on such a row of the shell's.
  - `docs/design/ALPHA_SCREENS.md`: the rows for `start.sh`, and that Windows' own question comes without a window.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The five rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's points on the start files, and the HCI Architect's rows (`t443-start-sh-three-rows.md`, `89acc826…`), accepted by that session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place, in `/bin/sh`, dash and bash:
  - The crate's 151 tests passed on this commit's code (`f8378885…`).
  - Eight planted faults, one at a time on the last of the four commits, each caught by the tests and the lines that were named before the run: QEMU is never made to quit; it is made to quit at once; the wait has no bound; whatever has the number is ended; the row on making it quit comes before it is seen to have ended; the shell's own row goes to the terminal; and held keys reach the wait, in a window and without one.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** `start.sh` asked QEMU to end and then waited for it without a bound. A QEMU that did not act on that could not be left: no key got the person out.

**Why `ps` is asked each time.** A shell may have collected the ended process already, and another program can have its number by then. The question is the one that an earlier start's number gets.

**Why the signals are ignored during the wait.** Each further Ctrl+C would end the `sleep` and the `ps` in there too. Held keys would use up QEMU's 15 seconds in a moment.

**What it costs.** Every start without a window takes about a second longer to end than before, and so can one that somebody stops in a window. `start.sh` looks once a second, and right after it has asked QEMU to end, QEMU is still there. The same planted records in `package-test`, on TASKS item 428's last commit (`73f14789…`) and on the last of this item's four (`3584d596…`):
- 3.3 to 3.5 s before, and 4.4 to 4.5 s now, for the ten that it ends only after a wait of about 3 seconds;
- 0.3 s before, and 1.3 to 1.4 s now, for the three that it ends at once.

**Limits:**
- A signal that comes right before a `wait` begins does not end that `wait`. The next signal does. That was so before.
- A real QEMU that does not act on being asked was never seen here. The tests have a small program that ignores each signal that it can.
- A QEMU whose words in `ps` do not have its usual name is not made to quit. The five rows come then.
- dash's row on an ended program has another form, and no test looks for it.
- `package-test` never ran on this commit alone. The packages of the two commits after it have the change in them.
- No person has tried it in a window.
