# TASKS item 444: the layer between the controls and a lent screen

- **Files:** new: `Cargo.toml`, `src/lib.rs`, `src/memory.rs`, `src/screen.rs`, `src/layer.rs`,
  `src/probe.rs` and `src/tests.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T10 and T12; ADR-0021 G1, G3 and Amendment 1 (the fence rule);
  ADR-0022 I3 (what the kernel says of a key); ADR-0005 A5 (a program ends with its last thread)
- **Source dependencies:** `intuence-controls`, `intuence-keys` and `intuence-rendering`. The write,
  the fence and the order of the colours follow the project's own
  `tests/kernel/first-frame/src/mapped.rs`, which was read
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: draft 2 whole with its
  tests and the script, and every difference up to draft 8. The Chief Security Architect, also an AI
  session, read `memory.rs` of draft 7 whole, by reading alone; it built and ran nothing. Draft 8
  has its three points. The Founder session, also an AI session, read the difference from draft 4 to
  7. No person has reviewed it
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** two runs that passed, on a Mac. The first, 2026-12-24, 03:15:13Z to 03:16:03Z,
  was on draft 7. All 20 host tests passed, and both examples in the comments. All 53 planted faults
  were caught, each by the tests named for it beforehand, and so was the one for the example that
  must not compile. Clippy passed on the host and for `x86_64-unknown-none`, with warnings as
  errors. The run also read the compiled library: what it calls outside of itself, and that
  `Screen::show` holds its fence. Two calls that can panic, a call that the probe left out and a
  fence left out were each planted there and named. Two runs before it, on the same day, ended with
  a stop. The first stopped at Clippy before any test, at a division whose divisor it could not see
  to be a constant and at `GivenOnce::take`. In the second all 20 tests passed, and it ended with
  two stops. The compiled library called a function for printing that was not on the list of allowed
  calls. It came from a derived `Debug`, which is now written by hand, and the list was not changed.
  And one planted fault, that the kernel is asked after the loan's end, was planted wrongly. It took
  the check for the end out altogether, so the loop in the test of the probe never ended. The three
  tests named for it failed, but what showed the endless loop was the script's limit of 300 seconds
  and no test's word, so the fault did not count as caught. The fault that takes its place asks the
  kernel once more and stops. Its three tests and its word were named before it ran. The second run
  that passed, 2026-12-24, 03:59:40Z to 03:59:48Z, was on the files as first committed. Against draft
  7 only comments differ, and one of them has a new example that must not compile. All 20 host tests
  and the three examples passed, and so did the look at the compiled library, with the four faults
  planted for it. Two faults that make an example compile were caught. A third run of the examples
  showed the compiler's own numbers: E0277 for a type that can't go to another thread, and E0597 for
  a value that doesn't stay long enough. The 53 planted faults were not repeated, since no line of
  code changed
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The kernel lends a program the screen and the keyboard. This crate turns the kernel's keys into the
controls' events, and copies what changed in the program's picture to the screen. It knows the
kernel by three calls that the program passes in, so its tests run on any computer.

**`unsafe` stands in one file,** `src/memory.rs`, for three things: the screen's memory with its
volatile write, the fence after it, and `GivenOnce`, which gives out a piece of a program's own data
once. In Rust 1.100.1 `core` has no stable type that does this without `unsafe`: that was looked up
in the sources of Rust's own library.

**The screen's memory is for a program with one thread.** The kernel can take the screen away at any
time. The next write then faults, and the kernel ends the thread; the program ends with its last
thread. So `Screen::new` asks its caller for one thread, and for memory outside of everything that
Rust has allocated. The Chief Security Architect found that these two promises were missing.

**What the tests can't show.** The screen is ordinary memory in them, and the kernel is a stand-in.
So they say nothing about the memory of a real screen, about QEMU, or about how long a picture
takes. Two points rest on reading alone: that `GivenOnce` reads and sets its flag in one step, and
that the compiler moves no write past the fence.

**The fence doesn't say that it keeps the status flags.** Its first form did. The gate on `unsafe`
refused that, since SFENCE isn't on the project's list of instructions that are known to leave the
flags alone (CLAUDE.md §13). Nothing here needs that promise. Without it the compiler takes it that
the flags may change, which is always safe. The Chief Security Architect read this change. After it,
2026-12-24, 16:43Z to 16:44Z, all 22 tests, the three examples, the look at the compiled library and
all 56 planted faults ran again and passed.
