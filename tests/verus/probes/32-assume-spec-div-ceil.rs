//! [cheating allowed] `assume_specification` of `u64::div_ceil` as the Rust documentation states it, then a use of it.
use vstd::prelude::*;
verus! {
pub assume_specification[ core::num::<impl u64>::div_ceil ](x: u64, y: u64) -> (r: u64)
    requires y > 0,
    ensures r as int == (x as int + y as int - 1) / (y as int);
fn f(a: u64) -> (r: u64)
    ensures r as int == (a as int + 63) / 64,
{
    a.div_ceil(64)
}
}
