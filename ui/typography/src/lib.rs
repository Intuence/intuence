//! The text engine of Intuence UI (CLAUDE.md §51; ADR-0024). Two of its steps so far (T4): letters
//! as a reader sees them, and the places where a line may or must end.
//!
//! It implements two algorithms of the Unicode® Standard, version 18.0.0, on that version's data:
//!
//! - **Letters:** the extended grapheme clusters of UAX #29, revision 49, with no change.
//! - **Line breaks:** UAX #14, revision 57. One thing differs, and conformance asks that it be
//!   said: [`raw::line_places`] never gives a place inside a letter (T4), where the annex sometimes
//!   has one, for example between a space and a loose accent.
//!
//! A text is bytes. Those that are not UTF-8 count as U+FFFD, one for each bad piece. A place is a
//! count of bytes from the text's start (T5 (b)).
//!
//! **No text and no place is an error, except a text that is too long.** An empty text is a text.
//! Any number is a place, the largest there is as well: one past the text's end counts as the end,
//! and one inside a letter, or inside a character's bytes, belongs to that letter. Every place that
//! a call gives back is the edge of a letter.
//!
//! **What a text can cost is fixed by its length** (T9). A call takes at most [`MAX_BYTES`], and
//! none reads a character more than twice. What it keeps in mind has a fixed size. No clock decides
//! anything.
//!
//! **No rule looks back over the text.** Many rules ask about the text before a place: accents,
//! joined emoji, pairs of flags, spaces after a bracket. Each such question has a field in one of
//! the two `Past` structs, which go forward with the text, one character at a time. Their comments
//! say which field answers which rule. A new rule gets a field there as well. If it walked back
//! instead, 1,000 accents on one letter would cost 500,000 steps, and not 1,000.
//!
//! **Not here yet:** the careful treatment of words from outside (T3 (d)). Its place is kept: every
//! call reads a text through one function, so a sign can stand there for a hidden character before
//! any rule sees it. Until it is built, the calls stand in [`raw`], and no control uses them.
//!
//! **Nothing of a text can be printed for debugging** (ADR-0024, its threats), since somebody may
//! have typed it. A type that could tell what is in one prints its name and no more.
//!
//! A plain library: no SDK interface, no `alloc`, no `unsafe`, no dependency, no global state, and
//! nothing here depends on the kernel.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::cast_possible_truncation
    )
)]

mod chars;
mod letters;
mod lines;
#[cfg(test)]
mod second_reading;
#[cfg(test)]
mod sequences;
mod tables;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unicode_tests;

/// **The raw rules: for this crate's own next steps, its tests and its fuzz target. No control
/// calls them.**
///
/// They take plain bytes, and nobody tells them where a text comes from. ADR-0024 T3 (d) says that
/// a text with nothing said about it comes from outside, and is then treated with care. Here
/// nothing is. The calls that a control gets are those of T5, and they come once the signs for
/// hidden characters are built.
pub mod raw {
    pub use crate::letters::{Letters, backspace, letter_start, letters, next_edge, previous_edge};
    pub use crate::lines::{LineEnd, LinePlaces, line_places};
    pub use crate::tables::{is_accent, is_space};
}

/// How many bytes one call takes (ADR-0024 T9).
pub const MAX_BYTES: usize = 65_536;

/// The text is longer than [`MAX_BYTES`]. Whoever shows it hands over the part in view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLong;

/// The text, if it is short enough for one call.
fn within_limit(text: &[u8]) -> Result<&[u8], TooLong> {
    if text.len() > MAX_BYTES {
        Err(TooLong)
    } else {
        Ok(text)
    }
}
