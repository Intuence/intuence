# TASKS item 358: a short CI run for the public index's files alone

- **Files:** `developer-tools/xtask/src/merge_rule.rs` and its tests (`merge_rule/tests.rs`); `developer-tools/xtask/src/supply_chain.rs` and `supply_chain/vet.rs` (each job's held first lines); `.github/workflows/ci.yml`.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-14.
- **Applicable specifications:** GitHub's "Evaluate expressions in workflows and actions" (docs.github.com, read 2026-12-14; no date or version shown): loose comparisons with numeric coercion, and a default `success()` in a job's `if:`. "Troubleshooting required status checks", as read for TASKS item 229.
- **Architecture decision:** none; TASKS item 358 under the Founder session's word (owner item 440), on the plan `t358-plan.md`, with the Founder session's rulings of 2026-12-14.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged. The `site` job runs the runner's own `python3` for the folder's tests, as the Public file index workflow does.
- **Code review:** before it landed, the coordinating session read `ci.yml`'s and `merge_rule.rs`'s diffs against three points (the jobs' conditions, the verdict when `changes` fails or is cancelled, and a change that mixes the folder with other files), and the Founder session read both diffs before its word (owner item 441). No person has reviewed it. This field was brought up to date by the coordinating session.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** 37 host tests of `merge_rule`, among `xtask`'s 1,198 passing; live controls L1 to L5 on scratch commits; the five steps run on the branch; K4 and K5 run on the development Mac; on CI after landing, K1 to K5 as kept draft pull requests 462 to 466, each as designed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

A change of `developer-tools/public-index/`'s files alone, every file a plain one, both names of a rename, is a kind of its own (`Kind::Site`), and runs `changes`, `site` and `merge rule`. `site` runs `SITE_STEPS`: the folder's own tests, since the merge rule cannot see the Public file index workflow's result; then the product-name gate with the committed set of the formats' names, the document gate, `vet-gate` (which reads `files.json`), and the merge-rule gate. Those are the gates whose modules say they read the folder, or that decide the run; a gate added later that reads the folder must be added by hand. The merge-rule gate holds the job to the list, one step each, in order. `check` waits for `changes`, and documents-only runs take that much longer (CL82). `site`'s condition is `!= 'false'`, so that the pull request adding the job, judged by the judge from before it, runs it. The cargo-deny and cargo-vet gates hold their jobs' new conditions. The entry is lane C's text, written into the record by the coordinating session once TASKS item 360 had landed.
