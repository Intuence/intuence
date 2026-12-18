//! A `for` over `0..n` with `continue` and an early `return`, and `%` on the index.
use vstd::prelude::*;
verus! {
fn f(s: &[u64], start: u64) -> (r: Option<u64>)
    requires s@.len() < 1000,
    ensures r is Some ==> r->0 < s@.len(),
{
    let n = s.len() as u64;
    for i in 0..n
        invariant n == s@.len(), s@.len() < 1000,
    {
        let index = (start % 1000 + i) % n;
        if s[index as usize] == u64::MAX {
            continue;
        }
        return Some(index);
    }
    None
}
}
