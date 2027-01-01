//! The program's three pages that a typed start waits for ([`Moment`]), drawn here as the program draws them (TASKS item
//! 444): by its own rules (`desktop/typing`), Intuence UI's controls and the release's font, into memory. There is no
//! kernel, no screen and no clock around them.
//!
//! The program has the same parts and shows its picture through the lent screen. So a page that is right here and wrong on
//! the screen is a fault of the way there: the loan, the keys, the copy to the screen or the program's own memory.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use intuence_controls::{
    Direction, Event, FieldMemory, FontEngine, Input, MemoryLayer, Refused, Scale, What,
};
use intuence_font::Font;
use intuence_keys::{ESCAPE, Key, Stroke, Types, US};
use intuence_typing_rules::{LINES, Memory, PAGE_BYTES, Page};
use intuence_typography::{DrawingRoom, Line, Room};

use super::{Moment, WORD};
use crate::{Result, read_file, repo_root};

/// The release's font, from the repository's root. The program carries these bytes, and nothing changes them (owner item
/// 630).
const FONT: &str = "assets/fonts/noto-sans/NotoSans-Regular.ttf";

/// Pages by their moment and size.
type Pages = BTreeMap<(&'static str, u32, u32), Vec<u32>>;

/// The pages that were drawn already: a start looks at the screen many times a second.
static DRAWN: Mutex<Pages> = Mutex::new(Pages::new());

/// The program's page at `moment`, on a screen of `width` by `height`: a [`super::Draws`].
pub(crate) fn drawn(moment: Moment, width: u32, height: u32) -> Result<Vec<u32>> {
    // A page is put there whole or not at all, so a test that panicked meanwhile left nothing half made.
    let mut pages = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (moment.name(), width, height);
    if let Some(page) = pages.get(&key) {
        return Ok(page.clone());
    }
    let page = draw(moment, width, height)?;
    pages.insert(key, page.clone());
    Ok(page)
}

/// Draws it.
fn draw(moment: Moment, width: u32, height: u32) -> Result<Vec<u32>> {
    let name = moment.name();
    let failed = |why: &str| format!("{name} can't be drawn at {width} by {height}: {why}");
    let refused = |refused: Refused| failed(&format!("the controls refuse it: {refused:?}"));
    let size = |side: u32| i32::try_from(side).map_err(|_| failed("no screen is so large"));
    let (columns, rows) = (size(width)?, size(height)?);
    let pixels = usize::try_from(u64::from(width) * u64::from(height))
        .map_err(|_| failed("no screen is so large"))?;

    let file = read_file(&repo_root().join(FONT))?;
    let font = Font::open(&file).map_err(|why| failed(&format!("{FONT}: {why:?}")))?;
    let (mut places, mut drawing) = (
        Box::new(Room::<PAGE_BYTES>::EMPTY),
        Box::new(DrawingRoom::EMPTY),
    );
    let mut engine = FontEngine::new(font, &mut places, &mut drawing);
    let (mut words, mut lines) = (vec![0; PAGE_BYTES], vec![Line::default(); PAGE_BYTES + 1]);
    let mut label_lines = vec![Line::default(); LINES];
    let memory = Memory {
        field: FieldMemory {
            words: &mut words,
            lines: &mut lines,
        },
        lines: &mut label_lines,
    };
    let mut page = Page::new(Direction::LeftToRight, memory).map_err(refused)?;

    let input = input(moment, (columns, rows)).map_err(|why| failed(&why))?;
    let (mut picture, mut shown) = (vec![0; pixels], vec![0; pixels]);
    let layer = MemoryLayer::new(&mut picture, &mut shown, (columns, rows), &US);
    let mut layer = layer.ok_or_else(|| failed("there is no such screen"))?;
    layer.give(&input);
    page.turn(&mut engine, &mut layer).map_err(refused)?;
    Ok(layer.shown().to_vec())
}

/// What the program gets until `moment`: the screen, the keyboard, and the keys.
fn input(moment: Moment, (width, height): (i32, i32)) -> Result<Vec<Input>> {
    let other = |what| Input::Other(Event { time: 0, what });
    let mut input = vec![
        other(What::Size {
            width,
            height,
            scale: Scale::PLAIN,
        }),
        other(What::KeyboardGained),
    ];
    let pressed = |usage| Input::Key {
        time: 0,
        key: Key {
            usage,
            stroke: Stroke::Pressed,
            modifiers: 0,
        },
        keys_lost: false,
    };
    if moment != Moment::Empty {
        for letter in WORD.chars() {
            let types =
                |types: &Types| matches!(types, Types::Words(words) if words.chars().eq([letter]));
            let row = US
                .rows
                .iter()
                .find(|row| row.layers.first().is_some_and(types));
            let row = row.ok_or_else(|| format!("no key types {letter:?} without Shift"))?;
            input.push(pressed(row.usage));
        }
    }
    if moment == Moment::Question {
        input.push(pressed(ESCAPE));
    }
    Ok(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screen of the package's machine, and the smallest that the pages take.
    const SIZE: (u32, u32) = (1_280, 800);

    /// The three pages are three pictures, each the same every time. The word is only in the field, and the question only
    /// in the row under it: what differs between two of them lies in rows of its own.
    #[test]
    fn the_three_pages_are_three_pictures() {
        let (width, height) = SIZE;
        let page = |moment| drawn(moment, width, height).unwrap();
        let pages = [Moment::Empty, Moment::Word, Moment::Question].map(page);
        for page in &pages {
            assert_eq!(page.len(), 1_280 * 800);
        }
        let [empty, word, question] = &pages;
        let rows = |a: &[u32], b: &[u32]| -> Vec<usize> {
            let differ = a.chunks(1_280).zip(b.chunks(1_280)).enumerate();
            differ
                .filter(|(_, (a, b))| a != b)
                .map(|(row, _)| row)
                .collect()
        };
        let (typed, asked) = (rows(empty, word), rows(word, question));
        assert!(!typed.is_empty() && !asked.is_empty());
        assert!(typed.last() < asked.first(), "{typed:?} {asked:?}");
        // Drawn again from nothing, and not taken from those that are kept.
        for (moment, page) in [Moment::Empty, Moment::Word, Moment::Question]
            .into_iter()
            .zip(&pages)
        {
            assert_eq!(&draw(moment, width, height).unwrap(), page, "{moment:?}");
        }
    }

    /// A screen on which the page has no room, and one that is none at all, is told by its size.
    #[test]
    fn a_screen_without_room_is_told_by_its_size() {
        for (width, height) in [(64, 48), (0, 800), (u32::MAX, 1)] {
            let refused = drawn(Moment::Word, width, height).unwrap_err();
            let size = format!("can't be drawn at {width} by {height}: ");
            assert!(refused.contains(&size), "{refused}");
        }
    }

    /// Each letter of the word has a key of its own, and the last key of the question is Esc.
    #[test]
    fn the_keys_are_the_words_and_esc() {
        let keys = |moment| -> Vec<u16> {
            let input = input(moment, (1_280, 800)).unwrap();
            let usage = |one: &Input| match one {
                Input::Key { key, .. } => Some(key.usage),
                Input::Other(_) => None,
            };
            input.iter().filter_map(usage).collect()
        };
        assert_eq!(keys(Moment::Empty), []);
        // The keyboard page of USB's usage tables: a letter's place in the alphabet, and 4 more.
        let word: Vec<u16> = WORD
            .bytes()
            .map(|byte| u16::from(byte - b'a') + 4)
            .collect();
        assert_eq!(keys(Moment::Word), word);
        assert_eq!(keys(Moment::Question), [word, vec![ESCAPE]].concat());
    }
}
