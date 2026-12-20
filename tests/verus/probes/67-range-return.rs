//! A `const fn` returning `core::ops::Range<u64>` (`0..0` early, else `a..b`), read by its callers through `.contains(&f)`, `.start` and `.end`, as `reserved_frames` and its callers do (TASKS item 383; `div_ceil` left out, its spec being the copy's).
use vstd::prelude::*;
verus! {
pub open spec fn sat(x: int) -> int { if x > u64::MAX as int { u64::MAX as int } else { x } }
pub open spec fn end_of(base: u64, pages: u64) -> int { sat(base as int + sat(pages as int * 4096)) / 4096 }
const fn frames_of(base: u64, pages: u64) -> (r: core::ops::Range<u64>)
    ensures
        pages == 0 ==> r.start == 0 && r.end == 0,
        pages != 0 ==> r.start == base / 4096 && r.end as int == end_of(base, pages),
{
    if pages == 0 {
        return 0..0;
    }
    let end = base.saturating_add(pages.saturating_mul(4096));
    base / 4096..end / 4096
}
fn touched(base: u64, pages: u64, f: u64) -> (r: bool)
    ensures r == (pages != 0 && base / 4096 <= f && (f as int) < end_of(base, pages)),
{
    frames_of(base, pages).contains(&f)
}
fn width(base: u64, pages: u64) -> (r: u64)
    ensures
        r as int == if pages != 0 && end_of(base, pages) > (base / 4096) as int {
            end_of(base, pages) - (base / 4096) as int
        } else {
            0
        },
{
    let fr = frames_of(base, pages);
    if fr.end > fr.start { fr.end - fr.start } else { 0 }
}
}
