//! `s.get(..n).unwrap_or(&[])` on a slice and on a field array, the first `n` items or none, as `kept` returns the kept ranges (TASKS item 383).
use vstd::prelude::*;
verus! {
fn first(s: &[(u64, u64)], n: usize) -> (r: &[(u64, u64)])
    ensures
        r@ == if n <= s@.len() { s@.subrange(0, n as int) } else { Seq::<(u64, u64)>::empty() },
{
    s.get(..n).unwrap_or(&[])
}
pub struct K { pub kept: [(u64, u64); 16], pub count: usize }
fn kept(k: &K) -> (r: &[(u64, u64)])
    ensures
        r@ == if k.count <= 16 { k.kept@.subrange(0, k.count as int) } else { Seq::<(u64, u64)>::empty() },
{
    k.kept.get(..k.count).unwrap_or(&[])
}
}
