//! `for r in it: regions` over the `&[T]` itself, as `reclaim` writes its walk, the iterator named and its invariant written through `it.index()` and `it.seq()`, a count stated (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
pub open spec fn count_kind(s: Seq<R>, kind: u32, n: int) -> int
    decreases n,
{
    if n <= 0 { 0 } else { count_kind(s, kind, n - 1) + if s[n - 1].kind == kind { 1int } else { 0int } }
}
proof fn lemma_count_bound(s: Seq<R>, kind: u32, n: int)
    ensures
        0 <= count_kind(s, kind, n),
        n >= 0 ==> count_kind(s, kind, n) <= n,
    decreases n,
{
    if n > 0 {
        lemma_count_bound(s, kind, n - 1);
    }
}
fn count(regions: &[R], kind: u32) -> (r: u64)
    requires
        regions@.len() < 1000,
    ensures
        r as int == count_kind(regions@, kind, regions@.len() as int),
{
    let mut n: u64 = 0;
    for r in it: regions
        invariant
            regions@.len() < 1000,
            it.seq().len() == regions@.len(),
            forall|k: int| 0 <= k < regions@.len() ==> *it.seq()[k] == regions@[k],
            n as int == count_kind(regions@, kind, it.index()),
    {
        proof {
            lemma_count_bound(regions@, kind, it.index());
        }
        if r.kind != kind {
            continue;
        }
        n += 1;
    }
    n
}
}
