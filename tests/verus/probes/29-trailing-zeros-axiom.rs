//! `(!w).trailing_zeros()` with vstd's `axiom_u64_trailing_zeros` enabled by `broadcast use`: its bound and its bit.
use vstd::prelude::*;
verus! {
broadcast use vstd::std_specs::bits::axiom_u64_trailing_zeros;
fn h(w: u64) -> (r: u32)
    requires w != u64::MAX,
    ensures r < 64, ((!w) >> (r as u64)) & 1u64 == 1u64,
{
    (!w).trailing_zeros()
}
}
