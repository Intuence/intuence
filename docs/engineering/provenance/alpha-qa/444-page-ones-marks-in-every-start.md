# TASKS items 425 and 444: alpha-qa asks every start for page 1's marks (row D4)

- **Files:** `src/each_start.rs` (new); `src/groups.rs`, `src/start.rs`, `src/screens.rs`, `src/lib.rs`, `README.md`;
  `docs/engineering/QA.md`, row D4
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's word of 2027-01-01, under owner items 440 and 615: the row stands for every start, by
  page 1 and the record alone, and is never left out
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read the commit whole and each planted fault against the order of the tests'
  assertions, 2027-01-01, by reading alone. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2027-01-01 on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`,
  on a draft with the same code. What ran on the commit itself stands in its pull request
  - **16:48Z to 16:53Z:** format and Clippy with `-D warnings` clean; 379 tests of the library and 9 in `tests/` passed, five of them new
  - **16:53Z to 16:58Z:** 10 planted faults in this commit, one at a time, among the 104 of `444-three-things-without-a-window.md`, each
    caught by the test named beforehand, with words that no other fault left
  - **17:00Z to 17:10Z, real starts** of the package of pull request 716's head (021217f5): page 1 had all its marks in each of the two
    starts for row K12, and in each of nine more, the five of row K8 among them
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was missing.** `QA.md`'s row D4 wants a picture with all of page 1's marks in every start. The tool had three gaps there:

- **A start without a window lost the row in silence** where no reading fell on its last page. Starts outside the groups that read the
  pages, the five of row K8 among them, never had it. The coordinating session found the first of the two.
- **A mark that no reading had was called "not run".** The list calls it a failure, since page 1 stands for a second with all of them
  (TASKS item 426).
- **A half page could take the whole one's place.** Since TASKS item 444 page 1 is drawn once more behind the picture, until the typing
  program draws. A reading in the middle of that has a part of its marks.

**What it does now:**

- **The row needs page 1 and the record alone,** and no last page.
- **One row at the run's end speaks for every start,** whatever its group. It fails if one start lacks a mark. It names each start that
  isn't asked, with the reason: it didn't come to the end of its checks, or its screen shows no pages.
- **"Not run"** is a start whose page 1 didn't read, one with two readings a second or more apart, and one of a package from before TASKS
  item 426. Whether the page stands for its second is taken from the package's own screens' page.
- **Page 1 is the one read last before the picture.** The record's own line on the picture tells it from the second drawing. The reading
  with the most marks isn't taken in its place, since a page that loses marks would pass then.

**What was judged before.** In the results that are kept on the development Mac, 15 starts of 2026-12-31 and 2027-01-01 have a row on page
1. Each had as many marks as the record has checks. So none of them would be judged otherwise now. A start that had no such row can't be
told.

**No older test asks less.** The older tests of the marks stand for a package from before TASKS item 426, and keep what they asked.
