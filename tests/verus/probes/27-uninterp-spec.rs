//! An `uninterp spec fn` over sequences, used in an `external_body` function's `ensures` and then by a caller.
use vstd::prelude::*;
verus! {
pub uninterp spec fn owned(r: Seq<u64>, f: u64) -> bool;
pub struct S<'a> { pub r: &'a [u64] }
impl<'a> S<'a> {
    pub open spec fn a(&self, f: int) -> bool { f != 0 && owned(self.r@, f as u64) }
    #[verifier::external_body]
    fn allocatable(&self, frame: u64) -> (r: bool)
        ensures r == self.a(frame as int),
    {
        frame != 0
    }
    fn zero(&self) -> (r: bool) ensures !r { self.allocatable(0) }
}
}
