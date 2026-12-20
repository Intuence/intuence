//! A field array copied to a local, `let Some(slot) = kept.get_mut(count) else { … }` and `*slot = range`, as `reclaim_except` fills its kept slots (TASKS item 383).
use vstd::prelude::*;
verus! {
pub struct S { pub kept: [(u64, u64); 16], pub count: usize }
fn push(s: &S, range: (u64, u64)) -> (r: Option<[(u64, u64); 16]>)
    ensures
        (r is Some) == (s.count < 16),
        r is Some ==> r->0@ == s.kept@.update(s.count as int, range),
{
    let (mut kept, count) = (s.kept, s.count);
    let Some(slot) = kept.get_mut(count) else {
        return None;
    };
    *slot = range;
    Some(kept)
}
}
