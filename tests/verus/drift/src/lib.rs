//! `verus-drift`: the drift tests that tie Verus's copies under `tests/verus/` to the code they
//! copy (CLAUDE.md §73; owner items 366, 561 and 571; TASKS item 382).
//!
//! Verus proves each copy in CI only (`.github/ci/verus.sh`), so a copy proves the real code only
//! while the two agree. These tests, which `cargo xtask check` runs on every change, fail when they
//! do not: each compares a copy with the real code token for token, once Verus's ghost code is
//! taken out of the copy by one fixed rule (the module `source`).
//!
//! **A test crate, and nothing else** (the coordinating session's ruling of 2026-12-17 on TASKS
//! item 382, Q2, confirmed by the Founder session under owner item 440). Everything in it is built
//! only for its tests, it reads every file it compares when a test runs, and no crate of an image
//! depends on it, not even as a dev-dependency. So no image is made from what it reads, and the
//! package's path gate need not name those files.
//!
//! - The module `handles`: the per-process handle table, `framekernel/src/handles.rs`, against
//!   `tests/verus/handles/handles.rs` (TASKS item 382).
//!
//! The frame allocator's drift test (TASKS item 149) is still `intuence-frame`'s own,
//! `framekernel/frame/src/verus_drift.rs`. It moves here in a follow-up item, numbered when TASKS
//! item 382 lands (the Founder session's ruling, under owner item 440). Until then the machinery in
//! `source` exists twice: here, and in that file.

#![forbid(unsafe_code)]

#[cfg(test)]
mod handles;
#[cfg(test)]
mod source;
