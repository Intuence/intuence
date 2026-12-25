# TASKS item 427: a space says what became of the display in it

- **Files:** `framekernel/frame/src/userspace.rs`: `DisplayPast` and `UserSpace::display`, both new, two fields of `UserSpace`,
  `UserSpace::map_display` and `UserSpace::take_display`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** none
- **Architecture decision:** ADR-0022's Amendment 2, and its dated note of this item
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole draft before the run, 2026-12-25. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests and Clippy. What the new function answers is judged by the host tests of the
  Framekernel's `picture.rs`, with made-up answers. No boot asks it but the alpha's, and there only the case without the three keys
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

A space already kept where the display was last mapped in it. It now counts how many pages of that mapping the kernel's own way back
took out, and notes a mapping that was refused because the display was no longer lent. All of it is written under the space's turn to
change. `UserSpace::display` reads the three together, for a boot proof that judges how a program ended.

Nothing in the kernel decides anything about a mapping by them. No `unsafe` was added or changed.
