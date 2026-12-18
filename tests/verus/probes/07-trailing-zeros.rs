//! `(!w).trailing_zeros()`: accepted (g), and whether `r < 64` follows with no lemma (h).
use vstd::prelude::*;
verus! {
fn g(w: u64) -> u32 {
    (!w).trailing_zeros()
}
fn h(w: u64) -> (r: u32)
    requires w != u64::MAX,
    ensures r < 64,
{
    (!w).trailing_zeros()
}
}
