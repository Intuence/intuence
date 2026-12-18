//! `#[verus::trusted]` under `--no-cheating`: `u64::div_ceil`'s `assume_specification` in a trusted module, and a trusted `external_body` function.
use vstd::prelude::*;
verus! {
#[verus::trusted]
mod std_specs {
    use vstd::prelude::*;
    pub assume_specification[ core::num::<impl u64>::div_ceil ](x: u64, y: u64) -> (r: u64)
        requires y > 0,
        ensures r as int == (x as int + y as int - 1) / (y as int);
}
#[verus::trusted]
#[verifier::external_body]
fn g() -> (r: bool)
    ensures r,
{
    true
}
fn f(a: u64) -> (r: u64)
    ensures r as int == (a as int + 63) / 64,
{
    a.div_ceil(64)
}
fn h() {
    let b = g();
    assert(b);
}
}
