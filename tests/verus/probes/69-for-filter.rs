//! `for r in regions.iter().filter(|r| r.kind == 1)`, a filtered walk, as `new` walks the `Usable` regions (TASKS item 383): whether Verus takes the form at all, no result stated.
use vstd::prelude::*;
verus! {
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
fn count_usable(regions: &[R]) -> u64 {
    let mut n: u64 = 0;
    for r in regions.iter().filter(|r: &&R| r.kind == 1) {
        if n < u64::MAX && r.pages > 0 {
            n += 1;
        }
    }
    n
}
}
