//! Probe 57's closure, stating its result: whether Verus then knows the mapped error (TASKS item 382).
use vstd::prelude::*;
verus! {
#[derive(PartialEq, Eq)]
pub enum Error { NoMemory, Limit }
fn first<T>(r: Result<u64, (Error, T)>) -> (out: Result<u64, Error>)
    ensures
        r is Ok ==> out == Ok::<u64, Error>(r->Ok_0),
        r is Err ==> out == Err::<u64, Error>(r->Err_0.0),
{
    r.map_err(|p: (Error, T)| -> (e: Error) ensures e == p.0 { p.0 })
}
}
