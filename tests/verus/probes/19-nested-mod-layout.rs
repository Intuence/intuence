//! `global layout usize is size == 8;`, an inline module with a const, a struct and a `#[repr(u32)]` enum, and `as` casts.
use vstd::prelude::*;
verus! {
global layout usize is size == 8;
mod inner {
    pub const C: usize = 8;
    pub struct R { pub a: u64, pub k: u32 }
    #[repr(u32)]
    pub enum K { A = 1, B = 2 }
}
use inner::{R, K};
pub const D: usize = 2 * inner::C;
fn f(r: &R) -> (x: u64) ensures x == r.a { r.a }
fn g() -> u32 { K::A as u32 }
fn h(x: u64) -> (i: usize) ensures i == x { x as usize }
}
