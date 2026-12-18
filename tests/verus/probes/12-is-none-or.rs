//! `bit.is_none_or(|b| b != 0)` on `Option<u32>`.
use vstd::prelude::*;
verus! {
fn f(bit: Option<u32>) -> bool {
    bit.is_none_or(|b| b != 0)
}
}
