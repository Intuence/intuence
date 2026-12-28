# TASKS item 246: a shared object says whether the known references are all, and a value set once goes with its cell

- **Files:** `framekernel/frame/src/objref.rs` and `framekernel/frame/src/once.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23, 2026-12-26 and 2026-12-27
  (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work and the Chief Security Architect's session (an AI session) each read the changes to `objref.rs` and
  `once.rs` on 2026-12-27, the three new `unsafe` blocks among them. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the host: 534 tests passed (2026-12-27), three new ones among them. The boot proof "programs started by
  programs" uses all of it. Without the `Drop` its last line fails (`ready-1`, 2026-12-27)
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`ObjectRef::are_all` and `ObjectRef::are_all_unmarked` hand the question on to the count in `intuence-sync`. Each has one `unsafe` block,
for the same reason as `deref`: the reference that asks keeps the object alive.

`SetOnce` drops its value when the cell goes. Before, a cell inside an object never gave back what it held. No such cell on `main` held
anything that has to be given back, so nothing was lost there. The new `Drop` has one `unsafe` block, whose comment says why the value
can't be half written at that moment. A static cell never goes, so nothing changes for one.
