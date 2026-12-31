# TASKS item 475: a test that waited in vain for a start says which one, and what became of it

- **Files:** `tests/start_script.rs`: what the waits of a start in a terminal say where they fail, and one test of the list of processes in
  it. No start file changes
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none. The Founder session asked for it before the test's next run
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, from 09:39:45Z to 09:44:54Z, on
  a draft of this change with the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** all 76 of `start_script.rs` passed before and after the two faults, in 117.3 and 117.8 s, and Clippy had no complaint. One is
    new, on the list of processes. No older test asks for more or less than before.
  - **Two planted faults,** each in one of the test's 51 starts, at the two places where it has been red. In both the message named that one
    start and no other. For the one whose QEMU never says its version it gave `/bin/dash`, `--headless` and Control and Backslash, and the
    program that hung stood among its processes. For the one whose `ps` never answers it gave `/bin/bash`, a window and Control and C
    twice, and that program too.
  - **The script called the first one "not as forecast".** Its pattern asked for a sentence of the real package, and the small package of
    these tests prints another one. All its other words were as forecast. It was not run again.
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** `a_qemu_that_does_not_end_when_asked_is_made_to_quit` makes 17 starts in each shell, all at once. It has been red twice:
on GitHub's Linux a start didn't end after its key, and on the development Mac one never came to its machine. The second message said only
"the machine's start did not happen within 30 s". It named no shell and no kind of start, and what the start had printed went with its
folder. So nobody can tell whether that start hung, was slow, or had ended at once with a refusal.

**What a failing wait says now:** the shell, the options, the way in which the test stops the start, how long it had waited, what the start
file had printed by then, and the start's own processes at that moment. The list is read before the test ends anything. It has the start's
own processes alone, each with its number, its parent's number, its state, its age and its name. No arguments and no folders are in it,
since the log of a red run can get into a public text.

**It asks for nothing more and nothing less.** No limit changes, and no wait passes or fails that didn't before. The tests that share these
waits get the same words. Where a test doesn't say how it stops its start, the message says "a way not told".

**A limit.** A process whose parent has ended belongs to nobody any more and isn't in the list.

**No cause is shown by it.** Why the two starts were red is open.
