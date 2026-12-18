//! A `u64 as usize` cast stated with no layout directive, for a value below 2^32.
use vstd::prelude::*;
verus! {
fn h(x: u64) -> (i: usize) requires x < 1000 ensures i == x { x as usize }
}
