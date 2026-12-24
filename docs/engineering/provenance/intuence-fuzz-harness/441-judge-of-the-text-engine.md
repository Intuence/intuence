# TASKS item 441: the judge of the text engine's six calls

- **Files:** `src/text.rs` and `examples/seeds_text.rs`, new; `src/lib.rs` (the module and its line
  in the head); `src/devices.rs`; `Cargo.toml`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none; the judge holds the engine to its own promises
- **Architecture decision:** ADR-0024 X4, its part for text; T3 (d), T5 and T9
- **Source dependencies:** `intuence-typography` is added, with its feature `count-work`
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the whole change. The
  Founder session's, also an AI session: the whole difference, by reading. The Chief Security
  Architect's, also an AI session: the whole difference but for the bytes of the seeds, by reading,
  and none of it run. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one run on a Mac, 2026-12-24, 05:07:44Z to 05:10:32Z, on the files as this
  commit has them: the five tests of the judge and one of the module that it shares passed. They
  caught all 24 planted faults, 19 in the engine and five in the judge and its seeds. The harness's
  other tests weren't run in it, and `cargo xtask check` hasn't run on this commit
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each input is any bytes and two places. The six calls get it twice, as words in one line and as
those of a field with many lines. The head of `src/text.rs` names what each run is judged by, E1 to
E7.

**What isn't asked:** which letters and which line places are the right ones. Unicode's own test
files, a second form of the rules and a second reading of the data do that in the engine's tests. A
text over the engine's limit isn't asked either, since the input is cut before.

**The judge doesn't ask the engine what is hidden.** By itself it knows 4,224 of the 4,276 hidden
characters. 4,141 are named by hand, and the rest are the control characters and the spaces that the
standard library knows. For these 4,224 it holds that the letters and the line places are the ones
that a sign would give. The other 52 run through every other promise, and the engine's own tests
hold them as signs. Two small programs, of this session and of the Chief Security Architect's, found
all 4,224 on the engine's list.

**The text is cut at a third of the engine's limit.** A sign has three bytes, so a longer input of
bad bytes would be too long as it is shown, and refusing it would be right.

**The judge's messages hold counts and places,** and nothing of the text. That is true of them
alone: the fuzzer itself prints a failing input, as for every target. Here that is made-up text. The
head of `src/text.rs` says it less exactly, and is mended with the file's next change.
