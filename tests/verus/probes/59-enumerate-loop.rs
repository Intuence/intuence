//! `for (i, &h) in list.iter().enumerate()`, as `check_all` walks its list (TASKS item 382).
use vstd::prelude::*;
verus! {
fn all_nonzero(list: &[u64]) -> (r: bool)
    ensures
        r == (forall|i: int| 0 <= i < list@.len() ==> list@[i] != 0),
{
    for (i, &h) in list.iter().enumerate()
        invariant
            forall|k: int| 0 <= k < i ==> list@[k] != 0,
    {
        if h == 0 {
            return false;
        }
    }
    true
}
}
