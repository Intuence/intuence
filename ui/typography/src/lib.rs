//! The text engine of Intuence UI (CLAUDE.md §51; ADR-0024). Four of its steps so far (T4):
//! letters as a reader sees them, the places where a line may or must end, the layout, which says
//! where each letter stands ([`Layout`]), and drawing a line of it ([`Pen`]). All four treat hidden
//! characters with care (T3 (d)).
//!
//! The first two are algorithms of the Unicode® Standard, version 18.0.0, on that version's data:
//!
//! - **Letters:** the extended grapheme clusters of UAX #29, revision 49, with no change.
//! - **Line breaks:** UAX #14, revision 57. One thing differs, and conformance asks that it be
//!   said: [`line_places`] never gives a place inside a letter (T4), where the annex sometimes has
//!   one, for example between a space and a loose accent.
//!
//! **Both run on the text as it is shown.** A sign stands for every character that nobody sees
//! ([`Words`]), and to the rules a sign is U+FFFD. So a name can't hide a character, change its
//! letters or steer its line breaks with one. The rules themselves stay as they are, and Unicode's
//! own test files are read with no signs.
//!
//! A text is bytes. Those that are not UTF-8 count as U+FFFD too, one for each bad piece. A place
//! is a count of bytes from the text's start (T5 (b)).
//!
//! **No text and no place is an error, except a text that is too long.** An empty text is a text.
//! Any number is a place, the largest there is as well: one past the text's end counts as the end,
//! and one inside a letter, or inside a character's bytes, belongs to that letter. Every place that
//! a call gives back is the edge of a letter.
//!
//! **What a text can cost is fixed by its length** (T9). A call takes at most [`MAX_BYTES`]. Those
//! on letters and line breaks read no character more than twice, those of the layout none more than
//! six times, and drawing a line none more than twelve times. How much of a font one line can draw
//! has a limit of its own. What a call keeps in mind has a fixed size, but for the layout's places
//! and for the letter that is being drawn. The program gives the memory for both ([`Room`],
//! [`DrawingRoom`]). No clock decides anything.
//!
//! **No rule looks back over the text.** Many rules ask about the text before a place: accents,
//! joined emoji, pairs of flags, spaces after a bracket. Each such question has a field in one of
//! the two `Past` structs, which go forward with the text, one character at a time. Their comments
//! say which field answers which rule. A new rule gets a field there as well. If it walked back
//! instead, 1,000 accents on one letter would cost 500,000 steps, and not 1,000.
//!
//! **Not here yet:** the joiners that Hindi and Telugu use inside words. Until the first font for
//! either language comes, each joiner is a sign.
//!
//! **Nothing of a text can be printed for debugging** (ADR-0024, its threats), since somebody may
//! have typed it. A type that could tell what is in one prints its name and no more.
//!
//! A plain library: no SDK interface, no `alloc`, no `unsafe`, no global state, and nothing here
//! depends on the kernel. It depends on the font reader, `intuence-font`, and on the filler of
//! outlines, `intuence-outline`. Neither of the two knows the other. (Its feature `count-work` adds
//! two counters for a fuzz target. A release refuses it.)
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

#[cfg(all(feature = "count-work", not(debug_assertions)))]
compile_error!(
    "`count-work` is for the fuzz target `text_engine` (tests/fuzz) alone, which is built with \
     debug assertions. Nothing that ships may ask for it."
);

mod chars;
#[cfg(feature = "count-work")]
mod cost;
mod layout;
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
mod words;

#[cfg(feature = "count-work")]
pub use cost::{characters_read, look_ups};
pub use layout::draw::{DrawingRoom, Drawn, LinePlace, Pen, PixelBox, PixelSize};
pub use layout::{CursorPlace, Layout, Line, NotLaidOut, Piece, Room, Shape, Side};
pub use letters::{Letters, backspace, letter_start, letters, next_edge, previous_edge};
pub use lines::{LineEnd, LinePlaces, line_places};
pub use tables::{is_accent, is_space};
pub use words::Words;

/// How many bytes one call takes (ADR-0024 T9).
pub const MAX_BYTES: usize = 65_536;

/// The text is longer than [`MAX_BYTES`]. Whoever shows it hands over the part in view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLong;

/// The text, if it is short enough for one call.
fn within_limit(words: Words<'_>) -> Result<Words<'_>, TooLong> {
    if words.len() > MAX_BYTES {
        Err(TooLong)
    } else {
        Ok(words)
    }
}
