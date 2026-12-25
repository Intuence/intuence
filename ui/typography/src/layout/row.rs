//! What is shown for each letter of a paragraph or of a line, and how wide it is (ADR-0024 T3 (d),
//! T4 and T9).
//!
//! **One function decides it:** [`fill_letter`]. Laying out, finding the cursor and handing out the
//! pieces all read the row that it leaves, so they can't disagree.
//!
//! A row lies in the memory that the program gave. It has one place for each character, and one
//! more for a letter that begins with an accent: a sign stands before that. Such an accent has two
//! bytes at least, so a row never has more places than its text has bytes.

use intuence_font::{Font, Glyph, Measures, Placed, TooMuchWork};

use crate::chars::{self, characters};
use crate::letters::{Letter, Letters};
use crate::tables::{is_accent, is_space};
use crate::words::Words;

/// How many characters a letter can have and still be shown by them (T9).
const MOST_CHARACTERS: usize = 64;

/// What the layout asks of a font, and nothing else. [`Font`] answers it, and so does the stand-in
/// of the tests, whose widths and distances can be worked out by hand. All lengths are in the
/// font's units.
pub(super) trait Face {
    /// How tall a line is, and how many units make the size of the letters.
    fn measures(&self) -> Measures;

    /// The drawing for a character, or `None` if the font lacks it.
    fn drawing(&self, character: char) -> Option<Glyph>;

    /// How wide a drawing is by itself.
    fn width(&self, drawing: Glyph) -> u16;

    /// Whether it is certain that a drawing shows nothing.
    fn is_empty(&self, drawing: Glyph) -> bool;

    /// Places the drawings of one stretch, from left to right. If the steps run out, they stand
    /// side by side by their own widths, and a counter of 0 asks for just that.
    fn place(&self, stretch: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork>;
}

impl Face for Font<'_> {
    fn measures(&self) -> Measures {
        Font::measures(self)
    }

    fn drawing(&self, character: char) -> Option<Glyph> {
        self.glyph(character)
    }

    fn width(&self, drawing: Glyph) -> u16 {
        // The reader tells a width only as it places, and without steps it places by widths alone.
        let mut alone = [Placed::new(drawing, false)];
        let _ = Font::place(self, &mut alone, &mut 0);
        let [placed] = alone;
        placed.width
    }

    fn is_empty(&self, drawing: Glyph) -> bool {
        self.draws_nothing(drawing)
    }

    fn place(&self, stretch: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork> {
        Font::place(self, stretch, steps)
    }
}

/// What a place shows if it isn't one of the font's drawings. The font never gets such a place.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    /// For a character that can't be drawn. An empty place counts as one too.
    Box,
    /// For a hidden character, or for a whole letter (T9).
    Sign,
    /// For a line feed that ends its line, and for what is left of a letter behind its one sign.
    Nothing,
}

impl Mark {
    /// A place with this mark. It names the one drawing that the font never gives for a character,
    /// and says in `y` which mark it is.
    fn place(self, width: u16) -> Placed {
        let mut place = Placed::EMPTY;
        place.width = width;
        place.advance = i32::from(width);
        place.y = match self {
            Self::Box => 0,
            Self::Sign => 1,
            Self::Nothing => 2,
        };
        place
    }

    /// The mark in `place`, or `None` if a drawing of the font stands there.
    pub(super) fn of(place: &Placed) -> Option<Self> {
        if place.glyph != Placed::EMPTY.glyph {
            return None;
        }
        Some(match place.y {
            1 => Self::Sign,
            2 => Self::Nothing,
            _ => Self::Box,
        })
    }
}

/// How many places `letter` has in its row.
fn places_of(letter: &Letter) -> usize {
    let sign_before = usize::from(is_accent(letter.first.character));
    letter.count.saturating_add(sign_before)
}

/// How wide a sign and a box are: half the size of the letters (A). The gap on each side of what is
/// drawn there lies inside this width.
fn mark_width(face: &impl Face) -> u16 {
    face.measures().units.div_ceil(2)
}

/// Fills the first places of `room` with what is shown for `words`, letter by letter, and says how
/// many. No distance of the font is in them yet. `whole` is the length of a whole line.
pub(super) fn fill(face: &impl Face, words: Words<'_>, whole: i64, room: &mut [Placed]) -> usize {
    let mut filled = 0_usize;
    let mut letters = Letters::new(words);
    while let Some(letter) = letters.next_letter() {
        let end = filled.saturating_add(places_of(&letter));
        // With a place for each byte there is always enough.
        let Some(places) = room.get_mut(filled..end) else {
            break;
        };
        fill_letter(face, words, &letter, whole, places);
        filled = end;
    }
    filled
}

/// What is shown for one letter. The first rule that fits counts:
///
/// 1. A letter of more than 64 characters is one sign, and the font is asked nothing (T9).
/// 2. For a line feed in a field of many lines nothing is shown. It ends its line.
/// 3. Any other letter is shown character by character ([`fill_character`]). If it begins with an
///    accent, a sign stands before that, since there is no letter for the accent to stand on.
/// 4. If all of that together is wider than a whole line, it is one sign after all (T9). In a line
///    that is narrower than the sign, the sign is as narrow as the line.
fn fill_letter(
    face: &impl Face,
    words: Words<'_>,
    letter: &Letter,
    whole: i64,
    places: &mut [Placed],
) {
    let first = letter.first.character;
    if letter.count <= MOST_CHARACTERS {
        if first == '\n' {
            places.fill(Mark::Nothing.place(0));
            return;
        }
        let mut free = places.iter_mut();
        if is_accent(first)
            && let Some(place) = free.next()
        {
            *place = Mark::Sign.place(mark_width(face));
        }
        for (place, character) in free.zip(characters(words.part(letter.start..letter.end))) {
            *place = fill_character(face, character);
        }
        if width_of(places) <= whole {
            return;
        }
    }
    places.fill(Mark::Nothing.place(0));
    if let Some(place) = places.first_mut() {
        let widest = u16::try_from(whole).unwrap_or(u16::MAX);
        *place = Mark::Sign.place(mark_width(face).min(widest));
    }
}

/// What is shown for one character of a letter:
///
/// - a hidden one has a sign. This is asked first, since most of the special spaces are hidden;
/// - one that the font lacks is a box, and so is one whose drawing is empty, unless it is a space;
/// - one to which the font gives no width is a box, a space too, unless it is an accent;
/// - any other has its drawing. For a space, that stands for its width alone.
///
/// Which character is a space and which an accent, Unicode's data say, and never the font.
fn fill_character(face: &impl Face, character: chars::Placed) -> Placed {
    if character.sign {
        return Mark::Sign.place(mark_width(face));
    }
    let character = character.character;
    let accent = is_accent(character);
    let drawing = face.drawing(character);
    let drawing = drawing.filter(|drawing| is_space(character) || !face.is_empty(*drawing));
    if let Some(drawing) = drawing {
        let width = face.width(drawing);
        if width > 0 || accent {
            let mut place = Placed::new(drawing, accent);
            place.width = width;
            return place;
        }
    }
    Mark::Box.place(mark_width(face))
}

/// Gives the drawings of `row` the font's distances, in `steps` steps at most, and says whether that
/// was enough. If it wasn't, **all** of them stand side by side by their own widths, those too that
/// were placed before the steps ran out.
///
/// Signs and boxes never reach the font. What stands between two of them is one stretch, and all
/// stretches share the one counter. An empty one is none.
pub(super) fn place(face: &impl Face, row: &mut [Placed], mut steps: u32) -> bool {
    let enough = stretches(row).all(|stretch| face.place(stretch, &mut steps).is_ok());
    if !enough {
        for stretch in stretches(row) {
            let _ = face.place(stretch, &mut 0);
        }
    }
    enough
}

fn stretches(row: &mut [Placed]) -> impl Iterator<Item = &mut [Placed]> {
    row.split_mut(|place| Mark::of(place).is_some())
        .filter(|stretch| !stretch.is_empty())
}

/// The letters of a text, each with its places in a row that is filled and placed.
pub(super) struct SetLetters<'t, 'r> {
    words: Words<'t>,
    letters: Letters<'t>,
    places: &'r [Placed],
}

impl<'t, 'r> SetLetters<'t, 'r> {
    pub(super) fn new(words: Words<'t>, row: &'r [Placed]) -> Self {
        Self {
            words,
            letters: Letters::new(words),
            places: row,
        }
    }
}

impl<'t, 'r> Iterator for SetLetters<'t, 'r> {
    type Item = SetLetter<'t, 'r>;

    fn next(&mut self) -> Option<SetLetter<'t, 'r>> {
        let letter = self.letters.next_letter()?;
        let (places, rest) = self.places.split_at_checked(places_of(&letter))?;
        self.places = rest;
        Some(SetLetter {
            words: self.words,
            letter,
            places,
        })
    }
}

/// One letter, and what is shown for it.
pub(super) struct SetLetter<'t, 'r> {
    words: Words<'t>,
    letter: Letter,
    places: &'r [Placed],
}

impl<'r> SetLetter<'_, 'r> {
    pub(super) const fn start(&self) -> usize {
        self.letter.start
    }

    pub(super) const fn end(&self) -> usize {
        self.letter.end
    }

    /// How wide it is by itself. As the last letter of a line it takes just that.
    pub(super) fn width(&self) -> i64 {
        width_of(self.places)
    }

    /// How far away the next letter stands.
    pub(super) fn advance(&self) -> i64 {
        sum(self.places.iter().map(|place| i64::from(place.advance)))
    }

    /// Whether it may hang over a line's end: a line feed, and an ordinary space that has the
    /// letter to itself. A sign never does, nor a space that is a box or has an accent on it.
    pub(super) fn hangs(&self) -> bool {
        let [place] = self.places else {
            return false;
        };
        match Mark::of(place) {
            Some(mark) => mark == Mark::Nothing,
            None => is_space(self.letter.first.character),
        }
    }

    /// Its places, each with whether something is to be drawn there. For a space nothing is, even
    /// if the font has a drawing for it.
    pub(super) fn places(&self) -> impl Iterator<Item = (&'r Placed, bool)> {
        let mut characters = characters(self.words.part(self.letter.start..self.letter.end));
        let mut sign_before = is_accent(self.letter.first.character);
        self.places.iter().map(move |place| {
            let space = !core::mem::take(&mut sign_before)
                && characters
                    .next()
                    .is_some_and(|read| is_space(read.character));
            let drawn = match Mark::of(place) {
                Some(mark) => mark != Mark::Nothing,
                None => !space,
            };
            (place, drawn)
        })
    }
}

fn width_of(places: &[Placed]) -> i64 {
    sum(places.iter().map(|place| i64::from(place.width)))
}

/// A sum that stops at the largest number. No text and no font gets there: 65,536 of the longest
/// distances that a font can hold come to less than 2 to the power of 37.
fn sum(lengths: impl Iterator<Item = i64>) -> i64 {
    lengths.fold(0, i64::saturating_add)
}
