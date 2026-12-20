//! `for r in regions` over a `&[T]` itself, not `.iter()`, as `reclaim` walks the regions (TASKS item 383): whether Verus takes the form at all, no result stated.
use vstd::prelude::*;
verus! {
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
fn count_kind(regions: &[R], kind: u32) -> u64 {
    let mut n: u64 = 0;
    for r in regions {
        if r.kind == kind && n < u64::MAX {
            n += 1;
        }
    }
    n
}
}
