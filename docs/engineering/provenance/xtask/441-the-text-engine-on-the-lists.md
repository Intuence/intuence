# TASKS item 441: the text engine joins xtask's lists

- **Files:** `src/main.rs`: `intuence-typography` in `FREESTANDING_LIBS`. `src/product_name/table.rs`: one kept file. Outside the
  crate: one line of `deny.toml`
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** none
- **Architecture decision:** ADR-0024 T4; owner item 625 for Unicode License v3
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session's, one AI review, by reading: the whole change. No person has reviewed it
- **Licensing status:** unchanged for this crate
- **Test evidence:** on the development Mac, 2026-12-24, through the project's own commands:
  `cargo xtask coverage-gate` passed, with 48 packages placed. The library's tests, its Clippy on the host and on both
  freestanding targets, and the look for calls that could stop a program run in `cargo xtask check`, which the pull request
  names. The job for licences runs on GitHub alone
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**One library.** Programs will link it, so `cargo xtask check` treats it as it treats the font's reader: its tests on the
host, Clippy for the host and for both freestanding targets, and the no-panic check on the library's own object file. That
check doesn't see a short function that the compiler hands on to whoever calls it (TASKS item 448).

**One licence more in `deny.toml`,** for this library alone. Its tables are written from Unicode's data, so its manifest says
`(MIT OR Apache-2.0) AND Unicode-3.0`. The list for every other package stays as it was, and a third-party crate under
that licence is still refused.

**One file more that the gate on product names keeps:** `UnicodeData.txt`, where one character's name holds a word that was once
this product's name. The file stands byte for byte as Unicode published it, and nobody may change it. The gate still reads
Unicode's other files.

**One line of the coverage measurement's own file** counts `text-tables`, the tool that writes the tables. The owner added
it by running a small program (owner item 631). It stands in a commit of its own, directly before this item's first.

**Two steps in `cargo xtask check` for `text-tables`,** its Clippy and its tests, right behind those for `made-fonts`. The owner
added them by running one small program more on 2026-12-24 (owner item 634), since that function is closed to every session. The
commit is `ff5b1ffb`, twelve new lines, and it's merged here as it is. The gate on the list of what is counted is red on the
commits before that merge, and green from it on.
