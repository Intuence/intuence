# TASKS item 445: drawing a line, each letter as a small picture in shades of grey

- **Files:** new: `src/layout/draw.rs`, `src/layout/draw/tests.rs`. Changed: `Cargo.toml`,
  `src/layout.rs`, `src/lib.rs`, `src/tests.rs`; and both lock files, the workspace's and that of
  `tests/fuzz`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none beyond those of the steps before it
- **Architecture decision:** ADR-0024 T3 (d), T4 (step 9) and T9, and its rule on what can be
  printed
- **Source dependencies:** `intuence-outline`, which fills an outline. `intuence-font` and, for the
  tests, `made-fonts`, as before
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. Chief Architects, an AI session: read the whole
  draft, the list of planted faults and the test script before the first run, and the log of the
  second, 2026-12-24. The Founder session, also an AI session: read the code after the run and
  found no fault in it. It asked for one change, in the tests' comments, so that each says what its
  test holds
- **Licensing status:** unchanged
- **Test evidence:** three runs on a Mac, 2026-12-24. The first, at 22:46:18Z, stopped at once,
  before any test: Clippy named a copy in one test that isn't needed. That one line was changed,
  and it asks for the same as before. The second, 22:47:15Z to 22:57:10Z, passed. All 98 host tests
  passed, 21 of them new, and so did the 5 tests of the fuzz target `text_engine`. Clippy passed on
  the host and for `x86_64-unknown-none`, with warnings as errors. All 50 planted faults were
  caught, each by the tests named for it beforehand. The compiled library held each name that was
  asked for. Outside it calls five functions of `intuence-font` and five of `intuence-outline`, and
  `memcpy`, `memset`, `Formatter::write_str` and the check for UTF-8, and nothing else. Two planted
  calls of other kinds were each named. `intuence-outline` has a look of its own. The third,
  23:01:18Z to 23:01:31Z, came after the change to the tests' comments, and no other line changed:
  the formatter, Clippy for both targets and the 98 host tests passed again. The planted faults
  were not run again, and each still finds its place in the code. All fonts were made up in the
  tests: no picture was looked at, and nothing of the release's font was seen. These runs were on
  the commit before this one was joined, as the narrative's end says
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

The code was written from ADR-0024 and from a plan of this session. The Chief Security Architect,
Chief Architects, the R&D Lead and the Founder session answered its questions before any code was
written, and the Founder session decided the open points under owner items 440 and 615. All of them
are AI sessions. No other system's text engine was opened, neither its source nor its documents.

**No program draws with it yet.** The controls draw with it since the same commit
(`intuence-controls/445-letters-from-a-font.md`). No speed was measured but the one below, nothing
was drawn on a screen, and nobody has looked at a picture. So this step says nothing about how
letters look, in the release's font or in any other.

**The shades that the tests expect were worked out by hand.** For five of the pictures, and for the
steps of the costly letters, a small script then came to the same numbers. It follows the rules of
the filler as this session read them in its source. So a wrong reading would be in both.

**The drawing memory.** After each call that draws a line, the drawing memory is empty: no point,
no crossing and no shade of any letter is left in it. This says nothing of the stack. The Chief
Security Architect asked for it. One test holds it for six lines: two that are drawn whole, one
with a flawed drawing, one that runs out of steps and one that runs out of room in the filler, and
one that goes past the line's own limit. A line that the layout refuses never reaches the memory;
no test asks for that. All of the memory is emptied each time, since a count of what was used could
be wrong. On 2026-12-31 one emptying took 2.4 microseconds on the development Mac, an Apple M1 Max,
in an optimized build for the Mac itself: the middle of nine rounds, which lay between 2.35 and
2.43. A line of 40 letters took 65 with its emptying, and a line of one letter 3.9. The letters were
plain squares of a font made for the tests. The Mac is none of the processors that this system is
for, so the figures claim nothing. What a whole key takes is timed at the first boot with letters.

**One planted fault was planned and left out:** "the engine goes on after a flaw in the second
reading". A letter of several drawings is read twice, once for its size and once to be filled. The
second reading reads the same bytes, with just the steps that the first one took. So it can't fail
after a first one that went well, and no test can reach that way out. The Founder session took the
fault out of the plan before the first run. The way out stays in the code, with a comment that says
so. What the fault was meant for is held in two other places: a flaw in the first reading makes a
box of the whole letter, and the steps of the second reading are set aside.

**One planted fault is caught elsewhere than planned.** With the whole room filled in place of the
letter's box, the test on the cost of both readings still passes, since both sides of its
comparison cost more. The tests on the shades and on where a picture begins catch it. The list of
faults said so before the run.

**The limit for one line still has to be held against the release's font.** `LINE_STEPS` is
2,000,000 here, which is a first number. It has to be at least twice what the most costly line of
the release's font takes. The test that holds it needs that font, so it lands with the typing
program's part (TASKS item 444). The tests here hold what happens at the limit, for a number about
as large as this one. On 2026-12-25 that test passed with a copy of the font, in a run of the typing
program's part alone.

**What isn't noticed.** If one drawing of several leaves no shade, the letter is drawn without it,
and nothing says so. And two drawings that lie over each other and go around in opposite ways would
leave a hole. Both depend on the font, so the release's font gets a test of its own for each. They
are in `ui/typography/font/tests/release.rs`, for each character by itself.

**Two names that only tests use.** `Layout::pieces` and its `Piece` have no other user, since the
drawing reads the laid-out row itself. They become a thing of the tests with this crate's next
change. A new test then holds them against what is really drawn.

**Joined on 2026-12-31.** This part and the one in `ui/controls` were two commits of 2026-12-24,
`758b8ad6` and `d12e3ebb`, and were never pushed. The R&D Lead session (Claude Opus 5.6) put them
as one on top of the change that brings the release's font. No byte of their source files changed,
and the lock files were merged. What ran for the joined commit is in TASKS item 445's own entry,
since a commit can't hold the result of its own tests.
