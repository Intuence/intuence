//! `a.iter().chain(b).any(|&(lo, hi)| …)` over a field array and a slice of pairs, the closure stating its answer, as `allocatable` walks the reserved and the kept ranges (TASKS item 383).
use vstd::prelude::*;
verus! {
fn touches(a: &[(u64, u64); 8], b: &[(u64, u64)], f: u64) -> (r: bool)
    ensures
        r == ((exists|i: int| 0 <= i < 8 && a@[i].0 <= f && f < a@[i].1)
            || (exists|i: int| 0 <= i < b@.len() && b@[i].0 <= f && f < b@[i].1)),
{
    a.iter().chain(b).any(|&(lo, hi): &(u64, u64)| -> (t: bool) ensures t == (lo <= f && f < hi) { lo <= f && f < hi })
}
}
