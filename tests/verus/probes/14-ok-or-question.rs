//! `a.checked_add(b).ok_or(a)?` in a function that returns `Result`.
use vstd::prelude::*;
verus! {
fn f(a: u64, b: u64) -> (r: Result<u64, u64>)
    ensures a + b <= u64::MAX ==> r == Ok::<u64, u64>((a + b) as u64),
{
    let e = a.checked_add(b).ok_or(a)?;
    Ok(e)
}
}
