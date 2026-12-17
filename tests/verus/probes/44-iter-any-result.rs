//! What Verus knows of `s.iter().any(…)`'s result when the closure states its answer: the form `allocatable`'s body uses (stage 2's cost).
use vstd::prelude::*;
verus! {
fn has_three(s: &[u64]) -> (r: bool)
    ensures r == exists|i: int| 0 <= i < s@.len() && s@[i] == 3,
{
    s.iter().any(|&x: &u64| -> (t: bool) ensures t == (x == 3) { x == 3 })
}
}
