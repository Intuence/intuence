//! Whether vstd specifies `Vec::try_reserve`: a call, and what Verus knows of the vector after it (TASKS item 382, condition 2: a trusted specification only if vstd has none).
use vstd::prelude::*;
verus! {
fn room(v: &mut Vec<u32>) -> (r: bool)
    ensures
        final(v)@ == old(v)@,
{
    v.try_reserve(1).is_ok()
}
}
