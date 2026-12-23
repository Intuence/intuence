//! Kani's proof of the one function that every byte of a font is read through (CLAUDE.md §73;
//! TASKS item 442). Built only by `cargo kani` (`cfg(kani)`).
//!
//! What is proved: for any place and any length, [`Bytes::part`] gives exactly the bytes asked for
//! if all of them are there, and nothing otherwise. The bytes are at most 8, of any value. Nothing
//! is proved about longer ones, and nothing about what the reader does with what it reads.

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
        None => assert!(!there),
        Some(part) => {
            assert!(there && part.len() == len);
            let index: usize = kani::any();
            kani::assume(index < len);
            assert!(part.u8(index) == Some(bytes[at + index]));
        }
    }
}
