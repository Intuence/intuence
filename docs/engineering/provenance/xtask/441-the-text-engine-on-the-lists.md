# TASKS item 441: the text engine joins xtask's lists

- **Files:** `src/main.rs`: `intuence-typography` in `FREESTANDING_LIBS`. Outside the crate: one line of `deny.toml`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T4; owner item 625 for Unicode License v3
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged for this crate
- **Test evidence:** on the development Mac, 2026-12-24, through the project's own commands: PLACE-EVIDENCE
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**One library.** Programs will link it, so `cargo xtask check` treats it as it treats the font's reader: its tests on the
host, Clippy for the host and for both freestanding targets, and the no-panic check on the library's own object file. That
check doesn't see a short function that the compiler hands on to whoever calls it (TASKS item 448).

**One licence more in `deny.toml`,** for this library alone. Its tables are written from Unicode's data, so its manifest says
`(MIT OR Apache-2.0) AND Unicode-3.0`. The list for every other package stays as it was, and a third-party crate under
that licence is still refused.

**One line of the coverage measurement's own file** counts `text-tables`, the tool that writes the tables. The owner added
it by running a small program (owner item 631). It stands in a commit of its own, directly before this item's first.

PLACE-OWNER-STEPS
