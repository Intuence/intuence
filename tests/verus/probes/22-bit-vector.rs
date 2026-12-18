//! A `by (bit_vector)` proof function on setting and clearing one bit.
use vstd::prelude::*;
verus! {
proof fn set_bit(w: u64, b: u64, c: u64)
    by (bit_vector)
    requires b < 64, c < 64,
    ensures
        ((w | (1u64 << b)) & (1u64 << c) == 0) == (c != b && w & (1u64 << c) == 0),
        ((w & !(1u64 << b)) & (1u64 << c) == 0) == (c == b || w & (1u64 << c) == 0),
{
}
}
