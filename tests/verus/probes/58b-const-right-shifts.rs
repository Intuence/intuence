//! The table's two derived constants written as right shifts of a maximum, which cannot overflow: a rewrite the copy and `handles.rs` could share, as probe 58's `(1 << n) - 1` was refused (TASKS item 382).
use vstd::prelude::*;
verus! {
pub const SLOT_BITS: u32 = 24;
pub const GENERATION_BITS: u32 = 64 - SLOT_BITS;
const LAST_GENERATION: u64 = u64::MAX >> SLOT_BITS;
pub const MAX_HANDLES: usize = (u32::MAX >> (32 - SLOT_BITS)) as usize;
fn check() -> (r: bool)
    ensures r,
{
    assert(LAST_GENERATION == 0xFF_FFFF_FFFFu64) by (compute);
    assert(MAX_HANDLES == 0xFF_FFFFusize) by (compute);
    LAST_GENERATION == 0xFF_FFFF_FFFF && MAX_HANDLES == 0xFF_FFFF
}
}
