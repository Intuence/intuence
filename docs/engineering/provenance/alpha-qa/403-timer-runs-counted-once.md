# TASKS item 403: each run of the timer's check is counted once

- **Files:** `src/groups.rs`: `timer_runs`, its use in `timer_words`, and the test
  `each_run_of_the_timer_s_check_is_counted_once` with its two records' lines
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from lane C2's plan of the same day
- **Applicable specifications:** none; the lines are the kernel's own (TASKS item 394)
- **Architecture decision:** none. The plan was accepted on 2026-12-22 (owner item 440)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole change on 2026-12-22 before it was compiled.
  Lane D, an AI session too, read it the same day, by reading only, and "found no record in which the new count is wrong".
  No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 99 passed, the new one by its name. Control: with the old count in the code,
  that test failed, with 3 where 2 is right
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The kernel writes one line for each run of its timer's check, `APIC timer: run N: ...`. For some runs it writes a second,
`APIC timer: run N of M ...`, which says what became of the run. The tool counted both, so a run that was measured again
counted twice. It now counts the first kind alone. The kernel writes that line in one place, once for each run that ended and
before it decides anything about the run. So a start that was stopped during its first run still says 0 runs.

The test's lines are those of two real records, word for word, from TASKS item 394's turn `faults2-1`, whose kernels had a
fault planted in the timer's runs. The old count stands beside the right one in the test: 3 against 2, and 8 against 4.

The number is only printed, in a start's words in a report, and no outcome rests on it. Reports written before this can show
too many runs, and none was changed.
