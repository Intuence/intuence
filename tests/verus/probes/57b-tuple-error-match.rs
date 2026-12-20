//! The closure-free form of probe 57: a `match` that takes `insert`'s refused pair apart, as `duplicate` could (TASKS item 382).
use vstd::prelude::*;
verus! {
#[derive(PartialEq, Eq)]
pub enum Error { NoMemory, Limit }
fn first<T>(r: Result<u64, (Error, T)>) -> (out: Result<u64, Error>)
    ensures
        r is Ok ==> out == Ok::<u64, Error>(r->Ok_0),
        r is Err ==> out == Err::<u64, Error>(r->Err_0.0),
{
    match r {
        Ok(h) => Ok(h),
        Err((e, _)) => Err(e),
    }
}
}
