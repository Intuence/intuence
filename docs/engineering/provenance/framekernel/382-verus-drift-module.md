# TASKS item 382: the handle table's drift tests, a test module of framekernel

- **Files:** `framekernel/src/verus_drift.rs`, `framekernel/src/verus_drift/handles.rs`,
  `framekernel/src/verus_drift/handles/tests.rs` and `framekernel/src/verus_drift/source.rs`, moved here from the
  crate `tests/verus/drift`; and in `framekernel/src/lib.rs`, the module's one declaration, `#[cfg(test)]`
- **Authoring agent or contributor:** lane B (Claude Opus 5.5), 2026-12-18
- **Applicable specifications:** TASKS item 382's specification (its 2 (b) and 3.12, and the stub comparison), accepted by
  the coordinating session on 2026-12-17; Verus's guide, for the ghost forms the strip rule takes out; CLAUDE.md §73
- **Architecture decision:** owner items 366, 561 and 571 (Verus adopted); the Founder session's route of 2026-12-18,
  under owner item 440: the drift tests as a test module of framekernel, declared only `#[cfg(test)]`, which the Kani
  gate holds to that form
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged: the module is built only for framekernel's host tests
- **Code review:** the coordinating session and the Founder session read the plan and the turn that made the move; no
  person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** before the move was committed, on its diff: rustfmt's check, Clippy on framekernel's and xtask's
  every target, `cargo test -p framekernel --lib` with the 34 drift tests each by name, `cargo test -p xtask` whole, the
  Kani and provenance gates, and the kernel and the alpha's kernel built before and after it, byte for byte the same.
  What ran after it is in TASKS item 382's entry
- **Known external firmware/data dependencies:** none. The tests read `framekernel/src/handles.rs`,
  `framekernel/frame/src/nospec.rs`, `runtime/abi/src/lib.rs` and `tests/verus/handles/handles.rs` as text when they run
- **Open-source references consulted (§3):** none

## Narrative

The drift tests of Verus's copy of the per-process handle table were first a crate of their own, `verus-drift`, in
`tests/verus/drift`. The coordinating session's ruling of 2026-12-17 on TASKS item 382's Q2 chose it: a host-only test
crate that no image crate depends on needed no change to the package's path gate, and could hold the comparison's
machinery once for both drift tests.

On 2026-12-18 the new crate failed the step of `cargo xtask check`, and the quick gate, whose subject is coverage, a
file closed to this lane. The Founder session kept that file closed and routed the tests into an existing crate, as
TASKS item 149's drift test sits in `intuence-frame`.

The four files moved by `git mv`. What changed in them:
- the module path, `super::source` for `crate::source`;
- `source::read`'s root, framekernel's parent folder (`..` from its manifest's folder) for `../../..`;
- three error messages, which name the file's new path;
- the module root's documentation.

Nothing a test compares or asserts changed.

`framekernel/src/lib.rs` declares the module between `utf16` and `vfs`. Only module declarations and `use` items follow
it there, so no line of code in the file moves, and no panic location in an image changes.

The crate's row in `SOURCE_PROVENANCE.md` went with the crate.

The comparison's machinery exists twice until TASKS item 149's drift test moves here too: here, and in
`framekernel/frame/src/verus_drift.rs`.

*2026-12-27, TASKS item 246:* the table's form has changed. Its proofs stand in `tests/verus/handles`, and passed on
GitHub in run 52118620264.
