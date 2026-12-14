# TASKS item 360: a task's provenance is an entry file of its own, in its crate's folder

- **Files:** `developer-tools/xtask/src/provenance/entries.rs` (new) and its tests (`provenance/entries/tests.rs`, new); `provenance.rs`; `provenance/items.rs` and its tests.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-14.
- **Applicable specifications:** CLAUDE.md 7.12 §6, as owner item 552 accepted its words; decision item 122.
- **Architecture decision:** none; TASKS item 360 under the Founder session's word (owner item 440), on the plan `t360-plan.md`, way (a), with Q3.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** 45 host tests of the provenance module, among `xtask`'s 1,202 passing; live controls C1 to C6 on the tree, each plant undone; the 31 quick gates and `cargo xtask check` once, on the code's commit, `94984c6e`.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The provenance gate reads an entry file for each later task's own part of a crate's fields, in the crate's folder under `docs/engineering/provenance/`, and the crate's row is no longer edited for it (CLAUDE.md 7.12 §6). `provenance/entries.rs` holds each file to the form: its folder a crate with a row, its name the item and a short name, its first line the item, "Files" and §6's ten other fields once each and in order, none empty, a narrative, and no bare reference. The gate takes a crate's closed items as cited in its row or its entries, and its dependencies as named in either; the licence stays the row's. Its first two lines are as before, and a third counts the entry files. The changeover moved no row's text, shown by a script that compared the table's rows and the gate's lines at the parent and at the commit: the second line differs only by the changeover commit itself, which names TASKS item 360 and changes `xtask`. The live controls C1 to C6, and the host tests, are listed in TASKS item 360's entry in `docs/engineering/TASKS.md`. This file is the first entry file, and landed with the code.
