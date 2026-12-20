//! A `for` loop that sets every word of a `&mut [u64]` to `u64::MAX`, the form that would replace `bitmap.fill(u64::MAX)` in `new` (TASKS item 383; `fill` is refused, probe 25).
use vstd::prelude::*;
verus! {
fn fill_max(s: &mut [u64])
    ensures
        final(s)@.len() == old(s)@.len(),
        forall|i: int| 0 <= i < final(s)@.len() ==> final(s)@[i] == u64::MAX,
{
    let n = s.len();
    for i in 0..n
        invariant
            n == s@.len(),
            s@.len() == old(s)@.len(),
            forall|j: int| 0 <= j < i ==> s@[j] == u64::MAX,
    {
        s[i] = u64::MAX;
    }
}
}
