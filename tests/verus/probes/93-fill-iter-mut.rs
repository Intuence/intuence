//! `for word in it: s.iter_mut() { *word = u64::MAX; }`, the `iter_mut` form of R5 that would replace `bitmap.fill(u64::MAX)` in `new`, its result stated (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
fn fill_max(s: &mut [u64])
    ensures
        final(s)@.len() == old(s)@.len(),
        forall|i: int| 0 <= i < final(s)@.len() ==> final(s)@[i] == u64::MAX,
{
    for word in it: s.iter_mut() {
        *word = u64::MAX;
    }
}
}
