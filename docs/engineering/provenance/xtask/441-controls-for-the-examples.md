# TASKS item 441: controls for the examples of `own!` that must not build

- **Files:** `src/doctests.rs`: the line that `own-words-that-are-blank` names, the control `own-words-that-end-a-line`, and the
  comment above them
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T3 (d) and T6 (a); TASKS item 166 for the controls
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session's, one AI review, by reading: the change whole. The HCI Architect session's, also an AI
  session: the change whole, by reading. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask doctest-gate` finds each of the tree's 23 examples that must not compile named by one of 23
  controls, and each control's texts once. `cargo xtask doctest-controls` runs inside `cargo xtask check`, which the pull
  request names
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The signs for hidden characters changed the examples above `Own` in `ui/controls/src/own.rs`. Each that must not build now
stands beside one that does, and there is one more: a name with a line feed in it. The list here still had the old line of the
example with blanks, and no control for the new one, so `doctest-gate` refused the joined parts.

The new control lets a line feed pass in `can_be_a_name`. The example then builds, and the one with blanks still doesn't. The
control for blanks does the opposite. So each example is refused for the reason that it names.
