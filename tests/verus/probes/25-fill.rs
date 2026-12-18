//! `s.fill(u64::MAX)` on a `&mut [u64]`.
use vstd::prelude::*;
verus! {
fn f(s: &mut [u64]) {
    s.fill(u64::MAX);
}
}
