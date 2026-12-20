//! `checked_sub(1)?` and a shift in a function returning `Option`, as `split` reads a handle's slot (TASKS item 382).
use vstd::prelude::*;
verus! {
fn slot_of(handle: u64) -> (r: Option<u64>)
    ensures
        (handle >> 40u64) == 0 ==> r is None,
        (handle >> 40u64) > 0 ==> r == Some(((handle >> 40u64) - 1) as u64),
{
    let index = (handle >> 40u64).checked_sub(1)?;
    Some(index)
}
}
