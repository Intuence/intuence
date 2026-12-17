//! A `Vec` of a generic struct holding `Option<(T, u32)>`: `len`, `get`, `get_mut` and `push`, with what Verus knows of each (TASKS item 382).
use vstd::prelude::*;
verus! {
pub struct Slot<T> {
    pub generation: u64,
    pub entry: Option<(T, u32)>,
}
fn add<T>(v: &mut Vec<Slot<T>>) -> (r: usize)
    ensures
        final(v)@.len() == old(v)@.len() + 1,
        r == old(v)@.len(),
        final(v)@[r as int].generation == 1,
        final(v)@[r as int].entry is None,
{
    v.push(Slot { generation: 1, entry: None });
    v.len() - 1
}
fn generation_of<T>(v: &Vec<Slot<T>>, i: usize) -> (r: Option<u64>)
    ensures
        i < v@.len() ==> r == Some(v@[i as int].generation),
        i >= v@.len() ==> r is None,
{
    match v.get(i) {
        Some(slot) => Some(slot.generation),
        None => None,
    }
}
fn bump<T>(v: &mut Vec<Slot<T>>, i: usize)
    requires
        i < old(v)@.len(),
        old(v)@[i as int].generation < 100,
    ensures
        final(v)@.len() == old(v)@.len(),
        final(v)@[i as int].generation == old(v)@[i as int].generation + 1,
{
    let Some(slot) = v.get_mut(i) else {
        return;
    };
    slot.generation += 1;
}
}
