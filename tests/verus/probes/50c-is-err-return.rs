//! The closure-free form of probe 50: `if r.is_err() { return Err(NoMemory) }`, a rewrite `reserve` and `ensure_free_room` could take (TASKS item 382).
use vstd::prelude::*;
verus! {
#[derive(PartialEq, Eq)]
pub enum Error { NoMemory, Limit }
fn turn(r: Result<(), u8>) -> (out: Result<(), Error>)
    ensures
        r is Ok ==> out is Ok,
        r is Err ==> out == Err::<(), Error>(Error::NoMemory),
{
    if r.is_err() {
        return Err(Error::NoMemory);
    }
    Ok(())
}
}
