//! `for (slot, range) in held.iter_mut().zip(src)` with `*slot = *range` into a local array, as `new` copies the reserved ranges (TASKS item 383): whether Verus takes the form at all, no result stated.
use vstd::prelude::*;
verus! {
fn copy(src: &[(u64, u64)]) -> [(u64, u64); 8] {
    let mut held = [(0, 0); 8];
    for (slot, range) in held.iter_mut().zip(src) {
        *slot = *range;
    }
    held
}
}
