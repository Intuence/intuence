//! Probe 73 again with `r->Ok_0`, its own syntax mistake corrected: a constructor that writes every word of the `&'a mut [u64]` it is given, moves it into a struct, calls a `&mut self` method on the struct and returns `Result<Self, E>`, with the result's view stated, as `new` builds the allocator (TASKS item 383, run 2).
use vstd::prelude::*;
verus! {
pub enum E { TooSmall }
pub struct S<'a> { pub b: &'a mut [u64], pub n: u64 }
impl<'a> S<'a> {
    pub fn clear0(&mut self)
        requires
            old(self).b@.len() >= 1,
        ensures
            final(self).b@ == old(self).b@.update(0, 0u64),
            final(self).n == old(self).n,
    {
        self.b[0] = 0;
    }
    pub fn new(b: &'a mut [u64], need: usize) -> (r: Result<Self, E>)
        requires
            need >= 1,
        ensures
            r is Err ==> old(b)@.len() < need,
            r is Ok ==> r->Ok_0.b@.len() == old(b)@.len() && r->Ok_0.n == 0 && r->Ok_0.b@[0] == 0u64
                && (forall|i: int| 1 <= i < r->Ok_0.b@.len() ==> r->Ok_0.b@[i] == u64::MAX),
    {
        if b.len() < need {
            return Err(E::TooSmall);
        }
        let n = b.len();
        for i in 0..n
            invariant
                n == b@.len(),
                b@.len() == old(b)@.len(),
                forall|j: int| 0 <= j < i ==> b@[j] == u64::MAX,
        {
            b[i] = u64::MAX;
        }
        let mut s = Self { b, n: 0 };
        s.clear0();
        Ok(s)
    }
}
}
