//! `regions.iter().filter(..).map(..).max().unwrap_or(0)`, as `covered_end` finds the highest end (TASKS item 383): whether Verus takes the chain at all, no result stated.
use vstd::prelude::*;
verus! {
pub struct R { pub base: u64, pub pages: u64, pub kind: u32 }
fn top(regions: &[R]) -> u64 {
    regions
        .iter()
        .filter(|r: &&R| r.kind == 1 || r.kind == 9)
        .map(|r: &R| r.base.saturating_add(r.pages.saturating_mul(4096)))
        .max()
        .unwrap_or(0)
}
}
