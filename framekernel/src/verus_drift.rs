//! The drift tests that tie Verus's copy of the per-process handle table to the code it copies
//! (CLAUDE.md §73; owner items 366, 561 and 571; TASKS item 382).
//!
//! Verus proves `tests/verus/handles/handles.rs`, a copy of `framekernel/src/handles.rs`, in CI
//! only (`.github/ci/verus.sh`), so the copy proves the real code only while the two agree. These
//! tests are framekernel's own host tests, which `cargo xtask check` runs on every change, and
//! they fail when the two do not agree: they compare the copy with the real code token for token,
//! once Verus's ghost code is taken out of the copy by one fixed rule (the module `source`).
//!
//! **A test module, and nothing else** (the Founder session's route of 2026-12-18, under owner
//! item 440). `framekernel/src/lib.rs` declares it `#[cfg(test)]`, so it is built only for
//! framekernel's own tests: no build of the kernel holds it, nor any other crate's build, and the
//! Kani gate holds the declaration to that one form. It reads every file it compares when a test
//! runs, with no `include_str!` and no `#[path]`, so no image is made from what it reads, and the
//! package's path gate need not name those files.
//!
//! - The module `handles`: the per-process handle table, `framekernel/src/handles.rs`, against
//!   `tests/verus/handles/handles.rs`.
//!
//! The frame allocator's drift test (TASKS item 149) is still `intuence-frame`'s own,
//! `framekernel/frame/src/verus_drift.rs`. It moves here in a follow-up item, numbered when TASKS
//! item 382 lands (the Founder session's ruling, under owner item 440). Until then the machinery in
//! `source` exists twice: here, and in that file.

#![forbid(unsafe_code)]

mod handles;
mod source;
