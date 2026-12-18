//! `s.iter().any(|&x| x == 3)`, a slice iterator's `any` with a closure.
use vstd::prelude::*;
verus! {
fn f(s: &[u64]) -> bool {
    s.iter().any(|&x| x == 3)
}
}
