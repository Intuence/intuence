# TASKS item 358: the `changes` cases owed since it landed, and the merge rule's kind line in the singular

- **Files:** `developer-tools/xtask/src/merge_rule.rs` (`kind_line`, which `run` now writes) and its tests (`merge_rule/tests.rs`).
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-14.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 358's owed cases, and the line's singular, at the Founder session's word (owner item 440), given by the coordinating session after TASKS item 356 landed.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** `changes_that_failed_or_was_cancelled_is_refused_on_the_short_kinds` and `the_kind_line_counts_its_files_in_words_that_agree`, with the rest of `merge_rule`'s tests and `xtask`'s; the merge-rule gate; the 31 quick gates and `cargo xtask check` once before it landed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

TASKS item 358 landed owing two cases in the merge rule's tests: `changes` that failed, and `changes` that was cancelled, on the documents kind and on the public index's kind. Each is now refused there as on code, by one line naming `changes` and its result. `changes` is the job every kind runs (`Runs::Always`), so the cases pin what the code already did. The line `merge-rule` writes of a change's kind said "1 files" of a one-file change, for documents ("documents only: 1 files") and for the public index ("the public index's files only: 1 files"), as K1's run and pull request 467's showed. That line is now `kind_line`, which `run` writes to standard error, and it says "1 file" and "N files"; a test holds both forms for both kinds, and the code line.
