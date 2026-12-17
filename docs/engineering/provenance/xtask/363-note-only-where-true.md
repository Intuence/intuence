# TASKS item 363: the hardware records' note about the console log stands only where it is true

- **Files:**
  - `developer-tools/xtask/src/product_name/table.rs` (`When`, and `NOTES` with when each note applies);
  - `developer-tools/xtask/src/product_name.rs` (`note_for`, `with_note`, `log_keeps_an_earlier_name`, `log_note`, the pass's `false_notes`, and the gate's line for them);
  - its tests (`product_name/tests.rs`);
  - `developer-tools/xtask/src/product_name/kept-lines.txt` (TASKS item 83's line, by hand, with a comment line).
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-16.
- **Applicable specifications:** none.
- **Architecture decision:** none. TASKS item 363's plan (`t363-plan.md`, SHA-256 `011b7e7a…81cb9`), accepted with Q1 to Q3 by the coordinating session, which the Founder session let stand (owner item 440).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - the tests `a_kept_document_gets_its_note_once`, `the_console_log_note_stands_only_where_a_log_beside_the_record_keeps_an_earlier_name`, `the_gate_names_a_false_console_log_note` and `the_notes_that_say_nothing_of_another_file_apply_always`, with the rest of `product_name`'s tests and `xtask`'s;
  - the product-name gate on the committed tree, and three faults planted on it;
  - the 31 quick gates and `cargo xtask check`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** The rename put each note of `NOTES` after the first line of every file its pattern matched, and the product-name gate refuses a file the rename would still change. So every hardware record had to carry "The console log beside this record keeps the earlier name as the machine printed it.". The seven records from before the rename each have that log, and each log holds an earlier name, so the note is true of them. A record written after the rename with no log, the KVM guest's on an AMD EPYC 9V45 of 2026-12-14, could not land without a false sentence.

**What changed.**
- **Each note states when it applies.** The archived directives' note and the dated records' head line apply always: each speaks only of the file it is on, or of entries written before the rename, so each is true wherever it stands. The hardware records' note applies only where its claim holds: a file beside the record, with its name and `.log` for `.md`, that the pass reads (in a checkout, a tracked file), holding either earlier name's six letters in any case.
- **The pass does the rest.** It puts that note in where its condition holds, as the rename puts in the others. Where its condition does not hold, it adds nothing, and the gate refuses a record that carries the note anyway: "…its note says the console log beside it keeps the earlier name, and no log beside it that the gate reads holds one; take the note out (TASKS item 363)".
- **The rule for the old records is unchanged.** Their condition is read from their logs on every run, and nothing is decided by the date in a file's name. A record dated after the rename that quotes an older machine's log takes the note, and one dated before it with no log takes none.

**TASKS item 83's line,** owed here:
- TASKS.md:541's heading said "not landed", though the item landed in PR 47, merge `1c9c7a96`. Only the status was corrected.
- The line keeps the earlier name it was written with, so it is a kept line. Its one hash in `kept-lines.txt` was replaced by the new line's, `58ddbd50…5982` for `ee13f841…f57c`, with a comment line above it naming this item.
- The file is otherwise the rename's, written once.
