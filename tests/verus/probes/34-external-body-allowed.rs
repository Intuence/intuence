//! [cheating allowed] `#[verifier::external_body]` without `--no-cheating`: accepted, and whether it is counted as verified.
use vstd::prelude::*;
verus! {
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
