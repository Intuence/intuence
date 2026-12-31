//! The tests of drawing a line. Each uses the font's real reader and the real filler, on small
//! fonts that are made up here, and every place and shade is worked out by hand.
//!
//! Most of them draw letters of 10 pixels. Then a pixel is 100 of the font's units, a line's
//! baseline is 9 pixels below its top, and a sign or a frame is 7 pixels tall.

use made_fonts::{Drawing, Made, Part, accents, contours, parts, rule, rules, segments, square};

use super::*;
use crate::Room;
use crate::chars::reads;

/// Accents. All fonts here but one have no rules for them. So each stands behind its letter, where
/// the next letter would begin.
const ACUTE: char = '\u{301}';
const GRAVE: char = '\u{300}';
const ROOF: char = '\u{302}';

/// A hidden character: it is shown as a sign.
const HIDDEN: char = '\u{200B}';
/// It takes the next character into its letter, and these fonts lack it, so it is a box there.
const NUMBER_SIGN: char = '\u{600}';

/// Letters of 10 pixels.
const TEN: PixelSize = PixelSize::new(10, 1).unwrap();
/// The largest letters. A pixel is 15.625 units.
const LARGEST: PixelSize = PixelSize::new(PixelSize::MOST, 1).unwrap();

const PLACE: LinePlace = LinePlace {
    left: 3,
    top: 5,
    rows: 12,
};
/// For the largest letters: the baseline is 58 pixels below its top.
const TALL_PLACE: LinePlace = LinePlace { rows: 200, ..PLACE };

/// What was handed out: left, top, width and height, and the shades.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Got {
    Shades([i32; 4], Vec<u8>),
    Sign([i32; 4]),
    Frame([i32; 4]),
}

fn got(drawn: Drawn<'_>) -> Got {
    let sides = |pixels: PixelBox| [pixels.left, pixels.top, pixels.width, pixels.height];
    match drawn {
        Drawn::Shades(pixels, shades) => Got::Shades(sides(pixels), shades.to_vec()),
        Drawn::Sign(pixels) => Got::Sign(sides(pixels)),
        Drawn::Frame(pixels) => Got::Frame(sides(pixels)),
    }
}

/// A picture in which each row has these shades.
fn rows(left: i32, top: i32, height: i32, row: &[u8]) -> Got {
    let width = i32::try_from(row.len()).expect("a short row");
    let shades = row.repeat(usize::try_from(height).expect("some rows"));
    Got::Shades([left, top, width, height], shades)
}

/// A font of these characters, in order, each with its drawing and its width. The size of its
/// letters is 1,000 of its units. It asks for 900 above the baseline, 250 below, and 40 between.
fn font_of(letters: &[(char, Vec<u8>, u16)]) -> Made {
    let drawing = |bytes: Vec<u8>, width| Drawing {
        // The reader moves a drawing until its left side stands at this edge. A drawing says in its
        // second number where that side is, so here each one stays where its points are.
        edge: bytes
            .get(2..4)
            .map_or(0, |left| i16::from_be_bytes([left[0], left[1]])),
        bytes,
        width,
    };
    let mut drawings = vec![drawing(square(50, 0, 400), 500)];
    drawings.extend(
        letters
            .iter()
            .map(|letter| drawing(letter.1.clone(), letter.2)),
    );
    let characters: Vec<(char, u16)> = letters.iter().map(|letter| letter.0).zip(1..).collect();
    Made::new(&drawings, segments(&characters), false)
}

/// A rectangle that goes around as `square` does.
fn rectangle(left: i16, low: i16, right: i16, high: i16) -> Vec<u8> {
    contours(&[&corner_dots(left, low, right, high)])
}

fn corner_dots(left: i16, low: i16, right: i16, high: i16) -> [made_fonts::Dot; 4] {
    [
        (left, low, true),
        (left, high, true),
        (right, high, true),
        (right, low, true),
    ]
}

/// Bars that stand side by side. The steps for a line that crosses them grow by the square of their
/// number, so a few of them make a letter that costs much.
fn bars(count: i16, low: i16, high: i16) -> Vec<u8> {
    let bars: Vec<_> = (0..count)
        .map(|bar| corner_dots(20 * bar, low, 20 * bar + 10, high))
        .collect();
    let bars: Vec<&[made_fonts::Dot]> = bars.iter().map(|bar| bar.as_slice()).collect();
    contours(&bars)
}

/// A drawing whose points end too early.
fn broken() -> Vec<u8> {
    let mut bytes = square(0, 500, 100);
    bytes.truncate(bytes.len() - 3);
    bytes
}

/// Lays `words` out in lines that are never too long, and gives `work` the layout and the lines.
fn with_lines<T>(
    made: &Made,
    words: Words<'_>,
    work: impl FnOnce(&mut Layout<'_>, &[Line]) -> T,
) -> T {
    let file = made.write();
    let font = Font::open(&file).expect("a good font");
    let mut places = Room::<5_000>::EMPTY;
    let mut layout = Layout::new(font, &mut places);
    let mut lines = Vec::new();
    layout
        .lay_out(words, 0, 64, i32::MAX, &mut |line| lines.push(line))
        .expect("room");
    work(&mut layout, &lines)
}

/// The lines of `words`, each drawn after the other, in `size` at `place`, and all the steps.
fn draw_lines(
    room: &mut DrawingRoom,
    made: &Made,
    words: Words<'_>,
    size: PixelSize,
    place: LinePlace,
) -> (Vec<Vec<Got>>, u64) {
    with_lines(made, words, |layout, lines| {
        let mut pen = Pen::new(room);
        let mut drawn = Vec::new();
        for line in lines {
            let mut all = Vec::new();
            pen.draw(layout, words, line, size, place, &mut |drawn| {
                all.push(got(drawn));
            })
            .expect("room");
            drawn.push(all);
        }
        (drawn, pen.steps_since())
    })
}

fn draw(made: &Made, text: &str, size: PixelSize, place: LinePlace) -> (Vec<Got>, u64) {
    let mut room = Box::new(DrawingRoom::EMPTY);
    let words = Words::new(text.as_bytes());
    let (mut lines, steps) = draw_lines(&mut room, made, words, size, place);
    assert_eq!(lines.len(), 1);
    (lines.remove(0), steps)
}

/// One line with letters of 10 pixels.
fn ten(made: &Made, text: &str) -> Vec<Got> {
    draw(made, text, TEN, PLACE).0
}

/// The shade of a pixel says how much of it is covered. These are squares of 4 by 4 pixels, at each
/// quarter of a pixel.
#[test]
fn a_square_has_the_shades_worked_out_by_hand() {
    for (width, left, row) in [
        (400, 7, &[255, 255, 255, 255][..]),
        (425, 7, &[191, 255, 255, 255, 64]),
        (450, 7, &[128, 255, 255, 255, 128]),
        (475, 7, &[64, 255, 255, 255, 191]),
    ] {
        let font = font_of(&[('a', square(0, 0, 400), width)]);
        let first = rows(3, 10, 4, &[255; 4]);
        assert_eq!(ten(&font, "aa"), [first, rows(left, 10, 4, row)], "{width}");
    }
}

/// No rounding adds up along a line. The letters begin at 0, 4.3, 8.6 and 12.9 pixels. The nearest
/// quarters are 0, 4.25, 8.5 and 13. If each distance were rounded first, the last one would stand
/// at 12.75.
#[test]
fn a_place_is_rounded_once_and_never_added_up() {
    let font = font_of(&[('a', square(0, 0, 400), 430)]);
    let expected = [
        rows(3, 10, 4, &[255; 4]),
        rows(7, 10, 4, &[191, 255, 255, 255, 64]),
        rows(11, 10, 4, &[128, 255, 255, 255, 128]),
        rows(16, 10, 4, &[255; 4]),
    ];
    assert_eq!(ten(&font, "aaaa"), expected);
}

/// A font can move an accent upwards and downwards as well, and there too it goes to the nearest
/// quarter. This one belongs 1.3 pixels to the right of its letter's place, and 0.3 below its own
/// height. That makes 1.25 and 0.25, so it reaches from 4.75 to 5.75 pixels above the baseline.
#[test]
fn an_accent_stands_at_the_nearest_quarter_both_ways() {
    let mut font = font_of(&[
        ('e', square(0, 0, 400), 440),
        (ACUTE, square(0, 500, 100), 0),
    ]);
    // The accent's point (50, 500) belongs on the letter's point (180, 470).
    let on_letters = accents(&[(2, 0, 50, 500)], &[(1, &[Some((180, 470))])], 1);
    *font.table(b"GPOS") = rules(*b"latn", &[(*b"mark", &[0])], &[rule(4, 0, &[on_letters])]);
    let mut shades = vec![0, 143, 48, 0];
    shades.extend([0, 48, 16, 0]);
    shades.extend([255; 4 * 4]);
    let text = format!("e{ACUTE}");
    assert_eq!(ten(&font, &text), [Got::Shades([3, 8, 4, 6], shades)]);
}

/// A letter that costs more than its steps is a box, and the letters beside it are drawn where they
/// always stand.
#[test]
fn a_letter_past_its_steps_is_a_box_in_its_own_place() {
    let with = |count| {
        font_of(&[
            ('X', bars(count, 0, 700), 300),
            ('a', square(0, 0, 400), 430),
        ])
    };
    let (cheap, few) = draw(&with(1), "aXa", LARGEST, TALL_PLACE);
    let (costly, steps) = draw(&with(12), "aXa", LARGEST, TALL_PLACE);
    assert!(cheap.iter().all(|one| matches!(one, Got::Shades(..))));
    // The letter's place goes from 27.52 to 46.72 pixels, so from 28 to 47, with a gap of 4 on each
    // side. It is 44.8 pixels tall, so 45, and stands on the baseline.
    let expected = [
        cheap[0].clone(),
        Got::Frame([3 + 32, 5 + 58 - 45, 11, 45]),
        cheap[2].clone(),
    ];
    assert_eq!(costly, expected);
    // It took all that a letter has and no more, and the other two took what they always take.
    let most = u64::from(LETTER_STEPS);
    assert!(steps > most && steps < most + few, "{steps} and {few}");
}

/// If the drawing of its accent is flawed, or costs too much, the whole letter is a box. If the
/// letter holds a sign, it is one sign instead.
#[test]
fn a_letter_that_cannot_be_drawn_whole_is_one_box_or_one_sign() {
    for accent in [broken(), bars(24, 0, 700)] {
        let font = font_of(&[
            ('e', square(0, 0, 400), 440),
            ('o', square(0, 0, 400), 440),
            (ACUTE, accent, 0),
        ]);
        // 4 pixels leave 2 between the gaps, so the box has none.
        let next = ten(&font, "eo").remove(1);
        let text = format!("e{ACUTE}o");
        assert_eq!(ten(&font, &text), [Got::Frame([3, 7, 4, 7]), next]);

        let sign = Got::Sign([4, 7, 3, 7]);
        let text = format!("{HIDDEN}{ACUTE}");
        assert_eq!(ten(&font, &text), core::slice::from_ref(&sign));

        // The letter is 10 pixels wide: a box, a sign, and an accent without a width.
        let text = format!("{NUMBER_SIGN}{HIDDEN}{ACUTE}o");
        assert_eq!(ten(&font, &text), [sign, rows(13, 10, 4, &[255; 4])]);
    }
}

/// A character that the font lacks has a box of its own, and the rest of its letter is drawn. So is
/// an accent that stands on a sign.
#[test]
fn a_missing_character_takes_nothing_from_its_letter() {
    let font = font_of(&[
        ('e', square(0, 0, 400), 440),
        (ACUTE, square(-300, 500, 100), 0),
    ]);
    let square = rows(8, 10, 4, &[255; 4]);
    let text = format!("{NUMBER_SIGN}e");
    assert_eq!(ten(&font, &text), [square, Got::Frame([4, 7, 3, 7])]);
    let accent = rows(5, 8, 1, &[255]);
    let text = format!("{HIDDEN}{ACUTE}");
    assert_eq!(ten(&font, &text), [accent, Got::Sign([4, 7, 3, 7])]);
}

/// A letter without an area is a box, and so is one that lies wholly above its line. If only its
/// accent lies there, the accent is cut away and the letter stays.
#[test]
fn no_letter_shows_nothing_at_all() {
    let flat = |points: [(i16, i16); 3]| contours(&[&points.map(|(x, y)| (x, y, true))]);
    let font = font_of(&[
        (' ', Vec::new(), 250),
        // Three points on one line, slanted and flat: these two have no area.
        ('/', flat([(0, 0), (400, 400), (200, 200)]), 400),
        ('_', flat([(0, 0), (400, 0), (200, 0)]), 400),
        ('e', square(0, 0, 400), 400),
        // Above the line's first row, which begins at 900.
        ('h', square(0, 1_000, 100), 400),
        // Made of the space alone.
        ('p', parts(&[Part::moved(1, 0, 0)]), 400),
        (ACUTE, square(-300, 1_000, 100), 0),
    ]);
    for letter in ["/", "_", "h", "p"] {
        assert_eq!(ten(&font, letter), [Got::Frame([3, 7, 4, 7])], "{letter}");
    }
    // The accent alone is cut away. The picture still begins at the line's first row.
    let mut shades = vec![0; 5 * 4];
    shades.extend([255; 4 * 4]);
    let text = format!("e{ACUTE}");
    assert_eq!(ten(&font, &text), [Got::Shades([3, 5, 4, 9], shades)]);
}

/// No letter reaches above its line or below it. In a line without a row, and only there, a letter
/// shows nothing at all. It is handed out all the same.
#[test]
fn a_letter_never_leaves_the_rows_of_its_line() {
    let font = font_of(&[('a', square(0, 0, 400), 430)]);
    for (few, height) in [(1, 1), (0, 0), (-1, 0), (i32::MIN, 0)] {
        let place = LinePlace { rows: few, ..PLACE };
        let (all, _) = draw(&font, "a", TEN, place);
        assert_eq!(all, [Got::Frame([3, 5, 4, height])], "{few} rows");
    }
}

/// Past the steps of its line every letter is a box, a cheap one too. They are the same ones each
/// time, and the next line is whole.
#[test]
fn past_a_lines_steps_every_letter_is_a_box() {
    let font = font_of(&[('X', bars(4, 0, 700), 300), ('a', square(0, 0, 400), 430)]);
    let many = LINE_STEPS / 10_000;
    let text = "X".repeat(many as usize) + "a\na";
    let mut room = Box::new(DrawingRoom::EMPTY);
    let mut draw = || {
        let words = Words::in_many_lines(text.as_bytes());
        draw_lines(&mut room, &font, words, LARGEST, TALL_PLACE).0
    };
    let lines = draw();
    let [first, second] = &lines[..] else {
        panic!("two lines");
    };
    let drawn = |one: &Got| matches!(one, Got::Shades(..));
    let whole = first.iter().take_while(|one| drawn(one)).count();
    assert_eq!(first.len(), many as usize + 1);
    assert!((1..many as usize).contains(&whole), "{whole}");
    // The last one costs next to nothing.
    assert!(!first[whole..].iter().any(drawn));
    assert!(second.iter().all(drawn));
    assert_eq!(second.len(), 1);
    assert_eq!(draw(), lines);
}

/// What a line costs to draw grows with its length, and not with the square of it.
#[test]
fn twice_the_text_takes_about_twice_the_steps() {
    let font = font_of(&[
        ('e', square(0, 0, 400), 440),
        (ACUTE, square(-300, 500, 100), 0),
    ]);
    let [once, twice] = [200, 400].map(|letters| {
        let text = format!("e{ACUTE}").repeat(letters);
        let words = Words::new(text.as_bytes());
        let mut room = Box::new(DrawingRoom::EMPTY);
        with_lines(&font, words, |layout, lines| {
            let mut pen = Pen::new(&mut room);
            // Laying out is not counted here. It has a test of its own.
            let (read, bytes) = reads::during(|| {
                pen.draw(layout, words, &lines[0], TEN, PLACE, &mut |_| ())
                    .expect("room");
            });
            (pen.steps_since(), read, bytes)
        })
    });
    assert!(twice.0 <= 2 * once.0 + 100, "{once:?} and {twice:?}");
    assert!(twice.1 <= 2 * once.1 + 100, "{once:?} and {twice:?}");
    assert!(twice.2 <= 2 * once.2 + 100, "{once:?} and {twice:?}");
    // 400 letters of two characters, and each is read twelve times at most.
    assert!(twice.1 <= 12 * 800, "{twice:?}");
}

/// Each of these pairs gives the picture of one drawing. Where the drawings lie over each other, a
/// pixel that they half cover has half a shade, and not two halves. Where they touch in the middle
/// of a pixel, it has a whole one.
#[test]
fn what_lies_over_each_other_counts_once() {
    let font = font_of(&[
        // 0 to 4.5 pixels, 2.5 to 4.5, and 0 to 8.5.
        ('b', rectangle(0, 0, 450, 400), 400),
        ('s', rectangle(250, 100, 450, 300), 400),
        ('w', rectangle(0, 0, 850, 400), 400),
        // Behind a letter of 4 pixels: 0 to 4.5, 2.5 to 4.5, and 4.5 to 8.5.
        (GRAVE, rectangle(-400, 0, 50, 400), 0),
        (ACUTE, rectangle(-150, 100, 50, 300), 0),
        (ROOF, rectangle(50, 0, 450, 400), 0),
    ]);
    let alone = [rows(3, 10, 4, &[255, 255, 255, 255, 128])];
    assert_eq!(ten(&font, "b"), alone);
    assert_eq!(ten(&font, &format!("b{ACUTE}")), alone);
    assert_eq!(ten(&font, &format!("s{GRAVE}")), alone);
    let wide = [rows(
        3,
        10,
        4,
        &[255, 255, 255, 255, 255, 255, 255, 255, 128],
    )];
    assert_eq!(ten(&font, "w"), wide);
    assert_eq!(ten(&font, &format!("b{ROOF}")), wide);
}

/// An ordinary space has nothing to draw and takes no step, however many of them there are. A space
/// with an accent does.
#[test]
fn a_space_alone_draws_nothing_and_costs_nothing() {
    let font = font_of(&[
        // If anybody drew it, it would show.
        (' ', square(0, 0, 200), 250),
        ('a', square(0, 0, 400), 430),
        (ACUTE, square(-200, 500, 100), 0),
    ]);
    let steps = |text: &str| draw(&font, text, TEN, PLACE);
    let (two, cost) = steps("aa");
    // Four spaces are 10 pixels wide, so the second letter lies on its pixels as before.
    let (apart, same) = steps("a    a");
    assert_eq!((two.len(), apart.len()), (2, 2));
    assert_eq!((&two[0], cost), (&apart[0], same));
    assert_eq!(apart[1], rows(17, 10, 4, &[191, 255, 255, 255, 64]));

    let (one, cost) = steps("a");
    let behind = steps(&format!("a{}", " ".repeat(4_000)));
    assert_eq!(behind, (one, cost));

    // Its place is at 2.5 pixels, and the accent begins 2 to the left of that.
    let (accent, cost) = steps(&format!(" {ACUTE}"));
    assert_eq!(accent, [rows(3, 8, 1, &[128, 128])]);
    assert!(cost > 0);
}

/// A picture begins where the first of its shades is. That can be to the left of the letter's
/// place, and to the left of its first drawing.
#[test]
fn a_picture_begins_where_the_drawing_begins() {
    let font = font_of(&[
        ('e', square(0, 0, 400), 400),
        ('l', square(-200, 0, 400), 400),
        (ACUTE, square(-700, 0, 400), 0),
    ]);
    assert_eq!(ten(&font, "l"), [rows(1, 10, 4, &[255; 4])]);
    // From 3 to the left of the letter's place up to 1 to the right of it, and the letter itself.
    let text = format!("e{ACUTE}");
    assert_eq!(ten(&font, &text), [rows(0, 10, 4, &[255; 7])]);
}

/// A picture is rounded outwards on each side. The first of these begins 2.5 pixels to the left of
/// its place, and the second is 4.5 pixels tall.
#[test]
fn a_pixel_that_is_half_covered_is_in_the_picture() {
    let font = font_of(&[
        ('f', square(-250, 0, 400), 400),
        ('t', rectangle(0, 0, 400, 450), 400),
    ]);
    let wide = rows(0, 10, 4, &[128, 255, 255, 255, 128]);
    assert_eq!(ten(&font, "f"), [wide]);
    let mut shades = vec![128; 4];
    shades.extend([255; 4 * 4]);
    assert_eq!(ten(&font, "t"), [Got::Shades([3, 9, 4, 5], shades)]);
}

/// A letter of 192 columns is drawn, and so is one of 128 rows. With one more of either it isn't.
#[test]
fn a_letter_has_room_for_192_by_128_pixels() {
    for (letter, sides) in [
        (rectangle(0, 0, 3_000, 125), Some([192, 8])),
        (rectangle(0, 0, 3_001, 125), None),
        (rectangle(0, -1_125, 125, 875), Some([8, 128])),
        (rectangle(0, -1_126, 125, 875), None),
    ] {
        let font = font_of(&[('W', letter, 500)]);
        let (all, _) = draw(&font, "W", LARGEST, TALL_PLACE);
        let [one] = &all[..] else {
            panic!("one letter");
        };
        let found = match one {
            Got::Shades([_, _, width, height], _) => Some([*width, *height]),
            _ => None,
        };
        assert_eq!(found, sides);
    }
}

/// A letter of two drawings is read twice, and both readings count. The letter with an accent looks
/// just like the one drawing `B`, so filling it costs the same.
#[test]
fn both_readings_of_a_letter_are_paid_for() {
    let both = contours(&[
        &corner_dots(0, 0, 400, 400),
        &corner_dots(100, 500, 200, 600),
    ]);
    let made = font_of(&[
        ('B', both, 400),
        ('e', square(0, 0, 400), 400),
        (ACUTE, square(-300, 500, 100), 0),
    ]);
    let file = made.write();
    let font = Font::open(&file).expect("a good font");
    let reading = |character| {
        let mut points = vec![Spot::EMPTY; MAX_POINTS];
        let mut steps = 1_000;
        let glyph = font.glyph(character).expect("one of its characters");
        let read = font.outline(glyph, &mut points, &mut steps);
        assert!(read.is_ok());
        1_000 - steps
    };
    let text = format!("e{ACUTE}");
    let (one, alone) = draw(&made, "B", TEN, PLACE);
    let (two, taken) = draw(&made, &text, TEN, PLACE);
    assert_eq!(one, two);
    let filling = alone - u64::from(reading('B'));
    let read = u64::from(reading('e') + reading(ACUTE));
    assert_eq!(taken, 2 * read + filling);

    // With just as many steps it is drawn, and with one less it is a box.
    let taken = u32::try_from(taken).expect("a small letter");
    for (steps, left, drawn) in [
        (taken, 0, true),
        (taken - 1, 0, false),
        (taken + 7, 7, true),
    ] {
        let (all, after) = with_steps(&made, &text, steps);
        assert_eq!(after, left);
        assert_eq!(all.len(), 1);
        assert_eq!(matches!(all[0], Got::Shades(..)), drawn, "{steps}");
    }
}

/// The first letter of `text`, drawn with `steps` left in its line, and what is left then.
fn with_steps(made: &Made, text: &str, mut steps: u32) -> (Vec<Got>, u32) {
    let words = Words::new(text.as_bytes());
    let mut room = Box::new(DrawingRoom::EMPTY);
    let mut all = Vec::new();
    with_lines(made, words, |layout, lines| {
        let font = layout.0.face;
        let grid = Grid::new(&font, TEN, PLACE);
        let set = layout.0.set_again(words, &lines[0], lines[0].shown_bytes());
        let letter = set.expect("room").0.next().expect("a letter");
        let mut each = |drawn: Drawn<'_>| all.push(got(drawn));
        draw_letter(&mut room, &font, &grid, &letter, 0, &mut steps, &mut each);
    });
    (all, steps)
}

/// The baseline is what the font asks for above its letters, rounded up to a whole pixel. The gap
/// that it asks for between two lines changes nothing there. `size` counts 64ths of a unit, and the
/// scale is in percent, as in the controls.
#[test]
fn the_baseline_is_rounded_up_and_the_gap_is_below() {
    let made = font_of(&[('a', square(0, 0, 400), 430)]);
    let without_a_gap = made.clone().set16(b"hhea", 8, 0);
    for (size, percent, above) in [
        // 14.4, 18, 21.6 and 28.8.
        (16, 100, 15),
        (16, 125, 18),
        (16, 150, 22),
        (16, 200, 29),
        // 25.2, 31.5, 37.8 and 50.4.
        (28, 100, 26),
        (28, 125, 32),
        (28, 150, 38),
        (28, 200, 51),
    ] {
        let size = PixelSize::new(size * 64 * percent, 6_400).expect("a size");
        for font in [&made, &without_a_gap] {
            let (all, _) = draw(font, "a", size, TALL_PLACE);
            let [Got::Shades([_, top, _, height], _)] = &all[..] else {
                panic!("one letter");
            };
            assert_eq!(top + height, 5 + above, "{size:?}");
        }
    }
}

/// A wrong font can ask for less than nothing above its letters. Then the baseline is the line's
/// top.
#[test]
fn a_height_below_0_counts_as_0() {
    let font = font_of(&[('g', square(0, -400, 400), 430)]);
    let font = font.set16(b"hhea", 4, (-900_i16).cast_unsigned());
    assert_eq!(ten(&font, "g"), [rows(3, 5, 4, &[255; 4])]);
}

/// After each line every place of the drawing memory holds zeros again. Which of them were used,
/// this doesn't ask.
#[test]
fn the_drawing_memory_is_empty_after_each_line() {
    let font = font_of(&[
        // It takes too many places in the filler, and not too many steps: 128 rows of 16 lines,
        // each crossed 4 times.
        ('T', bars(2, -1_125, 875), 300),
        // Too many steps.
        ('X', bars(12, 0, 700), 300),
        ('a', square(0, 0, 400), 430),
        ('m', bars(4, 0, 700), 300),
        (ACUTE, broken(), 0),
    ]);
    let many = "m".repeat((LINE_STEPS / 10_000) as usize);
    let mut room = Box::new(DrawingRoom::EMPTY);
    for (text, boxes) in [
        ("a", Some(0)),
        ("ma", Some(0)),
        (&*format!("a{ACUTE}"), Some(1)),
        ("X", Some(1)),
        ("T", Some(1)),
        (&*many, None),
    ] {
        let words = Words::new(text.as_bytes());
        let (lines, steps) = draw_lines(&mut room, &font, words, LARGEST, TALL_PLACE);
        assert!(steps > 0, "{text}");
        let frames = lines[0].iter().filter(|one| matches!(one, Got::Frame(_)));
        let frames = frames.count();
        assert!(boxes.map_or(frames > 0, |boxes| boxes == frames), "{text}");
        assert!(
            room.points.iter().all(|spot| *spot == Spot::EMPTY),
            "{text}"
        );
        let empty = |crossing: &Crossing| *crossing == Crossing::EMPTY;
        assert!(room.crossings.iter().all(empty), "{text}");
        assert!(room.shades.iter().all(|shade| *shade == 0), "{text}");
    }
}

/// A size is a fraction. What isn't one, or is too large, is refused.
#[test]
fn a_size_is_more_than_nothing_and_64_pixels_at_most() {
    for (pixels, of) in [
        (0, 1),
        (1, 0),
        (65, 1),
        (6_401, 100),
        (1, 65_537),
        (u32::MAX, u32::MAX),
    ] {
        assert_eq!(PixelSize::new(pixels, of), None, "{pixels} of {of}");
    }
    for (pixels, of) in [(64, 1), (6_400, 100), (1, 65_536), (64 << 16, 1 << 16)] {
        assert!(PixelSize::new(pixels, of).is_some(), "{pixels} of {of}");
    }
}
