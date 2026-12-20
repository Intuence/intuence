//! A `while` loop over an index that sets every word of a `&mut [u64]` to `u64::MAX`, the form of R5 that needs no Clippy allow, its result stated (TASKS item 383, run 2; probe 72 proved the `for i in 0..n` form).
use vstd::prelude::*;
verus! {
fn fill_max(s: &mut [u64])
    ensures
        final(s)@.len() == old(s)@.len(),
        forall|i: int| 0 <= i < final(s)@.len() ==> final(s)@[i] == u64::MAX,
{
    let mut i: usize = 0;
    while i < s.len()
        invariant
            s@.len() == old(s)@.len(),
            i <= s@.len(),
            forall|k: int| 0 <= k < i ==> s@[k] == u64::MAX,
        decreases s@.len() - i,
    {
        s[i] = u64::MAX;
        i += 1;
    }
}
}
