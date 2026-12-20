//! R1: two `any`s sharing one closure variable with a pattern parameter, over an array's `iter()` and a slice's, the result stated, the form that replaces `allocatable`'s `chain(..).any(..)` (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
fn untouched(a: &[(u64, u64); 8], b: &[(u64, u64)], f: u64) -> (r: bool)
    ensures
        r == (!(exists|i: int| 0 <= i < 8 && a@[i].0 <= f && f < a@[i].1)
            && !(exists|i: int| 0 <= i < b@.len() && b@[i].0 <= f && f < b@[i].1)),
{
    let touched = |&(lo, hi): &(u64, u64)| -> (t: bool) ensures t == (lo <= f && f < hi) { lo <= f && f < hi };
    !a.iter().any(touched) && !b.iter().any(touched)
}
}
