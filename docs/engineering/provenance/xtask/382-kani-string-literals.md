# TASKS item 382: the Kani gate allows `kani` in listed drift-test files' string literals, counted; the merge rule's Verus paths; two rows of the kernel-stops sites list

- **Files:** `developer-tools/xtask/src/kani.rs`; `developer-tools/xtask/src/merge_rule.rs` and
  `developer-tools/xtask/src/merge_rule/tests.rs` (`VERUS_PATHS` and its test); and rows 848 and 862 of
  `developer-tools/xtask/src/kernel_stops_sites.tsv`
- **Authoring agent or contributor:** lane B (Claude Opus 5.5), 2026-12-18; the merge rule's paths and the two rows on
  2026-12-19
- **Applicable specifications:** CLAUDE.md §73; the Kani gate's rule (TASKS item 143); the merge rule's Verus
  condition (TASKS item 149); the kernel-stops sites list's rule (TASKS items 337, 350 and 367)
- **Architecture decision:** the coordinating session's ruling of 2026-12-18 on the drift tests' finding, with the
  Founder session's control 5; the Founder session's ruling of 2026-12-18 that the drift tests' module be declared
  exactly `#[cfg(test)]`; the Founder session's word of 2026-12-19 that the three real files join `VERUS_PATHS`, and its
  reading of `take_all` that re-paired the two rows; all under owner item 440
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session read the change whole, and the Founder session the declaration's rule; the
  coordinating session read the merge rule's change; the Founder session read `take_all` at the merge and on `main`
  before the two rows changed; no person has reviewed any of it
- **Licensing status:** unchanged
- **Test evidence:** `cargo test -p xtask` whole, with the exemption's ten tests and the declaration's twelve each by
  name; rustfmt's check and Clippy on xtask's every target; `cargo xtask kani-gate` passing on the tree. For the merge
  rule, `cargo test -p xtask` whole with `verus_runs_when_the_handle_tables_real_code_changed` and TASKS item 149's four
  Verus tests by name. For the two rows, `cargo xtask check` whole on the merge, which runs TASKS item 337's check
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The Kani gate refuses the word `kani` outside the proof modules' declarations. The handle table's drift tests name
`cfg(kani)` three times as text, to leave Kani's proof modules out of what they compare, and on 2026-12-18 the gate
refused them. The coordinating session chose an explicit, listed, narrow exemption over any way of writing the word
that the gate cannot see.

`STRING_KANI` lists the two files, each with the number of times the word stands in it outside its comments, under
one folder, `STRING_KANI_FOLDER`. The rules:
- **Where:** in a listed file, each occurrence must stand inside a string literal that opens and closes on its line
  and is not in an attribute, as xtask's own lexer (`lex`) reads the file.
- **How many:** the count must be exact.
- **The list:** it may name only `.rs` files of that folder that the tree holds, each once.
- **The module:** since the tests became framekernel's test module, `framekernel/src/lib.rs` must declare it once,
  exactly `#[cfg(test)] mod verus_drift;`.

What it does not catch is stated beside the list:
- a listed literal that a macro puts into an attribute;
- files that are not `.rs`.

Both are accepted for files built only for framekernel's own tests, which hold no harness: `cargo xtask kani` asks for
framekernel's library alone.

## The merge rule's Verus paths (2026-12-19)

Verus's job runs only when a file its proofs rest on changes. The list held TASKS item 149's copy and its real file,
and `tests/verus/`, which holds this item's copy and its checks, but not the real files this item's copy rests on:
`framekernel/src/handles.rs`, `framekernel/frame/src/nospec.rs`, whose `index` the copy stubs, and
`runtime/abi/src/lib.rs`, whose `Handle` and `Error` it stubs. A change to any of them alone would have skipped the
proofs. They join the list, with a test of their own and six near-misses that must not count: Kani's proofs of the
table, the drift tests, and four paths that only resemble the three. The drift tests stay off the list, since a
change to them changes nothing Verus proves, as TASKS item 149's own drift test is off it.

## Two rows of the kernel-stops sites list (2026-12-19)

`kernel_stops_sites.tsv` lists the growth in `HandleTable::take_all` with a digest of its holder, rows 848 and 862.
This branch's Verus form of `take_all` changed the holder, so the merge with `main` failed TASKS item 337's check. The
Founder session read `take_all` again at the merge and on `main`, found the same shape, and re-paired the two rows:
the digest `1a88afa1706fbc9b` and a reason that names the new lines and that reading. Nothing else in them changed.
