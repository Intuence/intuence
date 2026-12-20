# TASKS item 400: a Windows pseudo console for package-test, Kernel32's functions behind thin safe wrappers

- **Files:**
  - `Cargo.toml`;
  - `src/kernel32.rs`: the declarations, types and constants;
  - `src/lib.rs`: `PseudoConsole` and `AttributeValue`.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20.
- **Applicable specifications:** Microsoft's reference pages for CreatePseudoConsole, ClosePseudoConsole, COORD, CreatePipe, the process attribute list's three functions, CreateProcessW, STARTUPINFOEXW, STARTUPINFOW, PROCESS_INFORMATION, the process creation flags, WaitForSingleObject, GetExitCodeProcess, CloseHandle, "Windows Data Types" and "Common HRESULT Values", and two pages that are not references, "Creating a Pseudoconsole session" and "CTRL+C and CTRL+BREAK Signals".
  - Two values came from the `windows` crate 0.62.2's documentation pages, on the Founder session's word: PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE's value and HPCON's definition.
  - All were read on 2026-12-20, in memory, by documentation-only subagents, with no code carried over. `docs/research/2026-12-20-windows-pseudo-console.md` lists each page, its date and what it gave.
- **Architecture decision:** none; TASKS item 400, on lane C2's plan v2.1 (`2ff550a7…`), accepted by the Founder session and the coordinating session, Q1 (a) and Q2 under the Founder session's six conditions (owner item 440).
- **Source dependencies:** none: `std` only.
- **Toolchain requirements:** Windows only. On every other host the crate is empty (`#![cfg(windows)]`). Its real code is compiled and linted only on CI's Windows job, since the development Mac has no Windows target.
- **Code review:** no person has reviewed it. Before stage 3's pull request, the Chief Security Architect reads its `unsafe` blocks and SAFETY notes, and records the reading.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`).
- **Test evidence:** to come: CI's Windows Clippy step, and TASKS item 400's probe on CI's Windows package job.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none. Only Microsoft's documentation pages were read: no source code, and no sample code was carried over.

## Narrative

package-test needs to type Ctrl+C into a start without a window, and an answer to `cmd.exe`'s question, as a person's terminal types them, and to read what the person would see. A pseudo console does that, and Rust's standard library has none. So this crate declares the nine Kernel32 functions it needs, under Rust names linked to Kernel32's own, and offers package-test `PseudoConsole::start`, the input, the output, the process's number and its wait.

Each `unsafe` block holds one operation and a SAFETY note citing the page it rests on. Every handle is held in std's owned types, so each is closed once. The ends of the pipes given to the pseudo console are closed after the process is created (page 16). The output is read on a thread of the caller's while the pseudo console closes; on an early return from `start`, the output's read end is closed before the pseudo console (page 2).

**One thing the pages do not say plainly:** whether the process attribute is given the pseudo console's handle itself or a pointer to it. Page 6 says "a pointer to the value", and page 16 says the attribute is given "the pseudo console's handle, and its size". So `AttributeValue` offers both. The probe tries page 16's form first, and page 6's only if page 16's did not reach the child, and it reports which did. The records name that form as shown by CI, not documented.

xtask depends on the crate only on Windows, and keeps `#![forbid(unsafe_code)]`. The unsafe gate's host list names exactly this crate's two source files.
