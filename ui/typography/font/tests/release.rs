//! What the release's font holds, as the text engine relies on it (ADR-0024 T9 and its notes; TASKS
//! item 442). A new version of the font that changes any of it fails here, and somebody looks. The
//! font is Noto Sans Regular 2.015 without instructions, under the SIL Open Font License 1.1, whose
//! text lies beside it (owner item 630).
//!
//! The figures were measured with the reader, and once more by programs that share no code with it.
//! One session wrote them all. The steps of a layout are the exception: only the reader counts
//! those. One more condition, on the font's rules for pairs, can only be asked from inside the
//! crate: `src/placing/release.rs`.
//!
//! **Two short lists come from Unicode's data,** version 18.0.0, under the licence `Unicode-3.0`:
//! [`HIDDEN`] and [`ACCENTS`]. They hold only characters that the font has. The files, by SHA-256:
//! - `UnicodeData.txt`:
//!   `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950`
//! - `DerivedCoreProperties.txt`:
//!   `09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9`
//!
//! The text engine has such tables of its own. It depends on this crate, though, so asking it here
//! would make a circle.
#![forbid(unsafe_code)]

use intuence_crypto::Sha256;
use intuence_font::{Font, Glyph, MAX_POINTS, Piece, Placed, Spot, TooMuchWork, UNIT};
use intuence_outline::{Crossing, Filler, PIXEL, Point, Scale, Stop, room};
use made_fonts::{Dot, Drawing, Made, Part, contours, drawings, parts, segments, square};
use std::cmp::Reverse;
use std::fs;

/// Where the release's font lies, and its licence.
const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/fonts/noto-sans/NotoSans-Regular.ttf"
);
const LICENCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/fonts/noto-sans/OFL.txt"
);
/// How long each of the two is, and its SHA-256, as they were fetched on 2026-12-23.
const FILE_AS_FETCHED: (usize, &str) = (
    431_364,
    "f3961a9cde016d41a4879aecda1474d3a36d6bf54fa0e4643de029cc2248b0e8",
);
const LICENCE_AS_FETCHED: (usize, &str) = (
    4_396,
    "cee9892f9f0cc8fe882c9e9537ee6a89621d86ee7ceaf70b02e2b2b1c25c061a",
);

/// The largest picture of one letter, in pixels (ADR-0024 T9).
const COLUMNS: u16 = 192;
const ROWS: u16 = 128;
/// The most steps for one letter, and the places that a program has for the filler (T9).
const STEPS: u32 = 50_000;
const ROOM: usize = 10_000;
/// The steps of a layout for each byte of its text (T9).
const FOR_A_BYTE: u32 = 32;
/// The largest size of letters, in pixels to the em (T9).
const LARGEST: u32 = 64;
/// Alpha 2's two sizes, of ordinary words and of headings, and the largest. None is smaller than
/// the first, since no scale goes below 100 percent (T8).
const SIZES: [u32; 3] = [16, 28, LARGEST];

/// The ranges in which the font's characters lie, signs and marks among them. One ends where the
/// next 32 or more are missing. The writings are Latin, Greek and Cyrillic, and the engine can set
/// no other yet: it would show Hindi letters unjoined and in the wrong order as if that were right
/// (T4). A character outside of these fails, whatever it is.
const RANGES: [(char, char); 22] = [
    ('\0', '~'),
    ('\u{A0}', '\u{52F}'),
    ('\u{10FB}', '\u{10FB}'),
    ('\u{1AB0}', '\u{1ACE}'),
    ('\u{1C80}', '\u{1C88}'),
    ('\u{1D00}', '\u{20C0}'),
    ('\u{20F0}', '\u{215F}'),
    ('\u{2183}', '\u{2189}'),
    ('\u{2212}', '\u{2212}'),
    ('\u{25CC}', '\u{25CC}'),
    ('\u{2C60}', '\u{2C7F}'),
    ('\u{2DE0}', '\u{2E5D}'),
    ('\u{A640}', '\u{A69F}'),
    ('\u{A700}', '\u{A7FF}'),
    ('\u{A92E}', '\u{A92E}'),
    ('\u{AB30}', '\u{AB6B}'),
    ('\u{FB00}', '\u{FB06}'),
    ('\u{FE00}', '\u{FE2F}'),
    ('\u{FEFF}', '\u{FEFF}'),
    ('\u{FFFC}', '\u{FFFD}'),
    ('\u{10780}', '\u{107BA}'),
    ('\u{1DF00}', '\u{1DF1E}'),
];

/// Those of the font's characters that are hidden (T3 (d)). The engine shows a sign for each, and
/// never asks the font.
const HIDDEN: [(char, char); 11] = [
    ('\0', '\0'),
    ('\r', '\r'),
    ('\u{A0}', '\u{A0}'),
    ('\u{AD}', '\u{AD}'),
    ('\u{34F}', '\u{34F}'),
    ('\u{2000}', '\u{200F}'),
    ('\u{2028}', '\u{202F}'),
    ('\u{205F}', '\u{2064}'),
    ('\u{2066}', '\u{206F}'),
    ('\u{FE00}', '\u{FE00}'),
    ('\u{FEFF}', '\u{FEFF}'),
];

/// Those that are accents: of the category `Mn` or `Me`, and not hidden (T9).
const ACCENTS: [(char, char); 14] = [
    ('\u{300}', '\u{34E}'),
    ('\u{350}', '\u{36F}'),
    ('\u{483}', '\u{489}'),
    ('\u{1AB0}', '\u{1AC0}'),
    ('\u{1AC5}', '\u{1AC5}'),
    ('\u{1AC7}', '\u{1ACE}'),
    ('\u{1DC0}', '\u{1DF9}'),
    ('\u{1DFB}', '\u{1DFF}'),
    ('\u{20F0}', '\u{20F0}'),
    ('\u{2DE0}', '\u{2DFF}'),
    ('\u{A66F}', '\u{A672}'),
    ('\u{A674}', '\u{A67D}'),
    ('\u{A69E}', '\u{A69F}'),
    ('\u{FE20}', '\u{FE2F}'),
];

fn among(ranges: &[(char, char)], character: char) -> bool {
    ranges
        .iter()
        .any(|&(first, last)| (first..=last).contains(&character))
}

/// Every character that the font has, in order, with its drawing.
fn characters(font: &Font<'_>) -> Vec<(char, Glyph)> {
    ('\0'..=char::MAX)
        .filter_map(|character| Some((character, font.glyph(character)?)))
        .collect()
}

/// Those that the engine draws with the font.
fn drawn(font: &Font<'_>) -> Vec<(char, Glyph)> {
    let mut characters = characters(font);
    characters.retain(|&(character, _)| !among(&HIDDEN, character));
    characters
}

fn placed(font: &Font<'_>, character: char) -> Placed {
    let glyph = font.glyph(character).expect("the font has it");
    Placed::new(glyph, among(&ACCENTS, character))
}

/// Places a line without a limit, and says how many steps that took.
fn place(font: &Font<'_>, line: &mut [Placed]) -> u32 {
    let mut steps = u32::MAX;
    font.place(line, &mut steps).unwrap();
    u32::MAX - steps
}

/// The memory that a program has for one letter.
struct Memory {
    spots: Vec<Spot>,
    crossings: Vec<Crossing>,
    mask: Vec<u8>,
}

impl Memory {
    fn new(places: usize) -> Self {
        Self {
            spots: vec![Spot::EMPTY; MAX_POINTS],
            crossings: vec![Crossing::EMPTY; places],
            mask: vec![0; usize::from(COLUMNS) * usize::from(ROWS)],
        }
    }
}

#[derive(Clone, Copy)]
struct How {
    /// Pixels to the em.
    size: u32,
    /// Where the letter's place is from a pixel's corner, in steps of a pixel.
    at: Point,
    /// How many blocks as large as the picture are filled with the drawing.
    blocks: usize,
    steps: u32,
}

/// What came of a drawing: its picture's size, and whether any pixel has a shade.
#[derive(Debug, PartialEq, Eq)]
struct Drawn {
    width: u16,
    height: u16,
    shade: bool,
}

/// Draws one drawing as the engine does. Its picture is as large as the box around its points, so
/// it begins at the drawing's own left edge, which can be to the left of the letter's place.
fn draw(font: &Font<'_>, glyph: Glyph, how: How, memory: &mut Memory) -> Result<Drawn, String> {
    let Memory {
        spots,
        crossings,
        mask,
    } = memory;
    let mut steps = how.steps;
    let outline = font
        .outline(glyph, spots, &mut steps)
        .map_err(|flaw| format!("{flaw:?}"))?;
    let extent = outline.extent().ok_or("an empty drawing")?;

    let units = u32::from(font.measures().units) * UNIT.unsigned_abs();
    let scale = |zero| Scale::new(how.size * PIXEL.unsigned_abs(), units, zero).unwrap();
    let first = scale(how.at).point(extent.least.x, extent.most.y);
    let last = scale(how.at).point(extent.most.x, extent.least.y);
    let (left, top) = (first.x.div_euclid(PIXEL), first.y.div_euclid(PIXEL));
    let side = |from: i32, to: i32| {
        let end = (to + PIXEL - 1).div_euclid(PIXEL);
        u16::try_from(end - from).unwrap().max(1)
    };
    let (width, height) = (side(left, last.x), side(top, last.y));
    if width > COLUMNS || height > ROWS {
        return Err(format!("{width} by {height} pixels"));
    }
    let scale = scale(Point {
        x: how.at.x - left * PIXEL,
        y: how.at.y - top * PIXEL,
    });

    let why = |stop: Stop| format!("{stop:?}");
    let mut filler = Filler::new(width, height, crossings, &mut steps).map_err(why)?;
    let corner = Point {
        x: i32::from(width) * PIXEL,
        y: i32::from(height) * PIXEL,
    };
    // `finish` gives the first stop back, so none is lost here.
    for _ in 0..how.blocks {
        let _ = filler.line(Point { x: 0, y: corner.y }, Point { x: 0, y: 0 });
        let _ = filler.line(Point { x: corner.x, y: 0 }, corner);
    }
    let at = |point: intuence_font::Point| scale.point(point.x, point.y);
    outline.pieces(|piece| {
        let _ = match piece {
            Piece::Line(from, to) => filler.line(at(from), at(to)),
            Piece::Curve(from, control, to) => filler.curve(at(from), at(control), at(to)),
        };
    });
    let shade = filler.finish(mask).map_err(why)?;
    Ok(Drawn {
        width,
        height,
        shade,
    })
}

/// Both files are the ones that were fetched, byte for byte. Whoever takes a newer font changes
/// their lengths and hashes here, on purpose.
#[test]
fn the_font_and_its_licence_are_as_they_were_fetched() {
    for (path, as_fetched) in [(FILE, FILE_AS_FETCHED), (LICENCE, LICENCE_AS_FETCHED)] {
        let file = fs::read(path).unwrap();
        let hash: String = Sha256::digest(&file)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(
            (file.len(), hash.as_str()),
            as_fetched,
            "{path} has a wrong length or hash. The usual reason is a checkout that changes line ends"
        );
    }
}

/// None is a box: not for want of room, of steps or of pixels, and not because it is so thin that
/// no pixel has a shade.
#[test]
fn each_character_is_drawn() {
    /// The most places that a character takes, and which one: 16 for each row of its picture, and
    /// one for each time that its outline crosses one of the 16 lines in a row.
    const PLACES: usize = 8_486;
    const NEAREST: char = '\u{2031}';

    let file = fs::read(FILE).unwrap();
    let font = Font::open(&file).unwrap();
    let mut memory = Memory::new(PLACES);
    for size in SIZES {
        for (character, glyph) in drawn(&font) {
            // An accent goes to the nearest quarter of a pixel up and down too. Any other drawing
            // stands on the line.
            let ups = if among(&ACCENTS, character) { 4 } else { 1 };
            for place in 0..4 * ups {
                let how = How {
                    size,
                    at: Point {
                        x: place % 4 * (PIXEL / 4),
                        y: place / 4 * (PIXEL / 4),
                    },
                    blocks: 0,
                    steps: STEPS,
                };
                let shade = draw(&font, glyph, how, &mut memory).map(|drawn| drawn.shade);
                let expected = match character {
                    ' ' => Err("an empty drawing".to_owned()),
                    _ => Ok(true),
                };
                let code = u32::from(character);
                assert_eq!(
                    shade, expected,
                    "U+{code:04X}, {size} pixels, place {place}"
                );
            }
        }
    }

    let how = How {
        size: LARGEST,
        at: Point::default(),
        blocks: 0,
        steps: STEPS,
    };
    let glyph = font.glyph(NEAREST).unwrap();
    let drawn = draw(&font, glyph, how, &mut memory).unwrap();
    let one_fewer = draw(&font, glyph, how, &mut Memory::new(PLACES - 1));
    assert_eq!(one_fewer, Err("NoRoom".to_owned()), "it takes them all");
    // A letter with an accent can have a higher picture, of all the rows there are.
    let most = PLACES - room(drawn.height) + room(ROWS);
    assert!(most <= ROOM, "{most} places with all rows");
}

/// No text that a person can type on a US keyboard comes near the limit, nor does any character of
/// the font again and again, nor the most costly text that was found.
#[test]
fn a_text_stays_within_its_steps() {
    let file = fs::read(FILE).unwrap();
    let font = Font::open(&file).unwrap();

    let within = |characters: &[char]| {
        let mut line: Vec<Placed> = characters
            .iter()
            .map(|&character| placed(&font, character))
            .collect();
        let bytes: usize = characters.iter().map(|one| one.len_utf8()).sum();
        let mut steps = FOR_A_BYTE * u32::try_from(bytes).unwrap();
        assert_eq!(font.place(&mut line, &mut steps), Ok(()), "{characters:?}");
    };
    for left in ' '..='~' {
        for right in ' '..='~' {
            within(&[left, right].repeat(8));
        }
    }
    for (character, _) in drawn(&font) {
        within(&[character; 16]);
        // One letter with a pile of it, if it is an accent.
        within(&[&['o'][..], &[character; 15]].concat());
    }

    // The engine never hands this character on. But no text that was tried takes more: every one
    // and every two characters again and again, and every letter with a pile of one accent.
    let mut line = vec![placed(&font, '\0'); 65_536];
    let taken = place(&font, &mut line);
    assert_eq!(taken, 1_114_107);
    assert!(taken <= FOR_A_BYTE * 65_536);

    // Past the limit the letters stand side by side by their own widths.
    let mut line: Vec<Placed> = "r,r,".chars().map(|one| placed(&font, one)).collect();
    let mut one_fewer = place(&font, &mut line) - 1;
    assert_eq!(
        (line[0].width, line[0].advance),
        (413, 253),
        "the comma comes nearer"
    );
    let done = font.place(&mut line, &mut one_fewer);
    assert_eq!((done, one_fewer), (Err(TooMuchWork), 0));
    for one in &line {
        assert_eq!((one.advance, one.x, one.y), (i32::from(one.width), 0, 0));
    }
}

/// What T9 asks for: "how far each drawing reaches past its width and past the line's height, the
/// narrowest width, and the most that any pair takes away". An accent has no width to reach past,
/// so it isn't asked here: the engine cuts it to its line.
#[test]
fn how_far_the_drawings_reach() {
    let file = fs::read(FILE).unwrap();
    let font = Font::open(&file).unwrap();
    let measures = font.measures();
    assert_eq!(
        (measures.units, measures.above, measures.below, measures.gap),
        (1_000, 1_069, 293, 0)
    );

    let mut spots = vec![Spot::EMPTY; MAX_POINTS];
    let mut letters = Vec::new();
    // Past its place to the left and to the right, above the line and below it, in 64ths of a unit.
    let mut reaches = Vec::new();
    for (character, glyph) in drawn(&font) {
        if among(&ACCENTS, character) {
            continue;
        }
        let mut line = [Placed::new(glyph, false)];
        place(&font, &mut line);
        let width = i32::from(line[0].width);
        letters.push((width, character, glyph));
        let mut steps = STEPS;
        let outline = font.outline(glyph, &mut spots, &mut steps).unwrap();
        if let Some(extent) = outline.extent() {
            let reach = [
                -extent.least.x,
                extent.most.x - width * UNIT,
                extent.most.y - measures.above * UNIT,
                -extent.least.y - measures.below * UNIT,
            ];
            reaches.push((character, reach));
        }
    }
    assert_eq!(letters.len(), 2_646);
    assert_eq!(reaches.len(), 2_645, "the space alone is empty");

    // Of several that are equal, the first character.
    let most = |side: usize| {
        let all = reaches.iter().map(|one| (one.1[side], Reverse(one.0)));
        all.max().map(|(by, Reverse(character))| (by, character))
    };
    assert_eq!(most(0), Some((191 * UNIT, '\u{2044}')), "to the left");
    assert_eq!(most(1), Some((190 * UNIT, '\u{2044}')), "to the right");
    assert_eq!(most(2), Some((-2 * UNIT, '\u{1E14}')), "above the line");
    assert_eq!(most(3), Some((96 * UNIT, '\u{210A}')), "below the line");

    // Each line is cut to its own height. So no letter that the release's keyboard can type may
    // leave it (T9, the note on TASKS item 445). Its keys give the characters from the space to the
    // tilde.
    let leave: Vec<char> = reaches
        .iter()
        .filter(|(_, reach)| reach[2] > 0 || reach[3] > 0)
        .map(|one| one.0)
        .collect();
    assert_eq!(leave, ['\u{210A}', '\u{2E10}', '\u{2E11}', '\u{2E3E}']);
    assert!(
        leave
            .iter()
            .all(|character| !(' '..='~').contains(character))
    );
    assert!((' '..='~').all(|typed| letters.iter().any(|letter| letter.1 == typed)));

    let narrowest = letters.iter().map(|one| (one.0, one.1)).min();
    assert_eq!(narrowest, Some((130, '\u{2044}')));

    // Every letter before every other one. The line a, a, a, b, a, c, a and so on has both pairs of
    // a with each letter from a on: a before it, and it before a. So one such line for each a has
    // them all.
    let mut units = (0, Reverse(('\0', '\0')), 0);
    let mut part = units;
    for (index, &(width, a, glyph)) in letters.iter().enumerate() {
        let others = &letters[index..];
        let mut line: Vec<Placed> = others
            .iter()
            .flat_map(|other| [glyph, other.2])
            .chain([glyph])
            .map(|glyph| Placed::new(glyph, false))
            .collect();
        place(&font, &mut line);
        for (&(other_width, b, _), two) in others.iter().zip(line.as_chunks::<2>().0) {
            for (one, pair, width) in [(two[0], (a, b), width), (two[1], (b, a), other_width)] {
                let taken = (width - one.advance, Reverse(pair), width);
                units = units.max(taken);
                // As parts of their widths: taken / width against part / its width. No width is 0,
                // as the narrowest one shows.
                let (this, so_far) = (taken.0 * part.2, part.0 * width);
                if (this, taken.1) > (so_far, part.1) || part.2 == 0 {
                    part = taken;
                }
            }
        }
    }
    assert_eq!(units, (160, Reverse(('r', ',')), 413));
    assert_eq!(part, (80, Reverse(('\u{2018}', 'Æ')), 175));
    assert!(
        part.0 * 2 < part.2,
        "no pair comes to the half that a letter keeps"
    );
}

/// A new version of the font, or another one, that brings one more writing fails.
#[test]
fn the_characters_lie_in_the_ranges_on_the_list() {
    let others = |font: &Font<'_>| -> Vec<char> {
        characters(font)
            .into_iter()
            .map(|one| one.0)
            .filter(|&character| !among(&RANGES, character))
            .collect()
    };
    let file = fs::read(FILE).unwrap();
    let font = Font::open(&file).unwrap();
    assert_eq!(others(&font), Vec::<char>::new());
    for (first, last) in RANGES {
        let both = font.glyph(first).and(font.glyph(last));
        assert!(
            both.is_some(),
            "{first:?} to {last:?} is no wider than the font"
        );
    }

    // One Hindi letter is found.
    let mut listed = made_fonts::characters();
    listed.push(('\u{905}', made_fonts::V));
    let file = Made::new(&drawings(), segments(&listed), false).write();
    assert_eq!(others(&Font::open(&file).unwrap()), ['\u{905}']);
}

/// Whether no place in a drawing is gone around the other way than the drawings of a font are.
///
/// From the left, the filler takes 1 away where an outline goes up and adds 1 where it goes down. A
/// place whose sum isn't 0 is covered. In a drawing that is gone around the usual way no sum is
/// above 0. **A block as large as the picture asks for that:** its own sum is −1 everywhere. Filled
/// with a drawing it gives a full picture, unless the drawing's sum is 1 somewhere, and there is a
/// hole. Two blocks find a sum of 2, and so on. There are as many blocks as contours at most, since
/// one contour that goes around a place once adds no more than 1.
fn turns_one_way(font: &Font<'_>, glyph: Glyph, size: u32, memory: &mut Memory) -> bool {
    let mut steps = STEPS;
    let outline = font.outline(glyph, &mut memory.spots, &mut steps);
    let contours = outline.unwrap().contours().count();
    (1..=contours).all(|blocks| {
        let how = How {
            size,
            at: Point::default(),
            blocks,
            steps: u32::MAX,
        };
        let drawn = draw(font, glyph, how, memory).unwrap();
        let pixels = usize::from(drawn.width) * usize::from(drawn.height);
        memory.mask[..pixels].iter().all(|&shade| shade == u8::MAX)
    })
}

/// The engine fills a letter and its accents together, so what lies over each other counts once. In
/// a font where one drawing is gone around the other way somewhere, that would leave a hole (T9,
/// the note on TASKS item 445). It is asked of every character, since a digit can carry an accent
/// too.
#[test]
fn no_place_is_gone_around_the_other_way() {
    // Room for the blocks beside the drawing.
    let mut memory = Memory::new(1 << 18);
    let file = fs::read(FILE).unwrap();
    let font = Font::open(&file).unwrap();
    for size in SIZES {
        for (character, glyph) in characters(&font) {
            let code = u32::from(character);
            assert!(
                turns_one_way(&font, glyph, size, &mut memory),
                "U+{code:04X} at {size} pixels"
            );
        }
    }

    // What it has to find, and what it has to let pass.
    let usual = |x: i16, y: i16, side: i16| -> [Dot; 4] {
        [
            (x, y, true),
            (x, y + side, true),
            (x + side, y + side, true),
            (x + side, y, true),
        ]
    };
    let other_way = |x, y, side| {
        let mut dots = usual(x, y, side);
        dots.reverse();
        dots
    };
    let mirrored = Part::moved(1, 900, 0).turned(0x0040, &[-0x4000, 0x4000]);
    let cases = [
        ('A', "a square", true, square(0, 0, 400)),
        (
            'B',
            "a square with a hole",
            true,
            contours(&[&usual(0, 0, 400), &other_way(100, 100, 200)]),
        ),
        (
            'C',
            "a letter of two parts",
            true,
            parts(&[Part::moved(1, 0, 0), Part::moved(1, 500, 0)]),
        ),
        (
            'D',
            "a small piece that turns the other way",
            false,
            contours(&[&usual(0, 0, 400), &other_way(500, 0, 100)]),
        ),
        (
            'E',
            "a mirrored part",
            false,
            parts(&[Part::moved(1, 0, 0), mirrored]),
        ),
        (
            'F',
            "a hole that reaches past its square",
            false,
            contours(&[&usual(0, 0, 400), &other_way(300, 100, 200)]),
        ),
        // One block alone would leave a sum of 1 there, and so no hole.
        (
            'G',
            "two small pieces on each other that turn the other way",
            false,
            contours(&[
                &usual(0, 0, 400),
                &other_way(500, 0, 100),
                &other_way(500, 0, 100),
            ]),
        ),
    ];
    let mut made = vec![Drawing {
        bytes: Vec::new(),
        width: 500,
        edge: 0,
    }];
    let mut listed = Vec::new();
    for (number, (character, _, _, bytes)) in (1..).zip(&cases) {
        listed.push((*character, number));
        made.push(Drawing {
            bytes: bytes.clone(),
            width: 1_000,
            edge: 0,
        });
    }
    let file = Made::new(&made, segments(&listed), false).write();
    let font = Font::open(&file).unwrap();
    for size in SIZES {
        for (character, what, passes, _) in &cases {
            let glyph = font.glyph(*character).unwrap();
            let passed = turns_one_way(&font, glyph, size, &mut memory);
            assert_eq!(passed, *passes, "{what}, at {size} pixels");
        }
    }
}
