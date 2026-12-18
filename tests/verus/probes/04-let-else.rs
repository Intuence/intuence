//! `let Some(&w) = s.get(i) else { return 0; };`
use vstd::prelude::*;
verus! {
fn f(s: &[u64], i: usize) -> (r: u64)
    ensures i < s@.len() ==> r == s@[i as int], i >= s@.len() ==> r == 0,
{
    let Some(&w) = s.get(i) else { return 0; };
    w
}
}
