# TASKS item 425: the line on the number pad names the key of a Mac too

- **Files:** changed: `src/lib.rs` (one sentence of the status), `src/tests.rs` and `src/tests/model.rs`
  (the same sentence, which each of them has written out for itself)
- **Authoring agent or contributor:** a Claude Code session (the coordinating session), Claude Opus
  5.6, 2027-01-02. The Chief Researcher, an AI session, found that the design had asked for it
- **Applicable specifications:** none from outside
- **Architecture decision:** ADR-0024 T12: if the "clear" key of a Mac arrives as Num Lock, the line
  becomes "The number pad is off. Num Lock turns it on; on a Mac, the clear key." A tool tried it on
  2027-01-02 on one Mac, in the window of QEMU 11.2.0, and it did. No person has pressed the key of
  a real number pad
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** MIT OR Apache-2.0
- **Test evidence:** on the development Mac on 2027-01-02, all 50 host tests of the crate passed, and
  Clippy named nothing, on the host and for `x86_64-unknown-none`. One planted fault, in which the
  program alone keeps the old line, was caught by exactly the seven tests named beforehand. The
  page with the new line was drawn by the crate itself at 1280 by 800, on an empty field, behind a
  letter, and behind a letter and a plus sign. Two AI sessions read the three pictures, each alone,
  and have the same text in every row. No person has read them, and no start had shown them by then
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

**No test is new.** Three that were there already ask whether the whole page fits with each line of
the status. Two look at 18 sizes of the screen from 640 by 400 to 1280 by 800, one with made-up
letters and one with the font of the release. The third has that font on four of the sizes, at every
scale at which the page fits. They take the lines from the tests' own list, so they ask it of the
new one.

**The control for the three pictures:** with the old line the crate drew, to the last pixel, the page
that a start of the package had shown on its real screen before.
