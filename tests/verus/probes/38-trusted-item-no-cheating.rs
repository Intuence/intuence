//! `#[verus::trusted]` on one `assume_specification` item (no module) under `--no-cheating`, and an untrusted `external_body` beside it, which must still be refused.
use vstd::prelude::*;
verus! {
#[verus::trusted]
pub assume_specification[ core::num::<impl u64>::div_ceil ](x: u64, y: u64) -> (r: u64)
    requires y > 0,
    ensures r as int == (x as int + y as int - 1) / (y as int);
#[verifier::external_body]
fn untrusted() -> (r: bool)
    ensures r,
{
    true
}
fn f(a: u64) -> (r: u64)
    ensures r as int == (a as int + 63) / 64,
{
    a.div_ceil(64)
}
}
