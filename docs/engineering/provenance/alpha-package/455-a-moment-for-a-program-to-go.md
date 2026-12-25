# TASKS item 455: two tests give a program that a start only asked something ten seconds to go

- **Files:**
  - `tests/start_script.rs`: the two tests that stop `start.sh` while its files are checked, and while QEMU says its version. Each now looks for up to ten seconds whether the program that the start had asked is gone. A look that ends nothing is new for that. No other test has the wait. The messages of a stopped start now name the shell.
  - No start file changes.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-24 and 2026-12-25.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session made it an item of its own, under owner items 440 and 615, and set the four conditions that the narrative names.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it. One AI session read the change and its planted files whole, the coordinating session.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - On the development Mac, Rust 1.100.1 (main log `e525f547…`): the crate's 157 tests pass, none of them new. rustfmt and Clippy find nothing. Three planted changes of `start.sh` each did what was named before the run; the narrative says what. After that run one sentence of a comment was changed, and no line of code.
  - On GitHub's Linux, CI runs the two tests with the wait for the first time in this item's pull request.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** By 2026-12-25 these two tests had made three jobs red on GitHub's Linux, with "the machine was left running": the check of pull request 631 (159409682110), and on `main` the coverage job 159889207492 and the check 159918031468. In the first, the other 70 tests of `start_script` passed, and these two failed, both after Control and Backslash. In the coverage job it was the test on the files being checked, alone, after the same keys. The start had done right: it said that it was stopped and that nothing was started. That pull request changes nothing of this crate.

In both places `start.sh` runs a program inside `$(...)` to ask it something. So that program is no child of the start's own, and the start can end a moment before it has gone. The test looked once, with `kill -0`. That also says yes to a program that is ending, or that has ended and wasn't collected yet. The logs don't say which shell it was; now the message does.

**Why the program was late there is not known for certain.** That it was busy with the core dump that this key asks for is a guess. The third job supports it: its terminal shows `Quit (core dumped)` before the start's "Stopped.". So the key did make a program of that start write a dump. But a shell says this only of a process whose end it has collected, and such a process no longer answers `kill -0`. So it was another one than the one that was left. The other two jobs show no such row.

**What the tests do now.** After the start's end they look every tenth of a second, for up to ten seconds, whether the program is gone. Only then comes the old look, which ends what it finds. The old look alone, asked twice, would have said "gone" of a program that it had ended itself.

**Why only these two.** Their starts never began a machine, so they never said that one is gone. Where a start did begin one, it says that its machine has ended, and that has to be true at that moment. The other way was a look that tells an ending program from a running one. It would rest on the guess above, and macOS has no word for a program that is writing its dump.

**Why ten seconds.** The program in these tests ends by itself after 60. A start has 30 to end. So a program that is really left is still there when the ten are over.

**Three planted changes of `start.sh`, and why each is there:**
- `slow` shows the fault and its end. Both programs go about three seconds after they began. The two tests were red with it as they stood before, and are green now.
- `left` shows that the patience hides nothing. Both programs are really left, and both tests are red, ten seconds after the start's end.
- `late` shows that no other test got the patience. A real machine goes two seconds after its start's last words, and six other tests are red at once.

**Limits:**
- No run on the Mac had a program that was late by itself. Whether ten seconds are enough can only be seen on GitHub's Linux.
- Five more tests stop a start and weren't run with `late`. They use the same function, which gives no patience.
- After this key a person can see a shell's own row, `Quit (core dumped)`, before "Stopped.". The tests' look for a shell's rows knows only the form with the start file's name and a line number (TASKS item 443), so it lets this one pass.
