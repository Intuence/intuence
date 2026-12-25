# TASKS item 416: a Windows pseudo console, so that a test can type Ctrl+C as a person does

- **Files:** the whole crate, which is new:
  - `Cargo.toml`;
  - `src/kernel32.rs`: the declarations, types and constants of Kernel32 that it uses, and nothing else;
  - `src/lib.rs`: `PseudoConsole`, which starts one command in a pseudo console, types into it, gives its output and waits for its end; and the safe functions for Ctrl+C;
  - `src/listener.rs`: a small program that says whether a Ctrl+C reaches it. It forbids unsafe code;
  - `src/listener_words.rs`: what that program is told and what it says, which the tests build too;
  - `tests/ctrl_c.rs`: the one test that starts it, on Windows. It forbids unsafe code;
  - `tests/judging/mod.rs`: the cases and how each is read, built on every system;
  - `tests/ctrl_c_judging.rs`: the judging's own 18 tests, on every system. It forbids unsafe code.
- **Authoring agent or contributor:** lane C2: Claude Opus 5.5 on 2026-12-20, for the pseudo console; Claude Opus 5.6 on 2026-12-22 and 2026-12-23, for the listener, the functions for Ctrl+C, the tests, and the form that landed.
- **Applicable specifications:** Microsoft's reference pages, numbered 1 to 22 in `docs/research/2026-12-20-windows-pseudo-console.md`, with each page's own date and what it gave. Pages 1 to 17 were read on 2026-12-20, and pages 18 to 22 on 2026-12-22.
  - Two values came from the documentation pages of Microsoft's `windows` crate, 0.62.2, on the Founder session's word: the value of PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, and what HPCON is.
  - All of them were read in memory, and no code was carried over.
- **Architecture decision:** none of its own. ADR-0011 T1: a build tool starts no first-party program, so the listener is started by this crate's own test and by nothing else. Lane C2's plans for TASKS items 400 and 416, accepted by the Founder session under owner items 440 and 615.
- **Source dependencies:** none: `std` only.
- **Toolchain requirements:** no change to the pinned toolchain. The library's code compiles for a Windows target alone (`#![cfg(windows)]`). The development Mac can lint it for that target, and links and runs none of it.
- **Code review:** no person has reviewed it. The Chief Security Architect, an AI session, read the four `unsafe` blocks for Ctrl+C on 2026-12-22, and `lib.rs` and `kernel32.rs` whole on 2026-12-24, in the form that landed (`9d71ee68…`). By reading alone, it found each of the 20 blocks sound for any caller. It rested on this project's notes of Microsoft's pages, and did not compare with those pages or with Windows' own headers.
- **Licensing status:** MIT OR Apache-2.0 (the workspace's `license`).
- **Test evidence:**
  - On the development Mac, Rust 1.100.1 (main log `5b6926f1…`): the judging's 18 tests pass. Clippy finds nothing, for this Mac and for `x86_64-pc-windows-msvc`, with every warning an error. No line of the library ran there.
  - On Windows Server 2025, in the first control round (run 51552663409, on a branch that is never merged, 2026-12-24): Clippy finds nothing, the judging's 18 tests pass, and so does the test with the listener. Its six cases came out so:
    - nothing is typed: the listener hears nothing;
    - Ctrl+C is typed, and nobody has turned it on: the listener hears nothing, since the test's own process was started with Ctrl+C ignored;
    - the listener turns it on for itself first: it hears it after 50 ms;
    - the listener makes itself ignore it: it hears nothing;
    - the test's process has turned it on: the listener hears it after 100 ms;
    - the same through `cmd.exe` and a batch file: it hears it after 50 ms, and `cmd.exe` then asks its own question.
  - In the second control round, on another Windows Server 2025 machine (run 51583750057, on a branch that is never merged, 2026-12-24), the test with the listener passed again, with the same answer in each of the six cases. The judging's 18 tests and Clippy were not run there.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none. Only documentation pages were read: no source code, and no sample code.

## Narrative

**Why it is there.** `cargo xtask package-ctrl-c` has to type Ctrl+C into a start of the package, answer Windows' question, and read what a person would see. A pseudo console does that, and Rust's standard library has none.

**How it is built.** Each `unsafe` block holds one call or one conversion, with a note that names the page it rests on. Every handle is held in the standard library's owned types, so each is closed once. The command that it starts gets none of this process's handles.

**What changed since the control branches of TASKS item 400,** which had an earlier form that never landed:
- the pseudo console is given to a process in the one form that CI showed to work, with the three standard handles named and null. No page says plainly which form is right;
- the function that closed the input alone is gone, since nothing here needs it;
- a wait can no longer be given the one number that Windows takes for "for ever".

**Ctrl+C is a setting of a whole process.** What starts this process may have had it ignored, and each child inherits that. `turn_ctrl_c_on` ends that for the process and for each child that it starts afterwards, and nothing can undo it. So the crate's own test has one `#[test]` function alone, which runs its cases in a fixed order.

**What holds its `unsafe`.** The unsafe gate lists each of its Rust files: `src/lib.rs` with 19 sites, `src/kernel32.rs` with 1, and the other five with none. One more or one fewer is refused, and so is a file that is on neither list. On the development Mac the gate refused three planted faults: a list with one site too few for `src/lib.rs`, one `unsafe` block more in that file, and a file that was on neither list. A block that goes missing was not planted.

**What looks at it in CI.** The crate's Clippy, its judging tests and the typed Ctrl+C run in `package.yml`'s Windows job alone. `merge rule` doesn't ask for that job, so whoever merges a change of the crate reads it. The judging's 18 tests also run on a Mac and on Linux, if somebody starts them there.

**In the coverage measurement** the crate has an entry of its own, in words that the owner approved (owner item 626). Where the coverage job runs, the library is empty, so no line of it can be counted.

**Limits:**
- It was tried on GitHub's Windows Server 2025 alone, in a console that a program held.
- That a typed 0x03 becomes Ctrl+C was shown by CI. No page that was read says it.
