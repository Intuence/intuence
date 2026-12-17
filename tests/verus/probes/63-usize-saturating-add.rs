//! Whether vstd specifies `usize::saturating_add`, as `reserve` writes its slots' bound (TASKS item 382: run 50033674448 could not show `slots.len() + fresh <= MAX_HANDLES` from it). Its `checked_add` form beside it.
use vstd::prelude::*;
verus! {
fn bound(a: usize, b: usize) -> (r: bool)
    requires
        a <= 0xFF_FFFF,
    ensures
        r == (a as int + b as int > 0xFF_FFFF),
{
    a.saturating_add(b) > 0xFF_FFFF
}

fn bound_checked(a: usize, b: usize) -> (r: bool)
    requires
        a <= 0xFF_FFFF,
    ensures
        r == (a as int + b as int > 0xFF_FFFF),
{
    !matches!(a.checked_add(b), Some(total) if total <= 0xFF_FFFF)
}
}
