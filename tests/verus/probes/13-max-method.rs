//! `a.max(1)` on `u64`, with its result stated.
use vstd::prelude::*;
verus! {
fn f(a: u64) -> (r: u64)
    ensures r == if a > 1 { a } else { 1 },
{
    a.max(1)
}
}
