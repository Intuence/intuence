//! What Verus counts as verified: one exec fn, one proof fn, one spec fn, one open spec fn (expect the count to tell which).
use vstd::prelude::*;
verus! {
spec fn s1(x: int) -> int { x + 1 }
pub open spec fn s2(x: int) -> int { x + 2 }
proof fn p(x: int) ensures s1(x) < s2(x) {}
fn e(x: u64) -> (r: u64) requires x < 10 ensures r == x + 1 { x + 1 }
}
