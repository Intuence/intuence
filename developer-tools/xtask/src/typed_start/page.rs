//! The program's four pages that a typed start waits for ([`Moment`]), drawn here as the program draws them (TASKS item
//! 444): by its own rules (`desktop/typing`), Intuence UI's controls and the release's font, into memory. There is no
//! kernel, no screen and no clock around them.
//!
//! The program has the same parts and shows its picture through the lent screen. So a page that is right here and wrong on
//! the screen is a fault of the way there: the loan, the keys, the copy to the screen or the program's own memory.
//!
//! **A page that is wrong in both passes here,** and `package-test` can't see it: a fault in the program's own rules, in the
//! controls or in the font is in both pictures. So each of the four was read as a picture, and a host test holds them by
//! their hashes (`the_four_pages_are_the_pictures_that_were_read`). That test sees such a fault, and not a start.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use intuence_controls::{
    Direction, Event, FieldMemory, FontEngine, Input, MemoryLayer, Refused, Scale, What,
};
use intuence_font::Font;
use intuence_keys::{BACKSPACE, ESCAPE, Key, LEFT_SHIFT, Stroke, Types, US};
use intuence_typing_rules::{LINES, Memory, PAGE_BYTES, Page};
use intuence_typography::{DrawingRoom, Line, Room};

use super::{LINE, Moment, WORD};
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
    let pressed = |(usage, modifiers)| Input::Key {
        time: 0,
        key: Key {
            usage,
            stroke: Stroke::Pressed,
            modifiers,
        },
        keys_lost: false,
    };
    if moment != Moment::Empty {
        for character in LINE.chars().chain(['\n']).chain(WORD.chars()) {
            input.push(pressed(key_that_types(character)?));
        }
    }
    if matches!(moment, Moment::Shorter | Moment::Question) {
        input.push(pressed((BACKSPACE, 0)));
    }
    if moment == Moment::Question {
        input.push(pressed((ESCAPE, 0)));
    }
    Ok(input)
}

/// The key of the layout that types `character`, and the modifiers that are held with it: none if it can be, or else Shift.
fn key_that_types(character: char) -> Result<(u16, u8)> {
    let typed_on = |layer: usize| {
        let types =
            |types: &Types| matches!(types, Types::Words(words) if words.chars().eq([character]));
        US.rows
            .iter()
            .find(|row| row.layers.get(layer).is_some_and(types))
    };
    let plain = typed_on(0).map(|row| (row.usage, 0));
    plain
        .or_else(|| typed_on(1).map(|row| (row.usage, LEFT_SHIFT)))
        .ok_or_else(|| format!("no key types {character:?}, with Shift or without"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The screen of the package's machine, and the smallest that the pages take.
    const SIZE: (u32, u32) = (1_280, 800);

    /// Every moment that the steps wait for.
    const MOMENTS: [Moment; 4] = [
        Moment::Empty,
        Moment::Word,
        Moment::Shorter,
        Moment::Question,
    ];

    /// The four pages are four pictures, each the same every time. What is typed is only in the field, and the question only
    /// in the row under it: what differs between two of them lies in rows of its own. The letter that Backspace takes back
    /// stood in the field's second line, below the whole first one.
    #[test]
    fn the_four_pages_are_four_pictures() {
        let (width, height) = SIZE;
        let page = |moment| drawn(moment, width, height).unwrap();
        let pages = MOMENTS.map(page);
        for page in &pages {
            assert_eq!(page.len(), 1_280 * 800);
        }
        let [empty, word, shorter, question] = &pages;
        let rows = |a: &[u32], b: &[u32]| -> Vec<usize> {
            let differ = a.chunks(1_280).zip(b.chunks(1_280)).enumerate();
            differ
                .filter(|(_, (a, b))| a != b)
                .map(|(row, _)| row)
                .collect()
        };
        let (typed, taken, asked) = (
            rows(empty, word),
            rows(word, shorter),
            rows(shorter, question),
        );
        assert!(!typed.is_empty() && !taken.is_empty() && !asked.is_empty());
        assert!(typed.first() < taken.first(), "{typed:?} {taken:?}");
        assert!(taken.last() <= typed.last(), "{typed:?} {taken:?}");
        assert!(typed.last() < asked.first(), "{typed:?} {asked:?}");
        // Drawn again from nothing, and not taken from those that are kept.
        for (moment, page) in MOMENTS.into_iter().zip(&pages) {
            assert_eq!(&draw(moment, width, height).unwrap(), page, "{moment:?}");
        }
    }

    /// Every page that a start waits for, as it was read on 2027-01-01 and 2027-01-02 by two AI sessions, each alone, and by no
    /// person: every line, letter by letter, with the cursor's place. Each picture is held by the SHA-256 of the binary PPM that
    /// it makes. A page that differs in one point isn't the one that was read: whoever changes the page, its words or the font
    /// has these four read again, and puts the new ones here with the date.
    ///
    /// **Nothing else of this tool stands behind a fault in the program's own library,** since the pages are drawn with it.
    /// Before the picture of the whole line was held here, a library that dropped the third letter would have passed every start.
    #[test]
    fn the_four_pages_are_the_pictures_that_were_read() {
        let read = [
            (
                Moment::Empty,
                "91a3d2e6c305b457c8be28e32a8544639ba1aa9c03309fbc2e7ae8abfc3ec36e",
            ),
            (
                Moment::Word,
                "f4dc5ea66db9af6ebe1f14f34f9b8ec47d5d48fad15e2fe7aa562543db510478",
            ),
            (
                Moment::Shorter,
                "80431f701b6846075a6fe76f707a4df0e256c6f325c19ffc296bd2c62e065390",
            ),
            (
                Moment::Question,
                "c928a00a139cd9c35eb4cdb247f99c70b0a705e189d048201b4b7c16c0361e7e",
            ),
        ];
        assert_eq!(read.map(|(moment, _)| moment), MOMENTS);
        for (moment, read) in read {
            let mut picture = b"P6\n1280 800\n255\n".to_vec();
            for pixel in drawn(moment, SIZE.0, SIZE.1).unwrap() {
                picture.extend_from_slice(&pixel.to_be_bytes()[1..]);
            }
            assert_eq!(
                alpha_package::manifest::sha256(&picture),
                read,
                "{moment:?}"
            );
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

    /// Each letter has the key that USB's tables give it, the line's first one with Shift. Enter stands between the line and
    /// the word, and behind them come Backspace and Esc.
    #[test]
    fn the_keys_are_the_line_s_the_word_s_backspace_and_esc() {
        let keys = |moment| -> Vec<(u16, u8)> {
            let input = input(moment, (1_280, 800)).unwrap();
            let usage = |one: &Input| match one {
                Input::Key { key, .. } => Some((key.usage, key.modifiers)),
                Input::Other(_) => None,
            };
            input.iter().filter_map(usage).collect()
        };
        assert_eq!(keys(Moment::Empty), []);
        // The keyboard page of USB's usage tables: a letter's place in the alphabet, and 4 more; the digits from 0x1E on for
        // 1; and Enter, the space and the comma.
        let usage = |byte: u8| match byte {
            b'a'..=b'z' => u16::from(byte - b'a') + 4,
            b'1'..=b'9' => u16::from(byte - b'1') + 0x1E,
            b'\n' => 0x28,
            b' ' => 0x2C,
            b',' => 0x36,
            _ => panic!("{byte}"),
        };
        let mut typed = vec![(usage(b'h'), LEFT_SHIFT)];
        let rest = format!("{}\n{WORD}", LINE.strip_prefix('H').unwrap());
        typed.extend(rest.bytes().map(|byte| (usage(byte), 0)));
        assert_eq!(typed.len(), LINE.len() + 1 + WORD.len());
        assert_eq!(keys(Moment::Word), typed);
        typed.push((BACKSPACE, 0));
        assert_eq!(keys(Moment::Shorter), typed);
        typed.push((ESCAPE, 0));
        assert_eq!(keys(Moment::Question), typed);
    }

    /// A character that no key of the layout types is refused by its name.
    #[test]
    fn a_character_without_a_key_is_refused() {
        assert_eq!(key_that_types('a'), Ok((0x04, 0)));
        assert_eq!(key_that_types('A'), Ok((0x04, LEFT_SHIFT)));
        let refused = key_that_types('\u{0C05}').unwrap_err();
        assert!(refused.starts_with("no key types "), "{refused}");
    }
}
