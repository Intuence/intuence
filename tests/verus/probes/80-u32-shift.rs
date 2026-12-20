//! `s.reclaimed & (1 << raw) != 0` and `s.reclaimed |= 1 << raw` on a `u32` with `raw < 32`, the literal's type inferred, as `reclaim` tests and sets a kind's bit (TASKS item 383).
use vstd::prelude::*;
verus! {
pub struct S { pub reclaimed: u32 }
fn set(s: &mut S, raw: u32) -> (r: bool)
    requires
        raw < 32,
    ensures
        r == (old(s).reclaimed & (1u32 << raw) != 0u32),
        final(s).reclaimed == old(s).reclaimed | (1u32 << raw),
{
    let was = s.reclaimed & (1 << raw) != 0;
    s.reclaimed |= 1 << raw;
    was
}
}
