# TASKS item 445: the rules' tests run with letters from a font

- **Files:** new: `src/tests/release_font.rs` and `examples/page_picture.rs`. Changed:
  `Cargo.toml`, `src/lib.rs`, `src/tests.rs`; and the workspace's lock file. No line that the
  program runs has changed
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-25
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T3 (d), T9 and T12
- **Source dependencies:** new, for the tests and the example alone: `intuence-crypto`,
  `intuence-font`, `intuence-outline`, `intuence-typography` and `made-fonts`. As before:
  `intuence-controls` and `intuence-keys`, and `intuence-rendering` for the tests. One test reads
  the engine's limit from `ui/typography/src/layout/draw.rs`
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. The coordinating session, an AI session: read the
  whole draft, the list of planted faults and the test script before the runs, and each run's log
  after it, 2026-12-25
- **Licensing status:** unchanged. The release's font is not in this change
- **Test evidence:** two runs on a Mac, 2026-12-25, each on its first launch. The first was
  05:51:37Z to 06:01:35Z, on this crate and on `intuence-controls` together. All 22 host tests of
  this crate passed. None of them is new. All 57 host tests and 5 examples of `intuence-controls`
  passed too. Clippy passed on the host and for `x86_64-unknown-none`, with warnings as errors. All
  25 planted faults were caught, each by the tests named for it beforehand: 4 by the tests of this
  crate, and 21 by those of `intuence-controls`. One is new, and 24 had been caught in earlier
  runs. The same run read both compiled libraries, and each held every name that was asked for.
  Outside of itself and of the project's crates for controls and keys, this one calls `memcpy`,
  `memset`, `memcmp` and `Formatter::write_str`, and nothing else. Eight controls of the look were
  each named: five planted calls of other kinds, and three names that were missing. All fonts were
  made up in the tests: no picture was looked at, and nothing of the release's font was seen. The
  second was 06:21:18Z to 06:23:06Z, on this crate with the four new tests. In an ordinary run 26
  host tests passed, and the four that need the font were ignored by name. Without the font's name
  each of the four failed, and with another file as well, as they have to. With a copy of the
  release's font, whose SHA-256 was compared, all 30 passed. Clippy passed on the host and for
  `x86_64-unknown-none`, with warnings as errors. All 10 planted faults were caught, each by the
  tests named for it beforehand, in runs with the font. One of them is caught by a test that needs
  the font and by no other: half of the limit counted one step too few. The example drew the page
  into a file, and refused to write over it. How the page looks is no part of this evidence
- **Known external firmware/data dependencies:** four tests need the release's font. They know it
  by its SHA-256, and take its place from an environment variable. An ordinary run ignores them
- **Open-source references consulted (§3):** none

## Narrative

The controls have a third test engine: the real one, with a font that is made up. The tests of the
rules that ran on both false engines run on it as well.

**Four tests ask what a made-up font can't answer.** Is every letter that can be typed whole, at
each scale, and does nothing of it stay behind when it is gone? Is every word of the page whole?
Does the page fit on each screen, with three lines in the field? And does the most costly line take
no more than half of the steps that the engine allows?

**Each of them draws everything twice.** What the controls drew is drawn once more by the text
engine alone, on a larger sheet where nothing is cut. Then all of it has to be in the picture that
a person sees. So a fault in the text engine itself would be in both, and these tests would not
show it. The engine's own tests are for that.

**The four are not in an ordinary run.** They are ignored there, and a run of their own asks for
them. So nobody may count them as passed because an ordinary run is green. What does the checking
runs every time, with made-up fonts that hold faults on purpose.

**The most costly line is worked out, and not looked for by trying:** from the steps of each letter
that can be typed, and from the least width that it can have beside any other.

**The example draws the page into a file,** for a look at it on a development computer. No gate and
no job of the CI runs it.

**What these tests can't show.** They compare pixels. Whether the page is easy to read is for
people, and nobody outside the project has tried it.
