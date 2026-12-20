//! `1u32.checked_shl(k)` with its result stated, as `reclaim_except` makes a kind's bit (TASKS item 383).
use vstd::prelude::*;
verus! {
fn bit(k: u32) -> (r: Option<u32>)
    ensures
        k < 32 ==> r == Some(1u32 << k),
        k >= 32 ==> r is None,
{
    1u32.checked_shl(k)
}
}
