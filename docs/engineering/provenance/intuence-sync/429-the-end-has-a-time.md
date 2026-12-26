# TASKS item 429: the hand-over's model holds the time at which the loan ended

- **Files:** `framekernel/frame/sync/src/models.rs`: `Lent::bring_back` and the model
  `handover_the_key_ends_the_loan_whenever_it_comes`, with two constants
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's Amendment 7, F1: when a loan of the screen ended
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask loom`, which runs the model and its five controls
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The model compiles `framekernel/src/keyboard/screen.rs` itself, and that file now keeps the time of a loan's end. So the model gives the
keys a time and the record's way out a later one, and holds that the end is the keys' own time in every order. It is a check of the
record's rule and no measure of a clock: the model has none.

The time is asked for last, once the model has found that the keys ended the loan. So a wrong time alone gives its words, and the four
controls from before are caught by the words that caught them.

Nothing of the crate as it ships has changed.
