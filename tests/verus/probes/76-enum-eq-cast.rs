//! A `#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u32)]` enum compared with `==` and cast with `as u32` from a value, not a literal, as `reclaim` and `reclaim_except` read their kind (TASKS item 383).
use vstd::prelude::*;
verus! {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum K { Usable = 1, Reserved = 2, LoaderReclaimable = 9 }
fn is_usable(k: K) -> (r: bool)
    ensures r == (k == K::Usable),
{
    k == K::Usable
}
fn raw(k: K) -> (r: u32)
    ensures
        k == K::Usable ==> r == 1,
        k == K::LoaderReclaimable ==> r == 9,
{
    k as u32
}
}
