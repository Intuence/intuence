//! A `const` with an `ensures` and a proof in its body, Verus's own form, keeping probe 58's `(1 << n) - 1`: whether Verus has it (TASKS item 382; it would need a drift rule, so it is the less likely route).
use vstd::prelude::*;
verus! {
pub const SLOT_BITS: u32 = 24;
pub const GENERATION_BITS: u32 = 64 - SLOT_BITS;
pub exec const LAST_GENERATION: u64
    ensures LAST_GENERATION == 0xFF_FFFF_FFFFu64,
{
    proof {
        assert((1u64 << 40u64) == 0x100_0000_0000u64) by (bit_vector);
    }
    (1 << GENERATION_BITS) - 1
}
}
