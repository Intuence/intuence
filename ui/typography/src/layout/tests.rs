//! The layout's tests. All but two use a stand-in for the font (`stand_in.rs`), so every number here
//! can be worked out by hand: a sign and a box are 500 wide, A and V 600, and so on. In
//! [`every_text_is_laid_out_as_a_second_form_does`] a second, slow form (`slow.rs`) says what is
//! right.

use std::collections::BTreeSet;

use intuence_font::Measures;
use made_fonts::Made;

use super::*;
use crate::chars::reads;
use crate::letters::Letters;
use crate::sequences::{every_text, joined, kinds, long_texts};
use crate::tables::{count, letter_value};
use crate::{MAX_BYTES, backspace, is_accent};
use slow::{BOX, Drawn, SIGN};
use stand_in::StandIn;

mod slow;
mod stand_in;

/// The size at which each length counts units of the font.
const SIZE: i32 = 1_000;

const SIDES: [Side; 2] = [Side::Before, Side::After];

/// An accent that only the e has a place for.
const ACUTE: &str = "\u{301}";

/// A sign: it is a space that nobody sees.
const HIDDEN: &str = "\u{200B}";

fn one_line(text: &str) -> Words<'_> {
    Words::new(text.as_bytes())
}

fn many_lines(text: &str) -> Words<'_> {
    Words::in_many_lines(text.as_bytes())
}

/// A static that holds empty lines takes no room in a program's file only if they are all zeros.
#[test]
fn an_empty_line_is_the_default_and_all_zeros() {
    assert!(Line::EMPTY == Line::default());
    let Line {
        start,
        end,
        shown_end,
        plain,
        width,
        whole,
    } = Line::EMPTY;
    assert_eq!((start, end, shown_end, plain), (0, 0, 0, false));
    assert_eq!((width, whole), (0, 0));
}

/// A layout in a room with a place for each byte, and no more.
fn with_room<F: Face, T>(
    face: F,
    words: Words<'_>,
    work: impl FnOnce(&mut Setter<'_, F>) -> T,
) -> T {
    let mut room = vec![Placed::EMPTY; words.len()];
    work(&mut Setter::new(face, &mut room))
}

fn lay_out(face: impl Face, words: Words<'_>, size: i32, length: i32) -> Vec<Line> {
    let mut lines = Vec::new();
    with_room(face, words, |setter| {
        setter.lay_out(words, 0, size, length, &mut |line| lines.push(line))
    })
    .expect("room for every byte");
    lines
}

/// The pieces of a line, each drawing as its character. `character` knows them.
fn drawn_by(
    face: impl Face,
    character: impl Fn(Glyph) -> char,
    words: Words<'_>,
    line: &Line,
) -> Vec<Drawn> {
    let mut drawn = Vec::new();
    let mut each = |piece: Piece| {
        let stands = match piece.shape {
            Shape::Drawing(drawing) => character(drawing),
            Shape::Sign => SIGN,
            Shape::Box => BOX,
        };
        drawn.push((piece.letter, stands, piece.along, piece.up, piece.width));
    };
    with_room(face, words, |setter| setter.pieces(words, line, &mut each)).expect("room");
    drawn
}

fn drawn(font: &StandIn, words: Words<'_>, line: &Line) -> Vec<Drawn> {
    drawn_by(font, |drawing| font.character(drawing), words, line)
}

/// What each line shows, without its spaces: `#` is a sign and `?` a box.
fn looks_at(font: &StandIn, words: Words<'_>, size: i32, length: i32) -> Vec<String> {
    let lines = lay_out(font, words, size, length);
    let shows = |line| {
        drawn(font, words, line)
            .iter()
            .map(|piece| piece.1)
            .collect()
    };
    lines.iter().map(shows).collect()
}

fn looks(font: &StandIn, words: Words<'_>, length: i32) -> Vec<String> {
    looks_at(font, words, SIZE, length)
}

fn find(font: &StandIn, words: Words<'_>, lines: &[Line], at: usize, side: Side) -> (usize, i64) {
    let place = with_room(font, words, |setter| {
        setter.find(words, SIZE, lines, at, side)
    });
    let place = place.expect("room");
    (place.line, i64::from(place.along))
}

/// What a line's record says, but for the length that it was made for.
fn told(line: &Line) -> (usize, usize, usize, bool, i64) {
    let (bytes, shown) = (line.bytes(), line.shown_bytes());
    (bytes.start, bytes.end, shown.end, line.plain, line.width)
}

fn widths(lines: &[Line]) -> Vec<i64> {
    lines.iter().map(|line| line.width).collect()
}

fn ends(lines: &[Line]) -> Vec<usize> {
    lines.iter().map(|line| line.bytes().end).collect()
}

/// The stand-in, with one letter that takes more steps than a short text has.
fn costly(steps: u32) -> StandIn {
    let mut font = StandIn::new();
    font.steps = vec![('x', steps)];
    font
}

/// One character for each case that the layout knows, and a few more.
const KINDS: [char; 14] = [
    'A', 'V', 'W', 'o', 'e', 'x', 'z', '-', ' ', '\n', '\u{301}', '\u{308}', '\u{200B}', '\u{600}',
];

const LENGTHS: [i32; 4] = [0, 700, 1_300, 2_400];

/// Every text of up to two characters, and 300 longer ones. Each as one line and as many, at each
/// length.
fn each_text(mut each: impl FnMut(&str, Words<'_>, i32)) {
    let mut each = |text: &[char]| {
        let (text, _) = joined(text);
        for words in [one_line(&text), many_lines(&text)] {
            for length in LENGTHS {
                each(&text, words, length);
            }
        }
    };
    for length in 0..=2 {
        every_text(&KINDS, length, &mut each);
    }
    long_texts(&KINDS, 300, each);
}

/// Lines, pieces and every place of the cursor, against a form that was written from the plan.
#[test]
fn every_text_is_laid_out_as_a_second_form_does() {
    let mut plain = 0;
    for font in [StandIn::new(), costly(100)] {
        each_text(|text, words, length| {
            let wanted = slow::lines(&font, words, length.into());
            let lines = lay_out(&font, words, SIZE, length);
            let found: Vec<_> = lines.iter().map(told).collect();
            let records = wanted.iter().map(|line| {
                let shown_end = line.shown_end;
                (line.start, line.end, shown_end, line.plain, line.width)
            });
            assert_eq!(
                found,
                records.collect::<Vec<_>>(),
                "{text:?} within {length}"
            );
            for (line, wanted) in lines.iter().zip(&wanted) {
                let pieces = drawn(&font, words, line);
                assert_eq!(pieces, wanted.drawn, "{text:?} within {length}");
            }
            for at in 0..=text.len() + 1 {
                for side in SIDES {
                    let place = find(&font, words, &lines, at, side);
                    let wanted = slow::find(&wanted, at, side);
                    assert_eq!(place, wanted, "{text:?} within {length}, {at} {side:?}");
                }
            }
            plain += usize::from(lines.iter().any(|line| line.plain));
        });
    }
    // Otherwise the way by plain widths wasn't compared.
    assert!(plain > 100, "{plain}");
}

/// Test 1 and test 20 of the plan, and that `n` bytes have at most `n + 1` lines.
#[test]
fn every_byte_is_in_one_line_and_no_line_has_more_pieces_than_bytes() {
    let font = StandIn::new();
    let check = |name: &str, words: Words<'_>, length: i32| {
        let lines = lay_out(&font, words, SIZE, length);
        let mut end = 0;
        for line in &lines {
            assert_eq!(line.starts_at(), end, "{name} within {length}");
            end = line.bytes().end;
            let pieces = drawn(&font, words, line).len();
            assert!(pieces <= line.shown_bytes().len(), "{name} within {length}");
        }
        assert_eq!(end, words.len(), "{name} within {length}");
        assert!(lines.len() <= words.len() + 1, "{name} within {length}");
    };
    each_text(check);
    // Bytes that are not UTF-8: each bad piece is one character.
    for text in [
        &b"\xFF\xFF\xFF"[..],
        b"a\xE2\x82 \xF0\x9F\x91b\xC3",
        b"\x80",
    ] {
        for length in LENGTHS {
            check(&format!("{text:x?}"), Words::new(text), length);
        }
    }
    assert_eq!(
        looks(&font, Words::new(b"\xFFa\xFF"), 5_000),
        ["\u{FFFD}a\u{FFFD}"]
    );
}

/// Test 2. A stands 520 from the V behind it, V 530 from the A behind it.
#[test]
fn a_line_is_as_wide_as_its_last_letter_reaches() {
    let font = StandIn::new();
    // The second V reaches 520 + 600 + 250 + 520 + 600.
    let words = one_line("AV AV");
    for (length, wanted) in [(2_490, vec![2_490]), (2_489, vec![1_120, 1_120])] {
        assert_eq!(widths(&lay_out(&font, words, SIZE, length)), wanted);
    }
    // The first line ends before a V that would draw its last letter nearer. That doesn't count.
    let words = one_line("AVAV");
    for (length, wanted) in [(1_650, vec![1_650, 600]), (1_649, vec![1_120, 1_120])] {
        assert_eq!(widths(&lay_out(&font, words, SIZE, length)), wanted);
    }
    each_text(|text, words, length| {
        for line in lay_out(&font, words, SIZE, length) {
            assert!(line.width <= length.into(), "{text:?} within {length}");
        }
    });
}

/// Test 3.
#[test]
fn a_text_can_be_laid_out_from_any_of_its_paragraphs() {
    let font = StandIn::new();
    each_text(|text, _, length| {
        let words = many_lines(text);
        let whole = lay_out(&font, words, SIZE, length);
        for from in text.match_indices('\n').map(|(at, _)| at + 1) {
            let mut lines = Vec::new();
            with_room(&font, words, |setter| {
                setter.lay_out(words, from, SIZE, length, &mut |line| lines.push(line))
            })
            .expect("room");
            let first = whole.iter().position(|line| line.starts_at() == from);
            let first = first.expect("a line begins after each line feed");
            assert_eq!(
                lines,
                whole[first..],
                "{text:?} from {from} within {length}"
            );
        }
    });
    // From behind the end: the empty line at the end.
    let mut lines = Vec::new();
    let words = many_lines("a\nb");
    with_room(&font, words, |setter| {
        setter.lay_out(words, usize::MAX, SIZE, 700, &mut |line| lines.push(line))
    })
    .expect("room");
    let lines: Vec<_> = lines.iter().map(told).collect();
    assert_eq!(lines, [(3, 3, 3, false, 0)]);
}

/// Test 4.
#[test]
fn behind_a_last_line_feed_is_an_empty_line() {
    let font = StandIn::new();
    for (text, wanted) in [("", vec![0]), ("a\n", vec![2, 2]), ("\n\n", vec![1, 2, 2])] {
        let words = many_lines(text);
        let lines = lay_out(&font, words, SIZE, 700);
        assert_eq!(ends(&lines), wanted, "{text:?}");
        for side in SIDES {
            let place = find(&font, words, &lines, text.len(), side);
            assert_eq!(place, (lines.len() - 1, 0), "{text:?} {side:?}");
        }
    }
    // Where no line feed ends a line, it is a sign.
    assert_eq!(looks(&font, one_line("a\n"), 5_000), ["a#"]);
}

/// Test 5. The paragraph as one long line says where each letter stands in it.
#[test]
fn a_line_placed_by_itself_stands_as_in_its_paragraph() {
    let font = StandIn::new();
    let words = one_line("VAVAVoA e\u{301}\u{300}VAo AVAVA\u{200B}VAzVoVA");
    let long = lay_out(&font, words, SIZE, 100_000);
    let paragraph = drawn(&font, words, &long[0]);
    for length in (900..3_000).step_by(7) {
        let mut at = 0;
        for line in lay_out(&font, words, SIZE, length) {
            let pieces = drawn(&font, words, &line);
            let there = &paragraph[at..at + pieces.len()];
            for (piece, there) in pieces.iter().zip(there) {
                let wanted = (
                    there.0,
                    there.1,
                    there.2 - paragraph[at].2,
                    there.3,
                    there.4,
                );
                assert_eq!(*piece, wanted, "within {length}");
            }
            // The last letter. Its accents take no width.
            let last = pieces.last().expect("no empty line").0;
            let last = pieces.iter().find(|piece| piece.0 == last);
            let last = last.expect("its first piece");
            assert_eq!(line.width, last.2 + i64::from(last.4), "within {length}");
            at += pieces.len();
        }
        assert_eq!(at, paragraph.len(), "within {length}");
    }
}

/// Test 6.
#[test]
fn only_an_ordinary_space_hangs_over() {
    let font = StandIn::new();
    let text = format!("A{}V", " ".repeat(50));
    let words = one_line(&text);
    let lines = lay_out(&font, words, SIZE, 700);
    let lines: Vec<_> = lines.iter().map(told).collect();
    assert_eq!(lines, [(0, 51, 1, false, 600), (51, 52, 52, false, 600)]);
    // Spaces alone: one line, however many.
    let spaces = " ".repeat(50);
    let lines = lay_out(&font, one_line(&spaces), SIZE, 700);
    assert_eq!(
        lines.iter().map(told).collect::<Vec<_>>(),
        [(0, 50, 0, false, 0)]
    );

    let mut no_width = StandIn::new();
    no_width.widths = vec![(' ', 0)];
    for (name, font, text, wanted) in [
        ("a space", &font, "A ", vec!["A"]),
        ("a sign", &font, "A\u{200B}", vec!["A", "#"]),
        ("a hidden space", &font, "A\u{A0}", vec!["A", "#"]),
        (
            "a space with an accent",
            &font,
            "A \u{301}",
            vec!["A", "\u{301}"],
        ),
        (
            "a space behind a number sign",
            &font,
            "A\u{600} ",
            vec!["A", "?"],
        ),
        ("a space that is a box", &no_width, "A ", vec!["A", "?"]),
    ] {
        assert_eq!(looks(font, one_line(text), 800), wanted, "{name}");
    }
}

/// Test 7.
#[test]
fn a_long_word_is_cut_between_two_letters() {
    let font = StandIn::new();
    let lines = lay_out(&font, one_line("ooooo"), SIZE, 1_000);
    assert_eq!(ends(&lines), [2, 4, 5]);
    // Each letter here has three bytes, and an accent of no width.
    let text = format!("e{ACUTE}").repeat(5);
    let lines = lay_out(&font, one_line(&text), SIZE, 1_000);
    assert_eq!(ends(&lines), [6, 12, 15]);
    // And three with an accent of some width, so that a cut before it would let more fit.
    let lines = lay_out(&font, one_line(&"a\u{308}".repeat(3)), SIZE, 900);
    assert_eq!(ends(&lines), [3, 6, 9]);
}

/// Test 8.
#[test]
fn a_position_at_a_lines_end_has_two_sides() {
    let font = StandIn::new();
    let words = one_line("AV AVo");
    let lines = lay_out(&font, words, SIZE, 1_300);
    assert_eq!(ends(&lines), [3, 5, 6]);
    for (at, before, after) in [
        (0, (0, 0), (0, 0)),
        (1, (0, 520), (0, 520)),
        // Behind the space that hangs over.
        (3, (0, 1_370), (1, 0)),
        // The word was cut here, with no space.
        (5, (1, 1_120), (2, 0)),
        (6, (2, 440), (2, 440)),
        (usize::MAX, (2, 440), (2, 440)),
    ] {
        assert_eq!(find(&font, words, &lines, at, Side::Before), before, "{at}");
        assert_eq!(find(&font, words, &lines, at, Side::After), after, "{at}");
    }
}

/// Tests 9 and 10: a letter for each row of the plan's table.
#[test]
fn each_kind_of_letter_is_shown_as_the_table_says() {
    let mut font = StandIn::new();
    font.empty = vec!['m'];
    font.widths = vec![('n', 0)];
    let mut no_space = StandIn::new();
    no_space.widths = vec![(' ', 0)];
    let mut no_replacement = StandIn::new();
    no_replacement.lacks = vec!['\u{FFFD}'];
    let long = format!("e{}", ACUTE.repeat(64));
    let a = |along| ('a', along, 400);
    let sign = |along| (SIGN, along, 500);
    let a_box = |along| (BOX, along, 500);
    for (name, font, text, wanted) in [
        ("too many characters", &font, long.as_str(), vec![sign(0)]),
        (
            "a hidden character",
            &font,
            "a\u{200B}a",
            vec![a(0), sign(400), a(900)],
        ),
        (
            "a hidden space",
            &font,
            "a\u{2003}a",
            vec![a(0), sign(400), a(900)],
        ),
        ("a space", &font, "a a", vec![a(0), a(650)]),
        (
            "a space of no width",
            &no_space,
            "a a",
            vec![a(0), a_box(400), a(900)],
        ),
        (
            "an accent on nothing",
            &font,
            "\u{301}a",
            vec![sign(0), ('\u{301}', 500, 0), a(500)],
        ),
        (
            "one that the font lacks",
            &font,
            "aza",
            vec![a(0), a_box(400), a(900)],
        ),
        (
            "one that shows nothing",
            &font,
            "ama",
            vec![a(0), a_box(400), a(900)],
        ),
        (
            "one of no width",
            &font,
            "ana",
            vec![a(0), a_box(400), a(900)],
        ),
        ("any other", &font, "ai", vec![a(0), ('i', 400, 200)]),
        (
            "U+FFFD itself",
            &font,
            "\u{FFFD}a",
            vec![('\u{FFFD}', 0, 700), a(700)],
        ),
        (
            "U+FFFD that is lacking",
            &no_replacement,
            "\u{FFFD}a",
            vec![a_box(0), a(500)],
        ),
        (
            "an accent of some width",
            &font,
            "aW\u{308}",
            vec![a(0), ('W', 400, 900), ('\u{308}', 1_300, 100)],
        ),
    ] {
        let words = one_line(text);
        let lines = lay_out(font, words, SIZE, 5_000);
        assert_eq!(lines.len(), 1, "{name}");
        let pieces = drawn(font, words, &lines[0]);
        let pieces: Vec<_> = pieces
            .iter()
            .map(|piece| (piece.1, piece.2, piece.4))
            .collect();
        assert_eq!(pieces, wanted, "{name}");
    }
    // The last one again, in a line that is shorter than it by one unit.
    assert_eq!(looks(&font, one_line("W\u{308}"), 1_000), ["W\u{308}"]);
    assert_eq!(looks(&font, one_line("W\u{308}"), 999), ["#"]);
    // A line feed shows nothing, and behind it an accent has no letter either.
    let words = many_lines("a\n\u{301}a");
    assert_eq!(looks(&font, words, 5_000), ["a", "#\u{301}a"]);
}

/// Test 11, through the font reader: this font calls each of its letters an accent. That changes
/// neither what an accent is, nor what makes one letter, nor where an accent stands. But the font
/// loses its own rule for pairs, which passes over accents. So its lines can be wider and break
/// elsewhere, as those of a font without pairs.
#[test]
fn the_font_has_no_say_in_what_an_accent_is() {
    let mut made = Made::good();
    *made.table(b"GDEF") = made_fonts::kinds(&[(2, 8, 3)]);
    let file = made.write();
    let font = Font::open(&file).expect("a good font");
    let mut without_pairs = StandIn::new();
    without_pairs.pairs.clear();
    let words = one_line("AVe\u{301}Vo AV\u{301}A e\u{301}\u{300}");
    let lines = lay_out(&without_pairs, words, SIZE, 2_000);
    let both = |line| (told(line), drawn(&without_pairs, words, line));
    let wanted: Told = lines.iter().map(both).collect();
    assert_eq!(wanted.len(), 4);
    assert_eq!(by_the_reader(&font, words, 2_000), wanted);
}

/// Test 12. The diaeresis has a width, and no letter has a place for it.
#[test]
fn an_accent_without_a_place_stands_behind_its_letter() {
    let font = StandIn::new();
    let words = one_line("a\u{308}a");
    let lines = lay_out(&font, words, SIZE, 5_000);
    let wanted = vec![
        (0, 'a', 0, 0, 400),
        (0, '\u{308}', 400, 0, 100),
        (3, 'a', 500, 0, 400),
    ];
    assert_eq!(drawn(&font, words, &lines[0]), wanted);
    // An e has a place for the acute, and the acute one for the next.
    let on_it = one_line("ie\u{301}\u{301}a");
    let lines_on_it = lay_out(&font, on_it, SIZE, 5_000);
    let wanted = vec![
        (0, 'i', 0, 0, 200),
        (1, 'e', 200, 0, 440),
        (1, '\u{301}', 350, -50, 0),
        (1, '\u{301}', 350, 100, 0),
        (6, 'a', 640, 0, 400),
    ];
    assert_eq!(drawn(&font, on_it, &lines_on_it[0]), wanted);
    // The cursor has no place between a letter and its accent.
    let places = [0, 1, 2, 3, 4].map(|at| find(&font, words, &lines, at, Side::After).1);
    assert_eq!(places, [0, 0, 0, 500, 900]);
}

/// Test 13. The first of two neighbours stands as far away as a font can ask for.
#[test]
fn a_sum_of_huge_distances_is_right() {
    let mut font = StandIn::new();
    font.pairs = vec![('A', 'A', 1_114_079 - 600)];
    let text = "A".repeat(MAX_BYTES);
    let words = one_line(&text);
    // At this size a line is 2,147,483,647,000 of the font's units long.
    let lines = lay_out(&font, words, 1, i32::MAX);
    assert_eq!(widths(&lines), [65_535 * 1_114_079 + 600]);
    let place = with_room(&font, words, |setter| {
        setter.find(words, 1, &lines, MAX_BYTES, Side::After)
    });
    // 73,011,167,865 units of the font are 73,011,168 parts.
    assert_eq!(place.expect("room").along, 73_011_168);
    // At a large size the place has no number, and gets the largest there is.
    let place = with_room(&font, words, |setter| {
        setter.find(words, SIZE, &lines, MAX_BYTES, Side::After)
    });
    assert_eq!(place.expect("room").along, i32::MAX);
    // The other way round, each keeps half of its width.
    font.pairs = vec![('A', 'A', -1_000_000)];
    let lines = lay_out(&font, one_line("AAA"), SIZE, 5_000);
    assert_eq!(widths(&lines), [300 + 300 + 600]);
}

/// Test 14. The words `AV` stand 520 apart by the font's distances, and 600 by plain widths.
#[test]
fn past_its_steps_a_paragraph_stands_side_by_side() {
    // The costly letter comes last, so the font has placed the stretch before it already.
    let font = costly(1_000);
    let words = one_line("AV\u{200B}zAVx");
    let lines = lay_out(&font, words, SIZE, 5_000);
    let pieces = drawn(&font, words, &lines[0]);
    let places: Vec<_> = pieces.iter().map(|piece| (piece.1, piece.2)).collect();
    let wanted = [
        ('A', 0),
        ('V', 600),
        (SIGN, 1_200),
        (BOX, 1_700),
        ('A', 2_200),
        ('V', 2_800),
        ('x', 3_400),
    ];
    assert_eq!(places, wanted);
    assert_eq!(
        lines.iter().map(told).collect::<Vec<_>>(),
        [(0, 9, 9, true, 3_800)]
    );

    // Its first line has no costly letter, and alone it would have steps enough. Its mark counts.
    let lines = lay_out(&font, words, SIZE, 1_250);
    assert!(lines.iter().all(|line| line.plain));
    assert_eq!(widths(&lines), [1_200, 1_000, 1_200, 400]);
    assert_eq!(drawn(&font, words, &lines[0])[1].2, 600);
    assert_eq!(find(&font, words, &lines, 1, Side::After), (0, 600));

    // One byte pays for 32 steps.
    for (steps, plain) in [(32, false), (33, true)] {
        let lines = lay_out(&costly(steps), one_line("x"), SIZE, 5_000);
        assert_eq!(lines[0].plain, plain, "{steps}");
    }

    // The next paragraph has steps of its own.
    let words = many_lines("x\nAV");
    let lines = lay_out(&font, words, SIZE, 5_000);
    assert_eq!(
        lines.iter().map(|line| line.plain).collect::<Vec<_>>(),
        [true, false]
    );
    assert_eq!(widths(&lines), [400, 1_120]);

    // The other way round: a costly line in a paragraph that has steps enough. Its own four bytes
    // would pay for 128, and it takes 203.
    let font = costly(200);
    let words = one_line("xAV aaaa aaaa");
    let lines = lay_out(&font, words, SIZE, 1_600);
    assert_eq!(ends(&lines), [4, 9, 13]);
    assert!(lines.iter().all(|line| !line.plain));
    let last = drawn(&font, words, &lines[0])[2];
    assert_eq!((last.1, last.2), ('V', 920));
    assert_eq!(lines[0].width, 1_520);
}

/// One of the three calls that place letters, for a line that was laid out before.
type Call<'c> = &'c dyn Fn(&mut Setter<'_, &StandIn>, &Line) -> Result<(), NotLaidOut>;

/// Tests 15 and 22: the font gets the places of this text alone, and then the memory holds nothing
/// of the longer one before it.
#[test]
fn nothing_of_a_longer_text_stays_behind() {
    let font = StandIn::new();
    let long = one_line("AVAVoAV AVoVA AVAVo");
    let short = one_line("a\u{E9}b");
    let mut room = vec![Placed::EMPTY; 40];
    let mut setter = Setter::new(&font, &mut room);
    let mut lines = Vec::new();
    let calls: [(&str, Call<'_>); 3] = [
        ("laid out", &|setter, _| {
            setter.lay_out(short, 0, SIZE, 5_000, &mut |_| {})
        }),
        ("drawn", &|setter, line| {
            setter.pieces(short, line, &mut |_| {})
        }),
        ("found", &|setter, line| {
            let lines = [*line];
            setter.find(short, SIZE, &lines, 1, Side::After).map(|_| ())
        }),
    ];
    setter
        .lay_out(short, 0, SIZE, 5_000, &mut |line| lines.push(line))
        .expect("room");
    for (name, call) in calls {
        setter
            .lay_out(long, 0, SIZE, 5_000, &mut |_| {})
            .expect("room");
        font.placed.borrow_mut().clear();
        call(&mut setter, &lines[0]).expect("room");
        assert_eq!(
            *font.placed.borrow(),
            [("a\u{E9}b".to_owned(), false)],
            "{name}"
        );
        assert!(
            setter.room[..3].iter().all(|place| *place != Placed::EMPTY),
            "{name}"
        );
        assert!(
            setter.room[3..].iter().all(|place| *place == Placed::EMPTY),
            "{name}"
        );
    }
    // The memory can hold something before the first call as well.
    let mut room: Vec<Placed> = setter.room[..3].repeat(5);
    let mut setter = Setter::new(&font, &mut room);
    setter
        .lay_out(one_line("a"), 0, SIZE, 5_000, &mut |_| {})
        .expect("room");
    assert!(setter.room[1..].iter().all(|place| *place == Placed::EMPTY));
}

/// Test 16. At each scale both the letters and the line grow.
#[test]
fn lines_break_at_the_same_places_at_every_scale() {
    let font = StandIn::new();
    // Three letters are 1,320 of the font's units wide: 1,351.68 parts at 16 units.
    for (length, wanted) in [(1_352, vec![1_320]), (1_351, vec![880, 440])] {
        for percent in [100, 125, 150, 200] {
            // Every length here is a whole number of parts at each scale, but for 1,351 at 125
            // and at 150. There the next number below stands for it.
            let (size, length) = (1_024 * percent / 100, length * percent / 100);
            let lines = lay_out(&font, one_line("ooo"), size, length);
            assert_eq!(widths(&lines), wanted, "{length} at {percent} percent");
        }
    }
    each_text(|text, words, length| {
        let of = |percent| lay_out(&font, words, 1_024 * percent / 100, length * percent / 100);
        for percent in [125, 150, 200] {
            assert_eq!(
                of(percent),
                of(100),
                "{text:?} within {length} at {percent}"
            );
        }
    });
}

/// What laying `words` out and then drawing each of its lines cost: characters read, bytes looked
/// at, and look-ups.
fn costs(font: &StandIn, words: Words<'_>) -> [(usize, usize, usize); 2] {
    let mut lines = Vec::new();
    let cost = |work: &mut dyn FnMut()| {
        let mut read = (0, 0);
        let look_ups = count::during(|| read = reads::during(work));
        (read.0, read.1, look_ups)
    };
    let laying_out = cost(&mut || lines = lay_out(font, words, SIZE, 3_000));
    let drawing = cost(&mut || {
        for line in &lines {
            drawn(font, words, line);
        }
    });
    [laying_out, drawing]
}

/// Test 17. Texts that tempt a loop to go back to the start, or to look ahead to the end.
#[test]
fn twice_the_text_costs_twice_as_much() {
    let font = StandIn::new();
    for (name, piece) in [
        ("a sign after every letter", "a\u{200B}"),
        ("empty paragraphs", "\n"),
        ("accents on one letter", ACUTE),
        ("no place to break", "a"),
        ("words", "AV "),
        ("spaces", " "),
        ("number signs", "\u{600}"),
    ] {
        let [once, twice] = [500, 1_000].map(|pieces| {
            let text = piece.repeat(pieces);
            costs(&font, many_lines(&text))
        });
        let characters = piece.chars().count() * 1_000;
        let bytes = piece.len() * 1_000;
        for (once, twice, most) in [(once[0], twice[0], 6), (once[1], twice[1], 4)] {
            assert!(twice.0 <= most * characters, "{name}: {twice:?}");
            assert!(twice.1 <= most * bytes, "{name}: {twice:?}");
            assert!(twice.2 <= 16 * characters, "{name}: {twice:?}");
            // The few that a line or a paragraph has more, because it begins or ends elsewhere.
            assert!(twice.0 <= 2 * once.0 + 50, "{name}: {once:?} and {twice:?}");
            assert!(
                twice.2 <= 2 * once.2 + 100,
                "{name}: {once:?} and {twice:?}"
            );
        }
    }
}

/// Test 17, for the longest text there can be.
#[test]
fn the_longest_text_stays_within_its_steps() {
    let font = StandIn::new();
    let mut text = "a\u{200B}".repeat(MAX_BYTES / 4);
    assert_eq!(text.len(), MAX_BYTES);
    let lines = lay_out(&font, one_line(&text), SIZE, 3_000);
    // One step for each stretch. The stand-in refuses an empty one.
    assert_eq!(font.taken.get() as usize, MAX_BYTES / 4);
    assert_eq!(font.placed.borrow().len(), MAX_BYTES / 4);
    // Three letters and signs of 900 fit, and one more letter: 3 * 900 + 400 is too long.
    assert_eq!(lines.len(), (MAX_BYTES / 4).div_ceil(3));

    text.push('a');
    let words = one_line(&text);
    with_room(&font, words, |setter| {
        let mut given = 0;
        let found = setter.lay_out(words, 0, SIZE, 3_000, &mut |_| given += 1);
        assert_eq!(found, Err(NotLaidOut::TooLong));
        let found = setter.pieces(words, &lines[0], &mut |_| given += 1);
        assert_eq!(found, Err(NotLaidOut::TooLong));
        let place = setter.find(words, SIZE, &lines, 0, Side::After);
        assert_eq!(place, Err(NotLaidOut::TooLong));
        assert_eq!(given, 0);
    });
}

/// A paragraph with more bytes than there are places. The ones before it have been handed over.
#[test]
fn a_paragraph_needs_a_place_for_each_byte() {
    let font = StandIn::new();
    for (text, wanted, lines) in [
        ("abc\nabcd", Ok(()), 2),
        ("abc\nabcde", Err(NotLaidOut::NoRoom), 1),
        ("abcd\n", Err(NotLaidOut::NoRoom), 0),
    ] {
        let mut room = [Placed::EMPTY; 4];
        let mut setter = Setter::new(&font, &mut room);
        let mut count = 0;
        let found = setter.lay_out(many_lines(text), 0, SIZE, 5_000, &mut |_| count += 1);
        assert_eq!((found, count), (wanted, lines), "{text:?}");
    }
}

/// Numbers that make no sense as a size or a length stop nothing.
#[test]
fn any_size_and_any_length_has_an_answer() {
    let font = StandIn::new();
    let words = many_lines("AV o\ne\u{301}W");
    for size in [i32::MIN, -1, 0, 1, i32::MAX] {
        for length in [i32::MIN, -1, 0, 1, i32::MAX] {
            let lines = lay_out(&font, words, size, length);
            assert_eq!(ends(&lines).last(), Some(&words.len()), "{size}, {length}");
            for line in &lines {
                drawn(&font, words, line);
            }
            for at in 0..=words.len() {
                let place = with_room(&font, words, |setter| {
                    setter.find(words, size, &lines, at, Side::Before)
                });
                assert!(place.expect("room").along >= 0, "{size}, {length}");
            }
        }
        assert!(Setter::new(&font, &mut []).line_height(size) >= 0, "{size}");
    }
    // No lines at all is no text that was laid out. It has one answer, and no failure.
    assert_eq!(find(&font, words, &[], 3, Side::Before), (0, 0));
}

/// The font asks for 900 above, 250 below and 40 between: 1,190.
#[test]
fn a_lines_height_is_a_whole_number_of_units() {
    let font = StandIn::new();
    let setter = Setter::new(&font, &mut []);
    for (size, units) in [
        // 19.04 units, 23.8 and 38.08.
        (16 * 64, 20),
        (20 * 64, 24),
        (32 * 64, 39),
        // Just 119 units.
        (100 * 64, 119),
        (0, 0),
        (-64, 0),
    ] {
        assert_eq!(setter.line_height(size), units * 64, "{size}");
    }
    assert_eq!(setter.line_height(i32::MAX), i32::MAX);
}

/// A wrong font can give a measure below 0, and the reader doesn't check that. Such a measure counts
/// as 0, so it takes nothing away from the other two.
#[test]
fn a_measure_below_0_counts_as_0() {
    for (above, below, gap, units) in [
        // For letters of 16 the rest makes 4.64 units, 15.04 and 18.4.
        (-900, 250, 40, 5),
        (900, -250, 40, 16),
        (900, 250, -40, 19),
        (i32::MIN, i32::MIN, i32::MIN, 0),
    ] {
        let mut font = StandIn::new();
        font.measures = Measures {
            above,
            below,
            gap,
            ..font.measures
        };
        let height = Setter::new(&font, &mut []).line_height(16 * 64);
        assert_eq!(height, units * 64, "{above}, {below}, {gap}");
    }
}

/// A font as the reader gives it: what each line's record says, and its pieces.
type Told = Vec<((usize, usize, usize, bool, i64), Vec<Drawn>)>;

fn by_the_reader(font: &Font<'_>, words: Words<'_>, length: i32) -> Told {
    let characters = [' ', 'A', 'V', 'e', 'o', '\u{E9}', '\u{300}', '\u{301}'];
    let character = |drawing| {
        let is_it = |character: &char| font.glyph(*character) == Some(drawing);
        characters.into_iter().find(is_it).expect("one of the font")
    };
    let lines = lay_out(*font, words, SIZE, length);
    let both = |line| (told(line), drawn_by(*font, character, words, line));
    lines.iter().map(both).collect()
}

/// Test 19: `intuence-font` and its made-up font give what the stand-in gives.
#[test]
fn the_font_reader_gives_what_the_stand_in_gives() {
    let file = Made::good().write();
    let font = Font::open(&file).expect("a good font");
    let stand_in = StandIn::new();
    let kinds = [
        ' ', 'A', 'V', 'e', 'o', '\u{E9}', '\u{300}', '\u{301}', '\u{200B}', 'z', '\n',
    ];
    let mut accents_on_accents = 0;
    long_texts(&kinds, 400, |text| {
        // Where an accent has no place on its letter, the reader still puts the next accent on that
        // accent. The stand-in doesn't know that.
        let accent = |at: usize| text.get(at).is_some_and(|character| is_accent(*character));
        let two = |at: &usize| accent(*at) && accent(at + 1);
        for at in (0..text.len()).filter(two) {
            if at == 0 || text[at - 1] != 'e' {
                return;
            }
            accents_on_accents += 1;
        }
        let (text, _) = joined(text);
        for words in [one_line(&text), many_lines(&text)] {
            for length in LENGTHS {
                let lines = lay_out(&stand_in, words, SIZE, length);
                let both = |line| (told(line), drawn(&stand_in, words, line));
                let wanted: Told = lines.iter().map(both).collect();
                let found = by_the_reader(&font, words, length);
                assert_eq!(found, wanted, "{text:?} within {length}");
            }
        }
    });
    assert!(accents_on_accents > 0);
    for size in [0, 1, 1_024, 5_000] {
        let found = Setter::new(font, &mut []).line_height(size);
        let wanted = Setter::new(&stand_in, &mut []).line_height(size);
        assert_eq!(found, wanted, "{size}");
    }
}

/// Test 21. The rule for a pair moves the second letter as well. So a line that begins with that
/// letter pairs up differently from its paragraph.
#[test]
fn a_font_that_moves_the_second_of_a_pair_loses_nothing() {
    let mut font = StandIn::new();
    font.second = 100;
    let words = one_line("AVA VAV AVAVoVAVA\u{200B}VAVAVA");
    let long = lay_out(&font, words, SIZE, 100_000);
    let paragraph = drawn(&font, words, &long[0]);
    let mut moved = 0;
    for length in (900..4_000).step_by(100) {
        let lines = lay_out(&font, words, SIZE, length);
        let mut end = 0;
        for (number, line) in lines.iter().enumerate() {
            assert_eq!(line.starts_at(), end, "within {length}");
            end = line.bytes().end;
            let pieces = drawn(&font, words, line);
            let first = paragraph.iter().find(|piece| piece.0 == pieces[0].0);
            let start = first.expect("a piece of the paragraph").2;
            for (piece, next) in pieces.iter().zip(&pieces[1..]) {
                // At least half of the piece's width.
                assert!(
                    2 * (next.2 - piece.2) >= i64::from(piece.4),
                    "{piece:?} {next:?} within {length}"
                );
            }
            for piece in &pieces {
                let place = find(&font, words, &lines, piece.0, Side::After);
                assert_eq!(place, (number, piece.2), "within {length}");
                let there = paragraph.iter().find(|there| there.0 == piece.0);
                moved += usize::from(there.expect("the same piece").2 - start != piece.2);
            }
        }
        assert_eq!(end, words.len(), "within {length}");
    }
    // Otherwise the font had none of the harm that this is about.
    assert!(moved > 0);
}

/// A text, the length of its lines, and what they show.
type Case = (&'static str, String, i32, Vec<String>);

/// Tests L1 to L5 and L11: when a letter is one sign.
fn cases_of_one_sign() -> Vec<Case> {
    let with = |letter: &str, accents: usize| format!("{letter}{}", ACUTE.repeat(accents));
    let sign = || vec![SIGN.to_string()];
    let ways = |ways: &[&str]| ways.iter().map(|way| (*way).to_owned()).collect();
    let numbers = "\u{600}".repeat(40);
    vec![
        (
            "L1: 64 characters",
            with("e", 63),
            2_000,
            vec![with("e", 63)],
        ),
        ("L1: 65 characters", with("e", 64), 2_000, sign()),
        ("L2: 101 of no great width", with("e", 100), 2_000, sign()),
        (
            "L3",
            format!("{numbers}10 files"),
            2_000,
            ways(&["#0", "files"]),
        ),
        ("L4", "AW".to_owned(), 1_000, ways(&["A", "W"])),
        (
            "L4: too wide for a whole line",
            "AW".to_owned(),
            899,
            ways(&["A", "#"]),
        ),
        ("L5", with(HIDDEN, 64), 2_000, sign()),
        ("L11", with(HIDDEN, 63), 2_000, vec![with("#", 63)]),
        (
            "64 accents on nothing",
            with("", 64),
            2_000,
            vec![with("#", 64)],
        ),
        ("65 accents on nothing", with("", 65), 2_000, sign()),
    ]
}

#[test]
fn a_letter_that_is_too_long_or_too_wide_is_one_sign() {
    let font = StandIn::new();
    for (name, text, length, wanted) in cases_of_one_sign() {
        assert_eq!(looks(&font, one_line(&text), length), wanted, "{name}");
    }
}

/// Test L9: the same past the steps of the paragraph, and at each scale.
#[test]
fn one_sign_stands_past_the_steps_and_at_every_scale_too() {
    let mut font = StandIn::new();
    // Any letter that the font is asked to place takes them all.
    font.steps = ['e', 'A', 'W', '0', 'f', '\u{301}']
        .map(|one| (one, 100_000))
        .into();
    for (name, text, length, wanted) in cases_of_one_sign() {
        for percent in [100, 125, 150, 200] {
            let size = 1_024 * percent / 100;
            // The least length that holds as many of the font's units.
            let length = (length * size + 999) / 1_000;
            let words = one_line(&text);
            let found = looks_at(&font, words, size, length);
            assert_eq!(found, wanted, "{name} at {percent} percent");
            let lines = lay_out(&font, words, size, length);
            let one_sign = wanted == [SIGN.to_string()];
            assert!(lines.iter().all(|line| line.plain != one_sign), "{name}");
        }
    }
}

/// Test L6.
#[test]
fn the_cursor_goes_around_one_sign_and_backspace_takes_it_all() {
    let font = StandIn::new();
    let text = format!("ae{}a", ACUTE.repeat(100));
    let words = one_line(&text);
    let lines = lay_out(&font, words, SIZE, 5_000);
    let places: BTreeSet<_> = (0..=text.len())
        .map(|at| find(&font, words, &lines, at, Side::After).1)
        .collect();
    assert_eq!(places, BTreeSet::from([0, 400, 900, 1_300]));
    assert_eq!(find(&font, words, &lines, 202, Side::After), (0, 900));
    assert_eq!(backspace(words, 202), Ok(Some(1..202)));
}

/// Test L7.
#[test]
fn a_long_letter_is_never_asked_of_the_font() {
    let font = StandIn::new();
    let text = "\u{E9}".to_owned() + &ACUTE.repeat(MAX_BYTES / 2 - 1);
    assert_eq!(text.len(), MAX_BYTES);
    assert_eq!(looks(&font, one_line(&text), 5_000), ["#"]);
    assert_eq!(*font.asked.borrow(), "");
    assert!(font.placed.borrow().is_empty());
    assert_eq!(
        looks(&font, one_line(&text[..128]), 5_000)[0]
            .chars()
            .count(),
        64
    );
    // Laid out once, and drawn once.
    assert_eq!(font.asked.borrow().chars().count(), 2 * 64);
}

/// Test L8.
#[test]
fn a_sign_is_never_wider_than_its_line() {
    let font = StandIn::new();
    for (length, wanted) in [
        (600, 500),
        (500, 500),
        (499, 499),
        (300, 300),
        (1, 1),
        (0, 0),
    ] {
        for text in ["W", HIDDEN, "z"] {
            let words = one_line(text);
            let lines = lay_out(&font, words, SIZE, length);
            assert_eq!(widths(&lines), [wanted], "{text:?} within {length}");
            let pieces = drawn(&font, words, &lines[0]);
            // A box that fits stays a box.
            let stands = if text == "z" && length >= 500 {
                BOX
            } else {
                SIGN
            };
            let wanted = [(0, stands, 0, 0, u16::try_from(wanted).expect("a width"))];
            assert_eq!(pieces, wanted, "{text:?} within {length}");
        }
    }
}

/// Test L12, over a character of every class of the rules, and hidden ones of each kind.
#[test]
fn no_letter_holds_two_signs() {
    let mut characters = kinds(letter_value);
    characters.extend(['\u{200B}', '\u{200D}', '\u{FE0F}', '\u{E0041}', '\u{1F469}']);
    let mut signs = 0;
    let mut check = |text: &[char]| {
        let (text, _) = joined(text);
        for words in [one_line(&text), many_lines(&text)] {
            let mut letters = Letters::new(words);
            while let Some(letter) = letters.next_letter() {
                let read = crate::chars::characters(words.part(letter.start..letter.end));
                let found = read.filter(|read| read.sign).count();
                assert!(found <= 1, "{text:?}");
                signs += found;
            }
        }
    };
    for length in 1..=3 {
        every_text(&characters, length, &mut check);
    }
    long_texts(&characters, 2_000, &mut check);
    assert!(signs > 0);
}
