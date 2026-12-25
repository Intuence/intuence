# TASKS item 457: the comparison with a Mac leaves CI's workflow, and the gate holds its text

- **Files:** `src/merge_rule/macs.rs`, new: `IMAGES_TEXT`, `PACKAGE_AROUND`, `PACKAGE_JOBS`, `problems`, `text`,
  `around`, `job`, `lines`, and the tests `today_s_workflow_of_the_images_is_as_its_text_says`,
  `today_s_workflow_of_the_package_is_as_its_texts_say`, `a_file_that_isn_t_there_compares_nothing`,
  `another_line_anywhere_in_a_held_text_is_refused`, `another_line_outside_the_package_s_jobs_is_refused`,
  `what_isn_t_held_may_change` and `a_change_is_left_out_as_the_merge_rule_says`. `src/merge_rule.rs`: `JOBS` and `LEAVING` without the job, `gate`, and
  the head text. `src/merge_rule/shapes.rs`: `SHAPES` without the job. `src/merge_rule/held.rs`: comments alone.
  `src/merge_rule/forms.rs`: `what_stays_open_passes`. `src/merge_rule/tests.rs`: `MAY_BE_GONE`,
  `the_site_job_runs_its_list_in_order`, and without `the_comparison_with_a_mac_may_leave_and_nothing_else_with_it`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 457, on owner item 640 and the Founder session's word (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. Three AI sessions have read it: the coordinating session, the Chief
  Security Architect's and the Founder's
- **Licensing status:** unchanged
- **Test evidence:** lane B's runs on the development Mac, 2026-12-25, in a clone of its own, on `main` `b8943cf0` with a
  stand-in for owner item 640's entry, which `main` did not have yet, and with the change before this one (tree `715397a0`).
  Sixteen planted faults, each alone, were each refused by the tests named for it beforehand, in the planned words. With
  nothing planted, all 100 tests of the merge rule passed before and after the sixteen. The gate refused each of the thirteen
  that lie in a workflow's file alone, and passed before and after those thirteen with nothing planted. Nothing under
  `.github/`, in `src/merge_rule.rs` or in `src/merge_rule/` differs between `b8943cf0` and the `main` that both changes stand
  on, so the faults were not planted again. The pull request says what ran on this commit
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** `images-on-macos` was a job of `ci.yml`, so the merge rule asked for its result, and GitHub often has no Mac for
it (owner item 640). It is now a workflow of its own, `images-on-macos.yml`, with two jobs: `linux` makes the images and
keeps them, and `macos` has the steps that the job had, line for line. `package.yml`'s comparison is parted in the same
way: `same-bytes` compares the two Linux jobs, and `same-bytes-mac` compares Linux with the Mac.

**What holds now.** No job asks for the results of these comparisons, so one that no longer compares would show nowhere.
The gate holds them as text, a script's lines too:

- **`images-on-macos.yml`** whole, its events among it.
- **`package.yml`:**
  - **Both comparisons,** `same-bytes` and `same-bytes-mac`.
  - **The jobs whose numbers they compare,** `linux`, `ubuntu` and `macos`. Otherwise the job on the Mac could hand on
    Linux's own number, run on Linux, or write a number without starting the package, and the comparison would be green.
  - **What stands outside its jobs,** wherever it stands, the events apart. A `defaults:` there names the shell of every
    step, so `shell: bash -c true {0}` would let both comparisons be green without running a line of theirs. `BASH_ENV`
    in the `env:` there names a file that bash reads first. The plain reader of the merge rule gives these lines, as it
    does for `ci.yml`.

Empty lines and comments aren't held. The judge of a pull request doesn't read these texts, since they decide no merge.
It does hold the new file's rights to reading, and its actions to the hashes that the other files have.

**What leaves a change out of the workflow** is a list of four patterns, because GitHub decides it before any job runs. A
test holds the list to what the merge rule calls a document and to the public index's folder.

**What this does not hold.** In `package.yml`, the events and their lists of paths, the job `loader-wait`, and the job
`windows`, whose number `same-bytes` prints and doesn't compare. The events decide whether these jobs run at all, so an
alpha's release asks for a green run of both workflows on its own commit, by name (`docs/ALPHA_PLAN.md`). And nothing here
says whether a session made its run on the development Mac before a merge.
