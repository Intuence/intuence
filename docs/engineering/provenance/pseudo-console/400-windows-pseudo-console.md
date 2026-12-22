# TASKS item 400: a Windows pseudo console for package-test, Kernel32's functions behind thin safe wrappers

- **Files:**
  - `Cargo.toml`;
  - `src/kernel32.rs`: the declarations, types and constants;
  - `src/lib.rs`: `PseudoConsole` and `AttributeValue`;
  - `src/listener.rs`: a program that says whether a Ctrl+C reaches it (round 3). It forbids unsafe code;
  - `src/listener_words.rs`: what it is told and what it says, which the tests build too;
  - `tests/ctrl_c.rs`: the one test that starts it, on Windows. It forbids unsafe code;
  - `tests/judging/mod.rs`: the cases and how each is read, built on every system;
  - `tests/ctrl_c_judging.rs`: the judging's own tests, on every system. It forbids unsafe code.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20; round 3's part (Claude Opus 5.6), 2026-12-22.
- **Applicable specifications:** Microsoft's reference pages for CreatePseudoConsole, ClosePseudoConsole, COORD, CreatePipe, the process attribute list's three functions, CreateProcessW, STARTUPINFOEXW, STARTUPINFOW, PROCESS_INFORMATION, the process creation flags, WaitForSingleObject, GetExitCodeProcess, CloseHandle, "Windows Data Types" and "Common HRESULT Values", and two pages that are not references, "Creating a Pseudoconsole session" and "CTRL+C and CTRL+BREAK Signals".
  - Two values came from the `windows` crate 0.62.2's documentation pages, on the Founder session's word: PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE's value and HPCON's definition.
  - All were read on 2026-12-20, in memory, by documentation-only subagents, with no code carried over. `docs/research/2026-12-20-windows-pseudo-console.md` lists each page, its date and what it gave.
  - For round 3: SetConsoleCtrlHandler, HandlerRoutine and GetConsoleMode, read on 2026-12-22 on the same terms (pages 20 to 22 of the note).
- **Architecture decision:** none; TASKS item 400, on lane C2's plan v2.1 (`2ff550a7…`), accepted by the Founder session and the coordinating session, Q1 (a) and Q2 under the Founder session's six conditions (owner item 440). Round 3 is a test of the crate's own, since a build tool starts no first-party program (ADR-0011 T1, decision item 310).
- **Source dependencies:** none: `std` only.
- **Toolchain requirements:** Windows only. On every other host the crate is empty (`#![cfg(windows)]`). Its real code is compiled and linted only on CI's Windows job, since the development Mac has no Windows target.
- **Code review:** no person has reviewed it. The Chief Security Architect, an AI session, read round 3's four new `unsafe` blocks on 2026-12-22, found them sound for any caller, and then accepted `lib.rs` and `kernel32.rs` with its corrections to the notes. Before stage 3's pull request it reads the crate's other blocks too, and records the reading.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`).
- **Test evidence:** to come: CI's Windows Clippy step, and TASKS item 400's probe on CI's Windows package job.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none. Only Microsoft's documentation pages were read: no source code, and no sample code was carried over.

## Narrative

package-test needs to type Ctrl+C into a start without a window, and an answer to `cmd.exe`'s question, as a person's terminal types them, and to read what the person would see. A pseudo console does that, and Rust's standard library has none. So this crate declares the Kernel32 functions it needs, under Rust names linked to Kernel32's own, and offers package-test `PseudoConsole::start`, the input, the output, the process's number and its wait.

Each `unsafe` block holds one operation and a SAFETY note citing the page it rests on. Every handle is held in std's owned types, so each is closed once. The ends of the pipes given to the pseudo console are closed after the process is created (page 16). The output is read on a thread of the caller's while the pseudo console closes; on an early return from `start`, the output's read end is closed before the pseudo console (page 2).

**One thing the pages do not say plainly:** whether the process attribute is given the pseudo console's handle itself or a pointer to it. Page 6 says "a pointer to the value", and page 16 says the attribute is given "the pseudo console's handle, and its size". So `AttributeValue` offers both. The probe tries page 16's form first, and page 6's only if page 16's did not reach the child, and it reports which did. The records name that form as shown by CI, not documented.

xtask depends on the crate only on Windows, and keeps `#![forbid(unsafe_code)]`. The unsafe gate's host list names exactly this crate's two source files.

**Round 3 (2026-12-22):** round 2's six starts brought no question from `cmd.exe`, and nothing had shown that a child there can receive Ctrl+C. So the crate got `SetConsoleCtrlHandler` and `GetConsoleMode` behind safe functions, one handler that counts and does nothing else, the listener, and a test that starts it. `count_ctrl_c` and `ignore_ctrl_c` are called by the listener alone. `turn_ctrl_c_on` is called by the listener and, before L4, by the test's own process. `xtask` calls none of them.

**The unsafe gate would refuse this branch.** It refuses every file of the crate that is not on its host list, with or without `unsafe`, and the five files above are not on it. The gate is left as it is, since this branch is never merged and its workflow doesn't run the gate. Whatever lands needs a second list there: the files that must hold none.

**What a run of round 3 found is in its log's own words, not in the job's colour.** "No case received Ctrl+C", and L5 saying "none", are results, and each ends the job red.
