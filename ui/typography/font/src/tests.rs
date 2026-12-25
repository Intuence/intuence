//! The reader's tests, on made-up fonts whose every number can be worked out by hand
//! (`made-fonts`). F1 to F6 are those of the plan for TASKS item 442, section 4.

use super::*;
use made_fonts as made;
use made_fonts::{A, ACUTE, Drawing, E, E_ACUTE, GRAVE, MISSING, Made, O, Part, SPACE, V};
use std::collections::BTreeSet;

const PLENTY: u32 = 10_000_000;

/// The pieces of one drawing, by its number. Many fonts here have a drawing 0 like any other, and
/// [`Font::outline`] refuses that one, so it is asked for behind it.
fn outline(font: &Font<'_>, number: u16) -> Result<Vec<Piece>, Flaw> {
    let mut room = vec![Spot::default(); MAX_POINTS];
    let mut steps = PLENTY;
    let outline = match number {
        0 => font.numbered(0, &mut room, &mut steps),
        _ => font.outline(Glyph(number), &mut room, &mut steps),
    }?;
    let mut pieces = Vec::new();
    outline.pieces(|piece| pieces.push(piece));
    assert_eq!(outline.extent().is_none(), pieces.is_empty());
    Ok(pieces)
}

/// A place in whole font units.
fn at((x, y): (i32, i32)) -> Point {
    Point {
        x: x * UNIT,
        y: y * UNIT,
    }
}

fn line(from: (i32, i32), to: (i32, i32)) -> Piece {
    Piece::Line(at(from), at(to))
}

fn curve(from: (i32, i32), control: (i32, i32), to: (i32, i32)) -> Piece {
    Piece::Curve(at(from), at(control), at(to))
}

/// The straight lines through these corners, back from the last to the first.
fn lines(corners: &[(i32, i32)]) -> Vec<Piece> {
    let last = corners.last().copied();
    let before = last.iter().chain(corners);
    before.zip(corners).map(|(&a, &b)| line(a, b)).collect()
}

/// The file of a font whose drawings are these, from number 0 on.
fn font_of(drawings: Vec<Vec<u8>>) -> Vec<u8> {
    made_of(drawings).write()
}

/// The same font, to change it.
fn made_of(drawings: Vec<Vec<u8>>) -> Made {
    let drawings: Vec<_> = drawings
        .into_iter()
        .map(|bytes| Drawing {
            bytes,
            width: 100,
            edge: 0,
        })
        .collect();
    let mut font = Made::new(&drawings, made::segments(&[('a', 0)]), true);
    // Each drawing stays where its outline has it.
    made::put16(font.table(b"head"), 16, 2);
    font
}

/// The drawings of a text, not placed yet. The accents of these tests are the acute and the grave.
fn unplaced(font: &Font<'_>, text: &str) -> Vec<Placed> {
    text.chars()
        .map(|c| {
            let glyph = font.glyph(c).expect("the font has it");
            Placed::new(glyph, matches!(c, '\u{300}' | '\u{301}'))
        })
        .collect()
}

/// Sets a line of characters: for each, how far the line moves on, and its place.
fn set(font: &Font<'_>, text: &str) -> Vec<(i32, i32, i32)> {
    let mut line = unplaced(font, text);
    let mut steps = PLENTY;
    font.place(&mut line, &mut steps).unwrap();
    line.iter().map(|one| (one.advance, one.x, one.y)).collect()
}

// F1: a good font.

#[test]
fn f1_the_good_font_says_what_was_put_in() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    assert_eq!(
        font.measures(),
        Measures {
            units: 1_000,
            above: 900,
            below: 250,
            gap: 40
        }
    );
    for (character, number) in made::characters() {
        assert_eq!(font.glyph(character), Some(Glyph(number)), "{character:?}");
    }
    assert_eq!(
        font.placing(),
        Placing {
            used: 3,
            left_out: 0,
            wrong: None
        }
    );

    assert_eq!(outline(&font, SPACE), Ok(vec![]));
    assert_eq!(
        outline(&font, MISSING),
        Ok(lines(&[(50, 0), (50, 400), (450, 400), (450, 0)]))
    );
    assert_eq!(
        outline(&font, A),
        Ok(lines(&[(0, 0), (300, 700), (600, 0)]))
    );
    assert_eq!(
        outline(&font, V),
        Ok(lines(&[(0, 700), (600, 700), (300, 0)]))
    );
    // Four control points: the outline passes halfway between each two. `hmtx` has the left edge
    // at 20 and the outline at 0, so all of it moves by 20.
    assert_eq!(
        outline(&font, O),
        Ok(vec![
            curve((220, 0), (20, 0), (20, 200)),
            curve((20, 200), (20, 400), (220, 400)),
            curve((220, 400), (420, 400), (420, 200)),
            curve((420, 200), (420, 0), (220, 0)),
        ])
    );
    let e = vec![
        line((400, 0), (0, 0)),
        line((0, 0), (0, 400)),
        curve((0, 400), (400, 400), (400, 0)),
    ];
    assert_eq!(outline(&font, E), Ok(e.clone()));
    let accent = lines(&[(150, 450), (150, 550), (250, 550), (250, 450)]);
    assert_eq!(outline(&font, E_ACUTE), Ok([e, accent].concat()));
}

#[test]
fn f1_the_box_holds_the_whole_drawing() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    let mut room = [Spot::default(); 16];
    let mut steps = PLENTY;
    let outline = font.outline(Glyph(E_ACUTE), &mut room, &mut steps).unwrap();
    assert_eq!(
        outline.extent(),
        Some(Extent {
            least: at((0, 0)),
            most: at((400, 550))
        })
    );
    // Here each side has a point of its own, and none is the first one.
    let file = font_of(vec![made::contours(&[&[
        (50, 50, true),
        (10, 60, true),
        (40, 90, false),
        (80, 70, true),
        (30, 20, true),
    ]])]);
    let font = Font::open(&file).unwrap();
    let outline = font.numbered(0, &mut room, &mut steps).unwrap();
    assert_eq!(
        outline.extent(),
        Some(Extent {
            least: at((10, 20)),
            most: at((80, 90))
        }),
        "each side"
    );
}

/// A drawing that says it has no contour is empty, as one without any bytes is.
#[test]
fn f1_a_drawing_without_a_contour_is_empty() {
    let file = font_of(vec![made::words([0; 5]), vec![]]);
    let font = Font::open(&file).unwrap();
    assert_eq!(outline(&font, 0), Ok(vec![]));
    assert_eq!(outline(&font, 1), Ok(vec![]));
}

/// That a font has nothing at all for a drawing is told without its outline. Where the answer is no,
/// the outline can still be empty or flawed: here are both kinds.
#[test]
fn f1_a_drawing_of_nothing_is_told_without_its_outline() {
    let mut whole = made_of(vec![
        made::square(0, 0, 100),
        vec![],
        made::words([0; 5]),
        made::square(0, 0, 100),
        made::parts(&[Part::moved(1, 0, 0)]),
        made::parts(&[Part::moved(3, 0, 0)]),
        made::words([0; 5]),
    ]);
    let file = whole.write();
    let font = Font::open(&file).unwrap();
    for (number, nothing, empty, what) in [
        (1, true, true, "no bytes"),
        (2, true, true, "no contour"),
        (3, false, false, "a box"),
        (4, false, true, "its one part is empty"),
        (5, false, false, "its one part is a box"),
    ] {
        assert_eq!(font.draws_nothing(Glyph(number)), nothing, "{what}");
        let pieces = outline(&font, number).unwrap();
        assert_eq!(pieces.is_empty(), empty, "the outline: {what}");
    }
    // Drawing 0 is a box here, but `outline` never gives it.
    let unfilled = Placed::EMPTY.glyph;
    assert!(font.draws_nothing(unfilled), "a place that nobody filled");

    // Drawing 6 with another end, which is the last number in the list of places.
    let places = whole.table(b"loca");
    let last = places.len() - 2;
    let start = u16::from_be_bytes([places[last - 4], places[last - 3]]);
    for (end, what) in [
        (start + 1, "one byte"),
        (start - 1, "it ends before it begins"),
        (u16::MAX, "it ends outside the font"),
    ] {
        let file = whole.clone().set16(b"loca", last, end).write();
        let font = Font::open(&file).unwrap();
        assert!(!font.draws_nothing(Glyph(6)), "{what}");
        assert_eq!(outline(&font, 6), Err(Flaw::CutShort), "{what}");
    }
}

/// The short ways to write points, which the made-up fonts do not use by themselves: one flag for
/// several points, and steps of one byte, whose sign stands in the flag. Before them stand three
/// bytes of hinting instructions, which are passed over.
#[test]
fn f1_points_in_the_short_forms() {
    let mut zigzag = made::words([1, 0, 0, 0, 0, 4, 3]);
    zigzag.extend([0xFF; 3]);
    // Up and to the right, and three more like it; then down and to the left.
    zigzag.extend([0x3F, 3, 0x07]);
    zigzag.extend([10, 10, 10, 10, 10]);
    zigzag.extend([20, 10, 10, 10, 40]);
    let file = font_of(vec![zigzag]);
    let font = Font::open(&file).unwrap();
    assert_eq!(
        outline(&font, 0),
        Ok(lines(&[(10, 20), (20, 30), (30, 40), (40, 50), (30, 10)]))
    );
}

/// A contour whose last point is a control point, and one whose first point is. From a point to
/// itself there is no line.
#[test]
fn f1_a_contour_that_ends_in_a_curve() {
    let (a, b, control) = ((0, 0, true), (100, 0, true), (100, 100, false));
    let file = font_of(vec![
        made::contours(&[&[a, b, control]]),
        made::contours(&[&[control, a, b]]),
    ]);
    let font = Font::open(&file).unwrap();
    let straight = line((0, 0), (100, 0));
    let curved = curve((100, 0), (100, 100), (0, 0));
    assert_eq!(outline(&font, 0), Ok(vec![straight, curved]));
    assert_eq!(outline(&font, 1), Ok(vec![curved, straight]), "it is first");
}

/// Only the first three drawings have a width of their own. The others have the third's, and their
/// left edges stand one after the other behind the three.
#[test]
fn f1_drawings_without_a_width_share_the_last_one() {
    let file = Made::good().set16(b"hhea", 34, 3).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "oe"), [600, 600]);
    // The next two numbers of the table were V's width, 600, and its edge, 0. They are V's and o's
    // edges now.
    assert_eq!(
        outline(&font, V),
        Ok(lines(&[(600, 700), (1_200, 700), (900, 0)])),
        "V's edge"
    );
    let o = outline(&font, O).unwrap();
    assert_eq!(o[0], curve((200, 0), (0, 0), (0, 200)), "o's edge");
}

#[test]
fn f1_the_heights_come_from_os2_when_it_asks() {
    let mut font = Made::good();
    let mut os2 = vec![0; 96];
    made::put16(&mut os2, 0, 4);
    made::put16(&mut os2, 68, 1_069);
    made::put16(&mut os2, 70, (-293_i16).cast_unsigned());
    *font.table(b"OS/2") = os2;
    let above = |font: &Made| Font::open(&font.write()).unwrap().measures().above;
    assert_eq!(above(&font), 900, "it does not ask");
    let asks = font.set16(b"OS/2", 62, 0x80);
    let file = asks.write();
    assert_eq!(
        Font::open(&file).unwrap().measures(),
        Measures {
            units: 1_000,
            above: 1_069,
            below: 293,
            gap: 0
        }
    );
    assert_eq!(
        above(&asks.set16(b"OS/2", 0, 3)),
        900,
        "an older table cannot ask"
    );
}

// F2: every refusal and every flaw, by its name.

/// One number for each refusal. A new one does not compile until it is listed here, and then the
/// test below asks for a font that has it.
const REFUSALS: usize = 15;
fn number(refusal: Refusal) -> usize {
    match refusal {
        Refusal::TooLarge => 0,
        Refusal::NotThisKind => 1,
        Refusal::Directory => 2,
        Refusal::DirectoryNotInOrder(_) => 3,
        Refusal::OutsideFile(_) => 4,
        Refusal::Missing(_) => 5,
        Refusal::TooSmall(_) => 6,
        Refusal::WrongField(_) => 7,
        Refusal::Units => 8,
        Refusal::NoDrawings => 9,
        Refusal::Widths => 10,
        Refusal::FormOfPlaces => 11,
        Refusal::NoCharacters => 12,
        Refusal::CharactersNotInOrder => 13,
        Refusal::RuleLeadsOn => 14,
    }
}

/// The good font's file with some bytes changed.
fn with_bytes(at: usize, bytes: &[u8]) -> Vec<u8> {
    let mut file = Made::good().write();
    file[at..at + bytes.len()].copy_from_slice(bytes);
    file
}

/// The good font with one table shortened to `length`.
fn shortened(name: &[u8; 4], length: usize) -> Vec<u8> {
    let mut font = Made::good();
    font.table(name).truncate(length);
    font.write()
}

/// The good font with another list of characters.
fn listing(list: Vec<u8>) -> Vec<u8> {
    let font = Made::new(&made::drawings(), list, false);
    font.write()
}

#[test]
fn f2_every_refusal_has_its_name() {
    let good = Made::good;
    let set = |name: &[u8; 4], at, value| good().set16(name, at, value).write();
    let mut version_4 = vec![0; 77];
    made::put16(&mut version_4, 0, 4);
    let mut short_os2 = good();
    *short_os2.table(b"OS/2") = version_4;
    let segments = |list: &[u16]| listing(made::words(list.iter().copied()));
    // A list in form 12 that says it is 65,536 bytes longer than it is.
    let mut long_groups = made::groups(&[(66, 66, 1)]);
    made::put16(&mut long_groups, 4, 1);

    let mut cases: Vec<(String, Vec<u8>, Refusal)> = vec![
        (
            "one byte too many".into(),
            vec![0; MAX_FILE + 1],
            Refusal::TooLarge,
        ),
        ("no bytes".into(), vec![], Refusal::NotThisKind),
        (
            "the other outlines".into(),
            with_bytes(0, b"OTTO"),
            Refusal::NotThisKind,
        ),
        (
            "a collection".into(),
            with_bytes(0, b"ttcf"),
            Refusal::NotThisKind,
        ),
        (
            "65 tables".into(),
            with_bytes(4, &[0, 65]),
            Refusal::Directory,
        ),
        // Inside the first table's own entry. After it, that table is what is missing.
        (
            "a list cut short".into(),
            good().write()[..20].to_vec(),
            Refusal::Directory,
        ),
        (
            // The good font's first table is GDEF, and its second GPOS.
            "a table twice".into(),
            with_bytes(12 + 16, b"GDEF"),
            Refusal::DirectoryNotInOrder(GDEF),
        ),
        (
            "tables in the wrong order".into(),
            with_bytes(12, b"zzzz"),
            Refusal::DirectoryNotInOrder(GPOS),
        ),
        (
            "a place past the end".into(),
            with_bytes(12 + 8, &[0xFF; 4]),
            Refusal::OutsideFile(GDEF),
        ),
        (
            "a length past the end".into(),
            with_bytes(12 + 12, &[0xFF; 4]),
            Refusal::OutsideFile(GDEF),
        ),
        (
            "OS/2 cut short".into(),
            short_os2.write(),
            Refusal::TooSmall(OS2),
        ),
        ("no units".into(), set(b"head", 18, 0), Refusal::Units),
        ("too few units".into(), set(b"head", 18, 15), Refusal::Units),
        (
            "too many units".into(),
            set(b"head", 18, 16_385),
            Refusal::Units,
        ),
        ("no drawing".into(), set(b"maxp", 4, 0), Refusal::NoDrawings),
        ("no width".into(), set(b"hhea", 34, 0), Refusal::Widths),
        (
            "a width too many".into(),
            set(b"hhea", 34, 10),
            Refusal::Widths,
        ),
        (
            "a third form of places".into(),
            set(b"head", 50, 2),
            Refusal::FormOfPlaces,
        ),
        (
            "another platform's list".into(),
            set(b"cmap", 4, 1),
            Refusal::NoCharacters,
        ),
        (
            "a list in form 6".into(),
            set(b"cmap", 12, 6),
            Refusal::NoCharacters,
        ),
        (
            "too many lists".into(),
            set(b"cmap", 2, 65),
            Refusal::WrongField(CMAP),
        ),
        (
            "a cut list".into(),
            set(b"cmap", 14, 0xFFFF),
            Refusal::TooSmall(CMAP),
        ),
        (
            "half a segment".into(),
            set(b"cmap", 18, 3),
            Refusal::WrongField(CMAP),
        ),
        (
            "no segment".into(),
            set(b"cmap", 18, 0),
            Refusal::WrongField(CMAP),
        ),
        (
            "a segment that ends before it starts".into(),
            segments(&[4, 32, 0, 4, 0, 0, 0, 64, 0xFFFF, 0, 65, 0xFFFF, 0, 1, 0, 0]),
            Refusal::CharactersNotInOrder,
        ),
        (
            "segments that share a character".into(),
            segments(&[
                4, 32, 0, 4, 0, 0, 0, 0xFFFF, 0xFFFF, 0, 65, 0xFFFF, 0, 1, 0, 0,
            ]),
            Refusal::CharactersNotInOrder,
        ),
        (
            "segments without their end".into(),
            segments(&[4, 24, 0, 2, 0, 0, 0, 66, 0, 65, 0, 0]),
            Refusal::CharactersNotInOrder,
        ),
        (
            "a list too short for its arrays".into(),
            segments(&[4, 28, 0, 4, 0, 0, 0, 65, 0xFFFF, 0, 65, 0xFFFF, 0, 1]),
            Refusal::TooSmall(CMAP),
        ),
        (
            "a group that ends before it starts".into(),
            listing(made::groups(&[(66, 65, 1)])),
            Refusal::CharactersNotInOrder,
        ),
        (
            "groups that share a character".into(),
            listing(made::groups(&[(65, 66, 1), (66, 67, 1)])),
            Refusal::CharactersNotInOrder,
        ),
        (
            "a group past the last character".into(),
            listing(made::groups(&[(65, 0x11_0000, 1)])),
            Refusal::CharactersNotInOrder,
        ),
        (
            "a cut list of groups".into(),
            listing(long_groups),
            Refusal::TooSmall(CMAP),
        ),
    ];
    // Tables that must be there, and the fewest bytes each can have in the good font.
    for (tag, least) in [
        (HEAD, 54),
        (MAXP, 32),
        (HHEA, 36),
        (HMTX, 36),
        (LOCA, 20),
        (CMAP, 4),
    ] {
        let short = shortened(&tag.0, least - 1);
        cases.push((format!("{tag:?} cut short"), short, Refusal::TooSmall(tag)));
    }
    // The other form of the places has 4 bytes for each.
    let mut long = Made::new(&made::drawings(), made::segments(&made::characters()), true);
    long.table(&LOCA.0).truncate(39);
    let what = "long places cut short".into();
    cases.push((what, long.write(), Refusal::TooSmall(LOCA)));
    for tag in [HEAD, MAXP, HHEA, HMTX, LOCA, CMAP, GLYF] {
        let mut font = good();
        font.remove(&tag.0);
        cases.push((format!("no {tag:?}"), font.write(), Refusal::Missing(tag)));
    }
    for (tag, field, value) in [
        (HEAD, 0, 2),
        (HEAD, 12, 0),
        (HEAD, 52, 1),
        (MAXP, 0, 0),
        (HHEA, 0, 2),
        (HHEA, 32, 1),
        (CMAP, 0, 1),
    ] {
        let name = format!("{tag:?}'s field at {field}");
        cases.push((name, set(&tag.0, field, value), Refusal::WrongField(tag)));
    }

    let mut seen = BTreeSet::new();
    for (name, file, expected) in &cases {
        assert_eq!(Font::open(file).err(), Some(*expected), "{name}");
        seen.insert(number(*expected));
    }

    // Wrong placing rules do not refuse the font. The text is set without them.
    let leads_on = made::rule_elsewhere(9, 0, &[made::rule(2, 0, &[])]);
    let leads_on = made::rules(*b"latn", &[(*b"kern", &[0])], &[leads_on]);
    let too_many: Vec<u16> = (0..33).collect();
    let too_many = made::rules(
        *b"latn",
        &[(*b"kern", &too_many)],
        &vec![made::rule(2, 0, &[]); 33],
    );
    let numbers: Vec<u16> = (0..33).collect();
    let (some, others) = numbers.split_at(17);
    let too_many_in_two = made::rules(
        *b"latn",
        &[(*b"kern", some), (*b"mark", others)],
        &vec![made::rule(2, 0, &[]); 33],
    );
    // The good table with one field changed.
    let changed = |tag: Tag, at, value| {
        let mut table = good().table(&tag.0).clone();
        made::put16(&mut table, at, value);
        table
    };
    let one_rule = [made::rule(2, 0, &[])];
    let no_such_rule = made::rules(*b"latn", &[(*b"kern", &[1])], &one_rule);
    let no_such_feature =
        made::rules_by_script(&[(*b"latn", &[1])], &[(*b"kern", &[0])], &one_rule);
    let one_feature_often =
        made::rules_by_script(&[(*b"latn", &[0; 257])], &[(*b"kern", &[0])], &one_rule);
    let one_rule_often = made::rules(*b"latn", &[(*b"kern", &[0; 33])], &one_rule);
    let wrong = Refusal::WrongField(GPOS);
    let cases = [
        ("version 2", GPOS, changed(GPOS, 0, 2), wrong),
        ("cut short", GPOS, vec![0, 1], wrong),
        // The list of scripts begins at 10.
        ("257 scripts", GPOS, changed(GPOS, 10, 257), wrong),
        ("257 features", GPOS, one_feature_often, wrong),
        ("33 rules", GPOS, too_many, wrong),
        ("33 rules of two features", GPOS, too_many_in_two, wrong),
        ("one rule 33 times", GPOS, one_rule_often, wrong),
        ("no such rule", GPOS, no_such_rule, wrong),
        ("no such feature", GPOS, no_such_feature, wrong),
        (
            "version 2 of the kinds",
            GDEF,
            changed(GDEF, 0, 2),
            Refusal::WrongField(GDEF),
        ),
        ("elsewhere twice", GPOS, leads_on, Refusal::RuleLeadsOn),
    ];
    for (name, tag, table, expected) in cases {
        let mut font = good();
        *font.table(&tag.0) = table;
        let file = font.write();
        let font = Font::open(&file).unwrap();
        assert_eq!(
            font.placing(),
            Placing {
                used: 0,
                left_out: 0,
                wrong: Some(expected)
            },
            "{name}"
        );
        assert_eq!(set_widths(&font, "AV"), [600, 600]);
        seen.insert(number(expected));
    }
    let all: BTreeSet<_> = (0..REFUSALS).collect();
    assert_eq!(seen, all, "each refusal has its font");
}

fn set_widths(font: &Font<'_>, text: &str) -> Vec<i32> {
    set(font, text).into_iter().map(|one| one.0).collect()
}

/// The other side of each limit of `open`.
#[test]
fn f2_what_is_just_allowed_opens() {
    let mut largest = Made::good().write();
    largest.resize(MAX_FILE, 0);
    assert!(Font::open(&largest).is_ok());
    for units in [16, 16_384] {
        let file = Made::good().set16(b"head", 18, units).write();
        assert_eq!(Font::open(&file).unwrap().measures().units, units);
    }
    // 64 tables: the good font's nine and 55 that the reader does not know.
    let mut font = Made::good();
    for index in 0..55 {
        font.table(&[b'x', b'x', b'0' + index / 10, b'0' + index % 10]);
    }
    assert!(Font::open(&font.write()).is_ok());
    font.table(b"xx99");
    assert_eq!(Font::open(&font.write()).unwrap_err(), Refusal::Directory);
    // 64 lists of characters, of which only the last is of a platform that the reader knows.
    let mut lists = made::words([0, 64]);
    for index in 0..64 {
        let platform = if index == 63 { 3 } else { 9 };
        lists.extend(made::words([platform, 1, 0, 4 + 64 * 8]));
    }
    lists.extend(made::segments(&[('B', V)]));
    let mut font = Made::good();
    *font.table(b"cmap") = lists;
    let file = font.write();
    assert_eq!(Font::open(&file).unwrap().glyph('B'), Some(Glyph(V)));
    // 256 scripts, of which the first is Latin's, so no other is looked at.
    let file = Made::good().set16(b"GPOS", 10, 256).write();
    assert_eq!(Font::open(&file).unwrap().placing().used, 3);
    // 32 rules.
    let numbers: Vec<u16> = (0..32).collect();
    let rules = vec![made::rule(2, 0, &[]); 32];
    let mut font = Made::good();
    *font.table(b"GPOS") = made::rules(*b"latn", &[(*b"kern", &numbers)], &rules);
    let file = font.write();
    assert_eq!(
        Font::open(&file).unwrap().placing(),
        Placing {
            used: 32,
            left_out: 0,
            wrong: None
        }
    );
}

/// One number for each flaw, as above.
const FLAWS: usize = 12;
fn flaw_number(flaw: Flaw) -> usize {
    match flaw {
        Flaw::CutShort => 0,
        Flaw::ContoursNotInOrder => 1,
        Flaw::TooManyPoints => 2,
        Flaw::NoRoom => 3,
        Flaw::TooManyParts => 4,
        Flaw::TooDeep => 5,
        Flaw::PartMissing => 6,
        Flaw::PartNotPlaced => 7,
        Flaw::PartTurnedTwice => 8,
        Flaw::TooFar => 9,
        Flaw::TooMuchWork => 10,
        Flaw::Unfilled => 11,
    }
}

/// Points on a line, with a step up and down between them.
fn many(points: usize) -> Vec<u8> {
    let dots: Vec<made::Dot> = (0..points)
        .map(|index| (0, i16::try_from(index % 2).unwrap(), true))
        .collect();
    made::contours(&[&dots])
}

/// Two points, each 32,767 units further in one direction than the one before it. `flag` says that
/// the other direction takes no bytes.
fn two_steps(flag: u8) -> Vec<u8> {
    let mut bytes = made::words([1, 0, 0, 0, 0, 1, 0]);
    bytes.extend([flag; 2]);
    bytes.extend(made::words([32_767; 2]));
    bytes
}

/// A part that is placed by two points: one of the whole so far, and one of its own.
fn met(number: u16, whole: u16, own: u16) -> Part {
    Part {
        number,
        flags: 0x0001,
        rest: made::words([whole, own]),
    }
}

#[test]
fn f2_every_flaw_has_its_name() {
    let square = || made::square(0, 0, 100);
    let mut wrong_ends = made::contours(&[&[(0, 0, true)], &[(9, 9, true)]]);
    made::put16(&mut wrong_ends, 10, 1);
    let mut cut = square();
    cut.truncate(20);
    let drawings = vec![
        // 0 to 3
        square(),
        wrong_ends,
        cut,
        many(MAX_POINTS + 1),
        // 4: contains itself
        made::parts(&[Part::moved(4, 0, 0)]),
        // 5: a part whose number is the first that the font does not have
        made::parts(&[Part::moved(20, 0, 0)]),
        // 6 to 8: placed by a point that is not there, in the whole and in the part
        made::parts(&[met(0, 0, 0)]),
        made::parts(&[Part::moved(0, 0, 0), met(0, 4, 0)]),
        made::parts(&[Part::moved(0, 0, 0), met(0, 0, 4)]),
        // 9: turned in two ways
        made::parts(&[Part::moved(0, 0, 0).turned(0x0008 | 0x0040, &[1, 1, 1])]),
        // 10 and 11: too far, in one step and by a turn
        made::parts(&[Part::moved(0, 32_767, 0)]),
        made::parts(&[Part::moved(12, 0, 0).turned(0x0008, &[0x7FFF])]),
        // 12: a box from 20,000 on
        made::square(20_000, 0, 100),
        // 13: 257 parts with nothing in them: drawing 14 is empty
        made::parts(&vec![Part::moved(14, 0, 0); MAX_PARTS + 1]),
        vec![],
        // 15 and 16: too far to the right, and too far up, without any part
        two_steps(0x21),
        two_steps(0x11),
        // 17: a part that goes too far up
        made::parts(&[Part::moved(0, 0, 32_767)]),
        // 18: a part's distance, once it is scaled by a half more, is 45,000. The box, from -30,000
        // on, would come back to where a point can be.
        made::parts(&[Part::moved(19, 30_000, 0).turned(0x0808, &[0x6000])]),
        made::square(-20_000, 0, 100),
    ];
    let file = font_of(drawings);
    let font = Font::open(&file).unwrap();
    let mut seen = BTreeSet::new();
    for (drawing, expected) in [
        (1, Flaw::ContoursNotInOrder),
        (2, Flaw::CutShort),
        (3, Flaw::TooManyPoints),
        (4, Flaw::TooDeep),
        (5, Flaw::PartMissing),
        (6, Flaw::PartNotPlaced),
        (7, Flaw::PartNotPlaced),
        (8, Flaw::PartNotPlaced),
        (9, Flaw::PartTurnedTwice),
        (10, Flaw::TooFar),
        (11, Flaw::TooFar),
        (13, Flaw::TooManyParts),
        (15, Flaw::TooFar),
        (16, Flaw::TooFar),
        (17, Flaw::TooFar),
        (18, Flaw::TooFar),
    ] {
        assert_eq!(outline(&font, drawing), Err(expected), "drawing {drawing}");
        seen.insert(flaw_number(expected));
    }
    // A box has four points and takes 5 steps: one more for looking it up.
    for (places, mut steps, expected) in [
        (3, 5, Some(Flaw::NoRoom)),
        (4, 4, Some(Flaw::TooMuchWork)),
        (4, 5, None),
    ] {
        let mut room = vec![Spot::default(); places];
        let outline = font.numbered(0, &mut room, &mut steps);
        assert_eq!(outline.err(), expected, "{places} places");
        seen.extend(expected.map(flaw_number));
    }
    let mut steps = PLENTY;
    let unfilled = font.outline(Placed::EMPTY.glyph, &mut [], &mut steps);
    seen.extend(unfilled.err().map(flaw_number));
    let all: BTreeSet<_> = (0..FLAWS).collect();
    assert_eq!(seen, all, "each flaw has its drawing");
    // The font around them is as good as before.
    assert_eq!(
        outline(&font, 0),
        Ok(lines(&[(0, 0), (0, 100), (100, 100), (100, 0)]))
    );
}

/// A place that nobody filled names drawing 0, and here that is a real box. It gives a flaw, so the
/// caller draws a box of its own and never the font's drawing (ADR-0024 T2 (f)), and nothing is paid
/// for. As a part of another drawing, number 0 is one like any other.
#[test]
fn f2_an_empty_place_is_not_drawn() {
    let whole = made::parts(&[Part::moved(0, 0, 0)]);
    let file = font_of(vec![made::square(0, 0, 100), whole]);
    let font = Font::open(&file).unwrap();
    let mut room = vec![Spot::default(); MAX_POINTS];
    let mut steps = PLENTY;
    let outline = font.outline(Placed::EMPTY.glyph, &mut room, &mut steps);
    assert_eq!(outline.err(), Some(Flaw::Unfilled));
    assert_eq!(steps, PLENTY, "nothing is paid for");
    let mut steps = PLENTY;
    let outline = font.outline(Glyph(1), &mut room, &mut steps);
    let box_of_100 = Extent {
        least: at((0, 0)),
        most: at((100, 100)),
    };
    assert_eq!(
        outline.map(|outline| outline.extent()),
        Ok(Some(box_of_100)),
        "drawing 0 as a part"
    );
}

/// What is printed of a font: a table's name if all of it can be, and nothing else of its bytes.
#[test]
fn f2_only_printable_names_are_printed() {
    let printed = |name: &[u8; 4]| format!("{:?}", Tag(*name));
    for name in [b"GPOS", b"OS/2", b"cvt ", b" ~ ~"] {
        assert_eq!(printed(name).as_bytes(), name);
    }
    for name in [
        b"\x1B[2J",
        b"\x1Fabc",
        b"a\nbc",
        b"abc\x7F",
        b"ab\xC3\xA9",
        b"\xFF\xFE\xFD\xFC",
    ] {
        assert_eq!(printed(name), "????", "{name:02X?}");
    }
    // The second name in the font's list of tables. It now belongs before the first one.
    let mut file = Made::good().write();
    file[28..32].copy_from_slice(b"\x1B[2J");
    let refused = Font::open(&file).unwrap_err();
    assert_eq!(format!("{refused:?}"), "DirectoryNotInOrder(????)");
    assert_eq!(format!("{:?}", Bytes::new(b"GPOS")), "Bytes { .. }");
}

// F3: cut short.

/// The file, cut at every length: all of it is needed, so every cut is refused.
#[test]
fn f3_a_file_cut_short_is_refused() {
    let file = Made::good().write();
    assert!(Font::open(&file).is_ok());
    // Its last table, `maxp`, ends where the file does.
    for length in 0..file.len() {
        assert!(Font::open(&file[..length]).is_err(), "{length} bytes");
    }
}

/// Each table, cut at every length: the font is refused, or a drawing is, or what comes out is what
/// the whole font gives. A cut in the placing rules only takes some of them away.
#[test]
fn f3_a_table_cut_short_gives_no_wrong_answer() {
    let whole = Made::good().write();
    let whole = Font::open(&whole).unwrap();
    for name in [
        b"head", b"maxp", b"hhea", b"hmtx", b"loca", b"glyf", b"cmap", b"GPOS", b"GDEF",
    ] {
        for length in 0..Made::good().table(name).len() {
            let file = shortened(name, length);
            let Ok(font) = Font::open(&file) else {
                continue;
            };
            assert_eq!(font.measures(), whole.measures());
            for (character, number) in made::characters() {
                assert_eq!(font.glyph(character), Some(Glyph(number)));
                if let Ok(pieces) = outline(&font, number) {
                    assert_eq!(
                        Ok(pieces),
                        outline(&whole, number),
                        "{name:?}, {length} bytes"
                    );
                }
            }
            for text in ["AVA", "Vo", "e\u{301}\u{300}"] {
                let placed = set(&font, text);
                assert_eq!(placed.len(), text.chars().count());
                assert!(placed.iter().all(|one| (0..=600).contains(&one.0)));
            }
        }
    }
}

// F4: parts inside parts.

/// Drawing n is made of drawing n + 1 alone, and the last is a box.
fn deep(levels: usize) -> Vec<Vec<u8>> {
    let mut drawings: Vec<_> = (0..levels)
        .map(|n| made::parts(&[Part::moved(u16::try_from(n + 1).unwrap(), 1, 0)]))
        .collect();
    drawings.push(made::square(0, 0, 100));
    drawings
}

#[test]
fn f4_eight_deep_passes_and_nine_does_not() {
    let file = font_of(deep(MAX_DEPTH));
    let font = Font::open(&file).unwrap();
    // Each level moved it by 1.
    assert_eq!(
        outline(&font, 0),
        Ok(lines(&[(8, 0), (8, 100), (108, 100), (108, 0)]))
    );
    let file = font_of(deep(MAX_DEPTH + 1));
    let font = Font::open(&file).unwrap();
    assert_eq!(outline(&font, 0), Err(Flaw::TooDeep));
    assert!(outline(&font, 1).is_ok());
}

#[test]
fn f4_256_parts_pass_and_257_do_not() {
    // Counted in all: one drawing with 15 parts, each with 16 of its own, has 255. With one more
    // it has 256, and with two 257.
    let inner = made::parts(&vec![Part::moved(3, 0, 0); 16]);
    let outer = |more: usize| {
        let mut all = vec![Part::moved(2, 0, 0); 15];
        all.extend(vec![Part::moved(3, 0, 0); more]);
        made::parts(&all)
    };
    let file = font_of(vec![outer(1), outer(2), inner, made::square(0, 0, 1)]);
    let font = Font::open(&file).unwrap();
    assert_eq!(outline(&font, 0).unwrap().len(), (15 * 16 + 1) * 4);
    assert_eq!(outline(&font, 1), Err(Flaw::TooManyParts));
}

#[test]
fn f4_10_000_points_pass_and_10_001_do_not() {
    let two = |a, b| made::parts(&[Part::moved(a, 0, 0), Part::moved(b, 0, 0)]);
    let file = font_of(vec![two(2, 2), two(2, 3), many(5_000), many(5_001)]);
    let font = Font::open(&file).unwrap();
    assert_eq!(outline(&font, 0).unwrap().len(), MAX_POINTS);
    assert_eq!(outline(&font, 1), Err(Flaw::TooManyPoints));
}

/// Eight levels of 1,000 empty parts each would be 10²⁴ steps without one point.
#[test]
fn f4_empty_parts_in_empty_parts_end_soon() {
    let mut drawings: Vec<_> = (1..=8)
        .map(|next| made::parts(&vec![Part::moved(next, 0, 0); 1_000]))
        .collect();
    drawings.push(vec![]);
    let file = font_of(drawings);
    let font = Font::open(&file).unwrap();
    let mut steps = PLENTY;
    let flaw = font.numbered(0, &mut [], &mut steps).unwrap_err();
    assert_eq!(flaw, Flaw::TooManyParts);
    assert!(PLENTY - steps <= 300, "{} steps", PLENTY - steps);
}

#[test]
fn f4_parts_are_turned_scaled_and_moved() {
    // Half: 14 bits after the point.
    const HALF: i16 = 0x2000;
    const ONE: i16 = 0x4000;
    let scaled = |flags: u16| {
        let mut part = Part::moved(0, 100, 40).turned(0x0008, &[HALF]);
        part.flags |= flags;
        made::parts(&[part])
    };
    let file = font_of(vec![
        made::contours(&[&[(0, 0, true), (0, 200, true), (100, 0, true)]]),
        scaled(0),
        scaled(0x0800),
        scaled(0x1000),
        scaled(0x1800),
        // Half as wide, and as high as it was.
        made::parts(&[Part::moved(0, 0, 0).turned(0x0040, &[HALF, ONE])]),
        // A quarter turn to the left: x goes up, and y goes left.
        made::parts(&[Part::moved(0, 0, 0).turned(0x0080, &[0, ONE, -ONE, 0])]),
        // Its third point on the second point of the whole.
        made::parts(&[Part::moved(0, 0, 0), met(0, 1, 2)]),
        // One-byte distances with a sign.
        made::parts(&[Part {
            number: 0,
            flags: 0x0002,
            rest: vec![0xFF, 2],
        }]),
        // 128 units at 1/16,384 of their size are half of a 64th. It goes to the higher of the two
        // whole numbers beside it: 1 from a half, and 0 from minus a half.
        made::parts(&[Part::moved(10, 0, 0).turned(0x0008, &[1])]),
        made::contours(&[&[(128, 0, true), (-128, 0, true), (0, 128, true)]]),
        // As drawing 7, with one byte for each point's number.
        made::parts(&[
            Part::moved(0, 0, 0),
            Part {
                number: 0,
                flags: 0,
                rest: vec![1, 2],
            },
        ]),
    ]);
    let font = Font::open(&file).unwrap();
    let moved = lines(&[(100, 40), (100, 140), (150, 40)]);
    assert_eq!(outline(&font, 1), Ok(moved.clone()), "neither flag");
    assert_eq!(
        outline(&font, 2),
        Ok(lines(&[(50, 20), (50, 120), (100, 20)])),
        "the distance is scaled too"
    );
    assert_eq!(outline(&font, 3), Ok(moved.clone()), "it is not");
    assert_eq!(outline(&font, 4), Ok(moved), "both flags are as neither");
    assert_eq!(outline(&font, 5), Ok(lines(&[(0, 0), (0, 200), (50, 0)])));
    assert_eq!(outline(&font, 6), Ok(lines(&[(0, 0), (-200, 0), (0, 100)])));
    let first = lines(&[(0, 0), (0, 200), (100, 0)]);
    let second = lines(&[(-100, 200), (-100, 400), (0, 200)]);
    assert_eq!(outline(&font, 7), Ok([first, second].concat()));
    assert_eq!(outline(&font, 11), outline(&font, 7), "one byte each");
    assert_eq!(outline(&font, 8), Ok(lines(&[(-1, 2), (-1, 202), (99, 2)])));
    let (right, left, up) = (
        Point { x: 1, y: 0 },
        Point { x: 0, y: 0 },
        Point { x: 0, y: 1 },
    );
    assert_eq!(
        outline(&font, 9),
        Ok(vec![
            Piece::Line(up, right),
            Piece::Line(right, left),
            Piece::Line(left, up),
        ]),
        "to the nearest"
    );
}

/// A point can grow almost fourfold at each level. It is stopped at the first level where it is too
/// far, long before 32 bits end.
#[test]
fn f4_growing_parts_stop_at_the_format_s_end() {
    let mut drawings: Vec<_> = (1..=8)
        .map(|next| made::parts(&[Part::moved(next, 0, 0).turned(0x0080, &[0x7FFF; 4])]))
        .collect();
    drawings.push(made::square(0, 0, 1_000));
    let file = font_of(drawings);
    let font = Font::open(&file).unwrap();
    // The far corner is at (1,000, 1,000), then almost (4,000, 4,000), (16,000, 16,000), (64,000,
    // 64,000).
    for (drawing, expected) in [(7, true), (6, true), (5, false), (0, false)] {
        let outline = outline(&font, drawing);
        assert_eq!(outline.is_ok(), expected, "drawing {drawing}");
        if let Err(flaw) = outline {
            assert_eq!(flaw, Flaw::TooFar);
        }
    }
    // The format's own ends are not too far.
    // From one end to the other is more than two distances can say, so there are two stops between.
    let ends = made::contours(&[&[
        (-32_768, -32_768, true),
        (-1, -1, true),
        (0, 0, true),
        (32_767, 0, true),
        (0, 32_767, true),
    ]]);
    let file = font_of(vec![ends, made::parts(&[Part::moved(0, 1, 0)])]);
    let font = Font::open(&file).unwrap();
    assert!(outline(&font, 0).is_ok());
    assert_eq!(outline(&font, 1), Err(Flaw::TooFar), "one unit further");
}

// F5: kerning and accents.

#[test]
fn f5_pairs_come_together_and_accents_find_their_place() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "AVA"), [520, 530, 600]);
    assert_eq!(set_widths(&font, "Vo"), [560, 440], "from the second table");
    assert_eq!(
        set_widths(&font, "VV AA"),
        [600, 600, 250, 600, 600],
        "in no table"
    );
    assert_eq!(set_widths(&font, " V"), [250, 600], "a space has no pairs");
    // The rule for pairs does not see the accent between them. The accent has no place on A.
    assert_eq!(
        set(&font, "A\u{301}V"),
        [(520, 0, 0), (0, 0, 0), (600, 0, 0)]
    );
    // The accent's (50, 500) meets the letter's (200, 450): 150 to the right and 50 down, from the
    // letter's place, which is 440 back.
    assert_eq!(set(&font, "e\u{301}"), [(440, 0, 0), (0, -290, -50)]);
    // A grave on the acute: its (50, 500) meets (50, 650), so it is 150 above the acute.
    assert_eq!(
        set(&font, "Ve\u{301}\u{300}"),
        [(600, 0, 0), (440, 0, 0), (0, -290, -50), (0, -290, 100)]
    );
    // An accent with nothing before it stays where it is.
    assert_eq!(set(&font, "\u{301}e"), [(0, 0, 0), (440, 0, 0)]);
    // Nothing to place is no fault.
    assert!(set(&font, "").is_empty());
}

/// The good font with other rules, for any script.
fn ruled(features: &[made::Feature<'_>], rules: &[Vec<u8>]) -> Made {
    let mut font = Made::good();
    *font.table(b"GPOS") = made::rules(*b"DFLT", features, rules);
    font
}

/// Where the structure begins whose place stands in the field of `table` at `field`, if that place
/// is counted from the table's start.
fn child(table: &[u8], field: usize) -> usize {
    u16::from_be_bytes([table[field], table[field + 1]]).into()
}

/// The widths of a line in a font whose one rule is `rule`, and how many rules the reader uses.
fn by_rule(rule: Vec<u8>, text: &str) -> (Vec<i32>, usize) {
    let file = ruled(&[(*b"kern", &[0])], &[rule]).write();
    let font = Font::open(&file).unwrap();
    let placing = font.placing();
    assert_eq!(placing.wrong, None);
    (set_widths(&font, text), placing.used)
}

/// The same for one table of pairs.
fn by_pairs(table: Vec<u8>, text: &str) -> Vec<i32> {
    by_rule(made::rule(2, 0, &[table]), text).0
}

#[test]
fn f5_rules_elsewhere_and_by_ranges_are_the_same_rules() {
    let near = || made::pairs_by_list(&[(A, &[(V, -80)])]);
    let kern: &[made::Feature<'_>] = &[(*b"kern", &[0])];
    let elsewhere = || made::rule_elsewhere(2, 0, &[near()]);
    assert_eq!(by_rule(elsewhere(), "AVA"), (vec![520, 600, 600], 1));
    // In another version, or with a place of 0, it leads nowhere, and the rule is left out.
    for (field, value, what) in [(0, 2, "version 2"), (6, 0, "a place of 0")] {
        let mut rule = elsewhere();
        let at = child(&rule, 6) + field;
        made::put16(&mut rule, at, value);
        assert_eq!(by_rule(rule, "AV"), (vec![600, 600], 0), "{what}");
    }
    // Of its two tables, the second says that it is for accents. It is not read as one of pairs.
    let far = made::pairs_by_list(&[(E, &[(V, -80)])]);
    let mut rule = made::rule_elsewhere(2, 0, &[far, near()]);
    let second = child(&rule, 8);
    made::put16(&mut rule, second + 2, 4);
    assert_eq!(by_rule(rule, "AV"), (vec![600, 600], 1), "of two forms");
    // The first says which form the whole rule has. In a form that this reader does not know, the
    // second is not looked at, though it is one of pairs.
    let far = made::pairs_by_list(&[(E, &[(V, -80)])]);
    let mut rule = made::rule_elsewhere(2, 0, &[far, near()]);
    let first = child(&rule, 6);
    made::put16(&mut rule, first + 2, 8);
    assert_eq!(by_rule(rule, "AV"), (vec![600, 600], 0), "of form 8 first");

    // Everything from A to o on the left, as one range, in class 1 by a list of classes; V alone
    // on the right.
    let mut table = made::words([2, 0, 0x0004, 0, 0, 0, 2, 2, 0, 0, 0]);
    table.extend((-30_i16).to_be_bytes());
    let table = made::with(
        table,
        [
            (2, made::covers_ranges(&[(A, O, 0)])),
            (8, made::classes_from(A, &[1, 0, 1])),
            (10, made::classes(&[(V, V, 1)])),
        ],
    );
    let file = ruled(kern, &[made::rule(2, 0, &[table])]).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "AVoVV"), [570, 600, 410, 600, 600]);
    assert_eq!(set_widths(&font, "eV"), [440, 600], "e is not covered");

    // A and V as one range, each with a list of its own.
    let table = made::with(
        made::words([1, 0, 0x0004, 0, 2, 0, 0]),
        [
            (2, made::covers_ranges(&[(A, V, 0)])),
            (10, made::words([1, V, (-80_i16).cast_unsigned()])),
            (12, made::words([1, A, (-70_i16).cast_unsigned()])),
        ],
    );
    let file = ruled(kern, &[made::rule(2, 0, &[table])]).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "AVA"), [520, 530, 600], "a place in it");
    assert_eq!(set_widths(&font, " V"), [250, 600], "before the range");

    // The table has two classes of right drawings, 0 and 1, and e is in class 2.
    let table = made::pairs_by_class(&[V], &[(O, O, 1), (E, E, 2)], &[&[0, -40]]);
    let file = ruled(kern, &[made::rule(2, 0, &[table])]).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "VoVe"), [560, 440, 600, 440], "class 2");
}

/// A table of pairs is held to what it says of itself. What stands behind its end is not read as a
/// part of it.
#[test]
fn f5_a_table_of_pairs_ends_where_it_says() {
    // It covers A and V, and has a list for each. Then it says that it has one list, or that it covers
    // one drawing. V's own is there all the same.
    let lists = made::pairs_by_list(&[(A, &[(V, -80)]), (V, &[(A, -70)])]);
    assert_eq!(by_pairs(lists.clone(), "AVA"), [520, 530, 600]);
    for (at, what) in [(8, "a list too few"), (child(&lists, 2) + 2, "one covered")] {
        let mut lists = lists.clone();
        made::put16(&mut lists, at, 1);
        assert_eq!(by_pairs(lists, "AVA"), [520, 600, 600], "{what}");
    }

    // V is in class 1, and there is one row, for class 0. Behind it stand two ones: the form and
    // the count of the list of left drawings.
    let mut rows = made::pairs_by_class(&[V], &[(O, O, 1)], &[&[0, -40]]);
    let left = child(&rows, 8);
    made::put16(&mut rows, left + 6, 1);
    assert_eq!(by_pairs(rows, "Vo"), [600, 440], "a row too few");

    // The right classes are named one by one: o alone, in class 1. Behind it stands a 1 again. The
    // drawings beside o, V before it and e after it, are in class 0.
    let table = made::with(
        made::words([2, 0, 0x0004, 0, 0, 0, 1, 2, 0, (-40_i16).cast_unsigned()]),
        [
            (10, made::classes_from(O, &[1])),
            (2, made::covers(&[V])),
            (8, made::classes_from(V, &[0])),
        ],
    );
    assert_eq!(by_pairs(table.clone(), "Vo"), [560, 440]);
    assert_eq!(by_pairs(table.clone(), "Ve"), [600, 440], "after the last");
    assert_eq!(by_pairs(table, "VV"), [600, 600], "before the first");
}

/// A table or a list in a form that the format does not have says nothing.
#[test]
fn f5_a_form_that_does_not_exist_says_nothing() {
    let list = made::pairs_by_list(&[(A, &[(V, -80)])]);
    let class = made::pairs_by_class(&[A], &[(V, V, 1)], &[&[-30, -40]]);
    assert_eq!(by_pairs(list.clone(), "AV"), [520, 600]);
    assert_eq!(by_pairs(class.clone(), "AV"), [560, 600]);
    for (table, at, what) in [
        (&list, 0, "the pairs"),
        (&list, child(&list, 2), "the drawings it covers"),
        (&class, child(&class, 8), "the left classes"),
        (&class, child(&class, 10), "the right classes"),
    ] {
        let mut table = table.clone();
        made::put16(&mut table, at, 3);
        assert_eq!(by_pairs(table, "AV"), [600, 600], "{what}");
    }
}

/// A table of accents is held to its own counts too, and a letter can have no place for a class of
/// accents.
#[test]
fn f5_a_table_of_accents_ends_where_it_says() {
    // Accents of class 1 go on A, and those of class 0 on e.
    let table = made::accents(
        &[(ACUTE, 0, 50, 500), (GRAVE, 1, 50, 500)],
        &[
            (A, &[None, Some((300, 700))]),
            (E, &[Some((200, 450)), None]),
        ],
        2,
    );
    // Where an accent goes, from its own place, if one field of the table is changed.
    let goes = |text: &str, change: Option<(usize, u16)>| {
        let mut table = table.clone();
        if let Some((at, value)) = change {
            made::put16(&mut table, at, value);
        }
        let file = ruled(&[(*b"mark", &[0])], &[made::rule(4, 0, &[table])]).write();
        let line = set(&Font::open(&file).unwrap(), text);
        (line[1].1, line[1].2)
    };
    let (acute_on_e, grave_on_a) = ("e\u{301}", "A\u{300}");
    assert_eq!(goes(acute_on_e, None), (-290, -50));
    assert_eq!(goes(grave_on_a, None), (-350, 200));
    assert_eq!(goes("e\u{300}", None), (0, 0), "no place for its class");
    assert_eq!(goes("A\u{301}", None), (0, 0), "no place for its class");

    let (accents, letters) = (child(&table, 8), child(&table, 10));
    for (text, at, value, what) in [
        (acute_on_e, 0, 2, "version 2"),
        (grave_on_a, 6, 1, "a class too few"),
        (grave_on_a, accents, 1, "an accent too few"),
        (acute_on_e, letters, 1, "a letter too few"),
    ] {
        assert_eq!(goes(text, Some((at, value))), (0, 0), "{what}");
    }

    // The point of the first accent, the acute. Three forms of a point begin with the same numbers.
    let point = accents + child(&table[accents..], 4);
    for (form, expected) in [
        (0, (0, 0)),
        (1, (-290, -50)),
        (2, (-290, -50)),
        (3, (-290, -50)),
        (4, (0, 0)),
    ] {
        let goes = goes(acute_on_e, Some((point, form)));
        assert_eq!(goes, expected, "a point of form {form}");
    }
}

/// A rule that sees the accents of one set alone is used if the font has that set, and else left
/// out.
#[test]
fn f5_a_rule_with_a_set_needs_that_set() {
    let near = made::pairs_by_list(&[(A, &[(V, -80)])]);
    let used = |minor: u16, sets: [u16; 6], number: u16| {
        // The sets' table begins with these six numbers: its form, how many sets there are, and two
        // places. The grave's list stands behind them, at 12.
        let mut sets = made::words(sets);
        sets.extend(made::covers(&[GRAVE]));
        let kinds = made::with(made::words([1, minor, 0, 0, 0, 0, 0]), [(12, sets)]);
        let rule = made::with(made::words([2, 0x0010, 1, 0, number]), [(6, near.clone())]);
        let mut font = ruled(&[(*b"kern", &[0])], &[rule]);
        *font.table(b"GDEF") = kinds;
        let file = font.write();
        let font = Font::open(&file).unwrap();
        (font.placing().used, set_widths(&font, "AV")[0])
    };
    assert_eq!(used(2, [1, 1, 0, 12, 0, 12], 0), (1, 520));
    for (minor, sets, number, what) in [
        (2, [1, 1, 0, 12, 0, 12], 1, "past the count"),
        (2, [2, 1, 0, 12, 0, 12], 0, "sets in form 2"),
        (2, [1, 1, 0, 0, 0, 12], 0, "a place of 0"),
        (1, [1, 1, 0, 12, 0, 12], 0, "before version 1.2"),
    ] {
        assert_eq!(used(minor, sets, number), (0, 600), "{what}");
    }
}

/// Without a rule for accents on accents, each accent stands on the letter by itself.
#[test]
fn f5_two_accents_stand_on_one_letter() {
    let on_letters = made::accents(
        &[(ACUTE, 0, 50, 500), (GRAVE, 0, 50, 500)],
        &[(E, &[Some((200, 450))])],
        1,
    );
    let mut font = ruled(&[(*b"mark", &[0])], &[made::rule(4, 0, &[on_letters])]);
    let check = |font: &Made| {
        let file = font.write();
        assert_eq!(
            set(&Font::open(&file).unwrap(), "e\u{301}\u{300}"),
            [(440, 0, 0), (0, -290, -50), (0, -290, -50)]
        );
    };
    check(&font);
    // The font does not have to say that they are accents.
    font.remove(b"GDEF");
    check(&font);
}

/// Two accents begin the line. The grave finds no letter, and stands on the acute alone. The acute
/// after the e still finds its own.
#[test]
fn f5_an_accent_that_finds_no_letter_does_not_end_the_rule() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    assert_eq!(
        set(&font, "\u{301}\u{300}e\u{301}"),
        [(0, 0, 0), (0, 0, 150), (440, 0, 0), (0, -290, -50)]
    );
}

/// A table of kinds that says the acute is an accent of class 1 and the grave one of class 2.
fn accent_classes() -> Vec<u8> {
    let kinds = made::classes(&[(A, E, 1), (ACUTE, ACUTE, 3), (GRAVE, GRAVE, 3)]);
    let classes = made::classes(&[(ACUTE, ACUTE, 1), (GRAVE, GRAVE, 2)]);
    made::with(made::words([1, 0, 0, 0, 0, 0]), [(4, kinds), (10, classes)])
}

/// Each drawing goes where the slow way puts it (`placing/slowly.rs`): in every line of one to four
/// drawings, and in 100 long ones. The accents have widths of their own, the pairs move letters and
/// accents, once by more than half of a letter, and the caller calls an A an accent and an acute a
/// letter.
#[test]
fn f5_accents_land_where_the_slow_way_puts_them() {
    let marks = [(A, 0, 30, 20), (ACUTE, 0, 50, 500), (GRAVE, 1, 10, 540)];
    let kerning = made::pairs_by_list(&[
        (A, &[(E, -50), (ACUTE, -400)]),
        (E, &[(A, -400), (GRAVE, 70)]),
        (ACUTE, &[(ACUTE, 25)]),
    ]);
    let on_letters = made::accents(
        &marks,
        &[
            (A, &[Some((300, 700)), None]),
            (E, &[Some((200, 450)), Some((220, 460))]),
        ],
        2,
    );
    let on_accents = made::accents(
        &marks,
        &[
            (A, &[Some((310, 710)), Some((320, 720))]),
            (ACUTE, &[Some((50, 650)), Some((60, 640))]),
            (GRAVE, &[None, Some((40, 700))]),
        ],
        2,
    );
    let kinds = [
        (A, false),
        (E, false),
        (ACUTE, true),
        (GRAVE, true),
        (A, true),
        (ACUTE, false),
    ];
    let mut lines: Vec<Vec<usize>> = Vec::new();
    for length in 1..=4 {
        for number in 0..6_usize.pow(length) {
            let digits = (0..length).map(|digit| number / 6_usize.pow(digit) % 6);
            lines.push(digits.collect());
        }
    }
    // The long ones look random and are the same in every run.
    let mut state: u32 = 442;
    for _ in 0..100 {
        let numbers = (0..60).map(|_| {
            state = state.wrapping_mul(1_103_045).wrapping_add(12_347);
            usize::try_from(state >> 24).unwrap() % 6
        });
        lines.push(numbers.collect());
    }
    let mut moved = 0;
    // What each of the three rules passes over: nothing, letters, accents, or all accents but those
    // of one class.
    for flags in [
        [0x0008, 0, 0],
        [0, 0, 0],
        [0x0008, 0x0100, 0x0200],
        [0x0008, 0x0200, 0x0100],
        [0x0008, 0x0008, 0],
        [0, 0x0002, 0x0002],
        [0x0200, 0, 0x0008],
    ] {
        let [pairs, letters, accents] = flags;
        let rules = [
            made::rule(2, pairs, std::slice::from_ref(&kerning)),
            made::rule(4, letters, std::slice::from_ref(&on_letters)),
            made::rule(6, accents, std::slice::from_ref(&on_accents)),
        ];
        let mut font = ruled(&[(*b"kern", &[0, 1, 2])], &rules)
            .set16(b"hmtx", 4 * usize::from(ACUTE), 100)
            .set16(b"hmtx", 4 * usize::from(GRAVE), 71);
        *font.table(b"GDEF") = accent_classes();
        let file = font.write();
        let font = Font::open(&file).unwrap();
        assert_eq!(font.placing().used, 3);
        for line in &lines {
            let mut quick: Vec<_> = line
                .iter()
                .map(|&kind| Placed::new(Glyph(kinds[kind].0), kinds[kind].1))
                .collect();
            let mut slow = quick.clone();
            let mut steps = PLENTY;
            font.place(&mut quick, &mut steps).unwrap();
            crate::placing::slowly::place(&font, &mut slow).unwrap();
            let places = |line: &[Placed]| -> Vec<_> {
                line.iter()
                    .map(|one| (one.width, one.advance, one.x, one.y))
                    .collect()
            };
            assert_eq!(
                places(&quick),
                places(&slow),
                "{flags:x?}: the slow way puts {line:?} elsewhere"
            );
            moved += quick.iter().filter(|one| (one.x, one.y) != (0, 0)).count();
        }
    }
    assert!(moved > 10_000, "only {moved} accents were moved at all");
}

/// How far an accent goes back is counted from the last letter, and not from the line's start: these
/// letters together are wider than 32 bits can hold.
#[test]
fn f5_a_long_line_keeps_its_accents() {
    let file = Made::good()
        .set16(b"hmtx", 4 * usize::from(E), u16::MAX)
        .write();
    let font = Font::open(&file).unwrap();
    let line = set(&font, &("e".repeat(40_000) + "\u{301}"));
    // 150 to the right and 50 down from the letter's place, which is 65,535 back.
    assert_eq!(line[39_999..], [(65_535, 0, 0), (0, -65_385, -50)]);

    // Here the accents are as wide, so one letter's own go that far. The sum stands still, and the
    // last accent stops 151 to the right of the furthest place that 32 bits hold. The slow way would
    // put it at that place. Nobody can draw either.
    let on_letters = made::accents(&[(ACUTE, 0, 50, 500)], &[(E, &[Some((200, 450))])], 1);
    let file = ruled(&[(*b"mark", &[0])], &[made::rule(4, 0, &[on_letters])])
        .set16(b"hmtx", 4 * usize::from(ACUTE), u16::MAX)
        .write();
    let font = Font::open(&file).unwrap();
    let line = set(&font, &("e".to_owned() + &"\u{301}".repeat(40_000)));
    assert_eq!(line[1], (65_535, -290, -50));
    assert_eq!(line[40_000], (65_535, 150 - i32::MAX, -50));
}

/// What is an accent is the caller's to say, and not the font's. Here the font calls A an accent, or
/// has its rule pass over letters and calls A one.
#[test]
fn f5_only_what_is_marked_is_an_accent() {
    type Marks<'a> = &'a [(u16, u16, i16, i16)];
    // What e, A and an acute become.
    let line = |form: u16, flags: u16, kind: u16, marks: Marks<'_>, under: &[made::Under<'_>]| {
        let rule = made::rule(form, flags, &[made::accents(marks, under, 1)]);
        let mut font = ruled(&[(*b"mark", &[0])], &[rule]);
        *font.table(b"GDEF") = made::kinds(&[(A, A, kind), (ACUTE, ACUTE, 3)]);
        set(&Font::open(&font.write()).unwrap(), "eA\u{301}")
    };
    let acute = (ACUTE, 0, 50, 500);
    let on_a: made::Under<'_> = (A, &[Some((300, 700))]);
    let on_e: made::Under<'_> = (E, &[Some((200, 450))]);
    for form in [4, 6] {
        // The font has a place for A on the e, and one for the acute on A. The A stays, and so the
        // acute stands on it: 250 to the right and 200 up from its place, which is 600 back.
        assert_eq!(
            line(form, 0, 3, &[(A, 0, 50, 500), acute], &[on_a, on_e]),
            [(440, 0, 0), (600, 0, 0), (0, -350, 200)],
            "form {form}: a letter was moved"
        );
        // It has none for the acute on A. The acute stays where it is, and does not go to the e.
        for (kind, flags, what) in [(3, 0, "called an accent"), (1, 0x0002, "passed over")] {
            assert_eq!(
                line(form, flags, kind, &[acute], &[on_e]),
                [(440, 0, 0), (600, 0, 0), (0, 0, 0)],
                "form {form}: the A is {what}"
            );
        }
    }
}

/// Which rules a font has for Latin letters.
#[test]
fn f5_latin_s_own_rules_are_the_ones_that_count() {
    let by = |much| made::rule(2, 0, &[made::pairs_by_list(&[(A, &[(V, much)])])]);
    // Rule 0 for any script and rule 1 for Latin, whose name comes later. Two features of Latin's
    // name rule 1, and it is used once.
    let table = made::rules_by_script(
        &[(*b"DFLT", &[0]), (*b"latn", &[1, 2])],
        &[(*b"kern", &[0]), (*b"kern", &[1]), (*b"mark", &[1])],
        &[by(-10), by(-20)],
    );
    let mut font = Made::good();
    *font.table(b"GPOS") = table;
    let file = font.write();
    let font = Font::open(&file).unwrap();
    assert_eq!(font.placing().used, 1, "one rule, once");
    assert_eq!(set_widths(&font, "AV"), [580, 600], "Latin's");

    // A feature that this reader does not know is used if the script requires it. The number of
    // the required one stands at 24, after the header, one script and one language.
    let mut font = Made::good();
    *font.table(b"GPOS") = made::rules(*b"latn", &[(*b"zero", &[0])], &[by(-30)]);
    let widths = |font: &Made| set_widths(&Font::open(&font.write()).unwrap(), "AV");
    assert_eq!(widths(&font), [600, 600], "nobody asked for it");
    let required = font.set16(b"GPOS", 24, 0);
    assert_eq!(widths(&required), [570, 600], "it is required");

    // Of two scripts with the same name, the first counts.
    let mut font = Made::good();
    *font.table(b"GPOS") = made::rules_by_script(
        &[(*b"DFLT", &[0]), (*b"DFLT", &[1])],
        &[(*b"kern", &[0]), (*b"kern", &[1])],
        &[by(-10), by(-20)],
    );
    assert_eq!(widths(&font), [590, 600], "the first of the two");
}

/// The font's list says in which order its rules are used, and not the features that name them. What
/// a later rule says of an accent takes the place of what an earlier one said.
#[test]
fn f5_rules_are_used_in_the_order_of_the_font_s_list() {
    // Each rule sets its accents 10 units higher than the one before it in the list, and each two of
    // the three have one accent on one letter in common.
    let high = |y| Some((200, y));
    let acute = (ACUTE, 0, 50, 500);
    let grave = (GRAVE, 1, 50, 500);
    let rules = [
        made::accents(
            &[acute],
            &[(O, &[high(510), None]), (E, &[high(510), None])],
            2,
        ),
        made::accents(&[acute, grave], &[(E, &[high(520), high(520)])], 2),
        made::accents(
            &[acute, grave],
            &[(O, &[high(530), None]), (E, &[None, high(530)])],
            2,
        ),
    ]
    .map(|table| made::rule(4, 0, &[table]));
    let texts = ["e\u{301}", "e\u{300}", "o\u{301}"];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        // One feature names the first of them, and another one the rest.
        let features: &[made::Feature<'_>] = &[(*b"mark", &order[..1]), (*b"kern", &order[1..])];
        let file = ruled(features, &rules).write();
        let font = Font::open(&file).unwrap();
        let heights = texts.map(|text| set(&font, text)[1].2);
        assert_eq!(heights, [20, 30, 30], "{order:?}");
    }
}

#[test]
fn f5_a_pair_changes_the_distances_alone() {
    // What the line AAA becomes, if a table has these forms and numbers for the pair A and A.
    let line = |forms: [u16; 2], numbers: &[i16]| {
        let numbers = numbers.iter().map(|number| number.cast_unsigned());
        let list = made::words([1, A].into_iter().chain(numbers));
        let table = made::with(
            made::words([1, 0, forms[0], forms[1], 1, 0]),
            [(2, made::covers(&[A])), (10, list)],
        );
        let file = ruled(&[(*b"kern", &[0])], &[made::rule(2, 0, &[table])]).write();
        set(&Font::open(&file).unwrap(), "AAA")
    };
    // The second A is shifted back by its whole width, so onto the first one.
    assert_eq!(
        line([0, 0x0001], &[-600]),
        [(600, 0, 0), (600, 0, 0), (600, 0, 0)],
        "a shift to the side"
    );
    // For the first: up, the distance, and a correction. For the second: to the side, up, and the
    // distance.
    assert_eq!(
        line([0x0016, 0x0007], &[3, -20, 0x7777, -600, 9, -30]),
        [(580, 0, 0), (570, 0, 0), (600, 0, 0)],
        "the second A does not begin a pair of its own"
    );
    // For the first: up. For the second: the distance.
    assert_eq!(
        line([0x0002, 0x0004], &[9, -30]),
        [(600, 0, 0), (570, 0, 0), (600, 0, 0)],
        "the first has no distance"
    );
    // A form with a bit that the format keeps for later: how long its numbers are, nobody can say.
    assert_eq!(
        line([0x0104, 0], &[-20, 9]),
        [(600, 0, 0); 3],
        "a reserved bit"
    );
}

/// Kerning can take half of a letter's own width away, and no more. So the line never moves back,
/// and no letter's place lies on the one before it.
#[test]
fn f5_each_letter_keeps_half_of_its_width() {
    let far = made::pairs_by_list(&[
        (A, &[(A, -300), (V, -301), (O, -299)]),
        (V, &[(A, i16::MIN)]),
    ]);
    let far = ruled(&[(*b"kern", &[0])], &[made::rule(2, 0, &[far])]);
    let file = far.write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "AAVA"), [300, 300, 300, 600]);
    assert_eq!(set_widths(&font, "Ao"), [301, 440], "less than half");

    // A letter 1 unit wide keeps that one.
    let file = far.set16(b"hmtx", 4 * usize::from(A), 1).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(set_widths(&font, "AA"), [1, 1], "the narrowest letter");

    // What the letters' own widths are stays visible: a letter with none is drawn as a box.
    let mut line = unplaced(&font, "AV\u{301}");
    let mut steps = PLENTY;
    font.place(&mut line, &mut steps).unwrap();
    let own: Vec<_> = line.iter().map(|one| one.width).collect();
    assert_eq!(own, [1, 600, 0]);
}

/// The widest line: each drawing as wide as the format can say, and 32 rules that each move the line
/// on by as much as one rule can. No font can do more, by reading the code. Then 1,928 drawings are
/// longer than an `i32` can say, so whoever adds up a line has to check each sum.
#[test]
fn f5_a_line_of_1_928_can_be_too_long_for_32_bits() {
    // Each rule changes the distance after both drawings of a pair, and the second one begins no
    // other pair. So in a line of an even length each rule changes every distance once.
    let table = made::with(
        made::words([1, 0, 0x0004, 0x0004, 1, 0]),
        [
            (2, made::covers(&[A])),
            (10, made::words([1, A, 0x7FFF, 0x7FFF])),
        ],
    );
    let rule = made::rule(2, 0, &[table]);
    let numbers: Vec<u16> = (0..32).collect();
    let far = ruled(&[(*b"kern", &numbers[..])], &vec![rule; 32]);
    let file = far.set16(b"hmtx", 4 * usize::from(A), u16::MAX).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(font.placing().used, 32);

    let distances = set_widths(&font, &"A".repeat(1_928));
    let all: BTreeSet<_> = distances.iter().copied().collect();
    assert_eq!(all, BTreeSet::from([65_535 + 32 * 32_767]));
    let sum = |count: usize| {
        let mut some = distances[..count].iter();
        some.try_fold(0_i32, |sum, &one| sum.checked_add(one))
    };
    assert_eq!(sum(1_927), Some(2_146_830_233));
    assert_eq!(sum(1_928), None);
}

#[test]
fn f5_rules_of_other_forms_are_counted_and_others_features_are_not_used() {
    let near = || made::rule(2, 0, &[made::pairs_by_list(&[(A, &[(V, -80)])])]);
    // Rule 0 looks at more than two drawings, and rule 2 belongs to a feature that nobody asked
    // for.
    let features: &[made::Feature<'_>] = &[(*b"kern", &[0, 1]), (*b"zero", &[2])];
    let file = ruled(features, &[made::rule(8, 0, &[]), near(), near()]).write();
    let font = Font::open(&file).unwrap();
    assert_eq!(
        font.placing(),
        Placing {
            used: 1,
            left_out: 1,
            wrong: None
        }
    );
    assert_eq!(set_widths(&font, "AV"), [520, 600]);
    // A rule that sees only the accents of a set, and the font has no such set. The rule is left
    // out, and the one after it is used.
    let pair = made::pairs_by_list(&[(A, &[(V, -50)])]);
    let no_set = made::with(made::words([2, 0x0010, 1, 0, 9]), [(6, pair)]);
    let file = ruled(&[(*b"kern", &[0, 1])], &[no_set, near()]).write();
    let font = Font::open(&file).unwrap();
    let placing = font.placing();
    assert_eq!((placing.used, placing.left_out), (1, 1), "a missing set");
    assert_eq!(set_widths(&font, "AV"), [520, 600]);
    // A rule whose place in the font's list is 0 is not there. It is left out in the same way.
    let mut table = made::rules(*b"DFLT", &[(*b"kern", &[0, 1])], &[near(), near()]);
    let first = child(&table, 8) + 2;
    made::put16(&mut table, first, 0);
    let mut font = Made::good();
    *font.table(b"GPOS") = table;
    let file = font.write();
    let font = Font::open(&file).unwrap();
    let placing = font.placing();
    assert_eq!((placing.used, placing.left_out), (1, 1), "a missing rule");
    assert_eq!(set_widths(&font, "AV"), [520, 600], "the one after it");
    // Rules for a script that is not Latin's are not used, nor are Latin's for a single language. The
    // field at 18 has the place of those for all others, and here it is 0. Neither is an error.
    let mut other = Made::good();
    *other.table(b"GPOS") = made::rules(*b"cyrl", &[(*b"kern", &[0])], &[near()]);
    for font in [other, Made::good().set16(b"GPOS", 18, 0)] {
        let file = font.write();
        let font = Font::open(&file).unwrap();
        assert_eq!(
            font.placing(),
            Placing {
                used: 0,
                left_out: 0,
                wrong: None
            }
        );
        assert_eq!(set_widths(&font, "AV"), [600, 600]);
    }
    // A font without the two tables is as good.
    let mut none = Made::good();
    none.remove(b"GPOS");
    none.remove(b"GDEF");
    let file = none.write();
    assert_eq!(set_widths(&Font::open(&file).unwrap(), "AV"), [600, 600]);
}

/// Drawings a rule passes over: by their kind, by a class of accents, and by a set of them.
#[test]
fn f5_a_rule_sees_only_what_it_names() {
    let near = || made::pairs_by_list(&[(A, &[(V, -80), (ACUTE, -1), (GRAVE, -2)])]);
    // Here A is a letter, and V is of the kind of joined letters.
    let kinds = made::classes(&[(A, A, 1), (V, V, 2), (ACUTE, ACUTE, 3), (GRAVE, GRAVE, 3)]);
    let classes = made::classes(&[(ACUTE, ACUTE, 1), (GRAVE, GRAVE, 2)]);
    // One set, with the grave alone. Its place has 4 bytes.
    let mut sets = made::words([1, 1, 0, 8]);
    sets.extend(made::covers(&[GRAVE]));
    let gdef = made::with(
        made::words([1, 2, 0, 0, 0, 0, 0]),
        [(4, kinds), (10, classes), (12, sets)],
    );
    let texts = ["AV", "A\u{301}V", "A\u{300}V"];
    for (flags, expected) in [
        (0x0008, [520, 520, 520]),
        // Only accents of class 1, so the acute.
        (0x0100, [520, 599, 520]),
        // Only those of the set, so the grave.
        (0x0010, [520, 520, 598]),
        // To pass over all accents comes first.
        (0x0018, [520, 520, 520]),
        // Then the set, and then the class: here the grave's set, and the acute's class.
        (0x0110, [520, 520, 598]),
        (0x0000, [520, 599, 598]),
        // Without letters there is no A, and without joined letters no V.
        (0x0002, [600, 600, 600]),
        (0x0004, [600, 599, 598]),
    ] {
        let mut rule = made::words([2, flags, 1, 0]);
        if flags & 0x0010 != 0 {
            // The set's number, after the tables' places.
            rule.extend([0, 0]);
        }
        let rule = made::with(rule, [(6, near())]);
        let mut font = ruled(&[(*b"kern", &[0])], &[rule]);
        *font.table(b"GDEF") = gdef.clone();
        let file = font.write();
        let font = Font::open(&file).unwrap();
        let widths = texts.map(|text| set_widths(&font, text)[0]);
        assert_eq!(widths, expected, "flags {flags:#06x}");
    }
}

// F6: characters.

/// The search behind every list of a font: for each length and each answer it finds the first entry
/// that is far enough, and it asks about none outside the list.
#[test]
fn f6_the_search_finds_the_first_that_is_far_enough() {
    for count in 0..=17 {
        for answer in 0..=count {
            let found = bytes::first(count, |index| {
                assert!(index < count, "{index} of {count}");
                Some(index >= answer)
            });
            let expected = (answer < count).then_some(answer);
            assert_eq!(found, Some(expected), "{answer} of {count}");
        }
    }
    assert_eq!(bytes::first(3, |_| None), None, "an entry outside the font");
}

#[test]
fn f6_the_ends_of_segments_and_what_is_beside_them() {
    let check = |list: Vec<u8>, found: &[(char, u16)], not: &[char]| {
        let file = listing(list);
        let font = Font::open(&file).unwrap();
        for &(character, number) in found {
            assert_eq!(font.glyph(character), Some(Glyph(number)), "{character:?}");
        }
        for &character in not {
            assert_eq!(font.glyph(character), None, "{character:?}");
        }
    };
    // Form 4: B to E as one segment.
    let four = [('B', 2), ('C', 3), ('D', 4), ('E', 5)];
    check(
        made::segments(&four),
        &four,
        // U+10042 is 65,536 characters past B.
        &['A', 'F', '\0', '\u{FFFF}', '\u{10042}', char::MAX],
    );
    // Form 4 with a second table: a 0 in it is no drawing, and the rest are raised by 1.
    check(
        made::segment_with_table(0x42, &[1, 0, 3], 1),
        &[('B', 2), ('D', 4)],
        &['A', 'C', 'E'],
    );
    // The raise is counted modulo 65,536.
    check(
        made::segment_with_table(0x42, &[5], 0xFFFE),
        &[('B', 3)],
        &['A', 'C'],
    );
    // Form 12, with a group above the first 65,536 characters.
    check(
        made::groups(&[
            (0x42, 0x45, 2),
            (0x1_F600, 0x1_F601, 7),
            (0x10_FFFF, 0x10_FFFF, 1),
        ]),
        &[
            ('B', 2),
            ('E', 5),
            ('\u{1F600}', 7),
            ('\u{1F601}', 8),
            (char::MAX, 1),
        ],
        &['A', 'F', '\u{1F5FF}', '\u{1F602}', '\u{10FFFE}'],
    );
    // Drawing 0 is "missing", and drawing 9 is not in the font. Nor is any past 65,535, and so F has
    // none, though the last 16 bits of its number are those of drawing 2.
    check(
        made::groups(&[
            (0x42, 0x42, 0),
            (0x43, 0x44, 8),
            (0x45, 0x45, u32::MAX),
            (0x46, 0x46, 0x1_0002),
        ]),
        &[('C', 8)],
        &['B', 'D', 'E', 'F'],
    );
}

/// An empty place names drawing 0, and no character gives that one. So an empty place is never one
/// that a program has filled, and the program can tell the two apart.
#[test]
fn f6_no_character_gives_an_empty_place() {
    for list in [
        made::segments(&[('B', 0), ('C', 3)]),
        made::groups(&[(0x42, 0x42, 0), (0x43, 0x43, 3)]),
        // Drawing 0 for U+0000, drawing 1 for the next one, and so on.
        made::groups(&[(0, 0x10_FFFF, 0)]),
    ] {
        let file = listing(list);
        let font = Font::open(&file).unwrap();
        let mut given = 0;
        for character in '\0'..=char::MAX {
            if let Some(glyph) = font.glyph(character) {
                given += 1;
                assert_ne!(
                    glyph,
                    Placed::EMPTY.glyph,
                    "{character:?} gives an empty place"
                );
            }
        }
        assert_ne!(given, 0, "the list gives drawings");
    }
}

/// A static that is all zeros takes no room in a program's file. Each field stands here by its name,
/// so a new one changes this text.
#[test]
fn an_empty_place_is_all_zeros() {
    let empty = format!("{:?}", Placed::EMPTY);
    assert_eq!(
        empty,
        "Placed { glyph: Glyph(0), accent: false, width: 0, advance: 0, x: 0, y: 0, back: 0, along: 0 }"
    );
    let empty = format!("{:?}", Spot::EMPTY);
    assert_eq!(
        empty,
        "Spot { at: Point { x: 0, y: 0 }, flags: 0, last: false }"
    );
}

/// Of several lists, one that reaches every character is taken before one that does not, and the
/// Windows platform's before Unicode's own, wherever they stand.
#[test]
fn f6_the_best_list_is_taken() {
    let long = |drawing| made::groups(&[(0x42, 0x42, drawing)]);
    let short = |drawing| made::segments(&[('B', drawing)]);
    // From the best to the last one: its platform, its encoding, and the list, in which B has a
    // drawing of its own.
    let mut lists = vec![
        ([3, 10], long(2)),
        ([0, 4], long(3)),
        ([3, 1], short(4)),
        ([0, 3], short(5)),
    ];
    for best in 2..=5 {
        for order in ["the best is first", "the best is last"] {
            // The table names the lists and then holds them. The upper half of each place is 0.
            let mut head = made::words([0, u16::try_from(lists.len()).unwrap()]);
            for ([platform, encoding], _) in &lists {
                head.extend(made::words([*platform, *encoding, 0, 0]));
            }
            let bodies = lists.iter().map(|(_, list)| list.clone()).enumerate();
            let mut font = Made::good();
            *font.table(b"cmap") = made::with(head, bodies.map(|(at, list)| (10 + 8 * at, list)));
            let file = font.write();
            let found = Font::open(&file).map(|font| font.glyph('B'));
            assert_eq!(found, Ok(Some(Glyph(best))), "{order}");
            lists.reverse();
        }
        lists.remove(0);
    }
}

// The steps.

/// Placing a line takes as many steps as it does, and not one less. Without them, every drawing has
/// its plain width, and none is left for the next call.
#[test]
fn the_steps_of_placing_are_counted() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    let line = || unplaced(&font, "AVe\u{301}\u{300}");
    let mut whole = line();
    let mut steps = PLENTY;
    font.place(&mut whole, &mut steps).unwrap();
    let taken = PLENTY - steps;
    // Counted by hand, for five drawings and three rules:
    // - 5 widths;
    // - pairs: 7 drawings looked at, since V and e are looked at twice and the accents are passed
    //   over, and 3 tables asked: one for A and V, two for V and e;
    // - accents on letters: 5 drawings, and 2 tables for the two accents;
    // - accents on accents: the same;
    // - 5 drawings that go to their places.
    assert_eq!(taken, 5 + (7 + 3) + (5 + 2) + (5 + 2) + 5);
    let mut exact = taken;
    let mut placed = line();
    assert_eq!(font.place(&mut placed, &mut exact), Ok(()));
    assert_eq!((exact, placed), (0, whole));
    for less in 0..taken {
        let mut steps = less;
        let mut placed = line();
        assert_eq!(
            font.place(&mut placed, &mut steps),
            Err(TooMuchWork),
            "{less}"
        );
        assert_eq!(steps, 0);
        let plain: Vec<_> = placed
            .iter()
            .map(|one| (one.advance, one.x, one.y))
            .collect();
        assert_eq!(plain, [600, 600, 440, 0, 0].map(|width| (width, 0, 0)));
    }
}

/// Whoever limits the steps has then limited the calls too, whatever they are asked for.
#[test]
fn an_empty_line_costs_a_step() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    let mut steps = 2;
    let mut left = Vec::new();
    for _ in 0..3 {
        let done = font.place(&mut [], &mut steps);
        left.push((done, steps));
    }
    assert_eq!(left, [(Ok(()), 1), (Ok(()), 0), (Err(TooMuchWork), 0)]);
}

/// A counter of 0 asks for the plain widths, also for a line that was placed before. The layout of a
/// text does so for all of a paragraph once its steps have run out, and for each line of it later.
#[test]
fn a_counter_of_0_gives_the_plain_widths() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    let mut line = unplaced(&font, "AVe\u{301}");
    let mut steps = PLENTY;
    font.place(&mut line, &mut steps).unwrap();
    let seen = |line: &[Placed]| -> Vec<_> {
        line.iter()
            .map(|one| (one.width, one.advance, one.x, one.y))
            .collect()
    };
    assert_ne!(seen(&line)[0].1, 600, "A and V come together");
    assert_ne!(seen(&line)[3].3, 0, "the accent has its place");
    let mut steps = 0;
    assert_eq!(font.place(&mut line, &mut steps), Err(TooMuchWork));
    assert_eq!(
        seen(&line),
        [
            (600, 600, 0, 0),
            (600, 600, 0, 0),
            (440, 440, 0, 0),
            (0, 0, 0, 0)
        ]
    );
}

/// Twice as many accents on one letter cost at most twice the steps, over the whole of
/// [`Font::place`]. A walk back from each accent would cost four times as many, and so would a sum
/// for each of what lies between it and the letter. A text can have as many accents as it likes, so
/// one letter could then use up the steps of all that is placed with it.
#[test]
fn the_steps_grow_no_faster_than_the_line() {
    // A rule that sets both accents on `under`, as `form` and `flags` say.
    let on = |form: u16, flags: u16, under: u16| {
        let marks = [(ACUTE, 0, 50, 500), (GRAVE, 0, 50, 500)];
        made::rule(
            form,
            flags,
            &[made::accents(&marks, &[(under, &[Some((200, 450))])], 1)],
        )
    };
    let nine_and_one = "\u{301}".repeat(9) + "\u{300}";
    let (mut faster, mut counted) = (Vec::new(), Vec::new());
    for (rules, pile, name) in [
        (
            vec![on(4, 0, E)],
            "\u{301}",
            "all of them stand on the letter",
        ),
        (
            vec![on(4, 0, E), on(6, 0, ACUTE)],
            "\u{301}",
            "each stands on the one before it",
        ),
        (
            // They see accents of class 2 alone, so the graves.
            vec![on(4, 0x0200, E), on(6, 0x0200, GRAVE)],
            nine_and_one.as_str(),
            "the rules pass over most of them",
        ),
    ] {
        let numbers: Vec<u16> = (0..).take(rules.len()).collect();
        let mut font = ruled(&[(*b"mark", &numbers[..])], &rules);
        *font.table(b"GDEF") = accent_classes();
        let file = font.write();
        let font = Font::open(&file).unwrap();
        assert_eq!(font.placing().used, rules.len(), "{name}");
        let steps = |accents: usize| {
            let text = "e".to_owned() + &pile.repeat(accents / pile.chars().count());
            let mut line = unplaced(&font, &text);
            assert_eq!(line.len(), 1 + accents, "{name}");
            let mut steps = PLENTY;
            font.place(&mut line, &mut steps).unwrap();
            assert_ne!(line[accents].y, 0, "{name}: the last one has its place");
            PLENTY - steps
        };
        let (once, twice) = (steps(1_000), steps(2_000));
        if twice > 2 * once {
            faster.push(format!("{name}: {once} steps, then {twice}"));
        }
        counted.push((once, twice));
    }
    assert!(faster.is_empty(), "too many steps: {}", faster.join("; "));
    // The whole line, letter and accents, is paid for once at the start, once for each rule, and
    // once when the drawings are put in their places. Beside that, a rule pays for its one table for
    // each accent that it sees: the last two rules see one accent in ten. For 1,000 accents that is
    // 3 × 1,001 + 1,000, then 4 × 1,001 + 2 × 1,000, and then 4 × 1,001 + 2 × 100.
    assert_eq!(
        counted,
        [(4_003, 8_003), (6_004, 12_004), (4_204, 8_404)],
        "the steps for 1,000 accents and for 2,000"
    );
}

#[test]
fn the_steps_of_an_outline_are_counted() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    let mut room = [Spot::default(); 16];
    // Three drawings looked up, eight points read, and eight moved.
    let taken = 3 + 8 + 8;
    let mut steps = taken;
    assert!(font.outline(Glyph(E_ACUTE), &mut room, &mut steps).is_ok());
    assert_eq!(steps, 0);
    for less in 0..taken {
        let mut steps = less;
        let outline = font.outline(Glyph(E_ACUTE), &mut room, &mut steps);
        assert_eq!(outline.unwrap_err(), Flaw::TooMuchWork, "{less}");
        assert_eq!(steps, 0);
    }
}
