//! R2: `covered_end` as a loop, `for r in it: regions` with `end = end.max(..)`, its result stated against a recursive spec of the highest end of a region of kind 1 or 9, the iterator named as the Verus guide shows (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
pub open spec fn sat(x: int) -> int { if x > u64::MAX as int { u64::MAX as int } else { x } }
pub open spec fn end_sat(r: R) -> int { sat(r.base as int + sat(4096 * r.pages as int)) }
pub open spec fn covered_upto(s: Seq<R>, n: int) -> int
    decreases n,
{
    if n <= 0 {
        0
    } else {
        let r = s[n - 1];
        let rest = covered_upto(s, n - 1);
        if (r.kind == 1 || r.kind == 9) && end_sat(r) > rest { end_sat(r) } else { rest }
    }
}
fn covered_end(regions: &[R]) -> (r: u64)
    ensures
        r as int == covered_upto(regions@, regions@.len() as int),
{
    let mut end: u64 = 0;
    for r in it: regions
        invariant
            it.seq().len() == regions@.len(),
            forall|k: int| 0 <= k < regions@.len() ==> *it.seq()[k] == regions@[k],
            end as int == covered_upto(regions@, it.index()),
    {
        if r.kind == 1 || r.kind == 9 {
            end = end.max(r.base.saturating_add(r.pages.saturating_mul(4096)));
        }
    }
    end
}
}
