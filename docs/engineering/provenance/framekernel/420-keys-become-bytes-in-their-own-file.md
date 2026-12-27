# TASKS item 420: a person's keys become bytes in the keyboard's own file

- **Files:** `framekernel/src/kbd.rs`: `read_key_bytes`, new, and `read`, which only this file can call now;
  `framekernel/src/syscall.rs`: `keyboard_read`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none beyond those of the code that it changes
- **Architecture decision:** ADR-0021's Amendment 2, P6, and ADR-0022, I1, for what the system call does
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-26. The Chief Security Architect's
  session read both parts and the kernel source behind them (one AI review), 2026-12-26. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, `cargo xtask names-gate`, and `cargo xtask boot-typed-keys`, whose programs read their keys
  by this way
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The rule** is that no stop's message carries a value in the files that a person's keys go through. Its check is in the tool's part,
`docs/engineering/provenance/xtask/420-no-message-with-a-value-in-the-keyboards-files.md`, with the list of those files.

**What changed:** `keyboard_read` took the events out of the keyboard and made their bytes itself, in the file of all the system calls.
Now `read_key_bytes` does both in the keyboard's own file, and `keyboard_read` is given the bytes alone. So the list of files ends with
the keyboard's own, and the names gate holds the new function to the two files that may name it.

**What stayed:** the events are taken under the keyboard's lock and become bytes once it is released. The bytes are copied to the program
last, in one copy, since a copy can fault. What a program gets, in which order, and each error are as before.
