//! Kani's proofs of the filler's two sums (CLAUDE.md §73; TASKS item 442). Built only by
//! `cargo kani` (`cfg(kani)`).
//!
//! What is proved: [`span`] adds exactly the length of its span to a row, and to no pixel more than
//! a pixel's width, for a row of 4 pixels and any span on it. [`shade`] never gets lighter when more
//! is covered, and gives 0 for nothing and 255 for all.
//!
//! What is not: rows of more than 4 pixels, the scaling, the crossings and the cutting of curves.
//! They multiply and divide unknown numbers. The tests D2 and D3 are for them.
//!
//! **Covers:** a span of no length, one within a pixel, one from within the first pixel to within
//! the last, and the whole row; more cover with the same shade, and with a higher one where neither
//! is 0 or 255.
#![forbid(unsafe_code)]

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
    let end = PIXELS as i32 * PIXEL;
    let starts_within = 0 < from && from < PIXEL;
    kani::cover(from == to, "a span of no length");
    kani::cover(
        starts_within && from < to && to < PIXEL,
        "a span within a pixel",
    );
    kani::cover(
        starts_within && end - PIXEL < to && to < end,
        "a span from within the first pixel to within the last",
    );
    kani::cover(from == 0 && to == end, "the whole row");
}

#[kani::proof]
fn a_shade_follows_its_cover() {
    let all = LINES * PIXEL as u16;
    let less: u16 = kani::any();
    let more: u16 = kani::any();
    kani::assume(less <= more && more <= all);
    assert!(shade(less) <= shade(more));
    assert!(shade(0) == 0 && shade(all) == 255);
    kani::cover(
        less < more && shade(less) == shade(more),
        "the same shade for more cover",
    );
    kani::cover(
        0 < shade(less) && shade(less) < shade(more) && shade(more) < 255,
        "a higher shade for more cover, and neither 0 nor 255",
    );
}
