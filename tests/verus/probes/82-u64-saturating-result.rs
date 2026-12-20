//! `base.saturating_add(pages.saturating_mul(4096))` on `u64` with its result stated, as `allocatable` and `reserved_frames` compute a range's end (TASKS item 383; probe 26 took the form with no result).
use vstd::prelude::*;
verus! {
pub open spec fn sat(x: int) -> int { if x > u64::MAX as int { u64::MAX as int } else { x } }
fn end(base: u64, pages: u64) -> (r: u64)
    ensures r as int == sat(base as int + sat(pages as int * 4096)),
{
    base.saturating_add(pages.saturating_mul(4096))
}
}
