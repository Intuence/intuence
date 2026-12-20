//! `Vec<u32>::pop` and `push` of an index cast to `u32`, as the free list is used (TASKS item 382).
use vstd::prelude::*;
verus! {
fn next_free(free: &mut Vec<u32>) -> (r: Option<usize>)
    ensures
        old(free)@.len() == 0 ==> r is None && final(free)@ == old(free)@,
        old(free)@.len() > 0 ==> r == Some(old(free)@.last() as usize) && final(free)@ == old(free)@.drop_last(),
{
    match free.pop() {
        Some(i) => Some(i as usize),
        None => None,
    }
}
fn give_back(free: &mut Vec<u32>, i: usize)
    requires
        i <= u32::MAX,
    ensures
        final(free)@ == old(free)@.push(i as u32),
{
    free.push(i as u32);
}
}
