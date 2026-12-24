//! A stand-in for a font. Its widths and distances can be worked out by hand, a test can change
//! them, and it keeps a record of what it was asked.
//!
//! It has the characters and the numbers of `made_fonts::Made::good`, and more characters beside
//! them. The size of its letters is 1,000 of its units, so a sign and a box are 500 wide.
//!
//! | Characters | Width |
//! |---|---|
//! | A, V | 600 |
//! | e, o, é | 440 |
//! | the space | 250 |
//! | the grave and the acute accent | 0 |
//! | the diaeresis, an accent for which it never has a place | 100 |
//! | i | 200 |
//! | W | 900 |
//! | U+FFFD | 700 |
//! | any other that it has | 400 |
//!
//! A and V stand 80 closer together than their widths, V and A 70, and V and o 40, also with accents
//! between them. An e takes the grave and the acute, and each of these takes another.

use std::cell::{Cell, RefCell};

use intuence_font::{Font, Glyph, Measures, Placed, TooMuchWork};
use made_fonts::{Drawing, Made, segments, square};

use crate::layout::row::Face;

/// In order, and each once.
const CHARACTERS: &str = " -012AVWabcdefilmnosx\u{E9}\u{300}\u{301}\u{308}\u{FFFD}";

/// What the stand-in makes of a drawing in a stretch: how far away the next one stands, and how far
/// this one is moved to the right and up.
type Distance = (i32, i32, i32);

pub(super) struct StandIn {
    drawings: Vec<(char, Glyph)>,
    pub(super) measures: Measures,
    /// Widths that a test has changed.
    pub(super) widths: Vec<(char, u16)>,
    pub(super) lacks: Vec<char>,
    pub(super) empty: Vec<char>,
    /// Two characters that follow each other, and by how much that changes the first one's distance.
    pub(super) pairs: Vec<(char, char, i32)>,
    /// If it isn't 0: a pair changes the distance of its second drawing by this as well, and the
    /// next pair begins behind that one. OpenType allows it.
    pub(super) second: i32,
    /// How many steps a character takes, if it isn't one.
    pub(super) steps: Vec<(char, u32)>,
    /// Every character that it was asked a drawing for.
    pub(super) asked: RefCell<String>,
    /// Every stretch that it placed, and whether by plain widths.
    pub(super) placed: RefCell<Vec<(String, bool)>>,
    /// All the steps that it took.
    pub(super) taken: Cell<u32>,
}

impl StandIn {
    pub(super) fn new() -> Self {
        // Only a font makes a `Glyph`. So one is made up, and nothing else is ever asked of it.
        let list: Vec<(char, u16)> = CHARACTERS.chars().zip(1..).collect();
        let drawing = Drawing {
            bytes: square(0, 0, 400),
            width: 400,
            edge: 0,
        };
        let file = Made::new(&vec![drawing; list.len() + 1], segments(&list), false).write();
        let font = Font::open(&file).expect("a made-up font");
        let drawing = |character| font.glyph(character).expect("one of its characters");
        Self {
            drawings: CHARACTERS
                .chars()
                .map(|character| (character, drawing(character)))
                .collect(),
            measures: Measures {
                units: 1_000,
                above: 900,
                below: 250,
                gap: 40,
            },
            widths: Vec::new(),
            lacks: Vec::new(),
            empty: Vec::new(),
            pairs: vec![('A', 'V', -80), ('V', 'A', -70), ('V', 'o', -40)],
            second: 0,
            steps: Vec::new(),
            asked: RefCell::default(),
            placed: RefCell::default(),
            taken: Cell::new(0),
        }
    }

    /// The character of one of its drawings. No other drawing ever reaches it.
    pub(super) fn character(&self, drawing: Glyph) -> char {
        let found = self.drawings.iter().find(|(_, one)| *one == drawing);
        found.expect("a place that nobody filled").0
    }

    pub(super) fn has(&self, character: char) -> bool {
        CHARACTERS.contains(character) && !self.lacks.contains(&character)
    }

    pub(super) fn width_of(&self, character: char) -> u16 {
        let changed = self.widths.iter().find(|(one, _)| *one == character);
        changed.map_or_else(
            || match character {
                'A' | 'V' => 600,
                'e' | 'o' | '\u{E9}' => 440,
                ' ' => 250,
                '\u{300}' | '\u{301}' => 0,
                '\u{308}' => 100,
                'i' => 200,
                'W' => 900,
                '\u{FFFD}' => 700,
                _ => 400,
            },
            |(_, width)| *width,
        )
    }

    /// The steps for placing this stretch.
    pub(super) fn steps_of(&self, stretch: &[char]) -> u32 {
        let steps = |character: &char| {
            let changed = self.steps.iter().find(|(one, _)| one == character);
            changed.map_or(1, |(_, steps)| *steps)
        };
        stretch.iter().map(steps).sum::<u32>().max(1)
    }

    /// Where the drawings of a stretch stand.
    pub(super) fn distances(&self, stretch: &[char], plain: bool) -> Vec<Distance> {
        let is_accent = |character: char| ('\u{300}'..='\u{308}').contains(&character);
        let width = |at: usize| i32::from(self.width_of(stretch[at]));
        let mut found: Vec<Distance> = (0..stretch.len()).map(|at| (width(at), 0, 0)).collect();
        if plain {
            return found;
        }
        let letters: Vec<usize> = (0..stretch.len())
            .filter(|at| !is_accent(stretch[*at]))
            .collect();
        let mut change = |at: usize, by: i32| {
            let least = (width(at) + 1) / 2;
            found[at].0 = (found[at].0 + by).max(least);
        };
        let mut next = 0;
        while let Some([first, second]) = letters.get(next..next + 2) {
            next += 1;
            let pair = self
                .pairs
                .iter()
                .find(|(one, two, _)| (*one, *two) == (stretch[*first], stretch[*second]));
            if let Some((_, _, by)) = pair {
                change(*first, *by);
                if self.second != 0 {
                    change(*second, self.second);
                    next += 1;
                }
            }
        }
        // Where the next accent would go, from the start of the stretch.
        let mut free: Option<(i32, i32)> = None;
        let mut along = 0;
        for (character, distance) in stretch.iter().zip(&mut found) {
            free = match (*character, free) {
                ('\u{300}' | '\u{301}', Some((x, y))) => {
                    distance.1 = x - along;
                    distance.2 = y;
                    Some((x, y + 150))
                }
                ('e', _) => Some((along + 150, -50)),
                _ => None,
            };
            along = along.saturating_add(distance.0);
        }
        found
    }
}

impl Face for &StandIn {
    fn measures(&self) -> Measures {
        self.measures
    }

    fn drawing(&self, character: char) -> Option<Glyph> {
        self.asked.borrow_mut().push(character);
        let found = self.drawings.iter().find(|(one, _)| *one == character);
        found
            .filter(|_| self.has(character))
            .map(|(_, drawing)| *drawing)
    }

    fn width(&self, drawing: Glyph) -> u16 {
        self.width_of(self.character(drawing))
    }

    fn is_empty(&self, drawing: Glyph) -> bool {
        let character = self.character(drawing);
        character == ' ' || self.empty.contains(&character)
    }

    fn place(&self, stretch: &mut [Placed], steps: &mut u32) -> Result<(), TooMuchWork> {
        assert!(!stretch.is_empty(), "an empty stretch");
        let characters: Vec<char> = stretch
            .iter()
            .map(|place| self.character(place.glyph))
            .collect();
        for (place, character) in stretch.iter().zip(&characters) {
            assert_eq!(place.accent, crate::is_accent(*character), "{character:?}");
        }
        let left = steps.checked_sub(self.steps_of(&characters));
        let plain = left.is_none();
        self.taken
            .set(self.taken.get() + *steps - left.unwrap_or(0));
        *steps = left.unwrap_or(0);
        let found = self.distances(&characters, plain);
        for ((place, character), (advance, x, y)) in stretch.iter_mut().zip(&characters).zip(found)
        {
            place.width = self.width_of(*character);
            (place.advance, place.x, place.y) = (advance, x, y);
        }
        let stretch = characters.into_iter().collect();
        self.placed.borrow_mut().push((stretch, plain));
        if plain { Err(TooMuchWork) } else { Ok(()) }
    }
}
