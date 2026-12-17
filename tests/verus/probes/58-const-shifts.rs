//! The table's constants as `handles.rs` writes them: a `u32` bit count, shifts by it in `u64` and `usize`, and a `const` subtraction (TASKS item 382).
use vstd::prelude::*;
verus! {
pub const SLOT_BITS: u32 = 24;
pub const GENERATION_BITS: u32 = 64 - SLOT_BITS;
const LAST_GENERATION: u64 = (1 << GENERATION_BITS) - 1;
pub const MAX_HANDLES: usize = (1 << SLOT_BITS) - 1;
fn check() -> (r: bool)
    ensures r,
{
    assert(LAST_GENERATION == 0xFF_FFFF_FFFFu64) by (compute);
    assert(MAX_HANDLES == 0xFF_FFFFusize) by (compute);
    LAST_GENERATION == 0xFF_FFFF_FFFF && MAX_HANDLES == 0xFF_FFFF
}
}
