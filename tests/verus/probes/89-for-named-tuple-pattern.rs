//! `for &(base, pages) in it: list` over a slice of pairs, as `new` walks the reserved ranges, the iterator named and its invariant written through `it.index()` and `it.seq()`, a count stated (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
pub open spec fn count_nonempty(s: Seq<(u64, u64)>, n: int) -> int
    decreases n,
{
    if n <= 0 { 0 } else { count_nonempty(s, n - 1) + if s[n - 1].1 != 0 { 1int } else { 0int } }
}
proof fn lemma_count_bound(s: Seq<(u64, u64)>, n: int)
    ensures
        0 <= count_nonempty(s, n),
        n >= 0 ==> count_nonempty(s, n) <= n,
    decreases n,
{
    if n > 0 {
        lemma_count_bound(s, n - 1);
    }
}
fn count(list: &[(u64, u64)]) -> (r: u64)
    requires
        list@.len() < 1000,
    ensures
        r as int == count_nonempty(list@, list@.len() as int),
{
    let mut n: u64 = 0;
    for &(base, pages) in it: list
        invariant
            list@.len() < 1000,
            it.seq().len() == list@.len(),
            forall|k: int| 0 <= k < list@.len() ==> *it.seq()[k] == list@[k],
            n as int == count_nonempty(list@, it.index()),
    {
        proof {
            lemma_count_bound(list@, it.index());
        }
        if pages != 0 && base <= u64::MAX {
            n += 1;
        }
    }
    n
}
}
