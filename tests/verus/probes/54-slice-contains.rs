//! A slice's `contains`, as `check_all` looks for a handle later in its list (TASKS item 382).
use vstd::prelude::*;
verus! {
fn has(s: &[u64], x: u64) -> (r: bool)
    ensures
        r == s@.contains(x),
{
    s.contains(&x)
}
}
