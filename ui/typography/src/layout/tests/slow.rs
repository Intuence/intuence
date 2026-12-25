//! A second form of the layout, written from the plan's tables and not from the code beside it. It
//! is slow, keeps everything in lists, and asks the stand-in's numbers directly. The letters and
//! the places where a line may end are the engine's own, which have tests of their own.

use super::stand_in::StandIn;
use crate::chars::{Placed, characters};
use crate::words::Words;
use crate::{Side, is_accent, letters, line_places};

/// What stands somewhere: `#` for a sign, `?` for a box, and otherwise the character itself.
pub(super) type Stands = char;
pub(super) const SIGN: Stands = '#';
pub(super) const BOX: Stands = '?';

/// One thing that a letter shows, with its own width. `character` is what the font is asked to
/// place, if it is asked.
#[derive(Clone, Copy)]
struct Part {
    stands: Stands,
    character: Option<char>,
    width: u16,
}

/// A letter of a text, and what it shows. A line feed shows nothing.
#[derive(Clone)]
struct Letter {
    start: usize,
    end: usize,
    parts: Vec<Part>,
    line_feed: bool,
}

impl Letter {
    fn width(&self) -> i64 {
        self.parts.iter().map(|part| i64::from(part.width)).sum()
    }

    fn hangs(&self) -> bool {
        self.line_feed || (self.parts.len() == 1 && self.parts[0].character == Some(' '))
    }
}

/// Where something of a line is drawn: the byte of its letter, what it is, how far along, how far
/// up, and its own width.
pub(super) type Drawn = (usize, Stands, i64, i32, u16);

#[derive(Debug)]
pub(super) struct Line {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) shown_end: usize,
    pub(super) plain: bool,
    pub(super) width: i64,
    pub(super) drawn: Vec<Drawn>,
    /// Where each letter stands, by its first byte and its end.
    pub(super) letters: Vec<(usize, usize, i64)>,
    /// The far side of the last letter, whether it hangs over or not.
    pub(super) far_side: i64,
    pub(super) line_feed: bool,
}

/// What one letter shows. The four rules, in their order.
fn letter(font: &StandIn, read: &[Placed], whole: i64) -> Letter {
    let sign = |width| Part {
        stands: SIGN,
        character: None,
        width,
    };
    let mut letter = Letter {
        start: read[0].start,
        end: read[read.len() - 1].end,
        parts: Vec::new(),
        line_feed: read[0].character == '\n',
    };
    if letter.line_feed {
        return letter;
    }
    if read.len() <= 64 {
        if is_accent(read[0].character) {
            letter.parts.push(sign(500));
        }
        for read in read {
            let character = read.character;
            letter.parts.push(if read.sign {
                sign(500)
            } else if !font.has(character)
                || font.empty.contains(&character)
                || (font.width_of(character) == 0 && !is_accent(character))
            {
                Part {
                    stands: BOX,
                    character: None,
                    width: 500,
                }
            } else {
                Part {
                    stands: character,
                    character: Some(character),
                    width: font.width_of(character),
                }
            });
        }
        if letter.width() <= whole {
            return letter;
        }
    }
    letter.parts = vec![sign(whole.min(500).try_into().unwrap())];
    letter
}

/// Where each part of `letters` stands, from the start of the first: along, up, and how far away
/// the next one is. `steps` counts what the font took.
fn placed(
    font: &StandIn,
    letters: &[Letter],
    plain: bool,
    steps: &mut u32,
) -> Vec<Vec<(i64, i32, i64)>> {
    let parts: Vec<Part> = letters
        .iter()
        .flat_map(|letter| letter.parts.clone())
        .collect();
    let mut distances = Vec::new();
    while distances.len() < parts.len() {
        let rest = &parts[distances.len()..];
        let stretch: Vec<char> = rest.iter().map_while(|part| part.character).collect();
        if stretch.is_empty() {
            distances.push((i32::from(rest[0].width), 0, 0));
        } else {
            *steps += font.steps_of(&stretch);
            distances.extend(font.distances(&stretch, plain));
        }
    }
    let mut along = 0;
    let mut distances = distances.into_iter();
    letters
        .iter()
        .map(|letter| {
            let mine = distances.by_ref().take(letter.parts.len());
            mine.map(|(advance, x, up)| {
                let place = (along + i64::from(x), up, i64::from(advance));
                along += i64::from(advance);
                place
            })
            .collect()
        })
        .collect()
}

/// Where each letter stands, from the start of the first.
fn stands(placed: &[Vec<(i64, i32, i64)>]) -> Vec<i64> {
    let mut along = 0;
    placed
        .iter()
        .map(|parts| {
            let stands = along;
            along += parts.iter().map(|(_, _, advance)| advance).sum::<i64>();
            stands
        })
        .collect()
}

/// The lines of `words`, each placed by itself.
pub(super) fn lines(font: &StandIn, words: Words<'_>, whole: i64) -> Vec<Line> {
    let read: Vec<Placed> = characters(words).collect();
    let mut all: Vec<Letter> = letters(words)
        .expect("a short text")
        .map(|range| {
            let mine: Vec<Placed> = read
                .iter()
                .filter(|read| range.contains(&read.start))
                .copied()
                .collect();
            letter(font, &mine, whole)
        })
        .collect();
    let may_end: Vec<usize> = line_places(words)
        .expect("a short text")
        .map(|(place, _)| place)
        .collect();
    let mut lines = Vec::new();
    loop {
        let feed = all.iter().position(|letter| letter.line_feed);
        let rest = feed.map(|at| all.split_off(at + 1));
        paragraph(font, &all, &may_end, whole, words.len(), &mut lines);
        match rest {
            Some(rest) => all = rest,
            None => return lines,
        }
    }
}

fn paragraph(
    font: &StandIn,
    letters: &[Letter],
    may_end: &[usize],
    whole: i64,
    text_end: usize,
    lines: &mut Vec<Line>,
) {
    let Some(last) = letters.last() else {
        lines.push(line(font, &[], text_end, false));
        return;
    };
    let mut steps = 0;
    let mut along = stands(&placed(font, letters, false, &mut steps));
    let bytes = last.end - letters[0].start;
    let plain = steps as usize > 32 * bytes;
    if plain {
        along = stands(&placed(font, letters, true, &mut steps));
    }
    let mut first = 0;
    while first < letters.len() {
        // The first letter that has no room in this line. The first of all always has.
        let too_far = (first + 1..letters.len()).find(|at| {
            let far_side = along[*at] - along[first] + letters[*at].width();
            !letters[*at].hangs() && far_side > whole
        });
        let next = too_far.map_or(letters.len(), |too_far| {
            let ends = (first + 1..=too_far).rev();
            let mut ends = ends.filter(|end| may_end.contains(&letters[*end].start));
            ends.next().unwrap_or(too_far)
        });
        lines.push(line(
            font,
            &letters[first..next],
            letters[first].start,
            plain,
        ));
        first = next;
    }
}

fn line(font: &StandIn, letters: &[Letter], start: usize, plain: bool) -> Line {
    let placed = placed(font, letters, plain, &mut 0);
    let along = stands(&placed);
    let shown = letters.iter().rposition(|letter| !letter.hangs());
    let drawn = letters.iter().zip(&placed).flat_map(|(letter, places)| {
        let parts = letter.parts.iter().zip(places);
        parts
            .filter(|(part, _)| part.character != Some(' '))
            .map(|(part, (along, up, _))| (letter.start, part.stands, *along, *up, part.width))
    });
    Line {
        start,
        end: letters.last().map_or(start, |letter| letter.end),
        shown_end: shown.map_or(start, |at| letters[at].end),
        plain,
        width: shown.map_or(0, |at| along[at] + letters[at].width()),
        drawn: drawn.collect(),
        letters: letters
            .iter()
            .zip(&along)
            .map(|(letter, along)| (letter.start, letter.end, *along))
            .collect(),
        far_side: letters
            .last()
            .zip(along.last())
            .map_or(0, |(letter, along)| along + letter.width()),
        line_feed: letters.last().is_some_and(|letter| letter.line_feed),
    }
}

/// The number of the line that a position is in, and how far along it is.
pub(super) fn find(lines: &[Line], at: usize, side: Side) -> (usize, i64) {
    let at = at.min(lines[lines.len() - 1].end);
    let in_it = lines.iter().enumerate().filter(|(number, line)| {
        let there = line.letters.iter().any(|(_, end, _)| at < *end) && at >= line.start;
        let behind = at == line.end && !line.line_feed;
        let last = number + 1 == lines.len();
        there || (behind && (side == Side::Before || last))
    });
    let mut in_it = in_it.map(|(number, _)| number);
    // At the start of a line that wrapped, both lines have the place: the one above by its end.
    let number = match side {
        Side::Before => in_it.next(),
        Side::After => in_it.next_back(),
    };
    let number = number.expect("every place is in a line");
    let line = &lines[number];
    let letter = line.letters.iter().find(|(_, end, _)| at < *end);
    (number, letter.map_or(line.far_side, |(_, _, along)| *along))
}
