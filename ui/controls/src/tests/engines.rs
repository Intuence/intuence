//! Three text engines behind the calls of T5 (ADR-0024, test X7). Two of them are false: they need
//! neither Unicode's data nor a font, and their widths can be worked out by hand.
//!
//! - **Plain:** from left to right. Each character is a letter, and each is as wide as the next.
//! - **Pretend:** a script that nobody writes, with the traits that English lacks. It runs from
//!   right to left. A consonant and the vowels behind it are one letter. A letter that begins with
//!   s, t or n is joined to the one behind it, in one drawing that is narrower than the two.
//! - **Font:** the real one, with a small font that is made up here ([`plain_font`]). Its letters
//!   and its lines have the plain engine's sizes, so the same figures hold for both.
//!
//! In all three a loose accent belongs to the letter before it.

use core::cell::Cell;
use core::ops::Range;

use intuence_font::Font;
use intuence_typography as typography;
use made_fonts::{Drawing, Made, contours, segments, square};

use super::kept;
use crate::{Canvas, Caret, Direction, Engine, FontEngine, Length, Place, Position, Side, Text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Script {
    Plain,
    Pretend,
    Font,
}

impl Script {
    pub(crate) const ALL: [Self; 3] = [Self::Plain, Self::Pretend, Self::Font];

    pub(crate) fn direction(self) -> Direction {
        match self {
            Self::Plain | Self::Font => Direction::LeftToRight,
            Self::Pretend => Direction::RightToLeft,
        }
    }

    /// The engines for which the figures of this one hold.
    pub(crate) fn alike(self) -> &'static [Self] {
        match self {
            Self::Plain => &[Self::Plain, Self::Font],
            Self::Pretend => &[Self::Pretend],
            Self::Font => &[Self::Font],
        }
    }
}

type Real = FontEngine<'static, 4_096>;

pub(crate) struct Toy {
    pub(crate) script: Script,
    /// Whether it has the treatment for every word from outside, or for ASCII alone.
    pub(crate) treats_all: bool,
    /// Every line that was drawn: its words, where, and how long it is.
    pub(crate) drawn: Vec<(String, Place, Length)>,
    /// How many bytes of text all its calls together were asked to look at.
    pub(crate) given: Cell<usize>,
    /// The engine with a font, behind [`Script::Font`].
    pub(crate) real: Option<Real>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Line {
    start: usize,
    end: usize,
    /// Without the spaces at its end.
    length: Length,
    kind: Kind,
    /// The same line in the engine with a font.
    real: typography::Line,
}

/// Which words a line was laid out for: whether they are from outside, and whether a line feed ends
/// a line in them. Nobody may draw it or search in it as another kind.
type Kind = (bool, bool);

fn kind_of(text: Text<'_>) -> Kind {
    (text.is_from_outside(), text.line_feed_ends_a_line())
}

pub(crate) const ACCENT: char = '\u{301}';

fn is_vowel(character: char) -> bool {
    "aeiou".contains(character)
}

/// A letter is as wide as half its size.
fn width(size: Length) -> Length {
    Length::parts(size.in_parts() / 2)
}

/// A font in which a letter of 16 units is 8 wide, and its line 24 high, 18 of them above the
/// baseline. `changed` are the drawings and widths that differ from those of [`plain_font`].
pub(crate) fn font_with(changed: &[(char, Vec<u8>, u16)]) -> Made {
    let mut letters = vec![(' ', Vec::new(), 512)];
    // One, two or more of eight boxes, two by four, and never the same ones twice.
    for (pattern, character) in (1_i16..).zip(('!'..='~').chain(['é'])) {
        let boxes = (0_i16..8).filter(|bit| pattern & (1 << *bit) != 0);
        let boxes: Vec<_> = boxes
            .map(|bit| corners([64 + 224 * (bit % 2), 176 * (bit / 2)], [160, 144]))
            .collect();
        let boxes: Vec<&[made_fonts::Dot]> = boxes.iter().map(|one| one.as_slice()).collect();
        letters.push((character, contours(&boxes), 512));
    }
    letters.push((ACCENT, rectangle([-400, 760], [300, 100]), 0));
    for letter in changed {
        let old = letters.iter_mut().find(|old| old.0 == letter.0);
        *old.expect("a letter of the font") = letter.clone();
    }

    let drawing = |bytes: Vec<u8>, width| Drawing {
        // The reader moves a drawing until its left side stands at this edge. A drawing says in its
        // second number where that side is, so here each one stays where its points are.
        edge: bytes
            .get(2..4)
            .map_or(0, |left| i16::from_be_bytes([left[0], left[1]])),
        bytes,
        width,
    };
    let characters: Vec<(char, u16)> = letters.iter().map(|letter| letter.0).zip(1..).collect();
    let missing = drawing(square(50, 0, 400), 512);
    let drawings = letters.into_iter().map(|one| drawing(one.1, one.2));
    let drawings: Vec<Drawing> = [missing].into_iter().chain(drawings).collect();
    Made::new(&drawings, segments(&characters), false)
        .set16(b"head", 18, 1_024)
        .set16(b"hhea", 4, 1_152)
        .set16(b"hhea", 6, (-384_i16).cast_unsigned())
        .set16(b"hhea", 8, 0)
}

/// Every character of visible ASCII, the space, é and a loose accent. Each has a drawing of its
/// own, seven tenths of the letters' size tall at most. It lacks €.
fn plain_font() -> Made {
    font_with(&[])
}

/// A box from its lower left corner. 64 are a pixel, in letters of 16.
pub(crate) fn rectangle(corner: [i16; 2], sides: [i16; 2]) -> Vec<u8> {
    contours(&[&corners(corner, sides)])
}

fn corners([left, low]: [i16; 2], [width, height]: [i16; 2]) -> [made_fonts::Dot; 4] {
    let (right, high) = (left + width, low + height);
    [
        (left, low, true),
        (left, high, true),
        (right, high, true),
        (right, low, true),
    ]
}

/// The real engine, with a font that is made up. Its memory lives until the test's process ends.
pub(crate) fn engine_of<const PLACES: usize>(font: &Made) -> FontEngine<'static, PLACES> {
    let font = Font::open(kept(font.write())).expect("a good font");
    let places = Box::leak(Box::new(typography::Room::EMPTY));
    let drawing = Box::leak(Box::new(typography::DrawingRoom::EMPTY));
    FontEngine::new(font, places, drawing)
}

impl Toy {
    pub(crate) fn new(script: Script) -> Self {
        let real = (script == Script::Font).then(|| engine_of(&plain_font()));
        Self {
            script,
            treats_all: true,
            drawn: Vec::new(),
            given: Cell::new(0),
            real,
        }
    }

    /// The engine with this font.
    pub(crate) fn with_font(font: &Made) -> Self {
        Self {
            real: Some(engine_of(font)),
            ..Self::new(Script::Font)
        }
    }

    fn count(&self, bytes: usize) {
        self.given.set(self.given.get() + bytes);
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

    fn line(&self, text: Text<'_>, range: Range<usize>, size: Length) -> Line {
        let words = text.words();
        Line {
            start: range.start,
            end: range.end,
            length: self.length_of(words, range.start..seen_end(words, range.clone()), size),
            kind: kind_of(text),
            real: typography::Line::default(),
        }
    }
}

/// Where the spaces at a line's end begin, and its line feed.
fn seen_end(words: &str, line: Range<usize>) -> usize {
    let seen = words[line.clone()].trim_end_matches([' ', '\n']);
    line.start + seen.len()
}

/// The lines of the engine with a font. How long each is, the engine itself is asked.
fn real_lines(
    real: &mut Real,
    text: Text<'_>,
    from: usize,
    size: Length,
    length: Length,
) -> Vec<Line> {
    let mut lines = Vec::new();
    real.lay_out(text, from, size, length, &mut |line| lines.push(line));
    let starts = lines.iter().map(|line| line.starts_at());
    let ends = starts.skip(1).chain([text.words().len()]);
    let ranges: Vec<_> = lines.iter().zip(ends).collect();
    let line = |(line, end): (&typography::Line, usize)| {
        let start = line.starts_at();
        let position = Position {
            at: seen_end(text.words(), start..end),
            side: Side::Before,
        };
        let one = core::slice::from_ref(line);
        Line {
            start,
            end,
            length: real.find(text, size, one, position).along,
            kind: kind_of(text),
            real: *line,
        }
    };
    ranges.into_iter().map(line).collect()
}

impl Engine for Toy {
    type Line = Line;

    const MOST_BYTES: usize = Real::MOST_BYTES;

    const MOST_PIXELS: u32 = Real::MOST_PIXELS;

    /// One and a half times the size.
    fn line_height(&self, size: Length) -> Length {
        match &self.real {
            Some(real) => real.line_height(size),
            None => Length::parts(size.in_parts() * 3 / 2),
        }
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
        self.count(words.len() - from);
        if let Some(real) = &mut self.real {
            let lines = real_lines(real, text, from, size, length);
            return lines.into_iter().for_each(each);
        }
        let mut start = from;
        let mut after_a_space = from;
        for letter in self.letters(words, from..words.len()) {
            match &words[letter.clone()] {
                "\n" if text.line_feed_ends_a_line() => {
                    each(self.line(text, start..letter.end, size));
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
                each(self.line(text, start..end, size));
                start = end;
            }
        }
        each(self.line(text, start..words.len(), size));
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
        assert_eq!(line.kind, kind_of(text), "laid out as other words");
        let words = text.words();
        self.count(line.end - line.start);
        let shown = words[line.start..line.end].to_owned();
        self.drawn.push((shown, place, line.length));
        if let Some(real) = &mut self.real {
            return real.draw(text, size, &line.real, place, colour, canvas);
        }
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
        let alike = lines.iter().all(|line| line.kind == kind_of(text));
        assert!(alike, "laid out as other words");
        let after = lines.partition_point(|line| line.start <= position.at);
        let mut line = after.saturating_sub(1);
        if position.side == Side::Before && line > 0 && lines[line].start == position.at {
            line -= 1;
        }
        let start = lines[line].start;
        self.count(position.at - start);
        if let Some(real) = &mut self.real {
            let lines: Vec<_> = lines.iter().map(|line| line.real).collect();
            return real.find(text, size, &lines, position);
        }
        Caret {
            line,
            along: self.length_of(text.words(), start..position.at, size),
        }
    }

    fn letter_start(&self, text: Text<'_>, at: usize) -> usize {
        let words = text.words();
        self.count(words.len());
        if let Some(real) = &self.real {
            return real.letter_start(text, at);
        }
        let letters = self.letters(words, 0..words.len());
        let holds_it = letters.iter().find(|letter| letter.contains(&at));
        holds_it.map_or(words.len(), |letter| letter.start)
    }

    fn before(&self, text: Text<'_>, at: usize) -> usize {
        let words = text.words();
        self.count(words.len());
        if let Some(real) = &self.real {
            return real.before(text, at);
        }
        let letters = self.letters(words, 0..words.len());
        let before = letters.iter().rfind(|letter| letter.start < at);
        before.map_or(0, |letter| letter.start)
    }

    fn can_treat(&self, words: &str) -> bool {
        if let Some(real) = &self.real {
            return real.can_treat(words);
        }
        self.treats_all
            || words
                .bytes()
                .all(|byte| matches!(byte, b' '..=b'~' | b'\n'))
    }
}
