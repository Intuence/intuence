//! `a.saturating_add(b.saturating_mul(4096))` on `u64`.
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64) -> u64 {
    a.saturating_add(b.saturating_mul(4096))
}
}
