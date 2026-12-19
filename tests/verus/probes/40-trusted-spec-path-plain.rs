//! A `#[verus::trusted]` `assume_specification` of `u64::div_ceil` under `--no-cheating`, its path written `u64::div_ceil`.
use vstd::prelude::*;
verus! {
#[verus::trusted]
pub assume_specification[ u64::div_ceil ](x: u64, y: u64) -> (r: u64)
    requires y > 0,
    ensures r as int == (x as int + y as int - 1) / (y as int);
fn f(a: u64) -> (r: u64)
    ensures r as int == (a as int + 63) / 64,
{
    a.div_ceil(64)
}
}
