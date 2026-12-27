# TASKS item 420: a check refuses a stop whose message carries a value, in the keyboard's files

- **Files:** `developer-tools/xtask/src/kernel_stops_keys.rs`, new: the check with its host tests;
  `developer-tools/xtask/src/listed_names.rs`: the names gate runs its source half, and one more name;
  `developer-tools/xtask/src/kernel_stops.rs`: the list of kernel stops asks its other half; `developer-tools/xtask/src/typed_keys.rs`:
  one more file that may name the typed build's flag
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** ADR-0021's Amendment 2, P6
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-26. The Chief Security Architect's
  session read both parts and the kernel source behind them (one AI review), 2026-12-26. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the check's own host tests, `cargo xtask names-gate`, and `cargo xtask kernel-stops` on both kernels that `check`
  builds
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why:** once a person may have typed into a program, a stop's report leaves out the registers that can hold a key. The message at its
top stays. Some of Rust's own messages carry the value that the code had in hand: an index with the length, the two sides of a
comparison, the error that an `unwrap` found. In the files that a person's keys go through, no stop may have such a message.

**The list of files** is in the check, with the condition on which the keyboard's boot check stands outside it.

**Two halves,** since neither sees everything:

- The source half reads those files in the names gate. It takes a written stop only with one fixed text, and no `expect` or `unwrap` at
  all. It also holds that a part of a listed file is on the list too.
- The compiled half goes over every stop that a kernel image holds, wherever the list of kernel stops is held. It sees the checks that
  the compiler puts in, which stand nowhere in the source. It takes the kinds whose message is the same whatever the numbers were.

**The keyboard's boot check** is called once, from `kernel.rs`, before the verdict. The names gate holds the one caller and its place in
the text. That the text's order is the run's order there was read on 2026-12-26 by the session that wrote the check, an AI.

**What the check doesn't show:** it is about messages. What a report prints besides its message is the rule of the kernel's part,
`docs/engineering/provenance/framekernel/420-what-a-stop-shows.md`. And it knows the files by a list. A file that begins to handle keys
has to be put on it.

**Planted faults,** on 2026-12-26, in turn `p-faults-1`, on the development Mac, with the change on `main`'s commit a85b8b04. Each of the
eight was planted alone, and each was caught by what was named for it before: seven at the names gate, and one by
`cargo xtask kernel-stops` in both kernels. For the message with a value the gate said: "`panic` has another message than one fixed text,
and a person's keys go through here". With nothing planted, the names gate and both kernels passed before the first fault and after the
last.
