//! Kani's proof of the one function that every byte of a font is read through (CLAUDE.md §73;
//! TASKS item 442). Built only by `cargo kani` (`cfg(kani)`).
//!
//! What is proved: for any place and any length, [`Bytes::part`] gives exactly the bytes asked for
//! if all of them are there, and nothing otherwise. The bytes are at most 8, of any value. Nothing
//! is proved about longer ones, and nothing about what the reader does with what it reads.
//!
//! **Covers:** three ways for a part not to be there, an empty part, one in the middle, and all 8
//! bytes.
#![forbid(unsafe_code)]

use crate::bytes::Bytes;

const MOST: usize = 8;

#[kani::proof]
#[kani::unwind(10)]
fn a_part_is_all_there_or_nothing() {
    let bytes: [u8; MOST] = kani::any();
    let held: usize = kani::any();
    kani::assume(held <= MOST);
    let whole = Bytes::new(&bytes[..held]);
    let at: usize = kani::any();
    let len: usize = kani::any();
    // Worked out with more bits than the places have, so that it cannot wrap.
    let there = at as u128 + len as u128 <= held as u128;
    match whole.part(at, len) {
        None => {
            assert!(!there);
            let end = at.checked_add(len);
            kani::cover(end.is_none(), "an end past the largest number");
            kani::cover(end.is_some() && at > held, "a start past the bytes");
            kani::cover(
                end.is_some() && at < held,
                "a start in the bytes, an end past them",
            );
        }
        Some(part) => {
            assert!(there && part.len() == len);
            kani::cover(len == 0, "an empty part");
            let index: usize = kani::any();
            kani::assume(index < len);
            assert!(part.u8(index) == Some(bytes[at + index]));
            kani::cover(at > 0 && at + len < held, "a part with bytes on both sides");
            kani::cover(len == MOST, "all 8 bytes");
        }
    }
}
