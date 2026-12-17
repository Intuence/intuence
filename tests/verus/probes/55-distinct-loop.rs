//! A rewrite of `check_all`'s distinctness as two loops, with no `is_some_and` or `contains`: what Verus proves of it for every length (TASKS item 382).
use vstd::prelude::*;
verus! {
fn distinct(list: &[u64]) -> (r: bool)
    ensures
        r == (forall|i: int, j: int| 0 <= i < j < list@.len() ==> list@[i] != list@[j]),
{
    let mut i: usize = 0;
    while i < list.len()
        invariant
            i <= list@.len(),
            forall|a: int, b: int| 0 <= a < i && a < b < list@.len() ==> list@[a] != list@[b],
        decreases list@.len() - i,
    {
        let mut j: usize = i + 1;
        while j < list.len()
            invariant
                i < list@.len(),
                i + 1 <= j <= list@.len(),
                forall|a: int, b: int| 0 <= a < i && a < b < list@.len() ==> list@[a] != list@[b],
                forall|b: int| i < b < j ==> list@[i as int] != list@[b],
            decreases list@.len() - j,
        {
            if list[i] == list[j] {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    true
}
}
