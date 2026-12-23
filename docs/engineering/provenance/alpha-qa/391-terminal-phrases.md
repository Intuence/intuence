# TASKS item 391: a sentence of the start file is read across its rows

- **Files:** `src/start.rs`: `says`, `messages`, `has_row` and `INDENT`, with their use in the wait for the full-screen
  question; `src/groups.rs`: every place that looks for a phrase in a start's terminal; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none. The Founder session accepted the approach (owner item 440)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole change on 2026-12-23, in the very bytes that were
  then compiled. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1).
  - **The crate:** `cargo fmt --check` and Clippy with `-D warnings` clean; its tests, 102 and twice 4 passed, none failed or
    ignored, 8 of them checked by name, and the 102 passed as a release build too; the provenance gate passed. The first commit
    alone, in a copy: the same, with 101 and twice 4.
  - **Its conditions:** 14 were taken out or turned round in a copy, one at a time, and the tests caught all 14.
  - **Real starts:** the groups `start` and `machine` on the file that QA report 10 tested (`22b4106f…`), on QEMU 11.2.0 with its
    software processor. Each of the 74 rows had the outcome that it has in report 10, the 2 that failed there among them. No row of
    that file is broken inside a phrase, so this shows only that nothing else changed.
  - **Not tried:** a start file whose rows are broken inside a phrase, which comes with TASKS item 391's own change; the wait for
    the question, which needs a terminal, so it is shown by its unit test alone; Linux; Windows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** The tool looked for each phrase in the terminal's text as it stood, so a phrase had to stand in one row.
TASKS item 391 keeps the start files' rows within a terminal's 80 columns, and a sentence then goes on in the next row. A test
could fail on a start that said the right words.

**The rule.** `says` reads one message at a time, with each line break inside it, and the spaces and tabs around that break, as one
space. A blank line ends a message, and no phrase is read across it. Nothing else changes: other words between a phrase's
own words are no match, and letters, case and punctuation stay as they were printed.

**What stays as it was.** The test that wants "Stopped." alone in its row still reads row by row, in `has_row`. The record's lines
and the screen's rows are not joined: there each row stands by itself.
