//! `w & (1 << bit) == 0` with the literal's type inferred as u64, and `!w == u64::MAX`.
use vstd::prelude::*;
verus! {
fn f(w: u64, bit: u64) -> (r: bool)
    requires bit < 64,
    ensures r == (w & (1u64 << bit) == 0),
{
    w & (1 << bit) == 0
}
fn g(w: u64) -> (r: bool) ensures r == (w == u64::MAX) { w == u64::MAX }
}
