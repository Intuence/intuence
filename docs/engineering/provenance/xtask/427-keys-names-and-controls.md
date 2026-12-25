# TASKS item 427: three more keystrokes, seven more names and four more controls

- **Files:** `developer-tools/xtask/src/typed_keys.rs`: the lines at which xtask types, and those that it looks for;
  `developer-tools/xtask/src/listed_names.rs`: seven names, and two reasons; `developer-tools/xtask/src/loom.rs`: four controls, and
  the files that the models' copy takes from the Framekernel library; `developer-tools/xtask/src/unsafety.rs`: one reason
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0022's Amendment 2, and its dated note of this item
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole draft before the run, 2026-12-25, and `listed_names.rs` line
  by line. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, `cargo xtask names-gate`, `cargo xtask loom` and `cargo xtask boot-typed-keys`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**`cargo xtask boot-typed-keys`** types the three keys at three more of the kernel's lines, and compares four more of its answers
whole. One of the four says that a program without its keyboard read back what it had drawn.

**The names gate** holds seven more names, each to the files that may use it, with the reason: what puts the record of the screen's
loan into the keyboard's core, what counts the screen as given, what takes the record out, what sets a process's flag, what tells the
core of a program's end (two names), and what says who came first.

**The Loom step** copies `handover.rs` and `keyboard/screen.rs` beside the run queue, and has four controls for the new model.

**The gate on `unsafe`** lists no new file. Two programs of ring 3 now compile `first-frame`'s `mapped.rs`, and its reason says so.
