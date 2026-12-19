//! What Verus knows of `(a..b).find(…)`'s result when the closure states its answer (`ensures`), in the real code's `|&f|` form.
use vstd::prelude::*;
verus! {
fn used(s: &[u64], f: u64) -> (r: bool) ensures r == ((f as int) < s@.len() && s@[f as int] != 0) {
    (f as usize) < s.len() && s[f as usize] != 0
}
fn first_used(s: &[u64], a: u64, b: u64) -> (r: Option<u64>)
    requires a <= b,
    ensures
        r is Some ==> a <= r->0 < b && (r->0 as int) < s@.len() && s@[r->0 as int] != 0,
        r is None ==> forall|f: int| a <= f < b ==> !(f < s@.len() && s@[f] != 0),
{
    (a..b).find(|&f| -> (t: bool) ensures t == ((f as int) < s@.len() && s@[f as int] != 0) { used(s, f) })
}
}
