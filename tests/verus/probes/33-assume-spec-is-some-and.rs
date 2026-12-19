//! [cheating allowed] `assume_specification` of `Option::is_some_and` as the Rust documentation states it, then a use of it.
use vstd::prelude::*;
verus! {
pub assume_specification<T, F: FnOnce(T) -> bool>[ Option::<T>::is_some_and ](o: Option<T>, f: F) -> (r: bool)
    requires o is Some ==> call_requires(f, (o->0,)),
    ensures
        o is None ==> !r,
        o is Some ==> call_ensures(f, (o->0,), r);
fn g(a: u64, b: u64, c: u64) -> (r: bool)
    ensures r == (a + b <= c),
{
    a.checked_add(b).is_some_and(|e: u64| -> (t: bool) ensures t == (e <= c) { e <= c })
}
}
