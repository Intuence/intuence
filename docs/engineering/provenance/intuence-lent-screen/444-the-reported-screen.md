# TASKS item 444: what the kernel says of the screen is a `ReportedScreen`

- **Files:** `src/screen.rs`, `src/lib.rs`, `src/probe.rs` and `src/tests.rs`: the type `Reported`
  is `ReportedScreen` now
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-26
- **Applicable specifications:** none from outside
- **Architecture decision:** unchanged
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one run on a Mac, 2026-12-26, 18:41:05Z to 18:50:16Z, which passed. It tried
  this change alone, at commit 33d960ae, and again on the tree that joins it with `main`, at
  444cfb6d. Both times Clippy passed on the host and on `x86_64-unknown-none`, with warnings as
  errors, and so did all 22 host tests of this crate and its three examples. The whole run is in
  the entry `typing-program/444-the-program-and-its-twin.md`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Since TASKS item 462, a program's client of the kernel has a type `Reported` too: a value that the
kernel wrote, whether the client knows a name for it or not. A program that draws on a lent screen
needs both types in one place. So this crate's type says in its name what it is about.

Only the name changed. The typing program and the tests of the typing rules use the new one.
