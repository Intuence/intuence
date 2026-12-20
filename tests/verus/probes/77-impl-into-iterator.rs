//! A parameter `keep: impl IntoIterator<Item = (u64, u64)>` walked by `for range in keep`, as `reclaim_except` takes its ranges (TASKS item 383): whether Verus takes the form at all, no result stated.
use vstd::prelude::*;
verus! {
fn count(keep: impl IntoIterator<Item = (u64, u64)>) -> u64 {
    let mut n: u64 = 0;
    for range in keep {
        if n < u64::MAX && range.1 > 0 {
            n += 1;
        }
    }
    n
}
}
