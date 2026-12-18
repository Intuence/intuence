//! As 29, with vstd's `group_bits_axioms` enabled by `broadcast use`, stating only `r < 64`.
use vstd::prelude::*;
verus! {
broadcast use vstd::std_specs::bits::group_bits_axioms;
fn h(w: u64) -> (r: u32)
    requires w != u64::MAX,
    ensures r < 64,
{
    (!w).trailing_zeros()
}
}
