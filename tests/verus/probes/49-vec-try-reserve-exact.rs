//! Whether vstd specifies `Vec::try_reserve_exact`, as `take_all` calls it (TASKS item 382, condition 2).
use vstd::prelude::*;
verus! {
fn room(v: &mut Vec<u32>, n: usize) -> (r: bool)
    ensures
        final(v)@ == old(v)@,
{
    v.try_reserve_exact(n).is_ok()
}
}
