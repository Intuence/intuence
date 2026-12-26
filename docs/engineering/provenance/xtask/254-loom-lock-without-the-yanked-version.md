# TASKS item 254: Loom's lock without the yanked version

- **Files:** `src/loom.lock`: the version and the checksum of `pin-project-lite`. `src/supply_chain/tests.rs`: `ONE_IGNORED`
  and `an_ignored_entry_ends_on_its_day`. Outside the crate, `deny.toml` and `supply-chain/loom/config.toml`. The approved
  checksum, in `APPROVED_THIRD_PARTY`, is changed by the coordinating session in a commit of its own
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** TASKS item 254, on owner item 642 and the Founder session's word (owner items 440 and 615)
- **Source dependencies:** unchanged for xtask itself. In Loom's lock, which only Loom's models on the host use,
  `pin-project-lite` is 0.2.19 in place of 0.2.17. No other package of that lock changes
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change. The library's difference between the two versions was read whole by the
  coordinating session, an AI session. No person has read it. The Founder session, an AI session too, accepted that reading
- **Licensing status:** unchanged. The library is `Apache-2.0 OR MIT` in both versions, with the same two licence files
- **Test evidence:** on one Mac (Apple M1 Max), 2026-12-26: all of xtask's tests, the four planted faults below, and `cargo xtask
  check` on the last commit of this change, with all 97 Loom models and 152 negative controls. Each model tried as many orders
  as in an earlier `check` with 0.2.17
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none for writing code. The coordinating session read `pin-project-lite` 0.2.17
  and 0.2.19, and where `tracing` 0.1.44 and Loom use it, on 2026-12-26, to review a dependency. The session that wrote this
  change opened none of them

## Narrative

**Why.** crates.io withdrew 0.2.17 on 2026-12-02 for a fault that 0.2.19 mends. `deny.toml` had an entry for it whose last day is
2026-12-30, and `cargo xtask deny --advisories` refuses that entry from the day after.

**The reader and the writer are two sessions.** The Founder session fetched the file, on the owner's yes to this one file: once by
itself for the reading, and once with cargo for the tests. Both are the same byte for byte. The coordinating session read it as
text before anything compiled it, and wrote half a page on it. Lane C2 made the change from that half page and didn't open the
library.

**What the reading found.**

- The library's macro refuses four things that it took before. The one that led to the withdrawal is a type with both
  `project_replace` and a pinned `Drop`, which could break the promise that a pinned value is dropped in its place.
- It has three new places with `unsafe`. They mark something for the compiler, and none of them reads or writes memory. One of
  them reaches a user's crate, and only if the pinned `Drop` there carries attributes.
- In Loom's lock `tracing` alone depends on the library. It has one pinned `Drop`, without attributes and without
  `project_replace`, so it writes nothing that the new version refuses and gets no new `unsafe`.
- The library still has no build script and no procedural macro, and it brings no new dependency.

The reading alone doesn't show that the version compiles in Loom's tree, or that the models give the same results. `cargo xtask
check` shows both.

**The test never asks what day it is.** Before, `an_ignored_entry_ends_on_its_day` read the policy's own entry, so it couldn't
stay once the entry was gone.

- **Of the real policy** it now asks one thing: each entry, if there is one, names its last day.
- **Of a text of its own,** `ONE_IGNORED`, with the old entry word for word, it asks what it asked before: the entry holds on
  its last day, and neither on the next nor in the next year; one without a day, or with a vague one, is named.
- **The day itself** is held by the job that runs `cargo xtask deny --advisories` and reads the clock. `check` doesn't hold it,
  so an old commit's tests don't turn red by themselves.

**Planted faults, forecast before any run.** All four were caught.

| Fault | Forecast | What came |
|---|---|---|
| The old entry back in `deny.toml`, without its last day | `an_ignored_entry_ends_on_its_day` fails at its first claim, on the real policy | That test, and no other |
| The comparison of days in `ignored_too_long` always passes | The same test fails at 2026-12-31, on its own text | That test, and no other |
| The old checksum with the new version in Loom's lock | `cargo xtask loom` refuses the lock against the approved list, before it starts cargo | It did. Three of xtask's tests refuse it too; one had been expected |
| The new lock with the old approved line, which is lane C2's commit alone | The same comparison refuses it, in xtask's tests and in `cargo xtask loom` | It did, in the same three tests |

**What stays as it was.** `src/supply_chain/cargo-deny-0.21.0.jsonl` and the test that reads it still name 0.2.17: they hold
what cargo-deny printed on 2026-12-03.
