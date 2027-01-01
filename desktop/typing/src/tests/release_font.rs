//! The program's page and its field with the release's own font (ADR-0024 T3 and T9;
//! TASKS item 445).
//!
//! The font lies in the tree (TASKS item 442), so these tests are in every run. They know it by its
//! SHA-256, and with any other file they fail.
//!
//! **What does the checking is tested as well,** with fonts that are made up here. Each has faults
//! that were put in on purpose, and just those have to be found.

use std::collections::BTreeSet;

use intuence_controls::{MemoryLayer, Scale, look};
use intuence_crypto::Sha256;
use intuence_font::{Font, Glyph, MAX_POINTS, Piece, Placed, Spot, UNIT};
use intuence_keys::{Layout as Keyboard, Types, US};
use intuence_outline::{Crossing, Filler, PIXEL, Point, Scale as Fit};
use intuence_rendering::Surface;
use intuence_typography::{
    DrawingRoom, Drawn, Layout, LinePlace, Pen, PixelSize, Room, Side, Words,
};
use made_fonts::{Dot, Made, contours, pairs_by_list, rule, rules};

use super::engines::{Line, Script, Toy, font_with, rectangle};
use super::{EACH_STATUS, facts, kept, page_on_each_screen, put, says};
use crate::*;

const THE_FONT: &[u8] = include_bytes!("../../../../assets/fonts/noto-sans/NotoSans-Regular.ttf");
const SHA_256: &str = "f3961a9cde016d41a4879aecda1474d3a36d6bf54fa0e4643de029cc2248b0e8";

fn is_the_releases(file: &[u8]) -> bool {
    let digest = Sha256::digest(file);
    let found: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    found == SHA_256
}

fn release_font() -> Font<'static> {
    assert!(is_the_releases(THE_FONT), "this is not the release's font");
    Font::open(THE_FONT).expect("a good font")
}

fn opened(font: &Made) -> Font<'static> {
    Font::open(kept(font.write())).expect("a good font")
}

/// The controls' test engine with this font. It writes down each line that it draws.
fn engine_with(font: Font<'static>) -> Toy {
    let places = Box::leak(Box::new(Room::EMPTY));
    let drawing = Box::leak(Box::new(DrawingRoom::EMPTY));
    Toy {
        real: Some(FontEngine::new(font, places, drawing)),
        ..Toy::new(Script::Font)
    }
}

/// Every keyboard layout of the release.
const KEYBOARDS: [&Keyboard; 1] = [&US];

/// Every character that a key can type, but for the line feed.
fn letters() -> Vec<char> {
    let mut letters = BTreeSet::new();
    for keyboard in KEYBOARDS {
        for types in keyboard.rows.iter().flat_map(|row| row.layers) {
            match types {
                Types::Nothing => {}
                Types::Words(words) => letters.extend(words.chars()),
                Types::Waits(letter) => letters.extend([letter]),
            }
        }
        letters.extend(keyboard.fits.iter().map(|fit| fit.gives));
    }
    letters.remove(&'\n');
    assert!((' '..='~').all(|letter| letters.contains(&letter)));
    letters.into_iter().collect()
}

/// A scale for everything, and one for words, in percent.
type Scales = (i32, i32);

fn scales() -> impl Iterator<Item = Scales> {
    let each = |all| [100, 150, 200].map(|words| (all, words));
    [100, 125, 150, 200].into_iter().flat_map(each)
}

/// How tall letters are at a scale: in 64ths of a unit, and the scale for everything.
#[derive(Clone, Copy)]
struct Size {
    parts: i32,
    all: i32,
}

impl Size {
    fn of(size: Length, (all, words): Scales) -> Self {
        let parts = size.in_parts() * words / 100;
        Self { parts, all }
    }

    /// `None` for letters that are too large to be drawn.
    fn pixels(self) -> Option<PixelSize> {
        PixelSize::new((self.parts * self.all) as u32, PARTS_OF_A_PIXEL as u32)
    }
}

/// 64ths of a unit in one pixel, times the scale in percent.
const PARTS_OF_A_PIXEL: i32 = 6_400;

/// The two sizes of the controls at this scale.
fn sizes(scales: Scales) -> [Size; 2] {
    [look::TEXT, look::HEADING].map(|size| Size::of(size, scales))
}

/// The edge of a pixel that is nearest to `edge`.
fn pixel(edge: Length, all: i32) -> i32 {
    (2 * edge.in_parts() * all + PARTS_OF_A_PIXEL).div_euclid(2 * PARTS_OF_A_PIXEL)
}

#[derive(Clone, Copy)]
struct Screen {
    width: i32,
    height: i32,
    scales: Scales,
}

impl Screen {
    fn pixels(self) -> usize {
        (self.width * self.height) as usize
    }

    fn event(self) -> Event {
        let (all, words) = self.scales;
        let what = What::Size {
            width: self.width,
            height: self.height,
            scale: Scale::new(all as u16, words as u16).unwrap(),
        };
        Event { time: 0, what }
    }
}

/// The text engine by itself, without the controls.
struct Alone {
    font: Font<'static>,
    layout: Layout<'static>,
    pen: Pen<'static>,
}

impl Alone {
    fn new(font: Font<'static>) -> Self {
        let places: &'static mut Room<4_096> = Box::leak(Box::new(Room::EMPTY));
        Self {
            font,
            layout: Layout::new(font, places),
            pen: Pen::new(Box::leak(Box::new(DrawingRoom::EMPTY))),
        }
    }

    /// How long `words` are in one line, in 64ths of a unit.
    fn length(&mut self, words: &str, size: Size) -> i32 {
        let line = self.line(words, size, i32::MAX);
        let text = Words::new(words.as_bytes());
        let found = self
            .layout
            .find(text, size.parts, &[line], words.len(), Side::Before);
        found.unwrap().along
    }

    /// `words`, which have to fit, as one line in a place of this length. A letter that is wider
    /// than the place is a sign.
    fn line(&mut self, words: &str, size: Size, length: i32) -> intuence_typography::Line {
        let mut lines = Vec::new();
        let text = Words::new(words.as_bytes());
        let done = self
            .layout
            .lay_out(text, 0, size.parts, length, &mut |line| lines.push(line));
        assert_eq!((done, lines.len()), (Ok(()), 1));
        lines[0]
    }

    fn draw(
        &mut self,
        (words, length): (&str, i32),
        size: Size,
        place: LinePlace,
        each: &mut dyn FnMut(Drawn<'_>),
    ) {
        let line = self.line(words, size, length);
        let (text, size) = (Words::new(words.as_bytes()), size.pixels().unwrap());
        let done = self
            .pen
            .draw(&mut self.layout, text, &line, size, place, each);
        assert_eq!(done, Ok(()));
    }

    /// Whether a letter of `words` is higher than the font says that its letters are. The top of
    /// such a one can be cut.
    fn too_high(&self, words: &str) -> bool {
        let mut points = vec![Spot::EMPTY; MAX_POINTS];
        let top = self.font.measures().above * UNIT;
        words.chars().any(|letter| {
            let glyph = self.font.glyph(letter);
            let outline =
                glyph.and_then(|glyph| self.font.outline(glyph, &mut points, &mut 50_000).ok());
            let extent = outline.and_then(|outline| outline.extent());
            extent.is_some_and(|extent| extent.most.y > top)
        })
    }
}

/// How many pixels a sheet has beside each edge of the picture. A line gets as many rows more.
const BESIDE: i32 = 64;

/// The picture once more, larger on each side, so that nothing that is drawn on it is cut.
struct Sheet {
    pixels: Vec<u32>,
    screen: Screen,
}

impl Sheet {
    fn new(screen: Screen) -> Self {
        let sheet = Screen {
            width: screen.width + 2 * BESIDE,
            height: screen.height + 2 * BESIDE,
            ..screen
        };
        Self {
            pixels: vec![look::GROUND; sheet.pixels()],
            screen: sheet,
        }
    }

    /// `false` if this is a box or a sign, and no letter.
    fn draw(&mut self, drawn: Drawn<'_>) -> bool {
        let Drawn::Shades(at, shades) = drawn else {
            return false;
        };
        let (width, height) = (self.screen.width, self.screen.height);
        let mut sheet = Surface::new(&mut self.pixels, width, height, width).unwrap();
        sheet.blend_shades(shades, at.width, at.height, at.left, at.top, look::INK);
        true
    }

    /// Whether everything that was drawn on the sheet is in `picture` as well.
    fn is_in(&self, picture: &[u32]) -> bool {
        let width = self.screen.width - 2 * BESIDE;
        let height = self.screen.height - 2 * BESIDE;
        let mut drawn = (0..)
            .zip(&self.pixels)
            .filter(|(_, pixel)| **pixel != look::GROUND);
        drawn.all(|(at, pixel)| {
            let x = at % self.screen.width - BESIDE;
            let y = at / self.screen.width - BESIDE;
            (0..width).contains(&x)
                && (0..height).contains(&y)
                && picture[(y * width + x) as usize] == *pixel
        })
    }
}

/// What can be wrong with words on the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Wrong {
    /// The engine draws a box or a sign in the place of a letter.
    NoLetter,
    /// A part of a letter isn't in the picture, or all of it isn't.
    Cut,
    /// The words are gone, and something of them is still there.
    Stays,
}

/// Draws each line that the controls drew once more, by the text engine alone, and looks for all of
/// it in the picture that a person sees.
fn wrong_in(engine: &mut Toy, alone: &mut Alone, screen: Screen, picture: &[u32]) -> Option<Wrong> {
    let mut sheet = Sheet::new(screen);
    let (mut letters, mut too_high) = (true, false);
    for (words, place, _) in std::mem::take(&mut engine.drawn) {
        let words = words.trim_end_matches('\n');
        let is_this = |size: &Size| engine.line_height(Length::parts(size.parts)) == place.height;
        let size = sizes(screen.scales).into_iter().find(is_this).unwrap();
        let edge = |edge| pixel(edge, size.all);
        let top = edge(place.top);
        let length = place.length.in_parts();
        let place = LinePlace {
            left: edge(place.start) + BESIDE,
            top: top + BESIDE,
            rows: edge(place.bottom()) - top + BESIDE,
        };
        alone.draw((words, length), size, place, &mut |drawn| {
            letters &= sheet.draw(drawn)
        });
        too_high |= alone.too_high(words);
    }
    if !letters {
        return Some(Wrong::NoLetter);
    }
    (too_high || !sheet.is_in(picture)).then_some(Wrong::Cut)
}

const NAME: Own = own!("x");

/// Puts each letter into a field, three times in one line that is just as long as the three. So it
/// stands at both ends. Then takes it away again.
fn wrong_letters(font: Font<'static>, letters: &[char]) -> BTreeSet<(char, Wrong)> {
    let (mut engine, mut alone) = (engine_with(font), Alone::new(font));
    let mut found = BTreeSet::new();
    for scales in scales() {
        let height = Length::units(160);
        let beside = look::space(height).margin.plus(look::PADDING).times(2);
        let size = Size::of(look::TEXT, scales);
        for &letter in letters {
            let words = String::from_iter([letter; 3]);
            // One part more than they need, since their length was rounded.
            let length = beside.in_parts() + alone.length(&words, size) + 1;
            let screen = Screen {
                width: (length * size.all + PARTS_OF_A_PIXEL - 1) / PARTS_OF_A_PIXEL,
                height: pixel(height, size.all),
                scales,
            };
            let (mut drawn, mut shown) = (vec![0; screen.pixels()], vec![0; screen.pixels()]);
            let sides = (screen.width, screen.height);
            let mut layer = MemoryLayer::new(&mut drawn, &mut shown, sides, &US).unwrap();

            let mut label_lines = vec![Line::default(); 2];
            let (mut bytes, mut lines) = ([0; 12], vec![Line::default(); 13]);
            let memory = FieldMemory {
                words: &mut bytes,
                lines: &mut lines,
            };
            let mut window: Window<'_, Toy, 2> =
                Window::new(NAME, Direction::LeftToRight, &mut label_lines);
            let name = window.add_label(NAME, LabelKind::Text).unwrap();
            let done = window.add_field(FieldKind::ManyLines, name, None, memory);
            assert!(done.is_ok());
            window.event(&mut engine, &screen.event()).unwrap();

            // Nobody gave it the keyboard, so no cursor covers a letter.
            window.show(&mut engine, &mut layer);
            let empty = layer.shown().to_vec();
            engine.drawn.clear();
            put(&mut window, &mut engine, &words);
            window.show(&mut engine, &mut layer);
            let lines: Vec<&str> = engine.drawn.iter().map(|line| line.0.as_str()).collect();
            assert_eq!(lines, [words.as_str()]);
            let wrong = wrong_in(&mut engine, &mut alone, screen, layer.shown());
            found.extend(wrong.map(|wrong| (letter, wrong)));
            // A picture in which nothing changed would pass for a good one.
            if (layer.shown() == empty) != (letter == ' ') {
                found.insert((letter, Wrong::Cut));
            }

            put(&mut window, &mut engine, "");
            window.show(&mut engine, &mut layer);
            if layer.shown() != empty {
                found.insert((letter, Wrong::Stays));
            }
        }
    }
    found
}

/// The least screen, the widest one, and two between them, in pixels.
const SCREENS: [(i32, i32); 4] = [(640, 400), (640, 480), (800, 600), (WIDEST, 800)];

/// Looks at the program's page with each line of its status, on each of these screens and at every
/// scale at which it fits. Gives also how many of these there were.
fn wrong_pages(font: Font<'static>, screens: &[(i32, i32)]) -> (BTreeSet<Wrong>, usize) {
    let (mut engine, mut alone) = (engine_with(font), Alone::new(font));
    let (mut found, mut pages) = (BTreeSet::new(), 0);
    let at_each_scale = |&sides| scales().map(move |scales| (sides, scales));
    for ((width, height), scales) in screens.iter().flat_map(at_each_scale) {
        let screen = Screen {
            width,
            height,
            scales,
        };
        let (mut drawn, mut shown) = (vec![0; screen.pixels()], vec![0; screen.pixels()]);
        let mut layer = MemoryLayer::new(&mut drawn, &mut shown, (width, height), &US).unwrap();
        let (mut bytes, mut lines) = ([0; 64], vec![Line::default(); 65]);
        let mut label_lines = vec![Line::default(); LINES];
        let memory = Memory {
            field: FieldMemory {
                words: &mut bytes,
                lines: &mut lines,
            },
            lines: &mut label_lines,
        };
        let mut page = Page::new(Direction::LeftToRight, memory).unwrap();
        match page.event(&mut engine, &screen.event()) {
            // At the plain scale it has to fit everywhere.
            Err(Refused::NoRoom | Refused::TooLarge) if scales != (100, 100) => continue,
            done => assert_eq!(done, Ok(Next::GoOn)),
        }
        pages += 1;
        put(&mut page.window, &mut engine, &"\n".repeat(40));
        for (question, lost, pad, full, expected) in EACH_STATUS {
            if full {
                put(&mut page.window, &mut engine, &"\n".repeat(64));
            }
            facts(&mut page, question, lost, pad);
            engine.drawn.clear();
            page.show(&mut engine, &mut layer).unwrap();
            assert_eq!(says(&page), expected);
            found.extend(wrong_in(&mut engine, &mut alone, screen, layer.shown()));
        }
    }
    (found, pages)
}

/// The widest picture that the program can have, in pixels. No line is as long.
const WIDEST: i32 = 1_280;

/// Room for reading and filling one letter.
struct Tables {
    points: Vec<Spot>,
    crossings: Vec<Crossing>,
}

/// The steps of the reader and of the filler for a letter that begins `quarters` of a pixel after a
/// pixel's edge. They are worked out here from the two crates' own counters, without the engine.
fn steps_of(tables: &mut Tables, font: &Font<'_>, glyph: Glyph, size: Size, quarters: i32) -> u64 {
    let mut steps = u32::MAX;
    let outline = font.outline(glyph, &mut tables.points, &mut steps).unwrap();
    let extent = outline.extent().unwrap();
    let fit = |zero| {
        let steps = size.parts * size.all * (PIXEL / UNIT);
        let units = PARTS_OF_A_PIXEL * i32::from(font.measures().units);
        Fit::new(steps as u32, units as u32, zero).unwrap()
    };
    let start = quarters * PIXEL / 4;
    let whole = fit(Point { x: start, y: 0 });
    let least = whole.point(extent.least.x, extent.most.y);
    let most = whole.point(extent.most.x, extent.least.y);
    let (left, top) = (least.x.div_euclid(PIXEL), least.y.div_euclid(PIXEL));
    let side = |from: i32, to: i32| ((to + PIXEL - 1).div_euclid(PIXEL) - from) as u16;
    let (width, height) = (side(left, most.x), side(top, most.y));
    let fit = fit(Point {
        x: start - left * PIXEL,
        y: -top * PIXEL,
    });

    let mut mask = vec![0; usize::from(width) * usize::from(height)];
    let mut filler = Filler::new(width, height, &mut tables.crossings, &mut steps).unwrap();
    let at = |point: intuence_font::Point| fit.point(point.x, point.y);
    outline.pieces(|piece| {
        let done = match piece {
            Piece::Line(from, to) => filler.line(at(from), at(to)),
            Piece::Curve(from, control, to) => filler.curve(at(from), at(control), at(to)),
        };
        assert_eq!(done, Ok(()));
    });
    assert_eq!(filler.finish(&mut mask), Ok(true));
    (u32::MAX - steps).into()
}

/// How far the line moves on after `glyph` at least, whichever of `others` comes behind it.
fn least_width(font: &Font<'_>, glyph: Glyph, others: &[Glyph]) -> u64 {
    let widths = others.iter().map(|other| {
        let mut pair = [glyph, *other].map(|glyph| Placed::new(glyph, false));
        let mut steps = u32::MAX;
        font.place(&mut pair, &mut steps).unwrap();
        pair[0].advance as u64
    });
    widths.min().unwrap()
}

/// The most steps that any line of `letters` can take: worked out, and not looked for by trying.
/// And the steps of a line that is really drawn, full of the letter that costs the most for its
/// width.
fn most_costly_line(font: Font<'static>, letters: &[char]) -> (u64, u64) {
    let glyphs: Vec<Glyph> = letters
        .iter()
        .map(|&letter| font.glyph(letter).unwrap())
        .collect();
    let mut tables = Tables {
        points: vec![Spot::EMPTY; MAX_POINTS],
        crossings: vec![Crossing::EMPTY; 10_000],
    };
    let drawn: Vec<(char, Glyph, u64)> = letters
        .iter()
        .zip(&glyphs)
        .filter(|(_, glyph)| !font.draws_nothing(**glyph))
        .map(|(&letter, &glyph)| (letter, glyph, least_width(&font, glyph, &glyphs)))
        .collect();

    let mut worst = (0, 0, ' ', Size { parts: 0, all: 0 });
    for size in scales().flat_map(sizes) {
        if size.pixels().is_none() {
            continue;
        }
        let (mut line, mut letter_alone) = ((0, ' '), 0);
        for &(letter, glyph, width) in &drawn {
            let quarters = 0..4;
            let steps =
                quarters.map(|quarters| steps_of(&mut tables, &font, glyph, size, quarters));
            let steps = steps.max().unwrap();
            // Its steps divided by its width in pixels, times the pixels of the line.
            let pixels = width * (size.parts * size.all) as u64;
            let units = u64::from(font.measures().units) * PARTS_OF_A_PIXEL as u64;
            let full = (steps * WIDEST as u64 * units).div_ceil(pixels);
            line = line.max((full, letter));
            letter_alone = letter_alone.max(steps);
        }
        // One letter more: the last one can have begun just before the end.
        if line.0 + letter_alone > worst.0 + worst.1 {
            worst = (line.0, letter_alone, line.1, size);
        }
    }

    let (line, letter_alone, letter, size) = worst;
    let mut alone = Alone::new(font);
    let words = String::from_iter([letter; 1_300]);
    let mut starts = Vec::new();
    let length = WIDEST * PARTS_OF_A_PIXEL / size.all;
    let text = Words::new(words.as_bytes());
    let mut each = |line: intuence_typography::Line| starts.push(line.starts_at());
    let done = alone.layout.lay_out(text, 0, size.parts, length, &mut each);
    assert_eq!(done, Ok(()));
    let place = LinePlace {
        left: 0,
        top: 0,
        rows: 2 * BESIDE,
    };
    alone.draw((&words[..starts[1]], length), size, place, &mut |drawn| {
        assert!(matches!(drawn, Drawn::Shades(..)));
    });
    (line + letter_alone, alone.pen.steps_since())
}

/// The engine's limit for one line, from its own source. No call tells it, since no program has any
/// use for it.
fn line_steps() -> u64 {
    let source = include_str!("../../../../ui/typography/src/layout/draw.rs");
    let (_, rest) = source.split_once("const LINE_STEPS: u32 = ").unwrap();
    let (number, _) = rest.split_once(';').unwrap();
    number.replace('_', "").parse().unwrap()
}

// With the release's font.

#[test]
fn every_letter_is_whole_and_leaves_nothing_behind() {
    assert_eq!(wrong_letters(release_font(), &letters()), BTreeSet::new());
}

#[test]
fn every_word_of_the_page_is_whole() {
    let (wrong, pages) = wrong_pages(release_font(), &SCREENS);
    assert_eq!(wrong, BTreeSet::new());
    // At the plain scale on each of them at least.
    assert!(pages >= SCREENS.len(), "{pages}");
}

#[test]
fn the_page_fits_on_each_screen() {
    let font = release_font();
    page_on_each_screen("the release's font", &|| engine_with(font));
}

#[test]
fn no_line_takes_more_than_half_of_the_steps() {
    let (worked_out, really) = most_costly_line(release_font(), &letters());
    assert!(really <= worked_out);
    assert!(2 * worked_out <= line_steps());
}

// With fonts that are made up. In all of them 64 of the font's units are one unit of the screen in
// letters of 16, and a letter is 8 units wide.

#[test]
fn no_other_font_passes_for_the_releases() {
    assert!(!is_the_releases(&font_with(&[]).write()));
    assert!(!is_the_releases(&[]));
}

/// A box of a letter's own width, but for what it reaches past its place.
fn reaching(left: i16, right: i16, low: i16, high: i16) -> Vec<u8> {
    rectangle([-left, low], [left + 512 + right, high - low])
}

#[test]
fn a_letter_that_is_wrong_is_found() {
    // A field leaves 5 units beside its words, and at the largest scale for words a letter reaches
    // twice as far as at the plain one. The font's line begins 1,152 above the letters' feet, and
    // here it ends 353 below them, which isn't a whole number of pixels.
    let font = font_with(&[
        ('j', reaching(128, 0, 0, 700), 512),
        ('k', reaching(0, 128, 0, 700), 512),
        ('d', reaching(0, 0, 0, 1_152), 512),
        ('p', reaching(0, 0, -353, 700), 512),
        ('f', reaching(448, 0, 0, 700), 512),
        ('g', reaching(0, 448, 0, 700), 512),
        ('t', reaching(0, 0, 0, 1_300), 512),
        ('q', reaching(0, 0, -500, 700), 512),
    ]);
    let font = opened(&font.set16(b"hhea", 6, (-353_i16).cast_unsigned()));
    // The others keep to their places, and it lacks the last one.
    let letters = [' ', 'a', 'd', 'f', 'g', 'j', 'k', 'p', 'q', 't', '€'];
    let expected = [
        ('f', Wrong::Cut),
        ('g', Wrong::Cut),
        ('q', Wrong::Cut),
        ('t', Wrong::Cut),
        ('€', Wrong::NoLetter),
    ];
    assert_eq!(wrong_letters(font, &letters), expected.into());
}

#[test]
fn a_page_that_is_wrong_is_found() {
    // The last label begins with this letter. A label leaves 8 units beside its words.
    let font = |left, width| opened(&font_with(&[('E', reaching(left, 0, 0, 700), width)]));
    let (wrong, pages) = wrong_pages(font(128, 512), &SCREENS[..2]);
    assert_eq!(wrong, BTreeSet::new());
    // At the plain scale on both, and on the second one at 125 percent as well.
    assert!(pages >= 3, "{pages}");
    let (wrong, _) = wrong_pages(font(640, 512), &SCREENS[..1]);
    assert_eq!(wrong, [Wrong::Cut].into());
    // Wider than a whole line on the least screen. A sign stands in its place then.
    let (wrong, _) = wrong_pages(font(0, 40_000), &SCREENS[..1]);
    assert_eq!(wrong, [Wrong::NoLetter].into());
}

/// In this font a letter that costs much stands closer to itself than to any other: the pair takes
/// away half of its width. Whoever forgets the pairs works out half of what a line takes.
#[test]
fn the_most_costly_line_is_worked_out_with_its_pairs() {
    let zigzag: [Dot; 5] = [
        (0, 0, true),
        (120, 700, true),
        (240, 0, true),
        (360, 700, true),
        (480, 20, true),
    ];
    let mut font = font_with(&[('M', contours(&[&zigzag]), 512)]);
    let glyph = u16::from(b'M' - b' ') + 1;
    let closer = pairs_by_list(&[(glyph, &[(glyph, -256)])]);
    *font.table(b"GPOS") = rules(*b"latn", &[(*b"kern", &[0])], &[rule(2, 0, &[closer])]);
    // Beside it only letters that cost less.
    let (worked_out, really) = most_costly_line(opened(&font), &[' ', '!', 'M']);
    assert!(really <= worked_out, "{really} {worked_out}");
    assert!(4 * really > 3 * worked_out, "{really} {worked_out}");
}
