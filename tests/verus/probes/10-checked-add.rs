//! `a.checked_add(b)`, with its result stated.
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64) -> (r: Option<u64>)
    ensures
        a + b <= u64::MAX ==> r == Some((a + b) as u64),
        a + b > u64::MAX ==> r is None,
{
    a.checked_add(b)
}
}
