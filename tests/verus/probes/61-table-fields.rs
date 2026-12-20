//! A generic table with private fields read through `pub closed` spec accessors: `Vec::new()` in its literal, `limit.min(MAX)`, and `saturating_sub` on `usize`, as `new` and `free_slots` (TASKS item 382).
use vstd::prelude::*;
verus! {
pub const MAX: usize = 0xFF_FFFF;
pub struct Table<T> {
    items: Vec<T>,
    free: Vec<u32>,
    limit: usize,
    live: usize,
}
impl<T> Table<T> {
    pub closed spec fn limit_spec(&self) -> usize { self.limit }
    pub closed spec fn live_spec(&self) -> usize { self.live }
    pub closed spec fn count(&self) -> nat { self.items@.len() }
    pub fn new(limit: usize) -> (r: Self)
        ensures
            r.limit_spec() == if limit < MAX { limit } else { MAX },
            r.live_spec() == 0,
            r.count() == 0,
    {
        Self { items: Vec::new(), free: Vec::new(), limit: limit.min(MAX), live: 0 }
    }
    pub fn free_slots(&self) -> (r: usize)
        ensures r == if self.limit_spec() > self.live_spec() { (self.limit_spec() - self.live_spec()) as usize } else { 0 },
    {
        self.limit.saturating_sub(self.live)
    }
}
}
