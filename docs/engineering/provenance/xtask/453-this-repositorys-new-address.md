# TASKS item 453: the issues gate knows the repository's new address

- **Files:** `src/issues.rs`: the constant `THIS_REPOSITORY`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** none
- **Architecture decision:** none; owner item 635
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session's, one AI review: the whole change, by reading, and the new test tried once with the old name in
  the workflow. No person has reviewed it
- **Licensing status:** unchanged (MIT OR Apache-2.0)
- **Test evidence:** the tests of `issues.rs` take the address from this constant, so they hold the rule and not the name
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

An item in `TASKS.md` may link to one kind of issue: the outside report that it came from, in this repository. The gate knows
the repository by this constant, and the job that writes the issues refuses such a link in a run of any other repository. The
owner moved the repository to `Intuence/intuence` on 2026-12-24. No item has such a link today, so nothing was refused between
the move and this change.
