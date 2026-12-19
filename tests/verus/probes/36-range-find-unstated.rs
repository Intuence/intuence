//! As 35, with the real code's closure as it stands (no `ensures`): whether Verus still knows the result.
use vstd::prelude::*;
verus! {
fn used(s: &[u64], f: u64) -> (r: bool) ensures r == ((f as int) < s@.len() && s@[f as int] != 0) {
    (f as usize) < s.len() && s[f as usize] != 0
}
fn first_used(s: &[u64], a: u64, b: u64) -> (r: Option<u64>)
    requires a <= b,
    ensures r is Some ==> a <= r->0 < b && (r->0 as int) < s@.len() && s@[r->0 as int] != 0,
{
    (a..b).find(|&f| used(s, f))
}
}
