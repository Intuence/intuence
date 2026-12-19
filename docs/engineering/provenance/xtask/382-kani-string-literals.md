# TASKS item 382: the Kani gate allows `kani` in listed drift-test files' string literals, counted

- **Files:** `developer-tools/xtask/src/kani.rs`
- **Authoring agent or contributor:** lane B (Claude Opus 5.5), 2026-12-18
- **Applicable specifications:** CLAUDE.md §73; the Kani gate's rule (TASKS item 143)
- **Architecture decision:** the coordinating session's ruling of 2026-12-18 on the drift tests' finding, with the
  Founder session's control 5; the Founder session's ruling of 2026-12-18 that the drift tests' module be declared
  exactly `#[cfg(test)]`; both under owner item 440
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session read the change whole, and the Founder session the declaration's rule; no
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo test -p xtask` whole, with the exemption's ten tests and the declaration's twelve each by
  name; rustfmt's check and Clippy on xtask's every target; `cargo xtask kani-gate` passing on the tree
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
