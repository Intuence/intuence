//! A trait declared in verus! with a spec function and an exec method that ensures it, called on a generic `T: Typed`: the form the copy's `Typed` takes (TASKS item 382).
use vstd::prelude::*;
verus! {
pub trait Typed {
    spec fn spec_type(&self) -> u32;
    fn object_type(&self) -> (r: u32)
        ensures r == self.spec_type();
}
fn matches_type<T: Typed>(x: &T, want: u32) -> (r: bool)
    ensures r == (x.spec_type() == want),
{
    x.object_type() == want
}
}
