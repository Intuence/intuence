//! `if let Some(w) = self.b.get_mut(i)` and `*w |= 1`, through a `&'a mut [u64]` field.
use vstd::prelude::*;
verus! {
pub struct S<'a> { pub b: &'a mut [u64] }
impl<'a> S<'a> {
    pub fn or1(&mut self, i: usize)
        ensures
            i < old(self).b@.len() ==> final(self).b@ == old(self).b@.update(i as int, old(self).b@[i as int] | 1u64),
            i >= old(self).b@.len() ==> final(self).b@ == old(self).b@,
    {
        if let Some(w) = self.b.get_mut(i) {
            *w |= 1;
        }
    }
}
}
