//! `(a..b).find(|&x| x == 3)`, a range's `find` with a closure.
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64) -> Option<u64> {
    (a..b).find(|&x| x == 3)
}
}
