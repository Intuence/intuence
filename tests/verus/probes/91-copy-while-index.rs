//! A `while` loop over an index that copies a slice of at most 8 pairs into a local array, its result stated: the form that would replace `new`'s `iter_mut().zip` copy if probe 90 shows nothing (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
fn copy(src: &[(u64, u64)]) -> (r: [(u64, u64); 8])
    requires
        src@.len() <= 8,
    ensures
        forall|i: int| 0 <= i < src@.len() ==> r@[i] == src@[i],
{
    let mut held = [(0u64, 0u64); 8];
    let mut i: usize = 0;
    while i < src.len()
        invariant
            src@.len() <= 8,
            i <= src@.len(),
            forall|k: int| 0 <= k < i ==> held@[k] == src@[k],
        decreases src@.len() - i,
    {
        held[i] = src[i];
        i += 1;
    }
    held
}
}
