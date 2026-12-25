# TASKS item 427: the program closes its keyboard and draws on, or ends by its own fault

- **Files:** `tests/kernel/typed-keys/src/main.rs`: `alone` and `deeper`, both new, `main`, four steps of `Step`, and the declaration of
  `mapped`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** unchanged
- **Architecture decision:** ADR-0022's Amendment 2, and its dated note of this item; ADR-0021's Amendment 1 for the fence after what is
  drawn
- **Source dependencies:** `tests/kernel/first-frame/src/mapped.rs`, compiled into this program too
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole draft, and the drawing that came after it, each before its
  run, 2026-12-25. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask boot-typed-keys`, which starts the program both ways, and compares what it says of each
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Two more words can be given to the program at its start.

**With one of them** it maps the display and draws 64 pixels, closes its keyboard's handle, draws 64 others in the same place, and reads
them back. So its loan of the screen goes on without the keyboard's. It says whether it read what it had drawn, and leaves the screen
alone until it is let go. It doesn't go on drawing while the three keys come: its next access would end it, and the boot has to ask for
a second loan for it.

**With the other** it calls itself until its stack is full, and the page below the stack, which isn't there, ends it with a page fault.
It needs no `unsafe` for that.

**`unsafe`:** the program holds none of its own. It compiles `first-frame`'s `mapped.rs`, which has all of it, so there is one copy.
