//! A destructuring assignment to two fields, `(self.kept, self.count) = (kept, count)`, as `reclaim_except` stores its ranges (TASKS item 383).
use vstd::prelude::*;
verus! {
pub struct S { pub kept: [(u64, u64); 16], pub count: usize }
impl S {
    fn store(&mut self, kept: [(u64, u64); 16], count: usize)
        ensures
            final(self).kept@ == kept@,
            final(self).count == count,
    {
        (self.kept, self.count) = (kept, count);
    }
}
}
