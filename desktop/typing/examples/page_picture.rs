//! Draws the program's page into a picture file, so that somebody can look at it before anything
//! runs in an emulator. **It is for a development computer:** no gate, no build and no job of the
//! CI runs it, though they compile it. Nothing of it is in the program.
//!
//! ```text
//! cargo run --package intuence-typing-rules --example page_picture -- FONT PICTURE.bmp
//! ```
//!
//! Both paths have to be given. It never writes over a file that is there.

use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::Write;

use intuence_controls::{
    Direction, Event, FieldMemory, FontEngine, Input, MemoryLayer, Refused, Scale, What,
};
use intuence_font::Font;
use intuence_keys::{Key, LEFT_SHIFT, Stroke, Types, US};
use intuence_typing_rules::{LINES, Memory, PAGE_BYTES, Page};
use intuence_typography::{DrawingRoom, Line, Room};

const WIDTH: i32 = 1_280;
const HEIGHT: i32 = 800;

/// What is typed: every character of the US layout, and pairs that a font brings together.
const WORDS: &str = "The quick brown fox jumps over the lazy dog.\n\
    AVA To Type, WAVE: fj ff fi (jj) [ff] {pq}\n\
    ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz\n\
    0123456789 !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~\n";

fn main() -> Result<(), Box<dyn Error>> {
    let mut paths = std::env::args_os().skip(1);
    let (Some(font), Some(picture), None) = (paths.next(), paths.next(), paths.next()) else {
        return Err("two paths are needed: the font's, and the one for the picture".into());
    };
    let file = fs::read(font)?;
    let font = Font::open(&file).map_err(|refusal| format!("no good font: {refusal:?}"))?;
    let pixels = draw(font).map_err(|refused| format!("the page is refused: {refused:?}"))?;

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(picture)?;
    file.write_all(&bitmap(&pixels))?;
    Ok(())
}

/// The page after somebody typed [`WORDS`].
fn draw(font: Font<'_>) -> Result<Vec<u32>, Refused> {
    let mut places = Box::new(Room::<PAGE_BYTES>::EMPTY);
    let mut drawing = Box::new(DrawingRoom::EMPTY);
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
    let mut page = Page::new(Direction::LeftToRight, memory)?;

    let size = What::Size {
        width: WIDTH,
        height: HEIGHT,
        scale: Scale::PLAIN,
    };
    let other = |what| Input::Other(Event { time: 0, what });
    let mut input = vec![other(size), other(What::KeyboardGained)];
    input.extend(WORDS.chars().filter_map(key_for));

    let pixels = WIDTH.unsigned_abs() as usize * HEIGHT.unsigned_abs() as usize;
    let (mut drawn, mut shown) = (vec![0; pixels], vec![0; pixels]);
    let layer = MemoryLayer::new(&mut drawn, &mut shown, (WIDTH, HEIGHT), &US);
    let mut layer = layer.ok_or(Refused::NoRoom)?;
    layer.give(&input);
    page.turn(&mut engine, &mut layer)?;
    Ok(layer.shown().to_vec())
}

/// The key that types `character`, with Shift if it needs that.
fn key_for(character: char) -> Option<Input> {
    let types =
        |types: Types| matches!(types, Types::Words(words) if words.chars().eq([character]));
    US.rows.iter().find_map(|row| {
        let [plain, with_shift, ..] = row.layers;
        let modifiers = match (types(plain), types(with_shift)) {
            (true, _) => 0,
            (false, true) => LEFT_SHIFT,
            (false, false) => return None,
        };
        let key = Key {
            usage: row.usage,
            stroke: Stroke::Pressed,
            modifiers,
        };
        Some(Input::Key {
            time: 0,
            key,
            keys_lost: false,
        })
    })
}

/// A bitmap file: two headers, and then the pixels from the top row down.
fn bitmap(pixels: &[u32]) -> Vec<u8> {
    const HEADERS: u32 = 14 + 40;
    let bytes = 4 * WIDTH.unsigned_abs() * HEIGHT.unsigned_abs();
    let mut file = b"BM".to_vec();
    for number in [HEADERS + bytes, 0, HEADERS, 40] {
        file.extend(number.to_le_bytes());
    }
    // A height below 0 says that the first row is the top one.
    file.extend(WIDTH.to_le_bytes());
    file.extend((-HEIGHT).to_le_bytes());
    // One plane, and 32 bits for each pixel.
    file.extend([1, 0, 32, 0]);
    // Not packed, and how many bytes the pixels take. The rest may be 0.
    for number in [0, bytes, 0, 0, 0, 0] {
        file.extend(number.to_le_bytes());
    }
    file.extend(pixels.iter().flat_map(|pixel| pixel.to_le_bytes()));
    file
}
