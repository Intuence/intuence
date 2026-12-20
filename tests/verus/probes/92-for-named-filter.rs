//! `for r in it: regions.iter().filter(|r| r.kind == 1)`, as `new` walks the `Usable` regions, the iterator named, a count stated: whether Verus relates the filtered walk to the slice (TASKS item 383, run 2; if not, `new` walks every region and skips the others with `continue`, probe 88's form).
use vstd::prelude::*;
verus! {
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
pub open spec fn count_kind(s: Seq<R>, kind: u32, n: int) -> int
    decreases n,
{
    if n <= 0 { 0 } else { count_kind(s, kind, n - 1) + if s[n - 1].kind == kind { 1int } else { 0int } }
}
fn count_usable(regions: &[R]) -> (r: u64)
    requires
        regions@.len() < 1000,
    ensures
        r as int == count_kind(regions@, 1, regions@.len() as int),
{
    let mut n: u64 = 0;
    for r in it: regions.iter().filter(|r: &&R| -> (t: bool) ensures t == (r.kind == 1) { r.kind == 1 })
        invariant
            regions@.len() < 1000,
            n as int == it.index(),
    {
        if n < u64::MAX && r.pages <= u64::MAX {
            n += 1;
        }
    }
    n
}
}
