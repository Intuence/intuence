# TASKS item 441: the fuzz target text_engine

- **Files:** `targets/text_engine.rs` and `dicts/text_engine.dict`, new; `Cargo.toml`; `Cargo.lock`;
  the 14 seeds in `seeds/text_engine/`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24. The seeds are written by the harness's example `seeds_text`
- **Applicable specifications:** none beyond the harness's
- **Architecture decision:** ADR-0024 X4, its part for text, as far as letters and the places where
  a line may end. Laying out and drawing any text come with those steps
- **Source dependencies:** unchanged; `Cargo.lock` names `intuence-typography`, which the harness
  brings
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the whole change. The
  Founder session's, also an AI session: the whole difference, by reading. The Chief Security
  Architect's, also an AI session: the whole difference but for the bytes of the seeds, by reading,
  and none of it run. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the target's first run, and a planted fault that no test sees, on the files as
  this commit has them. `cargo xtask check` hasn't run on this commit
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The target is one call into the harness, and it begins by showing that its build stops on an
overflow. The dictionary has 48 entries in UTF-8, since a fuzzer that changes single bytes seldom
writes a whole joiner or half a flag.

**What ran,** on a Mac on 2026-12-24, with `cargo fuzz` 0.13.2, no sanitizer, and CI's limits for
time and memory. The target ran 43,739 inputs in 61 s and found nothing. Then one fault was planted
in the engine: a thin space got no sign. No test of the harness saw it. The fuzzer found it within
11 s, its build included, in an input of 1,567 bytes.

**These runs had the target under the name `text`.** It is `text_engine` since the parts were joined,
later that day. `host-tools-gate` counts the name of every program as a name that a command line of
ours may not use, and `text` is what two of them call a variable. The judge, the limits and the bytes
of the 14 seeds are the same; in the dictionary only the comment on its first line changed.

**What the target doesn't hold,** in short; `intuence-fuzz-harness`'s entry has the reasons:

- Of the 4,276 hidden characters the judge knows 4,224 by itself. The other 52 aren't held to their
  sign here, but in the engine's own tests.
- It doesn't ask for a text over the engine's limit, nor which letters and line places are the right
  ones.
- "Nothing of the text" is true of the judge's messages. The fuzzer itself prints a failing input.
