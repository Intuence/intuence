//! A `for` over `start..end` writing a `&mut [u64]` parameter, with an invariant naming the slice before and now.
use vstd::prelude::*;
verus! {
fn f(s: &mut [u64], start: usize, end: usize)
    requires start <= end <= s@.len(),
    ensures
        final(s)@.len() == old(s)@.len(),
        forall|i: int| start <= i < end ==> final(s)@[i] == 0,
{
    for i in start..end
        invariant
            s@.len() == old(s)@.len(),
            end <= s@.len(),
            forall|j: int| start <= j < i ==> s@[j] == 0,
    {
        s[i] = 0;
    }
}
}
