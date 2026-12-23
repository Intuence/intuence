//! Kani's proofs of the filler's two sums (CLAUDE.md §73; TASKS item 442). Built only by
//! `cargo kani` (`cfg(kani)`).
//!
//! What is proved: [`span`] adds exactly the length of its span to a row, and to no pixel more than
//! a pixel's width, for a row of 4 pixels and any span on it. [`shade`] never gets lighter when more
//! is covered, and gives 0 for nothing and 255 for all.
//!
//! What is not: rows of more than 4 pixels, the scaling, the crossings and the cutting of curves.
//! They multiply and divide unknown numbers. The tests D2 and D3 are for them.

use crate::{LINES, PIXEL, shade, span};

const PIXELS: usize = 4;

#[kani::proof]
#[kani::unwind(6)]
fn a_span_adds_its_own_length() {
    let from: i32 = kani::any();
    let to: i32 = kani::any();
    kani::assume(0 <= from && from <= to && to <= PIXELS as i32 * PIXEL);
    let mut covers = [0_u16; PIXELS];
    span(&mut covers, from, to);
    let mut sum = 0;
    for cover in covers {
        assert!(i32::from(cover) <= PIXEL);
        sum += i32::from(cover);
    }
    assert!(sum == to - from);
}

#[kani::proof]
fn a_shade_follows_its_cover() {
    let all = LINES * PIXEL as u16;
    let less: u16 = kani::any();
    let more: u16 = kani::any();
    kani::assume(less <= more && more <= all);
    assert!(shade(less) <= shade(more));
    assert!(shade(0) == 0 && shade(all) == 255);
}
