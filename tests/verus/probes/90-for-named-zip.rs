//! `for (slot, range) in it: held.iter_mut().zip(src)` with `*slot = *range`, as `new` copies the reserved ranges, its result stated with no invariant written: whether Verus knows what the loop wrote (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
fn copy(src: &[(u64, u64)]) -> (r: [(u64, u64); 8])
    requires
        src@.len() <= 8,
    ensures
        forall|i: int| 0 <= i < src@.len() ==> r@[i] == src@[i],
{
    let mut held = [(0u64, 0u64); 8];
    for (slot, range) in it: held.iter_mut().zip(src) {
        *slot = *range;
    }
    held
}
}
