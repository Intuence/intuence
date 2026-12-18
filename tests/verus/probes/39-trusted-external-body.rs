//! A `#[verus::trusted]` `external_body` function alone under `--no-cheating` (probe 37's second half, without its path error).
use vstd::prelude::*;
verus! {
#[verus::trusted]
#[verifier::external_body]
fn g() -> (r: bool)
    ensures r,
{
    true
}
fn h() {
    let b = g();
    assert(b);
}
}
