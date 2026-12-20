//! A `Result` whose error is a pair holding a generic `T`, mapped by a closure that takes the pair apart, as `duplicate` turns `insert`'s refusal into an error (TASKS item 382).
use vstd::prelude::*;
verus! {
#[derive(PartialEq, Eq)]
pub enum Error { NoMemory, Limit }
fn first<T>(r: Result<u64, (Error, T)>) -> (out: Result<u64, Error>)
    ensures
        r is Ok ==> out == Ok::<u64, Error>(r->Ok_0),
        r is Err ==> out == Err::<u64, Error>(r->Err_0.0),
{
    r.map_err(|(e, _)| e)
}
}
