//! `Option::take` on a field reached through `get_mut`, as `remove` empties a slot (TASKS item 382).
use vstd::prelude::*;
verus! {
pub struct Slot<T> {
    pub generation: u64,
    pub entry: Option<(T, u32)>,
}
fn empty<T>(v: &mut Vec<Slot<T>>, i: usize) -> (r: Option<(T, u32)>)
    requires
        i < old(v)@.len(),
    ensures
        r == old(v)@[i as int].entry,
        final(v)@[i as int].entry is None,
        final(v)@.len() == old(v)@.len(),
{
    let Some(slot) = v.get_mut(i) else {
        return None;
    };
    slot.entry.take()
}
}
