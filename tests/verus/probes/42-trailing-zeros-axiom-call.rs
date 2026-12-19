//! `(!w).trailing_zeros()` with vstd's `axiom_u64_trailing_zeros` called on the value in a proof block, stating only `r < 64`.
use vstd::prelude::*;
verus! {
fn h(w: u64) -> (r: u32)
    requires w != u64::MAX,
    ensures r < 64,
{
    let r = (!w).trailing_zeros();
    proof {
        vstd::std_specs::bits::axiom_u64_trailing_zeros(!w);
    }
    r
}
}
