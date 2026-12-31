//! What the text engine gives to a control, and nothing else (ADR-0024 T5).
//!
//! The calls are a trait, so that a control can't see which engine stands behind them. Beside the
//! one with a font, the tests put two false ones there: a plain one, and the pretend script of test
//! X7.

use core::fmt;

use crate::canvas::Canvas;
use crate::own::Own;
use crate::units::{Length, Place};

/// A text on its way to the engine, and where it comes from.
#[derive(Clone, Copy)]
pub struct Text<'t> {
    words: &'t str,
    source: Source,
}

#[derive(Clone, Copy)]
enum Source {
    Own,
    /// From outside, in one line.
    Outside,
    /// The same, in a field of many lines.
    OutsideInLines,
}

impl<'t> Text<'t> {
    /// The program's own words.
    pub const fn own(words: Own) -> Self {
        Self {
            words: words.words(),
            source: Source::Own,
        }
    }

    /// Words from outside, in one line: what a program says of a text about which it knows nothing
    /// more. No character in them ends a line.
    pub const fn from_outside(words: &'t str) -> Self {
        Self {
            words,
            source: Source::Outside,
        }
    }

    /// The words of a field of many lines, where a line feed ends a line. They count as words from
    /// outside, whoever typed them.
    pub const fn typed_in_lines(words: &'t str) -> Self {
        Self {
            words,
            source: Source::OutsideInLines,
        }
    }

    pub const fn words(&self) -> &'t str {
        self.words
    }

    /// Whether it counts as from outside, and needs the careful treatment (T3 (d)).
    pub const fn is_from_outside(&self) -> bool {
        !matches!(self.source, Source::Own)
    }

    /// Whether a line feed ends a line. In a field of many lines it does, and it is the only
    /// character from outside that may. In the program's own words none can stand.
    pub const fn line_feed_ends_a_line(&self) -> bool {
        matches!(self.source, Source::OutsideInLines)
    }
}

/// Its name alone, and none of its words.
impl fmt::Debug for Text<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Text { .. }")
    }
}

/// Which letter a position belongs to (T5 (a)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The one before it: at the end of a line that wrapped, this is the end of that line.
    Before,
    /// The one after it: the start of the next line.
    After,
}

/// A place in a text: a count of bytes, always at the edge of a letter, and a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub at: usize,
    pub side: Side,
}

/// Where a position is on the screen.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Caret {
    /// The number of its line, from 0.
    pub line: usize,
    /// How far it is from the line's start.
    pub along: Length,
}

/// Its name alone. Letters differ in their width, so how far it is can tell what stands before it.
impl fmt::Debug for Caret {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Caret { .. }")
    }
}

/// The text engine, as a control sees it. A `size` is the height of the letters in units, with the
/// scale for words already in it.
pub trait Engine {
    /// One laid-out line: which bytes it holds, its runs, and how long it is. Two lines that are
    /// equal and hold the same bytes look the same.
    type Line: Clone + Default + PartialEq;

    /// How many bytes one text can have. A window lets no longer one in.
    const MOST_BYTES: usize;

    /// How large letters can be: their size in pixels, with both scales. A window that is to have
    /// larger ones is refused ([`Refused::TooLarge`](crate::Refused::TooLarge)).
    const MOST_PIXELS: u32;

    /// From one line to the next.
    fn line_height(&self, size: Length) -> Length;

    /// Lays out `text` from the byte `from`, where a paragraph starts, to its end, and hands over
    /// each line in order. No line is longer than `length`, except for the spaces at its end.
    ///
    /// A text has at least one line, and a text that ends with a line feed has an empty one behind
    /// it. So `n` bytes give at most `n + 1` lines.
    fn lay_out(
        &mut self,
        text: Text<'_>,
        from: usize,
        size: Length,
        length: Length,
        each: &mut dyn FnMut(Self::Line),
    );

    /// The byte that `line` starts at.
    fn starts_at(line: &Self::Line) -> usize;

    /// Draws one line of `text` from the start of `place`, never outside `canvas`. A letter can
    /// reach a little past its own place, so the canvas is longer than `place` at both ends.
    fn draw(
        &mut self,
        text: Text<'_>,
        size: Length,
        line: &Self::Line,
        place: Place,
        colour: u32,
        canvas: &mut Canvas<'_, '_>,
    );

    /// Where `position` is. `lines` are all the lines of `text`.
    fn find(
        &mut self,
        text: Text<'_>,
        size: Length,
        lines: &[Self::Line],
        position: Position,
    ) -> Caret;

    /// The start of the letter that `at` is inside of, or `at` itself if it is a letter's edge. A
    /// place past the end is the end.
    fn letter_start(&self, text: Text<'_>, at: usize) -> usize;

    /// What Backspace removes: from the byte that this gives, up to `at` (T5 (c)).
    fn before(&self, text: Text<'_>, at: usize) -> usize;

    /// Whether the engine has the careful treatment that these words from outside need (T3 (d)). A
    /// field takes no others.
    fn can_treat(&self, words: &str) -> bool;
}
