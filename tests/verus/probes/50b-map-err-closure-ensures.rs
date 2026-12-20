//! `Result::map_err` with a closure that states its result, then `?`: whether Verus then knows the error, as probe 50's closure without one did not (TASKS item 382).
use vstd::prelude::*;
verus! {
#[derive(PartialEq, Eq)]
pub enum Error { NoMemory, Limit }
fn turn(r: Result<(), u8>) -> (out: Result<(), Error>)
    ensures
        r is Ok ==> out is Ok,
        r is Err ==> out == Err::<(), Error>(Error::NoMemory),
{
    r.map_err(|_x: u8| -> (e: Error) ensures e == Error::NoMemory { Error::NoMemory })?;
    Ok(())
}
}
