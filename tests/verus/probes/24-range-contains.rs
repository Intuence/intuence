//! `(a..b).contains(&x)` with its result stated.
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64, x: u64) -> (r: bool)
    ensures r == (a <= x && x < b),
{
    (a..b).contains(&x)
}
}
