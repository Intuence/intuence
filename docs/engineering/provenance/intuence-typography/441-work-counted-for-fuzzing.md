# TASKS item 441: the engine counts its work for the fuzz target text_engine

- **Files:** new: `src/cost.rs`. Changed: `Cargo.toml` (the feature `count-work`), `src/lib.rs`,
  `src/chars.rs` and `src/tables.rs`
- **Authoring agent or contributor:** a Claude Code session (the HCI Architect), Claude Opus 5.6,
  2026-12-24
- **Applicable specifications:** none beyond the earlier steps'
- **Architecture decision:** ADR-0024 T9: what a call costs follows the text's length
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, one AI review, by reading: the whole change. The
  Founder session's, also an AI session: the whole difference, by reading. The Chief Security
  Architect's, also an AI session: the whole difference but for the bytes of the seeds, by reading,
  and none of it run. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one run on a Mac, 2026-12-24, 05:07:44Z to 05:10:32Z, on the files as this
  commit has them: the crate's 46 host tests passed with the feature and without it. A release build
  without the feature compiled, and one with it was refused by the crate's own words. 19 faults were
  planted in this crate, and the harness's tests caught each. `cargo xtask check` hasn't run on this
  commit
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

The fuzz target `text_engine` judges, among other things, what a call costs. A clock can't tell that,
so the engine counts: how many characters it reads, and how many it looks up in its tables. Both are
counted where every reading and every look-up goes through, with one line each.

**Nothing that ships can have the counters.** They are behind the feature `count-work`, and
`src/lib.rs` has a `compile_error!` for a build with that feature and without debug assertions. That
line alone holds it. It fires in every release build, and the calls that build what ships name
`--release`, by the coordinating session's reading at `93e2f4d7`. No list of features exists that
would have to name it, as far as the coordinating session's search went; xtask's closed files
weren't in that search.

**The two numbers are atomic,** so the crate still has no `unsafe` code. They are sums since the
program began, and hold nothing of a text. A caller takes the difference around one call.

`src/lib.rs`, `src/chars.rs` and `src/tables.rs` got their present form here, after the runs that
the entry on the signs names. This run had them as they are.
