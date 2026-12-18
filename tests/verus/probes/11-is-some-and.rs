//! `a.checked_add(b).is_some_and(|e| e <= c)`.
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64, c: u64) -> bool {
    a.checked_add(b).is_some_and(|e| e <= c)
}
}
