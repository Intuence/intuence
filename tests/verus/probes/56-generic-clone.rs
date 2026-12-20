//! `clone` on a generic `T: Clone`, as `duplicate` copies an object: whether Verus accepts the call, and what it knows of the copy (TASKS item 382).
use vstd::prelude::*;
verus! {
fn copy_of<T: Clone>(x: &T) -> (r: T)
{
    x.clone()
}
}
