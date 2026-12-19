//! An inline module with a const and a struct, used through `use` (probe 19's second part).
use vstd::prelude::*;
verus! {
mod inner {
    pub const C: usize = 8;
    pub struct R { pub a: u64, pub k: u32 }
}
use inner::R;
pub const D: usize = 2 * inner::C;
fn f(r: &R) -> (x: u64) ensures x == r.a { r.a }
}
