# TASKS item 444: QEMU's control line on Windows, for the typed start

- **Files:** new is `src/package_test/control_line.rs`
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none was read for this file. That QEMU can have its control line on a named pipe of Windows,
  and how both behave there, came from general knowledge. A run on GitHub's Windows then showed most of it (Narrative)
- **Architecture decision:** none of its own
- **Source dependencies:** Rust's standard library alone. No `unsafe`, no network port, no other program, no third-party crate
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. The coordinating session, an AI session, read it on 2026-12-31 by
  reading alone. So did another AI agent of that session's own, which had not seen the code before, with the rest of the build
  tool's change. What it found was mended the same evening
- **Licensing status:** unchanged
- **Test evidence:** on a Mac, 2026-12-31: Clippy with warnings refused, for the Mac and for `x86_64-pc-windows-msvc`, the
  fifteen tests that run on every host, and fifteen planted faults, each of which failed exactly the tests that were named
  before. There a test file of the crate `pseudo-console` brought the file in, for that check alone. For xtask with the file in
  it, on the Mac on 2027-01-01: its 1,697 host tests passed, these fifteen among them. What ran on
  GitHub's Windows stands in the pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** The package's test types into the program that the package starts. On macOS and Linux it reaches QEMU over
a socket. On Windows it had no way to do that, and said so in its output. This file is that way: a named pipe, which `start.cmd`
gives to QEMU in the test's own copy. The package's `start.cmd` has no such pipe.

**What it does.** It opens the pipe, takes a picture of the machine's screen, presses keys with a pause behind each, asks for
the pointing devices, chooses one, and tells QEMU to quit. Each of these has a limit from its caller. A read cannot be broken
off with the standard library alone, so each question runs in a thread of its own. Once a limit is over, the line is given up,
and every later question says so at once, with the reason. So a QEMU that is silent cannot hold the test.

**There is one connection for a whole start.** QEMU waits at its start until somebody opens the pipe, and lets nobody in after
that. A try of its own showed this on GitHub's Windows on 2026-12-31, with QEMU 11.2 and its own older firmware (run
53023672248, on a branch that is never merged). It showed as well that QEMU's prompt and long answers come whole, that a key
changes the picture, that `quit` ends QEMU with the status 0, and that a name nobody has is told of as such. It also gave the
tests QEMU's own bytes for an answer.

**An old picture cannot pass for a new one.** The test asks for a picture at the same path several times a second. The old file
goes before QEMU is asked, and the new one counts only once it is as long as its own head says.

**The tests and their planted faults.** Everything but the opening of the pipe works on whatever can be read and written, so a
stand-in for QEMU is enough. Each test below was failed by the fault behind it:

| Test | Planted fault |
|---|---|
| An answer ends before its prompt | The prompt stays in the answer |
| An answer in pieces is the same, cut at every place and byte by byte | The prompt is looked for in the newest piece alone |
| A prompt with more behind it ends no answer | A prompt anywhere ends it |
| Keys go out one by one with their pauses | The line that QEMU writes back counts as its words. And: the pauses are left out |
| A name with a line break goes nowhere, and no key before it | Only the first key's name is looked at |
| The pointing device is the one asked for | The next number is sent |
| What QEMU objects to is an error | Any answer is a good one |
| An old picture does not pass for a new one | The old picture stays |
| A new picture is good once it is whole | It is looked at only once |
| Only a whole picture is one | It may be longer than it says |
| A path goes in quotation marks | It goes without them |
| A line without an answer is given up | The next question waits its limit too |
| A line that takes no question is given up | The error of the sending is dropped |
| Only `quit` may close the line | The line may close behind any question |

The fifteenth test has no fault of its own. It holds the stand-in's way of writing a question back against QEMU's own bytes from
the run on Windows.

**The two checks.** The first one ran on thirteen of these tests and the one without a fault, with fourteen faults. rustfmt
wanted another layout there, and all of it ran on rustfmt's version. The choosing of a pointing device came after that, with its
test and its fault, and the second check ran on the whole file again.

**Limits, by name.**

- **The opening and the pipe itself exist only on Windows.** On other hosts Clippy reads that code, and nothing runs it. A
  sixteenth test, on a name that nobody has, runs on Windows alone.
- **The path of a picture** goes to QEMU in quotation marks, with `/` in place of `\`. The try used names without a folder, so
  the first typed start on Windows is the first use of a whole path.
- **A virus scanner** can have the old picture open while it is removed, or while QEMU makes the new one. Then the step is red,
  and its error says which of the two failed.
- **An answer that has QEMU's prompt in its middle** would end too early if a piece of it stopped right there. None of the
  questions here has such an answer.
- **That QEMU ended well** isn't for this file to say, since a crash closes the line too. `start.cmd` goes on only once QEMU has
  ended, and judges its status.
- **One test waits three seconds** for a picture that never comes. So the file's tests take about four seconds.
