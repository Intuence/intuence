//! Views of a `&'a [T]` field and of a `[(u64, u64); 8]` field, and a `const fn` method.
use vstd::prelude::*;
verus! {
pub struct Pair { pub a: u64 }
pub struct S<'a> { pub r: &'a [Pair], pub a: [(u64, u64); 8], pub x: u64 }
impl<'a> S<'a> {
    pub open spec fn v(&self) -> Seq<Pair> { self.r@ }
    pub open spec fn w(&self) -> Seq<(u64, u64)> { self.a@ }
    fn len(&self) -> (r: usize) ensures r == self.r@.len() { self.r.len() }
    pub const fn x(&self) -> (r: u64) ensures r == self.x { self.x }
}
}
