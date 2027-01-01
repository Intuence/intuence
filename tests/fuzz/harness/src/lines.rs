//! A text laid out in lines and drawn, in the release's font (`intuence-typography` and
//! `intuence-controls`; ADR-0024 X4 and T9; TASKS item 482).
//!
//! An input is a few choices (6 bytes) and the text: every byte after them, UTF-8 or not. If the
//! input asks for it, the text comes again and again until it is long enough. So a short input
//! fills a page, and goes past it. One choice takes a made-up font, with letters that cost so much
//! that T9's limits are reached: no letter of the release's font comes near them. Another takes
//! sizes, lengths and places that no release has, from 28 bytes more.
//!
//! First the text goes through the engine's own calls:
//!
//! - **L1:** nothing panics. A text is refused if one of its paragraphs has more bytes than the
//!   memory has places, and only then.
//! - **L2:** the lines begin at 0 and go up, each at the edge of a letter, and one behind each line
//!   feed that ends a line. So every byte is in one line.
//! - **L3:** no line is longer than it may be, but for the spaces at its end. The judge works out by
//!   itself how long that is, and measures each letter with all its pieces, from where the first
//!   one stands. No letter is wider than its line, with all that there is to draw of it (T9). How
//!   wide each piece is the judge takes from the engine, so a wrong width in all places isn't seen
//!   here: the font's own tests hold the widths.
//! - **L4:** what there is to draw in a line belongs to its own letters, and comes in their order.
//!   No letter has more of it than characters, and a sign in front of an accent that stands alone.
//! - **L5:** a place is found in the line that holds it, and no further back than one before it.
//! - **L6:** what is drawn of a line lies in its rows. A letter's picture is full, and no larger
//!   than 192 by 128 pixels. Each letter that isn't a space hands something over: at most one
//!   picture, and each of its signs and boxes. And T9's limits turn no letter of the US layout into
//!   a box: in the release's font and its sizes, a line of nothing else hands over pictures alone.
//! - **L7:** a line takes no more steps than T9 gives it, and the letters behind them are boxes.
//!   Neither laying a text out nor drawing a line reads a character more often than the engine says
//!   of itself.
//! - **L8:** memory that has held another text gives what new memory gives, and there the lines are
//!   drawn from the last to the first. So no line depends on what was drawn before it.
//! - **L12:** a letter shows a sign if it holds a hidden character, and if it is an accent with no
//!   letter to stand on (T3 (d)), past the line's steps too. A letter of more than 64 characters is
//!   one sign and nothing else (T9).
//!
//! Then it goes into the field of a window, and the window is drawn into a picture that is as wide
//! as a screen of the release:
//!
//! - **L9:** the field takes the text if it has the room. If not, nothing changes.
//! - **L10:** no pixel changes but in the field's whole rows, between the inner edges of its box.
//!   All that changes is shown, and the picture is the same one if the window is drawn anew.
//! - **L11:** the last line is in view, and no row is empty while lines are out of view. Of each
//!   line in view that holds a visible ASCII sign or a hidden character, something is drawn in its
//!   own row, and in a row without letters nothing is.
//!
//! **What isn't judged here,** since tests of the engine and of the controls hold it:
//!
//! - Whether the drawing memory is empty after a line: `the_drawing_memory_is_empty_after_each_line`.
//!   Nobody outside the engine can look into it.
//! - What the memory for laying out still holds: `nothing_of_a_longer_text_stays_behind`.
//! - Whether a line is as full as it can be: `every_text_is_laid_out_as_a_second_form_does`. An
//!   engine that ends a line after each letter would break no promise of this file.
//! - The 32 steps of placing for each byte: `past_its_steps_a_paragraph_stands_side_by_side`. No
//!   call tells them.
//! - Where the cursor stands: `the_cursor_stands_at_the_end_of_the_words`.
//!
//! And nobody asks yet for the rows of a line whose place is any three numbers.
//!
//! **What an input can cost has a limit,** by counts and never by a clock: the text's length, eight
//! lines to draw, and [`WORK`] steps for drawing them.
//!
//! The judge's messages hold the promise's name, numbers of lines and counts of bytes, and nothing
//! of the text or of a picture. So no type here that holds any of it can be printed.
//!
//! Written from ADR-0024 and the documentation of the two crates.

use crate::devices::Cursor;
use crate::text::{Kind, alone, character_ends, nobody_sees};
use intuence_controls::{
    Action, Direction, Engine as _, Event, FieldKind, FieldMemory, FontEngine, Handle, LabelKind,
    Length, MemoryLayer, Node, Position, Refused, Role, Scale, What, Window, look, own,
};
use intuence_font::Font;
use intuence_keys::{Layout as Keys, US};
use intuence_typography::{
    self as typography, DrawingRoom, Drawn, Layout, Line, LinePlace, NotLaidOut, Pen, Piece,
    PixelBox, PixelSize, Room, Shape, Words, characters_read, is_accent, letters,
};
use made_fonts::{Dot, Drawing, Made, contours, pairs_by_list, rule, rules, segments, square};
use std::ops::{Range, RangeInclusive};
use std::sync::LazyLock;

/// How many bytes a page of the typing program takes (ADR-0024 T12), and so how many places its
/// memory for laying out has. The program's own number is `PAGE_BYTES` in `desktop/typing`.
pub(crate) const PLACES: usize = 4_096;
/// The longest text, a little more than a page.
const LONGEST: usize = 4_200;
/// The longest line, in units: a little more than the widest screen.
const LONGEST_LINE: u16 = 1_300;
/// How wide the release's screens can be, in pixels.
const WIDTHS: [i32; 4] = [640, 800, 1_024, 1_280];
/// How high each picture is here. A lower one was tried, and brought too few more inputs.
const HEIGHT: i32 = 400;
/// How many lengths make a unit (T8 (e)).
const UNIT: i32 = 64;

/// The steps for all letters of one line (T9).
const LINE_STEPS: u64 = 2_000_000;
/// No more lines of an input are drawn once they took this many steps together.
const WORK: u64 = 4_000_000;
/// The largest picture of one letter, in pixels (T9).
const LARGEST: (i32, i32) = (192, 128);
/// A letter of more characters than this is one sign (T9).
const MOST_CHARACTERS: usize = 64;
/// No line has the steps for so many `X` of the made-up font. Each takes more than 20,000.
const MANY_COSTLY: usize = 100;
/// How often laying a text out, and drawing a line, may read a character of it.
const READS_TO_LAY_OUT: usize = 6;
const READS_TO_DRAW: usize = 12;

/// What the memory holds before the text comes: letters, an accent, a bad byte and a hidden sign.
const OTHER: &[u8] = b"Another text, e\xCC\x81 and \xFF and \xE2\x80\x8B.";

/// The font of the release, as the typing program has it.
static RELEASE: LazyLock<Font<'static>> = LazyLock::new(|| {
    let file: &'static [u8] =
        include_bytes!("../../../../assets/fonts/noto-sans/NotoSans-Regular.ttf");
    Font::open(file).expect("the release's font")
});
static MADE_UP: LazyLock<Vec<u8>> = LazyLock::new(|| made_up().write());

pub(crate) fn release() -> Font<'static> {
    *RELEASE
}

/// The font for T9's limits, with letters of 1,000 units. The steps are the R&D Lead session's own
/// count, for letters of 64 pixels.
///
/// | Character | What it is |
/// |---|---|
/// | `a` | A square, which costs next to nothing |
/// | `X` | Four bars: about 26,800 steps, so 200 cost more than a line may |
/// | `Y` | Twelve bars: more than the 50,000 steps that a letter may cost |
/// | `m` | 192 pixels wide at the start of a line, which is the most, and 193 behind another |
/// | `W` | It reaches far out of its place on all sides |
/// | `w` | Wider than most lines, where it is a sign |
/// | `-` | A flat drawing, which leaves no shade |
/// | `/` | A drawing whose points end too early |
/// | `i` | A letter without a width, which the engine shows as a box |
///
/// **Its one rule moves two `a` apart by 40, by way of 40 tables.** A letter that is in none of them
/// costs about 44 steps to place, and a text pays 32 for each byte. So in a paragraph with few `a`
/// the letters stand side by side by their own widths, and a line that forgot this would come out
/// longer.
fn made_up() -> Made {
    let bars = |count: i16| {
        let bars: Vec<[Dot; 4]> = (0..count)
            .map(|bar| corners([20 * bar, 0], [20 * bar + 10, 700]))
            .collect();
        let bars: Vec<&[Dot]> = bars.iter().map(<[Dot; 4]>::as_slice).collect();
        contours(&bars)
    };
    let mut broken = square(0, 500, 100);
    broken.truncate(broken.len() - 3);
    let far = contours(&[&corners([-600, -700], [1_500, 1_500])]);
    let flat = contours(&[&corners([0, 300], [400, 300])]);
    let wide = contours(&[&corners([0, 0], [3_000, 100])]);
    let of_characters = [
        (' ', Vec::new(), 250),
        ('-', flat, 450),
        ('/', broken, 400),
        ('W', far, 512),
        ('X', bars(4), 300),
        ('Y', bars(12), 300),
        ('a', square(0, 0, 400), 430),
        ('i', square(0, 0, 100), 0),
        ('m', wide, 3_050),
        ('w', square(0, 0, 400), 60_000),
        ('\u{301}', square(-300, 500, 100), 0),
    ];
    let characters: Vec<(char, u16)> = of_characters.iter().map(|one| one.0).zip(1..).collect();
    // The first drawing is for what the font lacks.
    let mut drawings = vec![drawing(square(50, 0, 400), 500)];
    drawings.extend(
        of_characters
            .into_iter()
            .map(|(_, bytes, width)| drawing(bytes, width)),
    );
    let mut made = Made::new(&drawings, segments(&characters), false);
    let of_a = characters.iter().find(|one| one.0 == 'a');
    let (_, a) = *of_a.expect("it has an a");
    let tables = vec![pairs_by_list(&[(a, &[(a, 40)])]); 40];
    *made.table(b"GPOS") = rules(*b"latn", &[(*b"kern", &[0])], &[rule(2, 0, &tables)]);
    made
}

/// A drawing whose left edge is where its points are: it says so in its second number.
fn drawing(bytes: Vec<u8>, width: u16) -> Drawing {
    let edge = bytes
        .get(2..4)
        .map_or(0, |left| i16::from_be_bytes([left[0], left[1]]));
    Drawing { bytes, width, edge }
}

fn corners([left, low]: [i16; 2], [right, high]: [i16; 2]) -> [Dot; 4] {
    [
        (left, low, true),
        (left, high, true),
        (right, high, true),
        (right, low, true),
    ]
}

/// The `text_lines` target.
pub fn raw(data: &[u8]) {
    let _ = exercise(data);
}

/// The control of `text_lines`: the same target with a planted failure behind the layout, two ends
/// of lines, and all three things that a line can hand over. No seed reaches it.
pub fn raw_planted(data: &[u8]) {
    assert!(
        !exercise(data).all_three_late,
        "planted (text_lines_finds): a sign, a frame and a letter in one line after the second"
    );
}

/// What an input brought up, for the control and for the test that the seeds reach it all.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    refused: bool,
    wrapped: bool,
    letters: bool,
    signs: bool,
    frames: bool,
    out_of_steps: bool,
    /// Of the made-up font: a letter without a shade, one as wide as a picture can be, and a
    /// paragraph past its steps of placing.
    no_shade: bool,
    widest: bool,
    side_by_side: bool,
    /// Lines that L6, L7 and L12 ask more of: one of the US layout's letters alone, one of costly
    /// letters alone, and one with a hidden character, an accent that stands alone, or a letter of
    /// too many characters.
    typed: bool,
    costly: bool,
    hidden: bool,
    loose: bool,
    too_long: bool,
    field_is_full: bool,
    drawn_in_the_field: bool,
    lines_are_above: bool,
    all_three_late: bool,
}

/// Runs one input and judges it.
fn exercise(data: &[u8]) -> Seen {
    let _alone = alone();
    let mut input = Cursor::new(data);
    let asked = Asked::read(&mut input);
    let text = again(input.rest(), asked.bytes);
    let mut seen = Seen::default();
    by_the_engine(&asked, &text, &mut seen);
    in_a_picture(&asked, &String::from_utf8_lossy(&text), &mut seen);
    seen
}

/// `bytes` again and again until there are `asked`, or once if there are as many already.
fn again(bytes: &[u8], asked: usize) -> Vec<u8> {
    let length = asked.max(bytes.len()).min(LONGEST);
    bytes.iter().copied().cycle().take(length).collect()
}

/// What an input asks for, beside its text.
struct Asked {
    made_up: bool,
    kind: Kind,
    /// How high the letters are for the layout, and how long a line may be: in 64ths of a unit.
    size: i32,
    length: i32,
    /// How high they are drawn. `None` for a number of pixels that the engine refuses.
    pixels: Option<PixelSize>,
    /// How many of the layout's lengths the rows of a line count from. `None` if the place of the
    /// lines is any three numbers.
    rows_for: Option<i32>,
    place: LinePlace,
    /// Which lines are drawn.
    picks: u8,
    /// How long the text is at least.
    bytes: usize,
    /// How wide the window's picture is.
    width: i32,
}

impl Asked {
    fn read(input: &mut Cursor<'_>) -> Self {
        let choices = input.u8();
        let has = |bit: u8| choices & (1 << bit) != 0;
        let (length, picks, bytes) = (input.u16(), input.u8(), input.u16());
        // The sizes of words and of a heading.
        let units: u8 = if has(2) { 28 } else { 16 };
        let made_up = has(0);
        let pixels = if made_up {
            PixelSize::MOST
        } else {
            units.into()
        };
        let mut asked = Self {
            made_up,
            kind: if has(1) {
                Kind::OneLine
            } else {
                Kind::ManyLines
            },
            size: i32::from(units) * UNIT,
            length: i32::from(length % (LONGEST_LINE + 1)) * UNIT,
            pixels: PixelSize::new(pixels, 1),
            rows_for: Some(pixels.cast_signed() * UNIT),
            place: LinePlace {
                left: 32,
                top: 40,
                rows: 0,
            },
            picks,
            bytes: if has(6) {
                usize::from(bytes) % (LONGEST + 1)
            } else {
                0
            },
            width: WIDTHS[usize::from(choices >> 4) % WIDTHS.len()],
        };
        if has(3) {
            let mut any = || input.u32().cast_signed();
            (asked.size, asked.length) = (any(), any());
            asked.rows_for = None;
            asked.place = LinePlace {
                left: any(),
                top: any(),
                rows: any(),
            };
            asked.pixels = PixelSize::new(input.u32(), input.u32());
        }
        asked
    }

    fn font(&self) -> Font<'static> {
        if self.made_up {
            Font::open(MADE_UP.as_slice()).expect("the made-up font")
        } else {
            release()
        }
    }
}

/// What a line hands over, one after the other.
#[derive(PartialEq)]
enum Got {
    Letter(PixelBox, Vec<u8>),
    Sign(PixelBox),
    Frame(PixelBox),
}

impl From<Drawn<'_>> for Got {
    fn from(drawn: Drawn<'_>) -> Self {
        match drawn {
            Drawn::Shades(at, shades) => Self::Letter(at, shades.to_vec()),
            Drawn::Sign(at) => Self::Sign(at),
            Drawn::Frame(at) => Self::Frame(at),
        }
    }
}

/// All that the engine says of a text.
#[derive(PartialEq)]
struct Told {
    lines: Vec<Line>,
    /// Some of the lines by their numbers, with what each hands over and what it took.
    drawn: Vec<(usize, Vec<Got>, u64)>,
}

/// A text and what the judge knows of it.
struct Judged<'t> {
    kind: Kind,
    text: &'t [u8],
    /// Where each character ends.
    characters: Vec<usize>,
    letters: Vec<Range<usize>>,
}

impl<'t> Judged<'t> {
    fn new(kind: Kind, text: &'t [u8]) -> Self {
        let letters = letters(kind.words(text)).expect("a short text").collect();
        Self {
            kind,
            text,
            characters: character_ends(text),
            letters,
        }
    }

    fn words(&self) -> Words<'t> {
        self.kind.words(self.text)
    }

    /// Whether the byte before `end` is a line feed that ends a line.
    fn line_ends(&self, end: usize) -> bool {
        let before = end.checked_sub(1).and_then(|at| self.text.get(at));
        self.kind == Kind::ManyLines && before == Some(&b'\n')
    }

    /// How many bytes its longest paragraph has.
    fn longest_paragraph(&self) -> usize {
        match self.kind {
            Kind::OneLine => self.text.len(),
            Kind::ManyLines => {
                let paragraphs = self.text.split_inclusive(|byte| *byte == b'\n');
                paragraphs.map(<[u8]>::len).max().unwrap_or(0)
            }
        }
    }

    /// The letters that begin in `bytes`.
    fn letters_in(&self, bytes: &Range<usize>) -> &[Range<usize>] {
        let all = &self.letters;
        let from = all.partition_point(|letter| letter.start < bytes.start);
        let to = all.partition_point(|letter| letter.start < bytes.end);
        &all[from..to.max(from)]
    }

    /// Whether there is nothing to draw for `letter`: a space by itself, or the end of a line.
    fn is_blank(&self, letter: &Range<usize>) -> bool {
        let bytes = &self.text[letter.clone()];
        bytes == b" " || (self.kind == Kind::ManyLines && bytes == b"\n")
    }

    fn characters_in(&self, bytes: &Range<usize>) -> usize {
        let before = |place: usize| self.characters.partition_point(|end| *end <= place);
        before(bytes.end) - before(bytes.start)
    }

    fn is_too_long(&self, letter: &Range<usize>) -> bool {
        self.characters_in(letter) > MOST_CHARACTERS
    }

    fn is_hidden(&self, letter: &Range<usize>) -> bool {
        holds_hidden(self.kind, &self.text[letter.clone()])
    }

    /// Whether it is an accent that has no letter to stand on.
    fn is_loose(&self, letter: &Range<usize>) -> bool {
        let text = String::from_utf8_lossy(&self.text[letter.clone()]);
        text.chars().next().is_some_and(is_accent)
    }

    /// Whether `letter` is sure to show a sign: for a character that nobody sees, in front of an
    /// accent that stands alone (T3 (d)), or for all of a letter that is too long (T9).
    fn has_a_sign(&self, letter: &Range<usize>) -> bool {
        self.is_hidden(letter) || self.is_loose(letter) || self.is_too_long(letter)
    }
}

/// Whether `bytes` have a character that gets a sign because nobody sees it (T3 (d)). A line feed
/// that ends a line is none of them, and neither is a byte that isn't UTF-8.
fn holds_hidden(kind: Kind, bytes: &[u8]) -> bool {
    let ends_a_line = |character: char| kind == Kind::ManyLines && character == '\n';
    let text = String::from_utf8_lossy(bytes);
    text.chars()
        .any(|character| nobody_sees(character) && !ends_a_line(character))
}

fn by_the_engine(asked: &Asked, text: &[u8], seen: &mut Seen) {
    let judged = Judged::new(asked.kind, text);
    let mut places = Box::new(Room::<PLACES>::EMPTY);
    let mut drawing = Box::new(DrawingRoom::EMPTY);
    let mut layout = Layout::new(asked.font(), &mut *places);
    let mut pen = Pen::new(&mut drawing);
    hold_another_text(&mut layout, &mut pen);

    let told = told_of(&mut layout, &mut pen, asked, &judged, None);
    let fits = judged.longest_paragraph() <= PLACES;
    let told = match told {
        Ok(told) => told,
        Err(why) => {
            assert!(!fits, "L1: a text is refused that fits");
            assert!(why == NotLaidOut::NoRoom, "L1: refused for another reason");
            seen.refused = true;
            return;
        }
    };
    assert!(fits, "L1: a text is laid out that doesn't fit");

    let starts: Vec<usize> = told.lines.iter().map(Line::starts_at).collect();
    judge_starts(&judged, &starts);
    let whole = whole_line(asked, layout_units(asked));
    let mut things = Vec::new();
    for (number, line) in told.lines.iter().enumerate() {
        let mut pieces = Vec::new();
        let given = layout.pieces(judged.words(), line, &mut |piece| pieces.push(piece));
        assert!(given.is_ok(), "L1: the pieces of line {number} are refused");
        let bytes = bytes_of(&starts, number, text);
        things.push(judge_pieces(&judged, number, &bytes, &pieces, whole));
        let by_their_widths = |two: &[Piece]| {
            let are_a = text[two[0].letter..].starts_with(b"aa");
            let next = two[0].along + i64::from(two[0].width);
            are_a && two[1].letter == two[0].letter + 1 && two[1].along == next
        };
        seen.side_by_side |= asked.made_up && pieces.windows(2).any(by_their_widths);
    }
    judge_places(&judged, &starts, &mut |at| {
        let side = typography::Side::After;
        let found = layout.find(judged.words(), asked.size, &told.lines, at, side);
        let found = found.expect("L1: a place is refused");
        (found.line, found.along)
    });
    let place = asked.rows_for.map(|_| place_of(asked, &layout));
    for (number, got, steps) in &told.drawn {
        let bytes = bytes_of(&starts, *number, text);
        judge_drawn(*number, got, &things[*number], place, *steps);
        judge_letters(asked, &judged, *number, &bytes, got, seen);
        note(seen, *number, got, *steps);
        let is_frame = |one: &Got| matches!(one, Got::Frame(_));
        let is_flat = text[bytes].starts_with(b"-") && got.first().is_some_and(is_frame);
        seen.no_shade |= asked.made_up && is_flat;
    }
    let is_space = |at: usize| matches!(text[at - 1], b' ' | b'\n');
    seen.wrapped = starts.iter().skip(1).any(|start| !is_space(*start));

    let mut places = Box::new(Room::<PLACES>::EMPTY);
    let mut drawing = Box::new(DrawingRoom::EMPTY);
    let mut layout = Layout::new(asked.font(), &mut *places);
    let mut pen = Pen::new(&mut drawing);
    let backwards: Vec<usize> = told.drawn.iter().rev().map(|one| one.0).collect();
    let new = told_of(&mut layout, &mut pen, asked, &judged, Some(&backwards));
    let same = new.is_ok_and(|mut new| {
        new.drawn.reverse();
        new == told
    });
    assert!(
        same,
        "L8: new memory, or another order, gives something else"
    );
}

/// Lays another text out and draws it, so that the memory isn't empty.
fn hold_another_text(layout: &mut Layout<'_>, pen: &mut Pen<'_>) {
    let words = Words::new(OTHER);
    let mut only = Line::default();
    let laid_out = layout.lay_out(words, 0, 16 * UNIT, i32::MAX, &mut |line| only = line);
    laid_out.expect("a short text");
    let size = PixelSize::new(16, 1).expect("a small size");
    let place = LinePlace {
        left: 0,
        top: 0,
        rows: 22,
    };
    let drawn = pen.draw(layout, words, &only, size, place, &mut |_| ());
    drawn.expect("a short text");
    let _ = pen.steps_since();
}

/// Lays the text out and draws some of its lines: those that `numbers` says, in that order, or else
/// those that the input picks, until they took [`WORK`] steps.
fn told_of(
    layout: &mut Layout<'_>,
    pen: &mut Pen<'_>,
    asked: &Asked,
    judged: &Judged<'_>,
    numbers: Option<&[usize]>,
) -> Result<Told, NotLaidOut> {
    let words = judged.words();
    let before = characters_read();
    let mut lines = Vec::new();
    let mut each = |line| lines.push(line);
    layout.lay_out(words, 0, asked.size, asked.length, &mut each)?;
    let characters = judged.characters.len();
    judge_reads("laying out", before, READS_TO_LAY_OUT, characters);

    let place = place_of(asked, layout);
    let starts: Vec<usize> = lines.iter().map(Line::starts_at).collect();
    let (mut drawn, mut work) = (Vec::new(), 0);
    if let Some(size) = asked.pixels {
        let picked = picked(lines.len(), asked.picks);
        for number in numbers.unwrap_or(&picked).iter().copied() {
            if numbers.is_none() && work > WORK {
                break;
            }
            // Fewer lines than before are another answer, which L8 names.
            let Some(line) = lines.get(number) else {
                break;
            };
            let before = characters_read();
            let mut got = Vec::new();
            let mut each = |one: Drawn<'_>| got.push(Got::from(one));
            pen.draw(layout, words, line, size, place, &mut each)?;
            let bytes = bytes_of(&starts, number, judged.text);
            let characters = judged.characters_in(&bytes);
            judge_reads("drawing a line", before, READS_TO_DRAW, characters);
            let steps = pen.steps_since();
            work += steps;
            drawn.push((number, got, steps));
        }
    }
    Ok(Told { lines, drawn })
}

/// The first line, the last, and six between them that `picks` moves along.
fn picked(count: usize, picks: u8) -> Vec<usize> {
    let mut numbers: Vec<usize> = (0..6)
        .map(|part| (part * count / 6 + usize::from(picks)) % count)
        .collect();
    numbers.extend([0, count - 1]);
    numbers.sort_unstable();
    numbers.dedup();
    numbers
}

/// The bytes of the line `number`.
fn bytes_of(starts: &[usize], number: usize, text: &[u8]) -> Range<usize> {
    let end = starts.get(number + 1).copied().unwrap_or(text.len());
    starts[number]..end
}

/// Where the lines are drawn: a line has as many rows as it is high, unless the input says it.
fn place_of(asked: &Asked, layout: &Layout<'_>) -> LinePlace {
    let rows = asked
        .rows_for
        .map_or(asked.place.rows, |size| layout.line_height(size) / UNIT);
    LinePlace {
        rows,
        ..asked.place
    }
}

fn layout_units(asked: &Asked) -> i64 {
    asked.font().measures().units.into()
}

/// How long a line may be, in the font's units, of which `units` are as high as the letters.
/// Letters of no size fit any line.
fn whole_line(asked: &Asked, units: i64) -> i64 {
    if asked.size <= 0 {
        return i64::MAX;
    }
    i64::from(asked.length.max(0)) * units / i64::from(asked.size)
}

/// L7, for a call that began when the engine had counted to `before`.
fn judge_reads(what: &str, before: usize, most: usize, characters: usize) {
    let read = characters_read().wrapping_sub(before);
    assert!(
        read <= most * characters,
        "L7: {what} reads {read} for {characters} characters"
    );
}

/// L2.
fn judge_starts(judged: &Judged<'_>, starts: &[usize]) {
    let end = judged.text.len();
    assert!(starts.first() == Some(&0), "L2: no line begins at 0");
    assert!(
        starts.is_sorted_by(|one, next| one < next),
        "L2: a line doesn't begin behind the one before it"
    );
    let is_edge = |at: usize| {
        let letters = &judged.letters;
        at == end || letters.binary_search_by_key(&at, |one| one.start).is_ok()
    };
    for start in starts {
        assert!(is_edge(*start), "L2: {start} is inside a letter");
    }
    for at in (1..=end).filter(|at| judged.line_ends(*at)) {
        assert!(
            starts.binary_search(&at).is_ok(),
            "L2: no line begins behind the line feed before {at}"
        );
    }
    let last_is_empty = starts.last() == Some(&end);
    assert!(
        !last_is_empty || end == 0 || judged.line_ends(end),
        "L2: an empty line stands behind the text"
    );
}

/// L3, L4 and L12, for the line `number`, which has these `bytes` and may be `whole` units long. It
/// says how many things the line can hand over (L6). All that the font draws of a letter comes as
/// one picture, and each sign and each box by itself. If a letter can't be drawn whole, one thing
/// stands for all of it.
fn judge_pieces(
    judged: &Judged<'_>,
    number: usize,
    bytes: &Range<usize>,
    pieces: &[Piece],
    whole: i64,
) -> RangeInclusive<usize> {
    let letters = judged.letters_in(bytes);
    let mut before = 0;
    for piece in pieces {
        let its_own = letters.binary_search_by_key(&piece.letter, |one| one.start);
        assert!(its_own.is_ok(), "L4: line {number} has a piece of another");
        assert!(piece.letter >= before, "L4: line {number} goes back");
        before = piece.letter;
    }
    let mut rest = pieces;
    let (mut least, mut most) = (0, 0);
    for letter in letters {
        let of_it = rest.partition_point(|piece| piece.letter <= letter.start);
        let (its_own, later) = rest.split_at(of_it);
        rest = later;
        let widths = its_own.iter().map(|one| i64::from(one.width));
        let wide = widths.sum::<i64>();
        assert!(wide <= whole, "L3: a letter is wider than line {number}");
        // Where a letter ends is where its first piece stands and the widths of all, since the font
        // moves nothing but accents. A space has no piece, so a letter on one can't be measured so.
        if judged.text[letter.start] != b' '
            && let Some(first) = its_own.first()
        {
            let end = first.along + wide;
            assert!(end <= whole, "L3: line {number} is too long");
        }

        let count = |is: fn(&Shape) -> bool| its_own.iter().filter(|one| is(&one.shape)).count();
        let signs = count(|shape| matches!(shape, Shape::Sign));
        let drawings = count(|shape| matches!(shape, Shape::Drawing(_)));
        if judged.is_too_long(letter) {
            let one_sign = signs == 1 && its_own.len() == 1;
            assert!(one_sign, "L12: a long letter of line {number} isn't a sign");
        }
        if judged.is_hidden(letter) {
            assert!(signs > 0, "L12: a character of line {number} is hidden");
        }
        let loose = judged.is_loose(letter);
        assert!(!loose || signs > 0, "L12: an accent alone in line {number}");
        let shown = judged.characters_in(letter) + usize::from(loose);
        let few = its_own.len() <= shown;
        assert!(few, "L4: a letter of line {number} has too many pieces");

        // In a line that is shorter than a space, that is a sign as well (T9).
        least += usize::from(!judged.is_blank(letter) || !its_own.is_empty());
        most += its_own.len() - drawings + drawings.min(1);
    }
    least..=most
}

/// L5, at sixteen letters. `find` gives the line of a place, and how far it is from its start.
fn judge_places(
    judged: &Judged<'_>,
    starts: &[usize],
    find: &mut dyn FnMut(usize) -> (usize, i32),
) {
    let letters = &judged.letters;
    let mut before = (0, 0);
    for part in 0..16 {
        let Some(letter) = letters.get(part * letters.len() / 16) else {
            return;
        };
        let at = letter.start;
        let (line, along) = find(at);
        let holds = starts.partition_point(|start| *start <= at) - 1;
        assert!(line == holds, "L5: {at} isn't in line {line}");
        let back = along < 0 || (line == before.0 && along < before.1);
        assert!(!back, "L5: {at} stands before an earlier place of its line");
        before = (line, along);
    }
}

/// L12 for the line `number`, which has these `bytes` and has handed `got` over, and what L6 and L7
/// ask of a line whose letters are all of one kind.
fn judge_letters(
    asked: &Asked,
    judged: &Judged<'_>,
    number: usize,
    bytes: &Range<usize>,
    got: &[Got],
    seen: &mut Seen,
) {
    let all = judged.letters_in(bytes).iter();
    let letters: Vec<_> = all.filter(|one| !judged.is_blank(one)).collect();
    let count = |is: &dyn Fn(&Range<usize>) -> bool| letters.iter().filter(|one| is(one)).count();
    judge_signs(number, got, count(&|one| judged.has_a_sign(one)));
    seen.hidden |= count(&|one| judged.is_hidden(one)) > 0;
    seen.loose |= count(&|one| judged.is_loose(one)) > 0;
    seen.too_long |= count(&|one| judged.is_too_long(one)) > 0;

    // A line with sizes from the ends of the numbers can cost anything.
    if asked.rows_for.is_none() || letters.is_empty() {
        return;
    }
    let all_are = |is: &dyn Fn(&[u8]) -> bool| count(&|one| !is(&judged.text[one.clone()])) == 0;
    if asked.made_up && all_are(&|letter| letter == b"X") {
        judge_costly(number, got);
        seen.costly = true;
    }
    // In a shorter line a wide letter can be a sign. And a line with other letters can have many
    // accents, and so run out of steps.
    let units = layout_units(asked);
    let has_room = whole_line(asked, units) >= 2 * units;
    if !asked.made_up && has_room && all_are(&|letter| matches!(letter, [b'!'..=b'~'])) {
        judge_typed(number, got);
        seen.typed = true;
    }
}

/// L12: at least as many signs as the line has letters that are sure to show one.
fn judge_signs(number: usize, got: &[Got], least: usize) {
    let signs = got.iter().filter(|one| matches!(one, Got::Sign(_)));
    let enough = signs.count() >= least;
    assert!(enough, "L12: line {number} hands too few signs over");
}

/// L7, for a line of nothing but `X` of the made-up font, which all cost the same.
fn judge_costly(number: usize, got: &[Got]) {
    let mut all = got.iter();
    let is_picture = |one: &&Got| matches!(one, Got::Letter(..));
    let pictures = all.by_ref().take_while(is_picture).count();
    let more = all.filter(is_picture).count();
    assert!(
        pictures <= MANY_COSTLY && more == 0,
        "L7: costly letters are drawn in line {number} past its steps"
    );
}

/// L6, for a line of the release's font with nothing but letters of the US layout and spaces.
fn judge_typed(number: usize, got: &[Got]) {
    let all = got.iter().all(|one| matches!(one, Got::Letter(..)));
    assert!(all, "L6: line {number} has a box for a US letter");
}

/// L6 and L7, for the line `number`. `things` is how many it can hand over, by [`judge_pieces`].
/// `place` is where the line was drawn, if that is a place in a picture.
fn judge_drawn(
    number: usize,
    got: &[Got],
    things: &RangeInclusive<usize>,
    place: Option<LinePlace>,
    steps: u64,
) {
    assert!(steps <= LINE_STEPS, "L7: line {number} takes {steps} steps");
    let count = got.len();
    assert!(
        things.contains(&count),
        "L6: line {number} hands {count} things over, and not {things:?}"
    );
    for one in got {
        let at = match one {
            Got::Letter(at, shades) => {
                let sides = (at.width, at.height);
                let fits = (1..=LARGEST.0).contains(&sides.0) && (1..=LARGEST.1).contains(&sides.1);
                assert!(fits, "L6: line {number} has a picture that is too large");
                let pixels = usize::try_from(sides.0 * sides.1);
                assert!(
                    pixels == Ok(shades.len()),
                    "L6: line {number} has a picture with too many shades or too few"
                );
                let empty = shades.iter().all(|shade| *shade == 0);
                assert!(!empty, "L6: line {number} has an empty picture");
                at
            }
            Got::Sign(at) | Got::Frame(at) => {
                assert!(
                    at.width > 0 && at.height >= 0,
                    "L6: line {number} has a sign or a frame without a side"
                );
                at
            }
        };
        if let Some(place) = place {
            let inside = at.top >= place.top && at.top + at.height <= place.top + place.rows;
            assert!(inside, "L6: line {number} leaves its rows");
        }
    }
}

fn note(seen: &mut Seen, number: usize, got: &[Got], steps: u64) {
    let any = |is: fn(&Got) -> bool| got.iter().any(is);
    let letters = any(|one| matches!(one, Got::Letter(..)));
    let signs = any(|one| matches!(one, Got::Sign(_)));
    let frames = any(|one| matches!(one, Got::Frame(_)));
    seen.letters |= letters;
    seen.signs |= signs;
    seen.frames |= frames;
    seen.out_of_steps |= steps == LINE_STEPS;
    seen.widest |= any(|one| matches!(one, Got::Letter(at, _) if at.width == LARGEST.0));
    seen.all_three_late |= number >= 2 && signs && frames && letters;
}

/// L9 to L11.
fn in_a_picture(asked: &Asked, words: &str, seen: &mut Seen) {
    let mut memory = Memory::new(PLACES, (asked.width, HEIGHT));
    let mut page = Page::open(&mut memory, asked.font(), &US);
    let before = page.picture().to_vec();
    let taken = page.replace(0, 0, words);
    page.show();
    if words.len() > PLACES {
        assert!(
            taken == Err(Refused::Full),
            "L9: the field takes more than it has room for"
        );
        let same = page.words().is_empty() && page.picture() == before;
        assert!(same, "L9: a text is refused, and something changed");
        seen.field_is_full = true;
        return;
    }
    assert!(taken.is_ok(), "L9: the field refuses a text that fits");
    assert!(page.words() == words, "L9: the field holds another text");
    let columns = usize::try_from(asked.width).expect("a width above 0");
    judge_picture(&before, page.picture(), columns, page.place_for_letters());
    let view = page.in_view(&before);
    let changed = page.picture().to_vec();
    page.draw_anew();
    let same = page.picture() == changed;
    assert!(same, "L10: drawn anew it is another picture");
    let starts = starts_of(&memory.lines);
    seen.drawn_in_the_field = judge_rows("L11", words, &starts, &view);
    seen.lines_are_above = view.above > 0;
}

/// Where the lines of a field begin, by its records. Those behind its last line are all zeros.
pub(crate) fn starts_of(lines: &[Line]) -> Vec<usize> {
    let later = lines.iter().skip(1).map(Line::starts_at);
    let later = later.take_while(|start| *start > 0);
    std::iter::once(0).chain(later).collect()
}

/// What a picture shows in the rows of a field.
pub(crate) struct InView {
    /// How many of the field's lines are out of view above them.
    above: usize,
    /// For each row whether something is drawn there.
    drawn: Vec<bool>,
}

/// L11, for a field with these `words`, whose lines begin at `starts`. It has another name in the
/// other target, `promise`. Gives whether a row had to hold something.
pub(crate) fn judge_rows(promise: &str, words: &str, starts: &[usize], view: &InView) -> bool {
    let text = words.as_bytes();
    let mut asked = false;
    for (row, drawn) in view.drawn.iter().enumerate() {
        let number = view.above + row;
        let bytes = if number < starts.len() {
            bytes_of(starts, number, text)
        } else {
            0..0
        };
        let line = &text[bytes];
        if line.iter().any(u8::is_ascii_graphic) || holds_hidden(Kind::ManyLines, line) {
            asked = true;
            assert!(*drawn, "{promise}: nothing is drawn of line {number}");
        } else if line.iter().all(|byte| matches!(byte, b' ' | b'\n')) {
            let empty = !*drawn;
            assert!(empty, "{promise}: line {number} has no letter and is drawn");
        }
    }
    // The cursor is in the last line, so the field shows just the lines that fill it (T7).
    let end = view.above + view.drawn.len();
    let last_is_in_view = end >= starts.len();
    assert!(last_is_in_view, "{promise}: the last line is out of view");
    let none_is_wasted = view.above == 0 || end == starts.len();
    assert!(none_is_wasted, "{promise}: a row is empty below the lines");
    asked
}

/// L10's first part, for a picture of `width` columns. The place that may change comes last: its
/// left and its right edge, and its upper and its lower one, in pixels.
fn judge_picture(
    before: &[u32],
    after: &[u32],
    width: usize,
    [left, right, top, bottom]: [usize; 4],
) {
    let rows = before.chunks(width).zip(after.chunks(width));
    for (row, (before, after)) in rows.enumerate() {
        let same = if (top..bottom).contains(&row) {
            before[..left] == after[..left] && before[right..] == after[right..]
        } else {
            before == after
        };
        assert!(same, "L10: a pixel outside the letters' place has changed");
    }
}

/// What a window with a heading and a field needs, as the typing program gives it.
pub(crate) struct Memory {
    pub(crate) words: Vec<u8>,
    pub(crate) lines: Vec<Line>,
    labels: Vec<Line>,
    places: Box<Room<PLACES>>,
    drawing: Box<DrawingRoom>,
    drawn: Vec<u32>,
    shown: Vec<u32>,
    picture: (i32, i32),
}

impl Memory {
    /// For a field that takes `bytes`, in a `picture` of so many pixels: its width and its height.
    pub(crate) fn new(bytes: usize, picture: (i32, i32)) -> Self {
        let pixels = (picture.0 * picture.1).unsigned_abs() as usize;
        Self {
            words: vec![0; bytes],
            lines: vec![Line::default(); bytes + 1],
            labels: vec![Line::default(); 16],
            places: Box::new(Room::EMPTY),
            drawing: Box::new(DrawingRoom::EMPTY),
            drawn: vec![0; pixels],
            shown: vec![0; pixels],
            picture,
        }
    }
}

type Engine<'m> = FontEngine<'m, PLACES>;

/// A window with a heading and a field below it, at the release's scale. There a unit is a pixel.
pub(crate) struct Page<'m> {
    pub(crate) window: Window<'m, Engine<'m>, 2>,
    pub(crate) engine: Engine<'m>,
    pub(crate) layer: MemoryLayer<'m>,
    size: What,
    /// How many columns the picture has.
    columns: usize,
    field: Handle,
    /// The field's number in the tree.
    number: u64,
}

/// An edge at the release's scale, to the nearest pixel.
fn pixels(edge: Length) -> usize {
    let pixels = (edge.in_parts() + UNIT / 2).div_euclid(UNIT);
    usize::try_from(pixels).expect("a place in the picture")
}

impl<'m> Page<'m> {
    /// Opens the window and draws it.
    pub(crate) fn open(memory: &'m mut Memory, font: Font<'m>, keys: &'static Keys) -> Self {
        let (width, height) = memory.picture;
        let name = own!("Page");
        let labels = memory.labels.as_mut_slice();
        let mut window: Window<'m, Engine<'m>, 2> =
            Window::new(name, Direction::LeftToRight, labels);
        let heading = window.add_label(name, LabelKind::Heading);
        let heading = heading.expect("a heading");
        let field = FieldMemory {
            words: memory.words.as_mut_slice(),
            lines: memory.lines.as_mut_slice(),
        };
        let field = window.add_field(FieldKind::ManyLines, heading, None, field);
        let picture = (width, height);
        let layer = MemoryLayer::new(&mut memory.drawn, &mut memory.shown, picture, keys);
        let is_field = |node: &Node<'_>| node.role == Role::TextField;
        let number = window.children().find(is_field).map(|node| node.number);
        let mut page = Self {
            columns: usize::try_from(width).expect("a width above 0"),
            field: field.expect("a field"),
            number: number.expect("a field"),
            window,
            engine: FontEngine::new(font, &mut memory.places, &mut memory.drawing),
            layer: layer.expect("a picture"),
            size: What::Size {
                width,
                height,
                scale: Scale::PLAIN,
            },
        };
        page.draw_anew();
        page
    }

    /// Tells the window its size, so that it draws all of itself.
    pub(crate) fn draw_anew(&mut self) {
        let event = Event {
            time: 0,
            what: self.size,
        };
        let done = self.window.event(&mut self.engine, &event);
        assert!(done.is_ok(), "the controls don't fit into the picture");
        self.show();
    }

    /// Draws what changed. All of it has to be shown (L10).
    pub(crate) fn show(&mut self) {
        self.window.show(&mut self.engine, &mut self.layer);
        let same = self.layer.drawn() == self.layer.shown();
        assert!(same, "L10: something is drawn and not shown");
    }

    pub(crate) fn picture(&self) -> &[u32] {
        self.layer.shown()
    }

    /// Has the field's words from the byte `from` to `to` replaced.
    pub(crate) fn replace(&mut self, from: usize, to: usize, words: &str) -> Result<(), Refused> {
        let place = |at| Position {
            at,
            side: intuence_controls::Side::Before,
        };
        let action = Action::ReplaceWords {
            from: place(from),
            to: place(to),
            words,
        };
        self.window.act(&mut self.engine, self.number, action)
    }

    /// The words of the field.
    pub(crate) fn words(&self) -> &str {
        let value = self.window.children().find_map(|node| node.value);
        value.expect("a field").words
    }

    /// Where letters can be drawn in the field, in pixels: between the inner edges of its line, as
    /// thick as that is with the keyboard, and from its first whole row to the end of the last one.
    fn place_for_letters(&self) -> [usize; 4] {
        let mut nodes = self.window.children();
        let field = nodes.find(|node| node.number == self.number);
        let place = field.expect("a field").place;
        let edges = [place.start, place.end(), place.top, place.bottom()];
        let [left, right, top, bottom] = edges.map(pixels);
        let line = pixels(look::KEYBOARD_LINE);
        // There is as much room above the rows as below them.
        let room = pixels(look::PADDING);
        let high = self.row_height();
        let rows = (bottom - top - 2 * room) / high;
        let top = top + room;
        [left + line, right - line, top, top + rows * high]
    }

    fn row_height(&self) -> usize {
        pixels(self.engine.line_height(look::TEXT))
    }

    /// What is drawn in the field's rows: where the picture is another one than `empty`, which is
    /// the same window's without words. Neither has the keyboard, so there is no cursor.
    pub(crate) fn in_view(&self, empty: &[u32]) -> InView {
        let [left, right, top, end] = self.place_for_letters();
        let high = self.row_height();
        let differs = |row: usize| {
            let row = row * self.columns + left..row * self.columns + right;
            empty[row.clone()] != self.picture()[row]
        };
        let rows = (top..end).step_by(high);
        let above = self.window.lines_above(self.field);
        InView {
            above: above.expect("a field"),
            drawn: rows
                .map(|first| (first..first + high).any(differs))
                .collect(),
        }
    }
}

/// The committed seeds of `text_lines`, in order.
pub fn seeds() -> Vec<Vec<u8>> {
    // The bits of the first byte.
    const OTHER_FONT: u8 = 1 << 0;
    const ONE_LINE: u8 = 1 << 1;
    const HEADING: u8 = 1 << 2;
    const ANY_NUMBERS: u8 = 1 << 3;
    const WIDER: u8 = 1 << 4;
    const WIDEST: u8 = 3 << 4;
    const AGAIN: u8 = 1 << 6;
    // The ends of the numbers with a sign.
    const MOST: u32 = i32::MAX.cast_unsigned();
    const LEAST: u32 = i32::MIN.cast_unsigned();
    let seed = |choices: u8, length: u16, picks: u8, bytes: u16, text: &[u8]| {
        let mut seed = vec![choices];
        seed.extend(length.to_le_bytes());
        seed.push(picks);
        seed.extend(bytes.to_le_bytes());
        seed.extend(text);
        seed
    };
    let any = |numbers: [u32; 7], text: &[u8]| {
        let mut rest: Vec<u8> = numbers.iter().flat_map(|one| one.to_le_bytes()).collect();
        rest.extend(text);
        seed(ANY_NUMBERS | ONE_LINE, 0, 3, 0, &rest)
    };
    let english = b"The first lines of a page, and a second paragraph below them.\n\
                    \"It isn't long,\" she said; 1,234.50 (or so).\n";
    let accents = "Cafe\u{301}, café, Å, Ω, Я, ₹ and – “so” …";
    let pile = format!("e{}f", "\u{301}".repeat(70));
    let hidden = "a\u{200B}b\u{202E}c \u{1F469}\u{200D}\u{1F467} \u{A0}\u{AD}d\te";
    let made_up = "WaX a/iY a\u{301}Y\u{301} w";
    let hidden_late = "X".repeat(90) + "\u{200B}\u{301}";
    vec![
        seed(0, 400, 0, 0, b""),
        seed(0, 400, 0, 0, english),
        // Narrower than some of the words, so they are cut.
        seed(HEADING | WIDER, 60, 1, 0, english),
        // Accents by themselves and as part of a letter, and letters of other scripts.
        seed(0, 200, 2, 0, accents.as_bytes()),
        // Hidden characters, characters that the font lacks, and bytes that are none.
        seed(ONE_LINE | WIDEST, 1_200, 0, 0, hidden.as_bytes()),
        seed(0, 300, 0, 0, b"ab\xFFc\xE2\x82 \xC0\xAF\xCC\x81 \xF0\x9F"),
        // One letter with more accents than a letter may have.
        seed(0, 300, 0, 0, pile.as_bytes()),
        // A page that is full, one that is full in two paragraphs, and one byte more than a
        // paragraph may have.
        seed(AGAIN | WIDER, 700, 5, 4_096, b"Words that fill a page. "),
        seed(AGAIN, 500, 9, 4_200, b"A paragraph, again and again.\n"),
        seed(AGAIN, 500, 0, 4_097, b"longer "),
        // Every letter of the made-up font, and then a line that takes more steps than it has.
        seed(OTHER_FONT, 900, 0, 0, made_up.as_bytes()),
        seed(OTHER_FONT | AGAIN, LONGEST_LINE, 0, 260, b"X"),
        // A letter without a shade. Then the widest picture, which only a letter at the start of a
        // line has, and behind it the same letter, which is one pixel too wide there.
        seed(OTHER_FONT, 900, 0, 0, b"-a\nmm"),
        // A paragraph past its steps of placing. Each line holds one word of 5,360 units and has
        // 5,375. Were its two `a` moved apart, by 40, it would be too long.
        seed(OTHER_FONT | AGAIN, 86, 3, 480, b"aa----------"),
        // One that isn't past them, with a word that is cut.
        seed(OTHER_FONT | AGAIN, 100, 3, 440, b"aaaaaaaa"),
        // Sizes, a length and a place from the ends of the numbers.
        any([1_024, 25_600, 0, 0, 22, 16, 1], b"Plain numbers."),
        any([1, MOST, LEAST, LEAST, 40, 64, 1], b"At one end."),
        any([MOST, 1, MOST, MOST, 40, 1, 1 << 16], b"At the other."),
        any([LEAST, LEAST, 7, 7, LEAST, 0, 0], b"Below 0, no size."),
        // A hidden character with an accent on it, in a line that has no steps left.
        seed(OTHER_FONT, LONGEST_LINE, 0, 0, hidden_late.as_bytes()),
        // Lines that end at a letter with an accent, each of them.
        seed(AGAIN, 300, 2, 600, "e\u{301}".as_bytes()),
        // Accents that stand alone, at the start of a text and behind a line's end. And one that
        // stands on a space.
        seed(0, 300, 0, 0, "\u{301}a\n\u{301} \u{301}b".as_bytes()),
        // One letter of two boxes, in a line that has room for one and a half.
        seed(0, 12, 0, 0, "\u{1F1E6}\u{1F1E7}".as_bytes()),
    ]
}

/// What a judge says to a wrong answer.
#[cfg(test)]
pub(crate) fn said(judge: impl FnOnce()) -> String {
    let judge = std::panic::AssertUnwindSafe(judge);
    let Err(message) = std::panic::catch_unwind(judge) else {
        panic!("the judge lets a wrong answer pass");
    };
    match message.downcast::<String>() {
        Ok(message) => *message,
        Err(message) => (*message.downcast::<&str>().expect("a message")).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixed_bytes;

    #[test]
    fn the_committed_seeds_are_current() {
        crate::devices::check_seeds("text_lines", &seeds());
    }

    #[test]
    fn every_seed_runs_clean() {
        for (number, seed) in seeds().iter().enumerate() {
            // Shown only if the test fails: which seed it was.
            println!("seed {number}");
            let _ = exercise(seed);
        }
        println!("what no seed is");
        let _ = exercise(&[]);
        let _ = exercise(&[0xFF; 4_096]);
        // The first byte asks for nothing, so the text is as long as an input can make it.
        let _ = exercise(&[0; 4_096]);
    }

    /// A target that only ever sees short lines and refusals would pass every other test. And the
    /// control has to be found by the fuzzer, so no seed may bring it along.
    #[test]
    fn the_seeds_reach_everything_but_the_planted_failure() {
        let all: Vec<Seen> = seeds().iter().map(|seed| exercise(seed)).collect();
        let reached = |what: fn(&Seen) -> bool| all.iter().any(what);
        assert!(reached(|seen| seen.refused), "refused");
        assert!(reached(|seen| seen.wrapped), "wrapped");
        assert!(reached(|seen| seen.letters), "letters");
        assert!(reached(|seen| seen.signs), "signs");
        assert!(reached(|seen| seen.frames), "frames");
        assert!(reached(|seen| seen.out_of_steps), "out of steps");
        assert!(reached(|seen| seen.no_shade), "no shade");
        assert!(reached(|seen| seen.widest), "the widest picture");
        assert!(reached(|seen| seen.side_by_side), "side by side");
        assert!(reached(|seen| seen.typed), "a line that can be typed");
        assert!(reached(|seen| seen.costly), "a costly line");
        assert!(reached(|seen| seen.hidden), "a hidden character");
        assert!(reached(|seen| seen.loose), "an accent alone");
        assert!(reached(|seen| seen.too_long), "a long letter");
        assert!(reached(|seen| seen.field_is_full), "the field is full");
        assert!(reached(|seen| seen.drawn_in_the_field), "drawn in it");
        assert!(reached(|seen| seen.lines_are_above), "lines above it");
        assert!(!reached(|seen| seen.all_three_late), "the planted failure");
    }

    #[test]
    fn the_planted_failure_is_there() {
        let mut input = vec![0, 200, 0, 0, 0, 0];
        input.extend("1\n2\na\u{200B}\u{1F469}".as_bytes());
        let message = said(|| raw_planted(&input));
        let planted = message.starts_with("planted (text_lines_finds)");
        assert!(planted, "{message}");
        raw(&input);
    }

    /// The memory has 4,096 places. A paragraph takes as many as it has bytes, its line feed too.
    #[test]
    fn a_page_is_filled_and_one_byte_more_is_refused() {
        let refused = |lengths: &[usize]| {
            let paragraphs: Vec<String> = lengths.iter().map(|count| "a".repeat(*count)).collect();
            // Lines of 500 units.
            let mut input = vec![0, 0xF4, 1, 0, 0, 0];
            input.extend(paragraphs.join("\n").as_bytes());
            let seen = exercise(&input);
            (seen.refused, seen.field_is_full)
        };
        assert_eq!(refused(&[4_096]), (false, false));
        assert_eq!(refused(&[4_097]), (true, true));
        assert_eq!(refused(&[4_095, 1]), (false, true));
        assert_eq!(refused(&[4_096, 1]), (true, true));
    }

    /// Texts of a few characters that the rules treat apart, in any order, and plain bytes.
    #[test]
    fn mixed_texts_run_clean() {
        let some = "aaXYWimw/ ,.\n\n-\u{E9}\u{301}\u{200B}\u{1F469}\u{915}\u{94D}\u{A0}\u{202E}";
        let some: Vec<char> = some.chars().collect();
        for seed in 0..100 {
            println!("the bytes of {seed}");
            let bytes = fixed_bytes(seed, 90);
            let _ = exercise(&bytes);
            let mut mixed = bytes[..6].to_vec();
            // Without numbers from the ends, which would take the text's first bytes.
            mixed[0] &= !(1 << 3);
            let text: String = bytes[6..]
                .iter()
                .map(|byte| some[usize::from(*byte) % some.len()])
                .collect();
            mixed.extend(text.as_bytes());
            let _ = exercise(&mixed);
        }
    }

    /// Each promise has an answer that breaks it, and the judge names that promise. No message holds
    /// more than words of this file and numbers: the text is all `Q`, which stands in none of them.
    #[test]
    fn each_broken_promise_is_named() {
        let _alone = alone();
        let text = b"QQ QQ\nQQ";
        let judged = Judged::new(Kind::ManyLines, text);
        let good = [0, 3, 6];
        judge_starts(&judged, &good);
        let mut all = Vec::new();
        let wrong: [&[usize]; 5] = [&[], &[3, 6], &[0, 6, 6], &[0, 3], &[0, 3, 6, 8]];
        for starts in wrong {
            all.push(("L2", said(|| judge_starts(&judged, starts))));
        }
        let accent = Judged::new(Kind::ManyLines, "Q\u{301}".as_bytes());
        all.push(("L2", said(|| judge_starts(&accent, &[0, 1]))));

        let shape = |shape: Shape, letter: usize, along: i64| Piece {
            letter,
            shape,
            along,
            up: 0,
            width: 10,
        };
        let piece = |letter: usize, along: i64| shape(Shape::Sign, letter, along);
        let right = [piece(3, 0), piece(4, 90)];
        assert_eq!(judge_pieces(&judged, 1, &(3..6), &right, 100), 2..=2);
        for (pieces, name) in [
            ([piece(3, 0), piece(4, 91)], "L3"),
            ([piece(3, 91), piece(4, 0)], "L3"),
            ([piece(3, 0), piece(6, 0)], "L4"),
            ([piece(4, 0), piece(3, 0)], "L4"),
        ] {
            let judge = || {
                let _ = judge_pieces(&judged, 1, &(3..6), &pieces, 100);
            };
            all.push((name, said(judge)));
        }

        // Texts of one letter, and how many things each can hand over.
        let things = |judged: &Judged<'_>, pieces: &[Piece]| {
            judge_pieces(judged, 0, &(0..judged.text.len()), pieces, 100)
        };
        let wrong = |judged: &Judged<'_>, pieces: &[Piece]| {
            said(|| {
                let _ = things(judged, pieces);
            })
        };
        let (sign, a_box) = (piece(0, 0), shape(Shape::Box, 0, 0));
        let drawing = release().glyph('Q').expect("a letter");
        let drawing = shape(Shape::Drawing(drawing), 0, 0);
        assert_eq!(things(&accent, &[drawing, drawing]), 1..=1);
        assert_eq!(things(&accent, &[drawing, a_box]), 1..=2);
        // Both widths count from where the first piece stands, and the accent may stand anywhere.
        assert_eq!(things(&accent, &[piece(0, 80), piece(0, 95)]), 1..=2);
        all.push(("L3", wrong(&accent, &[piece(0, 81), sign])));
        all.push(("L4", wrong(&accent, &[drawing; 3])));
        let hidden = Judged::new(Kind::ManyLines, "\u{200B}".as_bytes());
        assert_eq!(things(&hidden, &[sign]), 1..=1);
        all.push(("L12", wrong(&hidden, &[])));
        all.push(("L12", wrong(&hidden, &[a_box])));
        let loose = Judged::new(Kind::ManyLines, "\u{301}".as_bytes());
        assert_eq!(things(&loose, &[sign, drawing]), 1..=2);
        all.push(("L12", wrong(&loose, &[drawing])));
        all.push(("L12", wrong(&loose, &[a_box, drawing])));
        // 64 characters are still shown, and one more is not.
        let of = |characters: usize| format!("Q{}", "\u{301}".repeat(characters - 1));
        let (shown, long) = (of(64), of(65));
        let shown = Judged::new(Kind::ManyLines, shown.as_bytes());
        let long = Judged::new(Kind::ManyLines, long.as_bytes());
        assert_eq!(things(&shown, &[a_box; 10]), 1..=10);
        all.push(("L3", wrong(&shown, &[a_box; 11])));
        assert_eq!(things(&long, &[sign]), 1..=1);
        all.push(("L12", wrong(&long, &[a_box])));
        all.push(("L12", wrong(&long, &[sign, sign])));

        let right = |at: usize| (good.partition_point(|start| *start <= at) - 1, 5);
        judge_places(&judged, &good, &mut { right });
        all.push(("L5", said(|| judge_places(&judged, &good, &mut |_| (0, 0)))));
        let back = &mut |at: usize| (right(at).0, -i32::try_from(at).unwrap());
        all.push(("L5", said(|| judge_places(&judged, &good, back))));

        let place = LinePlace {
            left: 0,
            top: 10,
            rows: 20,
        };
        let at = |top: i32, width: i32, height: i32| PixelBox {
            left: 0,
            top,
            width,
            height,
        };
        let drawn = |got: &[Got], letters: usize, steps: u64| {
            judge_drawn(0, got, &(letters..=letters), Some(place), steps);
        };
        let full = || Got::Letter(at(10, 2, 20), vec![9; 40]);
        drawn(&[full(), Got::Sign(at(29, 1, 1))], 2, LINE_STEPS);
        for wrong in [
            Got::Letter(at(9, 2, 20), vec![9; 40]),
            Got::Letter(at(11, 2, 20), vec![9; 40]),
            Got::Letter(at(10, 2, 20), vec![9; 41]),
            Got::Letter(at(10, 2, 20), vec![0; 40]),
            Got::Letter(at(10, 193, 1), vec![9; 193]),
            Got::Sign(at(10, 0, 1)),
            Got::Frame(at(30, 1, 1)),
        ] {
            all.push(("L6", said(|| drawn(&[wrong], 1, 0))));
        }
        all.push(("L6", said(|| drawn(&[full()], 2, 0))));
        all.push(("L6", said(|| drawn(&[full(), full()], 1, 0))));
        all.push(("L7", said(|| drawn(&[full()], 1, LINE_STEPS + 1))));

        let (sign, frame) = (|| Got::Sign(at(10, 1, 1)), || Got::Frame(at(10, 1, 1)));
        judge_signs(0, &[full(), sign()], 1);
        all.push(("L12", said(|| judge_signs(0, &[full(), frame()], 1))));
        judge_typed(0, &[full(), full()]);
        for other in [sign(), frame()] {
            all.push(("L6", said(|| judge_typed(0, &[full(), other]))));
        }
        let many = |count: usize| (0..count).map(|_| full()).collect::<Vec<_>>();
        judge_costly(0, &many(MANY_COSTLY));
        judge_costly(0, &[full(), frame(), frame()]);
        all.push(("L7", said(|| judge_costly(0, &many(MANY_COSTLY + 1)))));
        let behind = [full(), frame(), full()];
        all.push(("L7", said(|| judge_costly(0, &behind))));

        let field = [1, 3, 1, 2];
        judge_picture(&[0; 12], &[0, 0, 0, 0, 0, 7, 7, 0, 0, 0, 0, 0], 4, field);
        for outside in [4, 7, 1, 9] {
            let mut after = [0; 12];
            after[outside] = 7;
            all.push(("L10", said(|| judge_picture(&[0; 12], &after, 4, field))));
        }

        // A line with letters, one with a space alone, and one with letters again.
        let rows = |above: usize, drawn: &[bool]| {
            let drawn = drawn.to_vec();
            judge_rows("L11", "QQ\n \nQQ", &[0, 3, 5], &InView { above, drawn })
        };
        assert!(rows(0, &[true, false, true, false]));
        assert!(!judge_rows(
            "L11",
            "",
            &[0],
            &InView {
                above: 0,
                drawn: vec![false; 3],
            }
        ));
        assert!(rows(1, &[false, true]));
        let wrong: [(usize, &[bool]); 6] = [
            (0, &[false, false, true]),
            (1, &[false, false]),
            (0, &[true, true, true]),
            (0, &[true, false, true, true]),
            (0, &[true, false]),
            // The first line is out of view, and a row below the last one is empty.
            (1, &[false, true, false]),
        ];
        for (above, drawn) in wrong {
            let judge = || {
                let _ = rows(above, drawn);
            };
            all.push(("L11", said(judge)));
        }
        let hides = |drawn: bool| {
            let drawn = vec![drawn];
            let _ = judge_rows("L11", "\u{200B}", &[0], &InView { above: 0, drawn });
        };
        hides(true);
        all.push(("L11", said(|| hides(false))));

        for (name, message) in all {
            let named = message.starts_with(&format!("{name}: "));
            assert!(named, "{name}: {message}");
            assert!(!message.contains('Q'), "{message}");
        }
    }

    /// The made-up font is there for T9's limits, so its letters have to go past them.
    #[test]
    fn the_made_up_letters_cost_what_they_should() {
        let _alone = alone();
        let mut input = vec![1; 1];
        input.extend([0; 5]);
        let asked = Asked::read(&mut Cursor::new(&input));
        let steps = |text: &[u8]| {
            let mut places = Box::new(Room::<PLACES>::EMPTY);
            let mut drawing = Box::new(DrawingRoom::EMPTY);
            let mut layout = Layout::new(asked.font(), &mut *places);
            let judged = Judged::new(Kind::OneLine, text);
            let long = Asked {
                length: i32::MAX,
                ..Asked::read(&mut Cursor::new(&input))
            };
            let mut pen = Pen::new(&mut drawing);
            let told = told_of(&mut layout, &mut pen, &long, &judged, None);
            told.expect("a short text").drawn[0].2
        };
        // What a letter has (T9): 50,000 steps.
        assert_eq!(steps(b"Y"), 50_000);
        // So a line has the steps for fewer than `MANY_COSTLY` of them.
        assert!((20_001..50_000).contains(&steps(b"X")));
        assert!(steps(b"a") < 10_000);
    }
}
