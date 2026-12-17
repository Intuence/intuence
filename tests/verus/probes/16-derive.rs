//! `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` on an enum with data, and `#[derive(Debug)]` on a struct.
use vstd::prelude::*;
verus! {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum E { A(u64), B }
#[derive(Debug)]
pub struct S { pub x: u64 }
fn f(s: &S) -> (r: E)
    ensures r == E::A(s.x),
{
    E::A(s.x)
}
}
