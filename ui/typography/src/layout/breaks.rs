//! From a paragraph that is placed to its lines (ADR-0024 T4 and T9).

use super::Line;
use super::row::{SetLetter, SetLetters};
use crate::lines::LinePlaces;
use crate::words::Words;

/// An edge between two letters of a paragraph, where a line can begin or end. Bytes and lengths
/// count from the paragraph's start.
#[derive(Clone, Copy, Default)]
struct Edge {
    at: usize,
    /// Where the letter after it stands.
    along: i64,
    /// The end of the last letter before it that doesn't hang over: its byte, and its far side.
    shown_end: usize,
    shown_along: i64,
}

impl Edge {
    /// The edge behind `letter`, which stands at this one.
    fn after(self, letter: &SetLetter<'_, '_>) -> Self {
        let mut next = Self {
            at: letter.end(),
            along: self.along.saturating_add(letter.advance()),
            ..self
        };
        if !letter.hangs() {
            next.shown_end = letter.end();
            next.shown_along = self.far_side(letter);
        }
        next
    }

    fn far_side(self, letter: &SetLetter<'_, '_>) -> i64 {
        self.along.saturating_add(letter.width())
    }
}

/// What all lines of a paragraph have in common.
#[derive(Clone, Copy)]
pub(super) struct Paragraph<'t> {
    pub(super) words: Words<'t>,
    /// The byte of the whole text that it starts at.
    pub(super) start: usize,
    /// The length of a whole line, in the font's units.
    pub(super) whole: i64,
    /// Its letters stand side by side by their own widths (T9).
    pub(super) plain: bool,
}

impl Paragraph<'_> {
    /// Hands over its lines in order: one at least, which is empty if the paragraph is.
    ///
    /// Each takes as many letters as fit, up to the last place where a line may end. Without such a
    /// place it is cut at a letter's edge, and so a word is never cut inside a letter. Spaces at a
    /// line's end hang over: they push nothing down, however many they are. A letter always fits a
    /// line of its own, since one that is wider was made a sign ([`super::row::fill`]).
    pub(super) fn lines(self, letters: SetLetters<'_, '_>, each: &mut dyn FnMut(Line)) {
        let mut places = LinePlaces::new(self.words).map(|(place, _)| place);
        let mut next_place = places.next();
        let mut start = Edge::default();
        let mut here = start;
        // The last edge in this line where it may end.
        let mut may_end = None;
        for letter in letters {
            let far_side = here.far_side(&letter);
            // Twice at most: after a break there may be too little room behind it as well.
            while !letter.hangs()
                && here.at > start.at
                && far_side.saturating_sub(start.along) > self.whole
            {
                let end = may_end.take().unwrap_or(here);
                each(self.line(start, end));
                start = end;
            }
            here = here.after(&letter);
            if next_place == Some(here.at) {
                may_end = Some(here);
                next_place = places.next();
            }
        }
        each(self.line(start, here));
    }

    fn line(self, start: Edge, end: Edge) -> Line {
        // A line that has nothing but what hangs over is as long as an empty one.
        let (shown_end, width) = if end.shown_end > start.at {
            (end.shown_end, end.shown_along.saturating_sub(start.along))
        } else {
            (start.at, 0)
        };
        let byte = |at: usize| u32::try_from(self.start.saturating_add(at)).unwrap_or(u32::MAX);
        Line {
            start: byte(start.at),
            end: byte(end.at),
            shown_end: byte(shown_end),
            plain: self.plain,
            width,
            whole: self.whole,
        }
    }
}
