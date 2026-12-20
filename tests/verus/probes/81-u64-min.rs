//! `a.min(b)` on `u64` with its result stated, as `new` and `reclaim` stop a walk at the bitmap's end (TASKS item 383).
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64) -> (r: u64)
    ensures r == if a < b { a } else { b },
{
    a.min(b)
}
}
