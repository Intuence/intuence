//! `Range::is_empty` on a `Range<u64>`, its result stated, beside the form R7 would write, `start < end`, as `keeps` tests its run (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
fn empty(a: u64, b: u64) -> (r: bool)
    ensures
        r == !(a < b),
{
    (a..b).is_empty()
}
fn nonempty(a: u64, b: u64) -> (r: bool)
    ensures
        r == (a < b),
{
    let w = a..b;
    w.start < w.end
}
}
