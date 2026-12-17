//! `x.next_multiple_of(a)` on `u64`, with its result stated by vstd's `next_multiple_of`.
use vstd::prelude::*;
verus! {
fn f(x: u64, a: u64) -> (r: u64)
    requires a > 0, x < 1000, a < 1000,
    ensures r == vstd::std_specs::num::next_multiple_of(x as int, a as int),
{
    x.next_multiple_of(a)
}
}
