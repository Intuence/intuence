# TASKS item 436: two CI jobs share the frame allocator's proofs, and the Kani gate compares CI's whole job

- **Files:** `src/kani.rs`: `Jobs`, `Share`, `ProofFile::jobs`, `ProofFile::own_name`, `KANI_JOB`, `line_counts`,
  `next_key`, `kani_job_lines`, `workflow_problems`, `share_problems`, `file_share_problems`, `control_job_problems`, and
  the tests `the_job_is_the_text_the_gate_knows`, `a_shared_file_has_each_harness_in_one_share` and
  `a_control_lies_in_one_job`. `src/merge_rule/tests.rs`: `kani` joins `code_passes_only_when_every_job_did`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 436, on the Founder session's word (owner items 440 and 615). The Chief Security
  Architect session set the comparison of the whole job, for SF-55
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session and the coordinating session each read the whole change on 2026-12-23. No person
  has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** lane B's runs on the development Mac, 2026-12-23, each in a clone at `5067f416`. `split-1` tried four
  edits on the gate as it was. `split-2` ran the change itself: xtask's 1358 host tests, its 31 quick gates and
  `cargo xtask check` passed, the two jobs' lists together are the old job's, and each planted fault was refused as
  predicted. No proof ran in them: CI's two jobs run the proofs
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** CI's job for the frame allocator's proofs ended at 116 minutes in a run where every other job had ended by about
56 (run 51175825635). Its work is 49 separate runs of `cargo kani`, so it can be shared. Two jobs now run it:

- `intuence-frame-single-frames`: making an allocator, and single frames. 11 harnesses and 18 controls.
- `intuence-frame-runs-and-reclaim`: runs of frames, and taking memory over. 5 harnesses and 15 controls.

By the log of CI job 158058040191 the two take about 59 and 54 of its 113 minutes. No harness, control, bound or option
changed, and `frames/proofs.rs` is untouched.

**The lists.** Each job's harnesses are written out in `PROOF_FILES`. Nothing says "the rest", so a new harness is in no
job until someone puts it into one. The gate refuses:

- a harness that is in no job's share, or in two;
- a name in a share that the file does not define;
- a control whose harnesses lie in two jobs.

`cargo xtask kani` runs the gate first, so each job then stops before its first proof.

**The workflow's job.** The gate held three lines of CI's job `kani`: the installation, the matrix and the step that runs
the proofs. Other changes to the job could have left a part unproved while it passed: an `exclude:` under the matrix, an
`if:` or a `continue-on-error:` on that step, and a `defaults:` on the job. On a copy of `5067f416`, xtask's host tests and
31 of its gates passed each of the four, and the whole `cargo xtask check` passed all four together. None of them was ever
on `main`, by a count over the 70 versions of `ci.yml` there up to `7f974d71`: 56 hold the job, and none has one of the
four. This is SF-55.

The gate now compares the whole job with one text, `KANI_JOB`, in which only the matrix's list comes from `PROOF_FILES`.
Any other line is refused, whatever it says, and so are the same lines in another order.

- **Comments.** A comment on a line of its own, and a line that is empty or holds spaces alone, are left out of the
  comparison. Such a comment may hold printable ASCII only, so that it can hold nothing but a comment. Leaving these lines
  out is right only while no `run:` of the job is a block of several lines. None is.
- **Where the job begins and ends.** It begins at its key below the line `jobs:`, and ends only at the next key. Every
  other line between belongs to it. This rests on `merge-rule-gate`, which holds `jobs:` and each job's key to one plain
  form, each once, and on the test named below.
- **The cost.** A change to the job, a new version of a pinned action included, is made in both files.
- **The workflow's top.** Its keys and its environment reach every job. The test
  `ci_runs_on_pull_requests_and_main_alone_and_reads_only` in `src/fuzz.rs` already holds them as they are.

**The merge rule** is unchanged. It sees one result for the whole matrix, and passes code only if that is `success`. Its
test now also tries `kani` as failed, cancelled and skipped.

**What this does not hold:**

- The gate holds the lists to the file of proofs. A proof or a control taken out of both is seen only by a reader.
- It holds the job's text, and not the scripts that the job runs.
- A pull request's own workflow file and gates judge it (TASKS item 229).
