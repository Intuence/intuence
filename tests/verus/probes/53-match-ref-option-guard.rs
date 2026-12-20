//! A `match` on a reference to `Option<(T, u32)>` with a guard, binding the pair's parts, as `get` reads a slot (TASKS item 382).
use vstd::prelude::*;
verus! {
pub struct Slot<T> {
    pub generation: u64,
    pub entry: Option<(T, u32)>,
}
fn rights_at<T>(slot: &Slot<T>, generation: u64) -> (r: Option<u32>)
    ensures
        r is Some <==> (slot.entry is Some && slot.generation == generation),
        r is Some ==> r->0 == (slot.entry->0).1,
{
    match &slot.entry {
        Some((_object, rights)) if slot.generation == generation => Some(*rights),
        _ => None,
    }
}
}
