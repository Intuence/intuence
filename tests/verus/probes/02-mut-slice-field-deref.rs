//! As 01, with the view written `(*self.b)@`.
use vstd::prelude::*;
verus! {
pub struct S<'a> { pub b: &'a mut [u64], pub n: u64 }
impl<'a> S<'a> {
    pub fn set(&mut self, i: usize)
        requires i < (*self.b)@.len(),
        ensures (*final(self).b)@ == (*old(self).b)@.update(i as int, 7u64), final(self).n == old(self).n,
    {
        self.b[i] = 7;
    }
}
}
