# TASKS item 445: the first controls join xtask's lists

- **Files:** `src/main.rs`: `intuence-controls` in `FREESTANDING_LIBS`, and one call in `no_panic_check`.
  `src/probe_names.rs` (new): the names that the crate's probe has to bring into its object. `src/doctests.rs`: the controls
  `own-words-from-run-time` and `own-words-that-are-blank`, and the constant `OWN`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-23. The HCI Architect session
  named the two edits for the examples and sent the 15 names as the compiler wrote them
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T3 (d), T5 to T10
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask doctest-gate` finds each of the tree's 22 examples that must not compile named by one of
  22 controls. `probe_names` has five tests of its own: each of the 15 names is held by its own symbol alone, and with any
  one of them gone the check refuses and says which. On 2026-12-23 the library was also built twice on a Mac, and a small
  script read both objects with this list. The whole one held all 15 names. With the call of `children` taken out of the
  probe, that name was missing and no other. `cargo xtask check` runs the five tests, the two new controls, the crate's
  tests, Clippy on the host and both freestanding targets, and the no-panic check
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`intuence-controls` is a library that programs will link, so `cargo xtask check` treats it as it treats `intuence-keys`:
its tests on the host, Clippy for the host and for both freestanding targets, and the no-panic check, which reads the
library's own object file.

Most of the crate is generic over the text engine, and such code is in a library's object only if something in the library
uses it. The crate has a probe for that, `src/probe.rs`. The check now asks for the 15 names that the probe brings, so that
a probe that brings less fails, and doesn't pass unseen. The names are compared by parts. The marks for the crate and for
the places inside a name are left out, since they change with the compiler.

Two things stay unseen. A new entry point is asked for only once somebody writes it into the list. And a short function
that the compiler hands on to whoever calls it isn't in the object.

Two examples in the crate's documentation must not compile: a control's name made from a text that was read at run time,
and a name of blanks. Each has a control now. The first makes the field of `Own` public. The second lets the check take
blanks for something visible. With either edit the example builds, which shows that it was refused for the reason that it
names.
