//! Two closures capturing a local and a reference, called from a third that `iter().any` runs, each stating its answer, as `allocatable`'s `inside` and `owned` are (TASKS item 383).
use vstd::prelude::*;
verus! {
pub open spec fn sat(x: int) -> int { if x > u64::MAX as int { u64::MAX as int } else { x } }
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
pub struct A { pub reclaimed: u32 }
pub open spec fn owned_spec(reclaimed: u32, kind: u32) -> bool {
    kind == 1 || (kind < 32 && reclaimed & (1u32 << kind) != 0u32)
}
pub open spec fn inside_spec(addr: u64, base: u64, pages: u64) -> bool {
    addr >= base && (addr as int) < sat(base as int + pages as int)
}
fn any_owned(al: &A, regions: &[R], addr: u64) -> (r: bool)
    ensures
        r == exists|i: int| 0 <= i < regions@.len()
            && owned_spec(al.reclaimed, regions@[i].kind)
            && inside_spec(addr, regions@[i].base, regions@[i].pages),
{
    let inside = |base: u64, pages: u64| -> (t: bool)
        ensures t == inside_spec(addr, base, pages)
    {
        addr >= base && addr < base.saturating_add(pages)
    };
    let owned = |kind: u32| -> (t: bool)
        ensures t == owned_spec(al.reclaimed, kind)
    {
        kind == 1 || (kind < 32 && al.reclaimed & (1 << kind) != 0)
    };
    regions.iter().any(|r: &R| -> (t: bool)
        ensures t == (owned_spec(al.reclaimed, r.kind) && inside_spec(addr, r.base, r.pages))
    {
        owned(r.kind) && inside(r.base, r.pages)
    })
}
}
