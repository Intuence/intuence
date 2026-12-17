//! A `#[repr(u32)]` enum with explicit values, and `K::A as u32` (probe 19's third part).
use vstd::prelude::*;
verus! {
#[repr(u32)]
pub enum K { A = 1, B = 2 }
fn g() -> u32 { K::A as u32 }
}
