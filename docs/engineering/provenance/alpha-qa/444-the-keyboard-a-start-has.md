# TASKS items 425 and 444: QA's tool goes by the keyboard that a start's machine has

- **Files:** `src/empty.rs`: whether a start's machine has the keyboard's controller, and which package may leave which check without a
  test; `src/screens.rs`, `src/groups.rs` and `src/status.rs`: the rows that ask it; `src/shim.rs`: how the keyboard is taken away;
  `src/host_checks.rs`: the start file's words in a test; `tests/real_run.rs`; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31 and 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read the drafts on 2026-12-31 and the commits whole on 2027-01-01, by reading
  alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on one Mac (macOS, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on drafts of the two
  commits. The drafts of 2027-01-01 have the same code as the commits. What ran on the commits themselves stands in their pull request
  - **Tests, 2026-12-31:** on the first commit's draft 340 tests of the library and 9 in `tests/` passed, five of them new, and Clippy had
    no complaint. The draft before was red in one of the five: the test had left the row's number out of the words that it expected. On the
    second commit's draft 341 and 9 passed, one of them new
  - **Planted faults, 2026-12-31:** 18 in the first commit and 6 in the second, each caught by the test that was named for it. One of the
    six forecasts had words that fit a second fault's log too: with both faults the keyboard's device stays. Sharper ones, held against the
    kept logs, fit its own log alone. The run wasn't repeated
  - **Real starts without the controller, 2026-12-31, 20:16Z to 20:19Z:** the group `start` with a development package from before TASKS
    item 444: 43 rows passed, none failed or not run, and 9 are for a person. Each of its four starts named both checks, and
    the row passed with "the start file gave QEMU a machine without the keyboard's controller"
  - **Tests, 2027-01-01, 15:05Z to 15:07Z,** behind the commit on the typing program: 354 tests of the library and 9 in `tests/` on the
    first, and 355 and 9 on the second; format and Clippy with `-D warnings` clean on both
  - **Real starts with the controller, 2027-01-01, 15:42Z to 15:45Z:** a development package from a draft of TASKS item 444. In
    each of its four starts the row passed with "the start file gave QEMU a machine with the keyboard's controller", and one check alone
    had nothing to test, which isn't on the keyboard
  - **2027-01-01, 16:48Z to 17:10Z, behind the last form of the commit before them:** 355 and 356 tests of the library; then the 24 faults
    once more among all 104, and nine real starts. `444-three-things-without-a-window.md` has those turns, and the same two logs again
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Two checks may have had nothing to test for a time,** "i8042" and "keyboard", as long as the package's machine had no controller for a
keyboard. TASKS item 444 gives it one. A development package from before that and one from after it have versions of the same form, and the
kernel's own word is what the row judges. So the tool goes by the reason itself: the words that the start file gave QEMU in that very start,
as the stand-in wrote them down before any change of its own.

- **With the controller:** the machine makes it, or `i8042=off` stands there and one device brings it. Then neither of the two may have
  nothing to test, in a package for testers or in another, and the refusal gives that as its reason.
- **Without it:** as before. A development package must name both, and a package for testers may name neither.
- **Anything else** (both ways at once, two devices, two machines, another value) doesn't read. The row fails and says so.

Until a start has come to QEMU, a package counts as one with the controller, which may leave the fewest checks without a test.

**The keyboard can be taken away again,** for the row that asks what the system says without one. The stand-in asks the same rule first. It
leaves out the one device, or writes `i8042=off` where the machine makes the controller itself. A machine that has none, as Alpha 1's, is
refused, and so is one that isn't clearly one of these.

**No older test asks less.** In two files the older tests keep their text, and call helpers that stand for a package from before the item.

**Limits.** No group takes the keyboard away yet, so that change is shown by its tests alone. A key that somebody holds down from the
beginning isn't a case of this rule. What it does stands in `alpha-package/444-the-machine-keeps-its-keyboard.md`.
