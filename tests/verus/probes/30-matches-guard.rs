//! `matches!(x, Some(w) if …)`, in place of `is_some_and`: as a value and as a loop's condition.
use vstd::prelude::*;
verus! {
fn f(s: &[u64], i: usize, b: u64) -> (r: bool)
    requires b < 64,
    ensures r == (i < s@.len() && s@[i as int] & (1u64 << b) == 0),
{
    matches!(s.get(i), Some(w) if w & (1 << b) == 0)
}
fn g(n: u64, count: u64) -> (r: u64)
    requires count > 0, n < 1000,
    ensures r <= n,
{
    let mut start: u64 = 0;
    while matches!(start.checked_add(count), Some(end) if end <= n)
        invariant start <= n, count > 0, n < 1000,
        decreases n - start,
    {
        start = start + count;
    }
    start
}
}
