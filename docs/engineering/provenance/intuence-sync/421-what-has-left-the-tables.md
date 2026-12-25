# TASKS item 421: what has left the page tables is held until a request has completed

- **Files:** `framekernel/frame/sync/src/leaving.rs`, new: `Leaving` and four tests; `framekernel/frame/sync/src/lib.rs`:
  the module's declaration; `framekernel/frame/sync/src/slots.rs`: the comment on `Counts::pages`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23, from its plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's notes of 2026-12-24 under TASKS item 421
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** The coordinating session and the Chief Security Architect session, both AI sessions, read the change on
  2026-12-23. On 2026-12-24 the second one compared the final files with what it had read. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 187 host tests passed on a trial commit with the same code, 2026-12-24. New:
  `a_request_that_completes_releases_what_is_held_once`, `a_stall_keeps_what_is_held_until_a_fresh_request_completes`,
  `an_answer_since_the_stall_releases_nothing_by_itself` and `what_is_still_held_at_the_drop_is_kept_for_good`. The controls
  are in TASKS item 421's entry, planted in copies of `5067f416`, where this crate's changed files are the same
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`Leaving` holds something from the moment it leaves the page tables until a request to drop its translations has completed on
every processor. Only such a request releases it. If it is dropped before that, what it holds is kept for good. The module has
no `unsafe`, no atomic and no lock.

`worth_asking` says whether a further request is worth sending. It is never a proof that the page is out of reach, and the
module's text says so.
