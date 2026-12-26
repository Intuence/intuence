# TASKS item 456: the merge rule holds the coverage step's new limit

- **Files:** `src/merge_rule/shapes.rs`, one number in the coverage job's shape. `src/merge_rule/forms.rs`: the test
  `a_matrix_and_an_environment_are_held`, which plants a shorter limit in that step and finds its line by the number
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 456, on the Founder session's word (owner items 440 and 615), by TASKS item 333's
  rule
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. The Founder session reads it line by line before the merge
- **Licensing status:** unchanged
- **Test evidence:** the pull request says what ran on this commit
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** The step "Measure what the host tests cover" may fail without failing its job, so the merge rule holds its whole
line, its limit in it. The limit goes from 80 to 95 minutes for a time, and the job's own from 90 to 105. The job's isn't in
its shape.

**What this does not do.** It makes nothing faster. TASKS item 456 stays open for that.
