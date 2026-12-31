//! What the engine with a font draws: signs and boxes, letters that reach past their place, and
//! texts at the engine's limits (TASKS item 445).
//!
//! At a scale of 100 a unit is a pixel. A letter is 8 pixels wide, and 64 of the font's units are
//! one pixel. A field's words lie in the columns 32 to 607, and their letters in 27 to 612. Its
//! first line begins in row 146, and its baseline is 18 pixels further down.

use core::ops::Range;

use intuence_typography as typography;
use made_fonts::Made;

use super::engines::{ACCENT, engine_of, font_with, rectangle};
use super::*;

/// It is shown as a sign, since nobody would see it.
const HIDDEN: &str = "\u{200B}";

/// A window that a test fills by itself, 640 by 400 pixels large.
struct Page<E: Engine + 'static> {
    window: Window<'static, E, 4>,
    engine: E,
    layer: MemoryLayer<'static>,
}

impl<E: Engine + 'static> Page<E> {
    fn new(engine: E) -> Self {
        let lines = kept(vec![E::Line::default(); 128]);
        let (drawn, shown) = (kept(vec![0; 256_000]), kept(vec![0; 256_000]));
        Self {
            window: Window::new(own!("Page"), Direction::LeftToRight, lines),
            engine,
            layer: MemoryLayer::new(drawn, shown, (640, 400), &US).unwrap(),
        }
    }

    /// Gives the controls their places, and draws them.
    fn open(&mut self) {
        let what = What::Size {
            width: 640,
            height: 400,
            scale: Scale::PLAIN,
        };
        let event = Event { time: 0, what };
        self.window.event(&mut self.engine, &event).unwrap();
        self.show();
    }

    fn show(&mut self) {
        self.window.show(&mut self.engine, &mut self.layer);
        let same = self.layer.drawn() == self.layer.shown();
        assert!(same, "something was drawn and not shown");
    }

    fn picture(&self) -> Vec<u32> {
        self.layer.shown().to_vec()
    }
}

/// The first and the last column in which two pictures of 640 columns differ, and the first and the
/// last row.
fn difference(one: &[u32], other: &[u32]) -> [usize; 4] {
    let pairs = one.iter().zip(other).enumerate();
    let places = pairs.filter(|(_, (one, other))| one != other);
    let places: Vec<_> = places.map(|(at, _)| (at % 640, at / 640)).collect();
    let columns = places.iter().map(|place| place.0);
    let rows = places.iter().map(|place| place.1);
    [
        columns.clone().min().expect("a difference"),
        columns.max().expect("a difference"),
        rows.clone().min().expect("a difference"),
        rows.max().expect("a difference"),
    ]
}

fn desk_with(font: &Made) -> Desk {
    Desk::with_engine(Toy::with_font(font), (640, 400), Scale::PLAIN, 4_096)
}

/// A line that is drawn by itself has the same pixels as in the whole page. The canvas ends inside
/// a letter on both sides.
#[test]
fn a_line_has_the_same_pixels_alone_and_in_the_page() {
    // At 110 percent the letters begin at a fraction of a pixel.
    for all in [100, 110, 125] {
        let scale = Scale::new(all, 100).unwrap();
        let view = View::new(200, 60, scale, Direction::LeftToRight);
        let mut engine = Toy::new(Script::Font);
        let text = Text::typed_in_lines("sun tan\nfun");
        let size = Length::units(16);
        let mut lines = Vec::new();
        engine.lay_out(text, 0, size, Length::units(100), &mut |line| {
            lines.push(line);
        });
        let row = |number: usize| Place {
            start: Length::units(9),
            top: Length::units(24).times(number),
            length: Length::units(100),
            height: Length::units(24),
        };
        let mut draw = |cut: Place, rows: Range<usize>| {
            let mut pixels = vec![GROUND; 200 * 60];
            let mut picture = Picture::new(&mut pixels, 200, 60).unwrap();
            let mut canvas = Canvas::new(&mut picture, view, cut);
            for number in rows {
                let line = &lines[number];
                engine.draw(text, size, line, row(number), INK, &mut canvas);
            }
            pixels
        };
        let page = draw(view.whole(), 0..2);
        let cut = Place {
            start: Length::units(12),
            length: Length::units(17),
            ..row(1)
        };
        let alone = draw(cut, 1..2);
        let cut = view.pixels(cut);
        let mut inked = 0;
        for (at, (page, alone)) in (0..).zip(page.iter().zip(&alone)) {
            let (x, y) = (at % 200, at / 200);
            let inside = (cut.x..cut.x + cut.w).contains(&x) && (cut.y..cut.y + cut.h).contains(&y);
            let expected = if inside { *page } else { GROUND };
            assert_eq!(*alone, expected, "{all} {x} {y}");
            inked += u32::from(expected != GROUND);
        }
        assert!(inked > 20, "{all} {inked}");
    }
}

/// f and j fill the 5 pixels beside a field's words, and F and J the 8 beside a label's.
fn reaching_letters() -> Made {
    font_with(&[
        ('f', rectangle([0, 0], [832, 400]), 512),
        ('j', rectangle([-320, 0], [832, 400]), 512),
        ('F', rectangle([0, 0], [1_024, 400]), 512),
        ('J', rectangle([-512, 0], [1_024, 400]), 512),
    ])
}

/// Letters may reach out of a field's words on both sides. When they are moved or removed, no pixel
/// of them stays.
#[test]
fn what_reaches_out_of_a_fields_words_leaves_nothing_behind() {
    let mut desk = desk_with(&reaching_letters());
    let empty = desk.picture();
    let long = "j".to_owned() + &"m".repeat(70) + "f";
    desk.put(0, &long).unwrap();
    // The lowest row of the letters. Without the keyboard, only column 24 has the field's line.
    desk.other(What::KeyboardLost);
    for (x, colour) in [(26, GROUND), (27, INK), (612, INK), (613, GROUND)] {
        assert_eq!(desk.pixel(x, 146 + 17), colour, "{x}");
    }
    desk.other(What::KeyboardGained);
    desk.put(0, "").unwrap();
    assert!(desk.picture() == empty);

    // Lines with such letters and lines without, until four are out of view, and all the way back.
    let mut ends = Vec::new();
    for line in [long.as_str(), "m"].into_iter().cycle().take(10) {
        for words in [line, "\n"] {
            let end = desk.words().len();
            desk.put(end, words).unwrap();
            assert!(desk.same_drawn_anew(), "{end}");
            ends.push(end);
        }
    }
    assert_eq!(desk.window.lines_above(desk.field), Ok(4));
    while let Some(end) = ends.pop() {
        desk.put(end, "").unwrap();
        assert!(desk.same_drawn_anew(), "back to {end}");
    }
    assert!(desk.picture() == empty);
}

/// The same for a label. Its words lie in the columns 24 to 615.
#[test]
fn what_reaches_out_of_a_labels_words_leaves_nothing_behind() {
    let mut page = Page::new(Toy::with_font(&reaching_letters()));
    let long = own!("JmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmF");
    let status = page.window.add_status(&[long]).unwrap();
    page.open();
    let empty = page.picture();
    page.window.status(status, 0, true).unwrap();
    page.show();
    let full = page.picture();
    for (x, colour) in [(15, GROUND), (16, INK), (623, INK), (624, GROUND)] {
        assert_eq!(full[(24 + 17) * 640 + x], colour, "{x}");
    }
    page.window.status(status, 0, false).unwrap();
    page.show();
    assert!(page.picture() == empty);
}

/// No pixel of a letter is outside its line or outside its control. Each W is 59 pixels wide, and
/// higher and lower than its line. So is each accent but for its lower edge: it begins half a pixel
/// below the line's upper edge, and all 63 lie over each other.
#[test]
fn no_letter_leaves_its_line_or_its_control() {
    let font = font_with(&[
        ('W', rectangle([-1_900, -900], [3_800, 2_800]), 512),
        (ACCENT, rectangle([-1_900, 1_120], [3_800, 900]), 0),
    ]);
    let wide = "W".to_owned() + &"m".repeat(70) + "W";
    let pile = "m".to_owned() + &ACCENT.to_string().repeat(63);
    for (words, expected) in [
        (wide, [27, 612, 170, 193]),
        // The accents begin 8 pixels behind the letter, and end 29.7 to the right of that. The
        // letter ends on the baseline.
        (pile, [27, 69, 170, 187]),
    ] {
        let mut desk = desk_with(&font);
        desk.keys("m\n");
        desk.other(What::KeyboardLost);
        let before = desk.picture();
        desk.put(2, &words).unwrap();
        assert_eq!(difference(&before, &desk.picture()), expected);
    }

    let picture = |middle: Own| {
        let mut page = Page::new(Toy::with_font(&font));
        for words in [own!("m"), middle, own!("m")] {
            page.window.add_label(words, LabelKind::Text).unwrap();
        }
        page.open();
        page.picture()
    };
    let wide = own!("WmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmW");
    let changed = difference(&picture(own!("m")), &picture(wide));
    assert_eq!(changed, [16, 623, 56, 79]);
}

/// A sign is a filled block, and a character that the font lacks is an empty frame. Here are two of
/// each, side by side. The places are worked out by hand.
#[test]
fn a_sign_is_filled_and_a_box_is_empty() {
    // In pixels: how wide and how tall both are, the gap on each side, and how thick a box's line
    // is.
    for (all, [width, tall, gap, thick]) in [
        (100, [6, 11, 1, 1]),
        (125, [8, 14, 1, 1]),
        (150, [8, 17, 2, 2]),
        (200, [12, 22, 2, 2]),
    ] {
        let pixels = |units: usize| (units * all + 50) / 100;
        let size = (640 * all as i32 / 100, 400 * all as i32 / 100);
        let scale = Scale::new(all as u16, 100).unwrap();
        let mut desk = Desk::with(Script::Font, size, scale, 64);
        desk.other(What::KeyboardLost);
        desk.put(0, &(HIDDEN.repeat(2) + "€€")).unwrap();

        let baseline = pixels(146) + (18 * all).div_ceil(100);
        let ink = |x: usize, y: usize| {
            (0..4).any(|number| {
                let left = pixels(32) + pixels(8) * number + gap;
                let inside = |edge: usize| {
                    (left + edge..left + width - edge).contains(&x)
                        && (baseline - tall + edge..baseline - edge).contains(&y)
                };
                inside(0) && (number < 2 || !inside(thick))
            })
        };
        for y in pixels(146)..pixels(170) {
            for x in pixels(27)..pixels(613) {
                let expected = if ink(x, y) { INK } else { GROUND };
                assert_eq!(desk.pixel(x, y), expected, "{all} {x} {y}");
            }
        }
    }
}

/// Something of a sign can be seen however small it is. The gaps go first, and then the sign is as
/// wide and as tall as it can be, in whole pixels.
#[test]
fn something_of_a_sign_always_stays() {
    let mut engine = Toy::new(Script::Font);
    let text = Text::typed_in_lines(HIDDEN);
    let view = View::new(20, 20, Scale::PLAIN, Direction::LeftToRight);
    for (size, expected) in [(1, 1), (2, 1), (3, 4), (4, 6)] {
        let size = Length::units(size);
        let mut lines = Vec::new();
        engine.lay_out(text, 0, size, Length::units(20), &mut |line| {
            lines.push(line);
        });
        let mut pixels = vec![GROUND; 400];
        let mut picture = Picture::new(&mut pixels, 20, 20).unwrap();
        let mut canvas = Canvas::new(&mut picture, view, view.whole());
        engine.draw(text, size, &lines[0], view.whole(), INK, &mut canvas);
        let inked = pixels.iter().filter(|pixel| **pixel == INK).count();
        assert_eq!(inked, expected, "{size:?}");
    }
}

/// A letter that is half a pixel wide, and whose drawing ends too early. Its box has one column,
/// and a line is two pixels thick there.
#[test]
fn the_box_of_a_narrow_letter_stays_in_its_place() {
    let mut broken = rectangle([0, 0], [100, 100]);
    broken.truncate(broken.len() - 3);
    let engine = Toy::with_font(&font_with(&[('i', broken, 16)]));
    let scale = Scale::new(200, 100).unwrap();
    let mut desk = Desk::with_engine(engine, (1_280, 800), scale, 64);
    desk.other(What::KeyboardLost);
    desk.put(0, "i").unwrap();
    let inked = |x: &usize| (292..340).any(|y| desk.pixel(*x, y) != GROUND);
    let columns: Vec<usize> = (54..1_226).filter(inked).collect();
    assert_eq!(columns, [64]);
}

/// A label's lines break by the room of its words, and not by its box, which is larger. The words
/// have 592 units, and the box has 608. These need 600 in one line.
#[test]
fn a_label_breaks_its_lines_by_the_place_of_its_words() {
    for script in Script::Plain.alike() {
        let mut page = Page::new(Toy::new(*script));
        let first =
            own!("mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm mmmmmmmmmmmmmm");
        for words in [first, own!("m")] {
            page.window.add_label(words, LabelKind::Text).unwrap();
        }
        page.open();
        let drawn = page.engine.drawn.iter().map(|line| line.0.len());
        assert_eq!(drawn.collect::<Vec<_>>(), [61, 14, 1], "{script:?}");
        let heights = page.window.children().map(|node| node.place.height);
        let expected = [48, 24].map(Length::units);
        assert_eq!(heights.collect::<Vec<_>>(), expected, "{script:?}");
    }
}

/// No sign stands at the end of a line. The line feed belongs to the first line, and nothing is
/// shown for it.
#[test]
fn the_end_of_a_line_has_no_sign() {
    let mut desk = Desk::new(Script::Font);
    desk.other(What::KeyboardLost);
    desk.put(0, "m").unwrap();
    let one = desk.picture();
    desk.put(1, "\n").unwrap();
    assert_eq!(desk.words(), "m\n");
    assert!(desk.picture() == one);
}

type Small = FontEngine<'static, 8>;

fn small_memory(bytes: usize) -> FieldMemory<'static, typography::Line> {
    FieldMemory {
        words: kept(vec![0; bytes]),
        lines: kept(vec![typography::Line::default(); bytes + 1]),
    }
}

/// No text that is let in can vanish. These are a label, a text of a status label and a field, each
/// with as many bytes as the engine has places, and with one less.
#[test]
fn every_text_that_is_let_in_is_drawn_to_its_end() {
    for words in [own!("mmmmmmm"), own!("mmmmmmmm")] {
        let count = words.words().len();
        let mut page = Page::<Small>::new(engine_of(&font_with(&[])));
        let label = page.window.add_label(words, LabelKind::Text).unwrap();
        let status = page.window.add_status(&[own!("m"), words]).unwrap();
        let memory = small_memory(count);
        let field = page
            .window
            .add_field(FieldKind::ManyLines, label, None, memory);
        field.unwrap();
        page.window.status(status, 1, true).unwrap();
        page.open();
        let is_field = |node: &Node<'_>| node.role == Role::TextField;
        let number = page.window.children().find(is_field).unwrap().number;
        let typed = replace(0, 0, words.words());
        page.window.act(&mut page.engine, number, typed).unwrap();
        page.show();

        let picture = page.picture();
        let mut places = Vec::new();
        for node in page.window.children() {
            // A field's words begin 8 units inside its box, and a label's 8 behind its start.
            let edge = if is_field(&node) { 8 } else { 0 };
            let top = node.place.top.in_parts() as usize / 64 + edge;
            let start = node.place.start.in_parts() as usize / 64 + 8;
            let inked = |x: &usize| (top..top + 24).any(|y| picture[y * 640 + x] != GROUND);
            let last = (27..613).filter(inked).max();
            // The last column of a letter's 8 stays empty.
            assert_eq!(last, Some(start + 8 * count - 2), "{count} {:?}", node.role);
            places.push(node.place);
        }
        assert_eq!(places.len(), 3);
    }
}

/// With one byte more a text is refused, and before anything is laid out: the window doesn't even
/// know its engine's value yet.
#[test]
fn a_text_with_one_byte_too_many_is_refused() {
    let mut page = Page::<Small>::new(engine_of(&font_with(&[])));
    let label = page.window.add_label(own!("m"), LabelKind::Text).unwrap();
    let long = own!("mmmmmmmmm");
    assert_eq!(
        page.window.add_label(long, LabelKind::Text),
        Err(Refused::NoRoom)
    );
    let texts = [own!("m"), long];
    assert_eq!(page.window.add_status(&texts), Err(Refused::NoRoom));
    let memory = small_memory(9);
    let field = page
        .window
        .add_field(FieldKind::ManyLines, label, None, memory);
    assert_eq!(field, Err(Refused::NoRoom));

    // More places than the engine can use are none more.
    assert_eq!(Small::MOST_BYTES, 8);
    let most = <FontEngine<'static, 70_000> as Engine>::MOST_BYTES;
    assert_eq!(most, typography::MAX_BYTES);
}

/// No window lets any of these through. If one ever does, nothing stops, and no letter is removed.
#[test]
fn what_the_engine_refuses_stops_nothing() {
    let mut engine: Small = engine_of(&font_with(&[]));
    let size = Length::units(16);
    let long = "m".repeat(typography::MAX_BYTES + 1);
    for (words, expected) in [
        ("12\n12345", &[0, 3][..]),
        ("123456789", &[0]),
        ("12\n123456789", &[0]),
        (&*long, &[0]),
    ] {
        let mut starts = Vec::new();
        let text = Text::typed_in_lines(words);
        engine.lay_out(text, 0, size, Length::units(100), &mut |line| {
            starts.push(Small::starts_at(&line));
        });
        assert_eq!(starts, expected, "{} bytes", words.len());
    }
    let text = Text::typed_in_lines(&long);
    let position = Position {
        at: 5,
        side: Side::After,
    };
    let line = [typography::Line::default()];
    assert!(engine.find(text, size, &line, position) == Caret::default());
    assert_eq!(engine.letter_start(text, 5), long.len());
    assert_eq!(engine.before(text, 5), 5);

    let view = View::new(80, 80, Scale::PLAIN, Direction::LeftToRight);
    let text = Text::typed_in_lines("m");
    for (size, expected) in [(64, true), (65, false)] {
        let size = Length::units(size);
        let mut lines = Vec::new();
        engine.lay_out(text, 0, size, size, &mut |line| lines.push(line));
        let mut pixels = vec![GROUND; 6_400];
        let mut picture = Picture::new(&mut pixels, 80, 80).unwrap();
        let mut canvas = Canvas::new(&mut picture, view, view.whole());
        engine.draw(text, size, &lines[0], view.whole(), INK, &mut canvas);
        assert_eq!(pixels.contains(&INK), expected, "{size:?}");
    }
}
