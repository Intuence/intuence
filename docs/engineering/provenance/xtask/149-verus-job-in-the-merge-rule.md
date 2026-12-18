# TASKS item 149: the Verus job in the merge rule, and Kani's controls of the rewritten searches

- **Files:** `developer-tools/xtask/src/merge_rule.rs`: `VERUS_PATHS`, `is_verus_path`, `holds_verus_path`, `verus`, `Runs::ForVerus`, `VERUS_JOB`, `VERUS_CONDITION`, `verus_refusals`, the `changed_files` refactor, the held line and `run`'s `verus=` line. `src/merge_rule/tests.rs`: `verus_for` and four tests. `src/kani.rs`: the three controls of `frames.rs`'s rewritten searches.
- **Authoring agent or contributor:** lane B (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 149 under owner items 561 and 571 and the Founder session's word (owner item 440), Q3 of lane B's plan: the job is path-filtered, and a skip with a path changed fails the merge rule. `verus` is a required check, as built (owner item 571).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session and the Founder session read the plan's Q3 and the evidence; no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - at `cf49d23a`: the merge rule's 43 tests passing, the four Verus tests among them (`verus_runs_only_when_a_file_its_proofs_rest_on_changed`, `verus_runs_when_the_change_cannot_be_listed`, `verus_may_be_skipped_only_when_no_file_of_its_changed`, `verus_s_job_is_held_to_its_condition`); xtask's 23 Kani tests; the Kani gate (97 harnesses, 150 controls); Clippy clean;
  - at `ade1c837`, on the development Mac, 2026-12-17: xtask's tests, 1,268 passed, 0 failed, 2 ignored; Clippy with `-D warnings` clean; the 31 quick gates passed;
  - in CI: the control runs of `ci-control/t149`, and pull request 501's run 50027528173 at `ade1c837`, where 45 jobs passed and 1 was skipped ("the public index's gates", whose files did not change), the Verus job among those that passed (1 min 8 s); Kani's three rewritten controls each caught, as the frame crate's entry quotes.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The `verus` job of `ci.yml` runs Verus's proofs and controls only when a file they rest on changed: `tests/verus/`, `frames.rs`, the two scripts (`.github/ci/install-verus.sh`, `.github/ci/verus.sh`), or `ci.yml`. It installs the pinned Verus with the first script, then runs the second, which checks the copy with `tests/verus/check.py`: the trusted base under `--no-cheating`, Verus's units by name, and every control.

`changes` answers `verus`. Every pull request needs the job's result, and the job may be skipped only when no such file changed: a skip with one changed is refused ("job `verus`: skipped, though a file its proofs rest on changed"), and a failure is refused on every kind. A change git cannot list runs it. The tests show each case.

Kani's three controls of `frames.rs`'s searches (`run-restarts-unaligned`, `free-run-without-ownership-check` and `free-run-frees-as-it-checks`) now name the text that D1 wrote, and each is still caught.
