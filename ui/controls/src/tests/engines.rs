//! Two false text engines behind the calls of T5 (ADR-0024, test X7). They need neither Unicode's
//! data nor a font, and their widths can be worked out by hand.
//!
//! - **Plain:** from left to right. Each character is a letter, and each is as wide as the next.
//! - **Pretend:** a script that nobody writes, with the traits that English lacks. It runs from
//!   right to left. A consonant and the vowels behind it are one letter. A letter that begins with
//!   s, t or n is joined to the one behind it, in one drawing that is narrower than the two.
//!
//! In both, a loose accent belongs to the letter before it.

use core::ops::Range;

use crate::{Canvas, Caret, Direction, Engine, Length, Place, Position, Side, Text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Script {
    Plain,
    Pretend,
}

impl Script {
    pub(crate) const BOTH: [Self; 2] = [Self::Plain, Self::Pretend];

    pub(crate) fn direction(self) -> Direction {
        match self {
            Self::Plain => Direction::LeftToRight,
            Self::Pretend => Direction::RightToLeft,
        }
    }
}

pub(crate) struct Toy {
    pub(crate) script: Script,
    /// Whether it has the treatment for every word from outside, or for ASCII alone.
    pub(crate) treats_all: bool,
    /// Every line that was drawn: its words, where, and how long it is.
    pub(crate) drawn: Vec<(String, Place, Length)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Line {
    start: usize,
    end: usize,
    /// Without the spaces at its end.
    length: Length,
}

const ACCENT: char = '\u{301}';

fn is_vowel(character: char) -> bool {
    "aeiou".contains(character)
}

/// A letter is as wide as half its size.
fn width(size: Length) -> Length {
    Length::parts(size.in_parts() / 2)
}

impl Toy {
    pub(crate) fn new(script: Script) -> Self {
        Self {
            script,
            treats_all: true,
            drawn: Vec::new(),
        }
    }

    fn letters(&self, words: &str, range: Range<usize>) -> Vec<Range<usize>> {
        let mut letters: Vec<Range<usize>> = Vec::new();
        for (at, character) in words[range.clone()].char_indices() {
            let start = range.start + at;
            let end = start + character.len_utf8();
            let first = letters
                .last()
                .and_then(|last| words[last.clone()].chars().next());
            let joins = first.is_some_and(|first| {
                (character == ACCENT && first != '\n')
                    || (self.script == Script::Pretend
                        && is_vowel(character)
                        && first.is_alphabetic()
                        && !is_vowel(first))
            });
            match letters.last_mut() {
                Some(last) if joins => last.end = end,
                _ => letters.push(start..end),
            }
        }
        letters
    }

    /// The drawings of a piece of text, each with its width.
    fn drawings(
        &self,
        words: &str,
        range: Range<usize>,
        size: Length,
    ) -> Vec<(Range<usize>, Length)> {
        let letters = self.letters(words, range);
        let mut drawings = Vec::new();
        let mut rest = letters.as_slice();
        while let [letter, others @ ..] = rest {
            let piece = &words[letter.clone()];
            let next = others.first().filter(|next| {
                self.script == Script::Pretend
                    && piece.starts_with(['s', 't', 'n'])
                    && !words[(*next).clone()].starts_with([' ', '\n'])
            });
            if let Some(next) = next {
                let joined = Length::parts(width(size).in_parts() * 5 / 4);
                drawings.push((letter.start..next.end, joined));
                rest = &others[1..];
            } else {
                let width = if piece == "\n" {
                    Length::ZERO
                } else {
                    width(size)
                };
                drawings.push((letter.clone(), width));
                rest = others;
            }
        }
        drawings
    }

    fn length_of(&self, words: &str, range: Range<usize>, size: Length) -> Length {
        let drawings = self.drawings(words, range, size);
        drawings
            .iter()
            .fold(Length::ZERO, |sum, (_, width)| sum.plus(*width))
    }

    fn line(&self, words: &str, range: Range<usize>, size: Length) -> Line {
        let seen = words[range.clone()].trim_end_matches([' ', '\n']).len();
        Line {
            start: range.start,
            end: range.end,
            length: self.length_of(words, range.start..range.start + seen, size),
        }
    }
}

impl Engine for Toy {
    type Line = Line;

    const MOST_BYTES: usize = 4_096;

    /// One and a half times the size.
    fn line_height(&self, size: Length) -> Length {
        Length::parts(size.in_parts() * 3 / 2)
    }

    /// A line ends after a space, or inside a word that is longer than the line.
    fn lay_out(
        &mut self,
        text: Text<'_>,
        from: usize,
        size: Length,
        length: Length,
        each: &mut dyn FnMut(Line),
    ) {
        let words = text.words();
        let mut start = from;
        let mut after_a_space = from;
        for letter in self.letters(words, from..words.len()) {
            match &words[letter.clone()] {
                "\n" if text.line_feed_ends_a_line() => {
                    each(self.line(words, start..letter.end, size));
                    start = letter.end;
                    after_a_space = start;
                    continue;
                }
                " " => {
                    after_a_space = letter.end;
                    continue;
                }
                _ => {}
            }
            while self.length_of(words, start..letter.end, size) > length {
                let end = if after_a_space > start {
                    after_a_space
                } else {
                    letter.start
                };
                if end == start {
                    break; // One letter that is longer than the line.
                }
                each(self.line(words, start..end, size));
                start = end;
            }
        }
        each(self.line(words, start..words.len(), size));
    }

    fn starts_at(line: &Line) -> usize {
        line.start
    }

    /// A letter is a pattern of small boxes in the middle half of the line, made from its bytes. So
    /// only the cursor is ever as high as the line. Each accent stands higher than the one before.
    fn draw(
        &mut self,
        text: Text<'_>,
        size: Length,
        line: &Line,
        place: Place,
        colour: u32,
        canvas: &mut Canvas<'_, '_>,
    ) {
        let words = text.words();
        let shown = words[line.start..line.end].to_owned();
        self.drawn.push((shown, place, line.length));
        let quarter = Length::parts(place.height.in_parts() / 4);
        let mut start = place.start;
        for (range, width) in self.drawings(words, line.start..line.end, size) {
            let piece = &words[range];
            let cell = Place {
                start,
                top: place.top.plus(quarter),
                length: Length::parts(width.in_parts() * 3 / 8),
                height: Length::parts(quarter.in_parts() / 2),
            };
            start = start.plus(width);
            if piece.trim().is_empty() {
                continue;
            }
            let bytes = piece.bytes();
            let pattern = bytes.fold(0_u32, |sum, byte| (sum * 31 + u32::from(byte)) % 255) + 1;
            for bit in 0..8 {
                if pattern & (1 << bit) != 0 {
                    let place = Place {
                        start: cell.start.plus(cell.length.times(bit % 2)),
                        top: cell.top.plus(cell.height.times(bit / 2)),
                        ..cell
                    };
                    canvas.fill(place, colour);
                }
            }
            for accent in 1..=piece.matches(ACCENT).count() {
                let place = Place {
                    top: cell.top.minus(cell.height.times(accent)),
                    ..cell
                };
                canvas.fill(place, colour);
            }
        }
    }

    fn find(&mut self, text: Text<'_>, size: Length, lines: &[Line], position: Position) -> Caret {
        let after = lines.partition_point(|line| line.start <= position.at);
        let mut line = after.saturating_sub(1);
        if position.side == Side::Before && line > 0 && lines[line].start == position.at {
            line -= 1;
        }
        let start = lines[line].start;
        Caret {
            line,
            along: self.length_of(text.words(), start..position.at, size),
        }
    }

    fn letter_start(&self, text: Text<'_>, at: usize) -> usize {
        let words = text.words();
        let letters = self.letters(words, 0..words.len());
        let holds_it = letters.iter().find(|letter| letter.contains(&at));
        holds_it.map_or(words.len(), |letter| letter.start)
    }

    fn before(&self, text: Text<'_>, at: usize) -> usize {
        let letters = self.letters(text.words(), 0..text.words().len());
        let before = letters.iter().rfind(|letter| letter.start < at);
        before.map_or(0, |letter| letter.start)
    }

    fn can_treat(&self, words: &str) -> bool {
        self.treats_all
            || words
                .bytes()
                .all(|byte| matches!(byte, b' '..=b'~' | b'\n'))
    }
}
