//! `Result::map_err` with a closure, then `?`, as `reserve` and `ensure_free_room` turn a failed reservation into `NoMemory` (TASKS item 382).
use vstd::prelude::*;
verus! {
#[derive(PartialEq, Eq)]
pub enum Error { NoMemory, Limit }
fn turn(r: Result<(), u8>) -> (out: Result<(), Error>)
    ensures
        r is Ok ==> out is Ok,
        r is Err ==> out == Err::<(), Error>(Error::NoMemory),
{
    r.map_err(|_| Error::NoMemory)?;
    Ok(())
}
}
