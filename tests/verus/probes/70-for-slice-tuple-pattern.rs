//! `for &(base, pages) in list`, a slice of pairs walked by pattern, as `new` walks the reserved ranges (TASKS item 383): whether Verus takes the form at all, no result stated.
use vstd::prelude::*;
verus! {
fn count_nonempty(list: &[(u64, u64)]) -> u64 {
    let mut n: u64 = 0;
    for &(base, pages) in list {
        if n < u64::MAX && pages > 0 && base < u64::MAX {
            n += 1;
        }
    }
    n
}
}
