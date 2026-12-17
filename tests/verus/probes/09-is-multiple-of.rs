//! `a.is_multiple_of(4096)` on `u64`.
use vstd::prelude::*;
verus! {
fn f(a: u64) -> bool {
    a.is_multiple_of(4096)
}
}
