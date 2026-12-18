//! `u64::from(x)` for `x: u32`, with its result stated.
use vstd::prelude::*;
verus! {
fn f(x: u32) -> (r: u64)
    ensures r == x,
{
    u64::from(x)
}
}
