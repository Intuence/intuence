# TASKS items 425 and 444: what alpha-qa asks a start without a window in place of its last page

- **Files:** `src/groups.rs`, `src/start.rs`, `src/each_start.rs`, `README.md`; `docs/engineering/QA.md`, the note under group D
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's, of 2027-01-01, under owner items 440 and 615. `QA.md` has it word for word. The order
  of the two pages is `docs/design/ALPHA_SCREENS.md`'s, since TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session: read the commit whole and each planted fault against the order of the tests'
  assertions, 2027-01-01, by reading alone. It found one forecast that was wrong, before anything ran. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2027-01-01 on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`,
  on drafts of the first seven commits of this pull request, with the same code. What ran on the commits themselves stands in it
  - **16:48Z to 16:53Z, each of the seven by itself:** format and Clippy with `-D warnings` clean; 350, 355, 356, 370, 374, 379 and 381
    tests of the library, and 9 in `tests/` each time
  - **16:53Z to 16:58Z, 104 planted faults on the last one,** one at a time: 80 older ones of the first five commits, 3 in the kept hashes
    of row K12, 10 in page 1's marks, and 11 in this commit. Each was caught by the test named beforehand, with the forecast words. The 381
    tests passed before and after them
  - **The script ended with 1 all the same.** The words of one older fault fit a second one's log too: the keyboard's device that stays, and
    another device that goes in its place. Sharper words, which ask for the disk's device as well, were held against all kept logs and fit
    the right one alone. The same two had overlapped on 2026-12-31. From 17:31Z to 17:33Z both ran once more with the sharper
    words, behind the commit of `425-how-long-page-one-stood.md`: each was caught by words of its own, and the script ended with 0
  - **17:00Z to 17:03Z:** row K12 on the package of pull request 716's head (`425-the-file-of-row-k12.md`)
  - **17:03Z to 17:10Z, nine real starts** of that package, the group `start` and the five of row K8: 48 rows passed, none failed, 2 were
    not run (K8's two other parts), and 9 are for a person, as forecast for every row. In each of the six starts without a window page 1
    stood with its six rows until the picture, and no reading had the last page on it. In the group's own one page 1 was last read 0.26 s
    before the picture, and 34 readings came from the picture on
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** Since TASKS item 444 the last page comes only behind the typing program, and the start file ends a start without a window before
that. So D2, D3, D5 and D4's first half had nothing to look at there, and stood as "not run". In starts with a window they are asked as
before, on the same file.

**What such a start is asked now.** Each of the three can fail:

- **Page 1 stood with its six rows until the picture.** The last reading of page 1 has the rows, and the first one of the picture comes at
  most 2 s behind it. The limit is this tool's own. In the starts that were looked at, no other screen was read between the two.
- **Page 1 had all its marks:** the row of D4 that every start has (`444-page-ones-marks-in-every-start.md`).
- **No reading had the last page on it.** Only readings from the picture on are counted, since that page can't come earlier. Without such a
  reading the row fails, and doesn't pass.

**Which starts.** Every one without a window, in whatever group, the five of row K8 among them. They need no further start for it, since
their screens are read like any other. Two rows at the run's end speak for all, and name each start that isn't asked, with the reason.

**How the package is told.** By the record's own last line of the checks, which the package's start file names too, and by the record's line
that the program did not start. Never by a version number. A package from before the program keeps D2 to D5 as they were.

**What it doesn't show.** That the last page would be right in such a start. Nobody sees it there, and the kernel doesn't know whether
there is a window.
