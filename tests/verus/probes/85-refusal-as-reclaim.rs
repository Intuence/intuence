//! R3: `reclaim_except`'s refusal written as `reclaim`'s, `raw == K::Usable as u32 || raw >= 32 || reclaimed & (1 << raw) != 0` with `raw >= 32` tested before the shift and `raw` from an enum's `as u32`, the result stated (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum K { Usable = 1, Reserved = 2, LoaderReclaimable = 9 }
pub struct S { pub reclaimed: u32 }
pub open spec fn refused(reclaimed: u32, raw: u32) -> bool {
    raw == 1 || raw >= 32 || reclaimed & (1u32 << raw) != 0u32
}
fn refuses(s: &S, kind: K) -> (r: bool)
    ensures
        r == refused(s.reclaimed, kind as u32),
{
    let raw = kind as u32;
    raw == K::Usable as u32 || raw >= 32 || s.reclaimed & (1 << raw) != 0
}
}
