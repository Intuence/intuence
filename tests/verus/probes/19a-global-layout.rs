//! `global layout usize is size == 8;` alone, with a `u64 as usize` cast stated (probe 19's first part).
use vstd::prelude::*;
verus! {
global layout usize is size == 8;
fn h(x: u64) -> (i: usize) ensures i == x { x as usize }
}
