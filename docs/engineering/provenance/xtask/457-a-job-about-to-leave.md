# TASKS item 457: a job of CI's workflow leaves in two pull requests, the rule first

- **Files:** `src/merge_rule.rs`: `LEAVING`, `missing`, `without_result`, `refusals`, `run`, `workflow_problems`, `gate`
  and the head text on a job removed or renamed on purpose. `src/merge_rule/held.rs`: `FILES`, and the test
  `the_file_of_the_comparison_with_a_mac_may_only_read`. `src/merge_rule/tests.rs`: `MAY_BE_GONE`,
  `results_that_name_too_little_are_refused`, `every_job_the_list_holds_must_have_a_result`,
  `a_job_about_to_leave_is_still_in_the_list`, `a_job_is_missed_unless_it_is_about_to_leave` and
  `the_comparison_with_a_mac_may_leave_and_nothing_else_with_it`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 457, on owner item 640 and the Founder session's word (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. Three AI sessions have read it: the coordinating session, the Chief
  Security Architect's and the Founder's
- **Licensing status:** unchanged
- **Test evidence:** lane B's runs on the development Mac, 2026-12-25, in a clone of its own, on `main` `b8943cf0` with a
  stand-in for owner item 640's entry, which `main` did not have yet. `cargo xtask check` passed there on this change (tree
  `b5de8ee9`), with 5,025 tests. Five planted faults, each alone, were each refused by the tests named for it beforehand, in
  the planned words. With nothing planted, all 94 tests of the merge rule passed before and after them. Nothing under
  `.github/`, in `src/merge_rule.rs` or in `src/merge_rule/` differs between `b8943cf0` and the `main` that this change stands
  on, so the faults were not planted again. The pull request says what ran on this commit
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** The judge of a pull request is built from `main`'s tip and asks for a result from every job that the tip's list
holds. So a pull request that takes a job away always had a red merge rule, and the rule for that case was a merge word
that quoted the red line. Since decision item 591 GitHub takes no pull request into `main` whose merge rule is red,
whoever merges it. So a job could no longer leave at all.

**What holds now.** `LEAVING` names the jobs that are about to leave, `images-on-macos` alone.

- **For the judge:** a job in it needs no result. One that has a result still needs `success`, or the `skipped` that its
  kind of change allows. The judge prints a line for each such job that has none.
- **For the gate:** a job in it may be missing from `ci.yml`. One that is there still has to be needed by the last job.
- **Every other job** is asked for as before, by both.
- **The second pull request** takes the job from `ci.yml`, `JOBS` and `LEAVING`, so no job stays in the list. A test
  refuses a name in `LEAVING` that `JOBS` doesn't hold: a later job of that name could be missing, and nobody would see it.

Both ask one function, `missing`, which takes the list as an argument. Its test passes lists of its own, so it holds when
`LEAVING` is empty too. The tests write what `LEAVING` holds a second time, so one job more there fails three of them.

**The new workflow's file** is in the list of files that the merge rule knows, before it is there. It has no row in the
list of rights to write, so the merge rule refuses it if it asks for one.

**Between the two pull requests** any change could take this one job out of `ci.yml`, and no other. It would be read: the
judge names a change of `ci.yml` and prints the line above.
