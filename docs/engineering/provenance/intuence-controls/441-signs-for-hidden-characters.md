# TASKS item 441: which words may end a line, and two examples for `own!`, the second step

- **Files:** changed: `src/canvas.rs`, `src/engine.rs`, `src/field.rs`, `src/own.rs` (its comment)
  and `src/tests.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T3 (d) with its notes of 2026-12-24, T5, T6 (a), and its
  threats
- **Source dependencies:** as before. Its tests take one file from `ui/typography`'s
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the first draft whole. It
  found one fault in a test's made-up data, which was mended before the first run. The Chief
  Security Architect's, also an AI session: the whole change, by reading. It ran none of it. The
  Founder session's, also an AI session: the whole change, by reading, but for the data lines of
  `tables/letters.rs`. With a small program of its own it worked the list out from the commit's
  copies of Unicode's files, and got the same 22 ranges and 4,276 code points. No person has
  reviewed it
- **Licensing status:** unchanged
- **Test evidence:** a run on a Mac, 2026-12-24, 04:08:18Z to 04:35:56Z, on the files as they land.
  All 37 host tests of the crate passed, and the five examples of `own!`: two that must compile and
  three that must not. All 6 planted faults were caught, each by the test named for it beforehand.
  Three more, planted in `own.rs`, made the examples compile that must not, each those that were
  named. In one run the examples lost the mark that they must not compile, and the compiler's own
  words said why they don't. No picture was looked at: the text in the tests is a made-up engine's
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`Text::typed` let a line feed end a line whatever the text was. Two calls take its place:
`Text::from_outside`, in which nothing ends a line, and `Text::typed_in_lines` for the field of many
lines.

The examples of `own!` that must not compile now stand each beside one that does and differs in one
word. The two planted faults on `own.rs` that TASKS item 445 lacked are in this change's run.

**`Caret` and `Canvas` could print a width.** Both stood on `main` with a derived `Debug` until this
change. `Caret` holds the cursor's place, and a `Canvas` can be cut to one letter's box. Letters
differ in their width, so for a short text either can tell the text. A new test asks of every public
type what it can tell, and that test made the authoring session look at `Caret`. The Chief Security
Architect, also an AI session, found the way through `Canvas`. Both print their name alone now.
