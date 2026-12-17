# TASKS item 359: the provenance gate fails when an open item's entry says its work is not on `main` while that work is

- **Files:** `developer-tools/xtask/src/provenance/landed.rs` (new) and its tests (`provenance/landed/tests.rs`, new); `provenance.rs` (the gate's call and its fourth line); `provenance/items.rs` (`closed_rows`, which `closed_items` now reads through); `developer-tools/xtask/src/merge_rule.rs` (`is_document`, now visible to the crate).
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-14.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 359 under the Founder session's word (owner item 440), on the plan `t359-plan.md`, with Q1 (the list alone), Q2 (owner item 430's list) and the three additions of 2026-12-14.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** the provenance module's 60 host tests, 11 of them new in `landed`, with the fixture of TASKS item 261's entry as it stood at `main` `48a04c1c`; the gate on the tree, which passes with no open item's claim standing (C0); C6, TASKS item 261's entry and Closed row put back as they stood at `48a04c1c`, refused by the gate and then undone; the 31 quick gates and `cargo xtask check` once before it landed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

TASKS item 353's half judged closed items only, so an open item whose entry still said "Not on `main`." after its code had landed went unseen; six such entries were found on 2026-12-14. The gate now reads the item list as the issues gate does (`issues::read_backlog`), and for each open item (one with no row in the Closed table, whose row is its landing) takes the last claim in its lines, its numbered line included, since a title often carries a status: "not on `main`" or "not landed", in any case, outside double quotes, whatever follows it ("not landed, not pushed", "not landed: it lands with …", "Not landed on `main`."), unless what follows is on a short closed list of continuations that make it a description. A later bullet whose leading bold words hold "landed" and not "not" answers it ("**Landed** on `main` …", "**The first piece landed** …"; not "**Still not landed:**"). A claim that stands while a commit of `HEAD`'s history, not a merge, names the item in its subject and changes something that is not a document by owner item 430's list is refused, naming the item, its line and up to three commits with a path each. That list has one entry today, " while", for TASKS item 359's own title, "…its work is not on `main` while that work is"; a use it does not cover is a claim, and an entry that did not mean one says it in other words. A fourth line of the gate counts the open items whose claim stands. It does not see an entry with no status at all, the "## Task contracts" sections, which piece of an item a commit is, or a subject that names an item only in passing.
