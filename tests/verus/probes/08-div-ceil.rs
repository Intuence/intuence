//! `a.div_ceil(64)` on `u64`.
use vstd::prelude::*;
verus! {
fn f(a: u64) -> u64 {
    a.div_ceil(64)
}
}
