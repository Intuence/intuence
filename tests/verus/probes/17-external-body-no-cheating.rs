//! `#[verifier::external_body]` and `#[verifier::external]` under `--no-cheating`.
use vstd::prelude::*;
verus! {
#[verifier::external]
fn k() -> bool { true }
#[verifier::external_body]
fn g() -> (r: bool)
    ensures r,
{
    k()
}
fn h() {
    let b = g();
    assert(b);
}
}
