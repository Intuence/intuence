//! `usize::try_from(u64).ok()?`, as `split` turns a slot number into an index (TASKS item 382).
use vstd::prelude::*;
verus! {
fn index_of(x: u64) -> (r: Option<usize>)
    ensures
        x <= usize::MAX ==> r == Some(x as usize),
{
    let i = usize::try_from(x).ok()?;
    Some(i)
}
}
