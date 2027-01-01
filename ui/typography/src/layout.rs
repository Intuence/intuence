//! From a text to its lines, and to where each letter stands in them (ADR-0024 T4, T5, T8 and T9).
//! Nothing is drawn here: that is [`draw`].
//!
//! - **A paragraph is placed as a whole,** with the font's distances between its letters, and then
//!   cut into lines. A paragraph ends after a line feed in a field of many lines.
//! - **A line can be placed again by itself,** to draw it or to find the cursor. That costs what the
//!   line costs, and not the whole text. It stands as it stood in its paragraph, but for its last
//!   letter, which has no next one. This holds for a font in which no pair rule moves the second of
//!   its two drawings.
//! - **What placing may cost is fixed by the text's length:** 32 steps for each byte. Past that the
//!   letters of the whole paragraph stand side by side by their own widths, and each of its lines
//!   carries a mark that says so. A line that is placed again goes by its mark, and never by what
//!   it costs. Otherwise it could be drawn by other widths than those by which it was laid out.
//! - **Sums are whole numbers of the font's units.** They are compared with a line's length as they
//!   are, and rounded once, as they go out. So no rounding decides where a line breaks.
//!
//! A `size` is the height of the letters, and like every other length that comes in or goes out it
//! counts 64ths of a unit (T8 (e)). The pieces of a line alone are in the font's units, since
//! drawing rounds them to pixels and to nothing before that.

use core::fmt;
use core::ops::Range;

use intuence_font::{Font, Glyph, Placed};

use crate::chars::characters;
use crate::within_limit;
use crate::words::Words;

use breaks::Paragraph;
use row::{Face, Mark, SetLetters};

mod breaks;
pub(crate) mod draw;
mod row;

/// How many steps of placing each byte of a text pays for (T9).
const STEPS_FOR_A_BYTE: u32 = 32;

/// How many lengths make a unit (T8 (e)).
const UNIT: i64 = 64;

/// Why a text wasn't laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotLaidOut {
    /// It is longer than [`MAX_BYTES`](crate::MAX_BYTES). Whoever shows it hands over the part in
    /// view.
    TooLong,
    /// One of its paragraphs has more bytes than the program gave places ([`Room`]).
    NoRoom,
}

/// The program's memory for laying out: a place for each byte of the longest paragraph. An empty
/// one is all zeros, so a static that holds it takes no room in the program's file.
pub struct Room<const PLACES: usize>([Placed; PLACES]);

impl<const PLACES: usize> Room<PLACES> {
    pub const EMPTY: Self = Self([Placed::EMPTY; PLACES]);
}

/// Its name once, and nothing for each place: their number tells how many letters there are.
impl<const PLACES: usize> fmt::Debug for Room<PLACES> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Room { .. }")
    }
}

/// The record of one line. It is what the program keeps, so it has 32 bytes at most, and an empty
/// one is all zeros. Two that are equal look the same if they hold the same bytes.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Line {
    start: u32,
    end: u32,
    /// Its end without the spaces that hang over.
    shown_end: u32,
    /// Its paragraph took more steps than it had, so its letters stand side by side.
    plain: bool,
    /// From its start to the far side of the last letter that doesn't hang over, in the font's
    /// units.
    width: i64,
    /// The length of a whole line, in the font's units. A letter that is wider is a sign, and it
    /// has to be one again when the line is placed by itself.
    whole: i64,
}

const _: () = assert!(size_of::<Line>() <= 32);

/// Its name alone. Where a line ends, and how wide it is, can tell which words are in it.
impl fmt::Debug for Line {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Line { .. }")
    }
}

impl Line {
    /// The same as the default, for a program that keeps its lines in a static.
    pub const EMPTY: Self = Self {
        start: 0,
        end: 0,
        shown_end: 0,
        plain: false,
        width: 0,
        whole: 0,
    };

    /// The byte of the text that it starts at.
    #[must_use]
    pub const fn starts_at(&self) -> usize {
        self.start as usize
    }

    const fn bytes(&self) -> Range<usize> {
        self.start as usize..self.end as usize
    }

    const fn shown_bytes(&self) -> Range<usize> {
        self.start as usize..self.shown_end as usize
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

/// Where a position is on the screen.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct CursorPlace {
    /// The number of its line, from 0.
    pub line: usize,
    /// How far it is from the line's start. Behind spaces that hang over, that can be more than the
    /// line is long.
    pub along: i32,
}

/// Its name alone. Letters differ in their width, so how far it is can tell what stands before it.
impl fmt::Debug for CursorPlace {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("CursorPlace { .. }")
    }
}

/// What there is to draw at one place of a line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// One of the font's drawings.
    Drawing(Glyph),
    /// For a hidden character (T3 (d)), or for a letter that is too long or too wide (T9).
    Sign,
    /// For a character that can't be drawn.
    Box,
}

/// Its name alone: which it is can tell which character stands there.
impl fmt::Debug for Shape {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Shape { .. }")
    }
}

/// One piece of a line, in the font's units.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// The byte of the text that its letter starts at. All pieces of a letter have the same one.
    pub letter: usize,
    pub shape: Shape,
    /// How far from the line's start it is drawn.
    pub along: i64,
    /// How far above the line that the letters stand on. Only an accent is ever moved up or down.
    pub up: i32,
    /// How wide it is by itself. A sign and a box have a gap on each side inside this width.
    pub width: u16,
}

/// Its name alone.
impl fmt::Debug for Piece {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Piece { .. }")
    }
}

/// Lays out texts with one font, in memory that the program gave. The program makes it once, and
/// no control ever names a font.
///
/// Between two calls the memory holds the letters that were placed last, and nothing of any text
/// before that.
pub struct Layout<'a>(Setter<'a, Font<'a>>);

/// Its name alone: its memory holds the letters that were placed last.
impl fmt::Debug for Layout<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Layout { .. }")
    }
}

impl<'a> Layout<'a> {
    #[must_use]
    pub fn new<const PLACES: usize>(font: Font<'a>, room: &'a mut Room<PLACES>) -> Self {
        Self(Setter::new(font, &mut room.0))
    }

    /// From one line to the next: what the font asks for, rounded up to a whole unit. It is the
    /// same for every line of one size.
    #[must_use]
    pub fn line_height(&self, size: i32) -> i32 {
        self.0.line_height(size)
    }

    /// Lays out `words` from the byte `from`, where a paragraph starts, to the end, and hands over
    /// each line in order. No line is longer than `length`, except for the spaces at its end.
    ///
    /// Together the lines hold every byte from there on once. There is always one, and a text that
    /// ends with a line feed has an empty one behind it. So `n` bytes give at most `n + 1` lines.
    ///
    /// If there is no room for a paragraph, the lines of those before it have been handed over
    /// already. They count for nothing then.
    pub fn lay_out(
        &mut self,
        words: Words<'_>,
        from: usize,
        size: i32,
        length: i32,
        each: &mut dyn FnMut(Line),
    ) -> Result<(), NotLaidOut> {
        self.0.lay_out(words, from, size, length, each)
    }

    /// Where the position at the byte `at` is. `lines` are all the lines of `words`, laid out with
    /// this size.
    ///
    /// Any number is a place, as for the calls on letters: one past the end is the end, and one
    /// inside a letter is that letter's start. At the start of a line, `side` decides whether it is
    /// there or at the end of the line before. After a line feed it is always there: only a line
    /// that wrapped has two such places.
    pub fn find(
        &mut self,
        words: Words<'_>,
        size: i32,
        lines: &[Line],
        at: usize,
        side: Side,
    ) -> Result<CursorPlace, NotLaidOut> {
        self.0.find(words, size, lines, at, side)
    }

    /// Hands over what there is to draw in `line`, from its start on. `words` is the whole text
    /// that it is a line of. Spaces have no piece, and those at its end aren't even read.
    pub fn pieces(
        &mut self,
        words: Words<'_>,
        line: &Line,
        each: &mut dyn FnMut(Piece),
    ) -> Result<(), NotLaidOut> {
        self.0.pieces(words, line, each)
    }
}

/// [`Layout`], for any [`Face`].
struct Setter<'a, F> {
    face: F,
    room: &'a mut [Placed],
    /// How many places may hold something.
    used: usize,
}

impl<'a, F: Face> Setter<'a, F> {
    const fn new(face: F, room: &'a mut [Placed]) -> Self {
        // Nobody says that the memory is empty.
        let used = room.len();
        Self { face, room, used }
    }

    fn line_height(&self, size: i32) -> i32 {
        let measures = self.face.measures();
        // The reader doesn't check the signs of the three.
        let parts = [measures.above, measures.below, measures.gap].map(|part| part.max(0));
        let tall = parts
            .into_iter()
            .fold(0, |sum: i64, part| sum.saturating_add(i64::from(part)));
        let unit = i64::from(measures.units).saturating_mul(UNIT);
        let tall = tall.saturating_mul(i64::from(size.max(0)));
        let units = tall
            .saturating_add(unit.saturating_sub(1))
            .checked_div(unit)
            .unwrap_or(0);
        i32::try_from(units.saturating_mul(UNIT)).unwrap_or(i32::MAX)
    }

    fn lay_out(
        &mut self,
        words: Words<'_>,
        from: usize,
        size: i32,
        length: i32,
        each: &mut dyn FnMut(Line),
    ) -> Result<(), NotLaidOut> {
        let words = within_limit(words).map_err(|_| NotLaidOut::TooLong)?;
        let whole = self.in_the_fonts_units(length, size);
        let from = from.min(words.len());
        // One pass over the text finds all line feeds. To begin again at each paragraph would look
        // at the rest of the text each time, since a text is checked for good UTF-8 as a whole.
        let mut read = characters(words.part(from..words.len()));
        let mut start = from;
        loop {
            let line_feed = read.find(|read| read.character == '\n');
            let end = line_feed.map_or(words.len(), |line_feed| from.saturating_add(line_feed.end));
            let paragraph = words.part(start..end);
            let (letters, plain) = self.set(paragraph, whole, steps_for(paragraph))?;
            let paragraph = Paragraph {
                words: paragraph,
                start,
                whole,
                plain,
            };
            paragraph.lines(letters, each);
            if line_feed.is_none() {
                return Ok(());
            }
            // Behind the last line feed this is the text's end: one more paragraph, and empty.
            start = end;
        }
    }

    fn find(
        &mut self,
        words: Words<'_>,
        size: i32,
        lines: &[Line],
        at: usize,
        side: Side,
    ) -> Result<CursorPlace, NotLaidOut> {
        let words = within_limit(words).map_err(|_| NotLaidOut::TooLong)?;
        let at = at.min(words.len());
        let mut number = lines
            .partition_point(|line| line.starts_at() <= at)
            .saturating_sub(1);
        let above = number.checked_sub(1);
        if side == Side::Before
            && lines.get(number).is_some_and(|line| line.starts_at() == at)
            && let Some(above) = above
            && let Some(line) = lines.get(above)
        {
            let last = characters(words.part(line.bytes())).last();
            if last.is_some_and(|last| last.character != '\n') {
                number = above;
            }
        }
        let Some(line) = lines.get(number) else {
            return Ok(CursorPlace::default());
        };
        let (letters, _) = self.set_again(words, line, line.bytes())?;
        // Where the letter stands, and the far side of the one before it.
        let (mut along, mut far_side) = (0_i64, 0);
        let mut found = None;
        for letter in letters {
            if at < line.starts_at().saturating_add(letter.end()) {
                found = Some(along);
                break;
            }
            far_side = along.saturating_add(letter.width());
            along = along.saturating_add(letter.advance());
        }
        Ok(CursorPlace {
            line: number,
            along: self.in_parts(found.unwrap_or(far_side), size),
        })
    }

    fn pieces(
        &mut self,
        words: Words<'_>,
        line: &Line,
        each: &mut dyn FnMut(Piece),
    ) -> Result<(), NotLaidOut> {
        let words = within_limit(words).map_err(|_| NotLaidOut::TooLong)?;
        let (letters, _) = self.set_again(words, line, line.shown_bytes())?;
        let mut along = 0_i64;
        for letter in letters {
            for (place, drawn) in letter.places() {
                if drawn {
                    let (shape, x, up) = match Mark::of(place) {
                        None => (Shape::Drawing(place.glyph), place.x, place.y),
                        Some(Mark::Sign) => (Shape::Sign, 0, 0),
                        Some(Mark::Box | Mark::Nothing) => (Shape::Box, 0, 0),
                    };
                    each(Piece {
                        letter: line.starts_at().saturating_add(letter.start()),
                        shape,
                        along: along.saturating_add(i64::from(x)),
                        up,
                        width: place.width,
                    });
                }
                along = along.saturating_add(i64::from(place.advance));
            }
        }
        Ok(())
    }

    /// Places the part of a line at `bytes` again, by itself, as its paragraph was placed.
    ///
    /// It gets steps for the whole text, and not for its own bytes alone. Its paragraph is a part
    /// of that text, so the line has enough wherever the paragraph had. It can have taken more than
    /// its share there, where other letters took less.
    fn set_again<'t>(
        &mut self,
        words: Words<'t>,
        line: &Line,
        bytes: Range<usize>,
    ) -> Result<(SetLetters<'t, '_>, bool), NotLaidOut> {
        let steps = if line.plain { 0 } else { steps_for(words) };
        self.set(words.part(bytes), line.whole, steps)
    }

    /// Fills the memory with `words`, one paragraph or a part of one, and places them. It gives
    /// their letters, and whether they stand side by side by their own widths.
    fn set<'t>(
        &mut self,
        words: Words<'t>,
        whole: i64,
        steps: u32,
    ) -> Result<(SetLetters<'t, '_>, bool), NotLaidOut> {
        let Some(room) = self.room.get_mut(..words.len()) else {
            return Err(NotLaidOut::NoRoom);
        };
        let filled = row::fill(&self.face, words, whole, room);
        // Nothing of a longer text stays behind.
        if let Some(left) = self.room.get_mut(filled..self.used) {
            left.fill(Placed::EMPTY);
        }
        self.used = filled;
        let row = self.room.get_mut(..filled).unwrap_or(&mut []);
        let enough = row::place(&self.face, row, steps);
        Ok((SetLetters::new(words, row), !enough))
    }

    /// How many whole units of the font fit in `length`. A width in the font's units is a whole
    /// number, so it fits just if it isn't more than this. Letters of no size fit any line.
    fn in_the_fonts_units(&self, length: i32, size: i32) -> i64 {
        i64::from(length.max(0))
            .saturating_mul(i64::from(self.face.measures().units))
            .checked_div(i64::from(size.max(0)))
            .unwrap_or(i64::MAX)
    }

    /// A length in the font's units as 64ths of a unit, to the nearest. It is never below 0 here.
    fn in_parts(&self, along: i64, size: i32) -> i32 {
        let units = self.face.measures().units;
        let parts = along
            .saturating_mul(i64::from(size.max(0)))
            .saturating_add(i64::from(units / 2))
            .checked_div(i64::from(units))
            .unwrap_or(0);
        i32::try_from(parts).unwrap_or(i32::MAX)
    }
}

/// The steps for placing that the length of `words` pays for.
fn steps_for(words: Words<'_>) -> u32 {
    u32::try_from(words.len())
        .unwrap_or(u32::MAX)
        .saturating_mul(STEPS_FOR_A_BYTE)
}

#[cfg(test)]
mod tests;
