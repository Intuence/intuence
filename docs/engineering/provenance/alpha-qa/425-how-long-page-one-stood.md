# TASKS item 425: alpha-qa takes how long page 1 stood from the moment when it goes for good

- **Files:** `src/start.rs`, `src/groups.rs`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** none. The second for which page 1 stands with its last mark is TASKS item 426's
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read both drafts whole and the new planted faults against the test's readings,
  2027-01-01, by reading alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2027-01-01 on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`.
  The first draft lacked the count of how often page 1 went. The second has the commit's code
  - **17:29Z to 17:31Z, the first draft:** format and Clippy with `-D warnings` clean; 382 tests of the library and 9 in `tests/` passed;
    then 6 planted faults, one at a time, all caught
  - **17:43Z to 17:48Z, the second draft:** the same tests, and 7 planted faults, 4 of them new here, and 3 older ones that go into the
    same function. Each was caught by the test named beforehand, with words of its own
  - **17:49Z to 17:53Z, the two files with a planted last mark,** built from the second draft and started once each: all 12 rows of each
    passed, with 89 of 89 marks, the last one an X in one and a question mark in the other. Each stood for 1.03 s, read every 0.26 s at
    the least. **Page 1 was seen to go three times in the one start and twice in the other.** So the old way would have taken another
    moment in both
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** On two files with a planted last mark the tool asks whether page 1 stood for its second with that mark. It took the
time at the first moment when page 1 went, and never again. In a real start the display's own check can be that moment: it takes the screen
in the middle of the checks, and page 1 comes back. Its last marks come after that. So the row could fail for "too short a time" though
the page stood for its second, or go by a time that isn't the last mark's.

**How it was seen.** By reading, on 2027-01-01. In six starts with a window of that day a reading had fallen on the display's check, by the
tool's own notes on what stood after page 1.

**The result of before.** Both files had run once, on 2026-12-31, and passed, each with 1.54 s. What was kept of them doesn't say at which
going of page 1 that time was taken. So nobody should build on those two, and the runs above take their place.

**What it does now.** Each time that page 1 goes, the time is taken anew, and the last one counts. Page 1 is drawn once more behind the
picture since TASKS item 444, and that drawing counts for nothing here. The row says how often page 1 was seen to go.

**A second thing in the same place:** the frame of the display's check counted as standing until another screen came, though page 1 was back
long before. It is over now when page 1 comes back. Only the time in C2's words could be wrong by it.

**What is judged otherwise:** the one row of D4 on those two files. Every other row stays as it was.
