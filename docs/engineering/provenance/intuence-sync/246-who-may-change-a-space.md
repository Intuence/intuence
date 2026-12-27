# TASKS item 246: who may change a process's memory, and how a start asks who else holds it

- **Files:** new: `framekernel/frame/sync/src/stage.rs`. Changed: `refcount.rs`, `models.rs` and `lib.rs` there
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23 and 2026-12-26 (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work read these changes on 2026-12-27, the models among them. The Chief Security Architect's session (an AI
  session) read `stage.rs` and the changes to `refcount.rs` and `lib.rs` on 2026-12-27, and not the models. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the host: 199 tests passed (2026-12-27). Loom: nine new models, each with its controls. The whole of Loom's
  list passed with them on 2026-12-27: 106 models, and 169 controls that were each caught, in 221 runs. The object of this crate for
  the kernel's target asks for no symbol that it didn't ask for before
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`Stage` says whose an address space is: its creator's, nobody's while a start is at it, the kernel's while the child is ready, or its
own. `close` moves it under the lock of the mapping records, and compares after that. The other way round, another thread of the creator
could map an object between the two.

`RefCount::are_all` asks whether the references that the caller knows are all there are. `are_all_unmarked` reads the count first and
the mark after it: a count without the other reference comes with everything that its holder did before.

`HandedOver` is the one way back to the creator once the space is the process's own and its thread was refused. `Place` holds at most
one ready child, once.

The models run these types with the crate's own lock and count. Loom's results hold within each model's bounds.

A good start beside one that fails is searched in two models, one for each of the two ways in which a start fails late. **Two failing
starts at once aren't searched any more.** One model with both was stopped after 25 minutes without an end (2026-12-27, on the
development Mac). Why the two are enough is by reading, and not by a model: a start touches the child only between its `close` and the
step that gives the space back or hands it over for good, and one that finds the space closed takes one lock and ends. If each failing start
leaves the child as it found it, the second one meets what the first one met. Two controls take that very step away, one in each model.
