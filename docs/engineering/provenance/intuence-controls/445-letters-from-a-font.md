# TASKS item 445: the controls draw letters from a font

- **Files:** new: `src/font_engine.rs`, `src/reach.rs`, `src/tests/drawn.rs`. Changed:
  `Cargo.toml`, `src/canvas.rs`, `src/engine.rs`, `src/field.rs`, `src/layer.rs`, `src/lib.rs`,
  `src/look.rs`, `src/own.rs`, `src/probe.rs`, `src/tests.rs`, `src/tests/engines.rs`,
  `src/units.rs`, `src/window.rs`; and the workspace's lock file
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T3 (d), T5, T8 and T9, and its rule on what can be printed
- **Source dependencies:** new: `intuence-typography`, which lays a text out and draws a line, and
  `intuence-font`, which reads the font. For the tests, `made-fonts`. As before: `intuence-keys`
  and `intuence-rendering`
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it. Chief Architects, an AI session: read the whole
  draft, the list of planted faults and the test script before the run, and the run's log after it,
  2026-12-24. The Founder session, also an AI session: read the whole draft and found no fault in
  it
- **Licensing status:** unchanged
- **Test evidence:** one run on a Mac, 2026-12-24, 23:06:39Z to 23:39:17Z. It passed on its first
  launch. All 54 host tests passed, 16 of them new, and so did the 5 examples in the documentation.
  Clippy passed on the host and for `x86_64-unknown-none`, with warnings as errors. All 76 planted
  faults were caught, each by the tests named for it beforehand: 40 are new, and 36 are those of
  this crate's earlier runs in the files that change here, planted again. The same run read the
  compiled library. It held each name that was asked for. Outside it calls six functions of
  `intuence-typography`, two of `intuence-keys` and two of `intuence-rendering`, and `memcpy`,
  `memset`, `memcmp`, `Formatter::write_str` and the check for UTF-8, and nothing else. Each of the
  three libraries has a look of its own. Six controls of the look were each named: four planted
  calls of other kinds, and two names that were missing. All fonts were made up in the tests: no
  picture was looked at, and nothing of the release's font was seen. This run was on the commit
  before this one was joined, as the narrative's end says
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The code was written from ADR-0024 and from the same plan as the drawing in `intuence-typography`.
No other system's controls or text fields were read, and no screen, wording or measure of one was
copied.

**What is new.** `FontEngine` puts the text engine behind the calls that a control knows. It is the
one place that knows units on one side and whole pixels on the other. Each test of the label and of
the field now runs on it as well, with a made-up font, beside the two false engines.

**No program uses it yet.** Alpha 2's typing program will be the first (TASKS item 444).

**A control has two boxes now.** One is for its words, and lines are laid out in it. The other is
longer, since a letter can reach a little past its own place. It is the one that is cleared, moved
and shown, so nothing of such a letter stays behind. A field leaves 5 units at each end, and a
label 8. Both numbers are first choices. A test with the release's font has to show whether they are
enough. It is in the typing program's part (TASKS item 444), and passed there on 2026-12-25 with a
copy of the font, for the letters that can be typed. No test in this change shows it.

**No text can vanish without a word.** If the engine refused a text, the control would show an
empty line and nobody would know why. So a window asks for the engine's own limit before it takes a
text. It refuses letters of more than 64 pixels in the same way, and that error is new.

**What one key costs is not measured yet.** The engine empties the whole drawing memory, 264,576
bytes, after each line that it draws. On the development Mac one emptying takes 2.4 microseconds
(2026-12-31; the figures are in `intuence-typography`'s entry `445-drawing-a-line.md`). That is none
of the processors that this system is for. How long a whole key takes is measured at the first boot
with letters.

**One planted fault leaves no trace on a picture:** a field that draws its words as if they came
from outside, in one line. The engine draws nothing for a line feed that ends a line, whatever it
is told about the words. So the test engines compare the kind of the words when a line is laid out,
drawn and searched, and that catches it. A second fault stands beside it: no line feed ends a line.
That one is caught on the picture itself.

**The random test is shorter on the engine with a font:** 2,000 changes, where the two false
engines get 50,000 each, since real letters take longer.

**It sets lines from left to right only.** In a window whose words begin on the right, its letters
would begin at the wrong edge. No window of the release is like that, and the type's own comment
says it.

**A second probe for the no-panic check.** `FontEngine` is generic, as `Window` is, so the compiled
library would hold none of it. `src/probe.rs` brings in one with 64 places. `cargo xtask check`
asks for its names from the commit that puts them on its list. One small function is still not in
the compiled library: `FontEngine::new`, which needs a font. It has no index, no sum and no loop.

**One older test asks for less at four pairs of scales, and for more at the other eight.**
`every_word_is_whole_at_each_scale` drew at twelve pairs. At four of them the heading's letters
would now be larger than 64 pixels, and the window refuses them. For those four the test holds the
refusal in place of the whole words. The reason is ADR-0024's note of 2026-12-24 to T9: such a size
is refused as a whole. The Founder session, an AI session, accepted the change on 2026-12-31 (owner
items 440 and 615). Nobody can change a scale in Alpha 2.

**A person who needs large words must not meet that refusal.** So the same note asks for three
things before a person can ever change a scale. The scale for everything gets a highest value. The
limit of 64 pixels rises until the largest words of the release's own controls fit with both scales
at their highest. And a host test holds that. None of the three is built: that is TASKS item 481.

**Joined on 2026-12-31.** This part and the one in `ui/typography` were two commits of 2026-12-24,
`d12e3ebb` and `758b8ad6`, and were never pushed. The R&D Lead session (Claude Opus 5.6) put them
as one on top of the change that brings the release's font. No byte of their source files changed,
and the lock files were merged. What ran for the joined commit is in TASKS item 445's own entry,
since a commit can't hold the result of its own tests.
