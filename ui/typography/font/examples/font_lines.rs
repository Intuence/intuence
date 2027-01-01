//! Prints what this crate reads in a font file, one line for each thing, so that the lines of
//! another reader can be held against them (TASKS items 442 and 447):
//!
//! ```text
//! cargo run --package intuence-font --example font_lines -- <font file> [<list of texts>]
//! ```
//!
//! First the line `font`: the units of the em square, how far a line of text reaches above and
//! below, and the gap between two lines. Then a line `width` for each character that the font has a
//! drawing for, a line `points` for each of them, and a line `pair` for each two characters up to
//! U+017F whose distance the font changes. Last a line `accent` for each of these characters with
//! each accent from U+0300 to U+036F, if the accent is drawn anywhere but at its own place in the
//! line. All figures are whole font units.
//!
//! With a list of texts, a line `text` for each of them comes after all these: its characters, the
//! place of each one counted from the beginning of the text, and the width of the whole. The list
//! has one text on each line, written as the characters are written here, with a space between two.
#![forbid(unsafe_code)]

use intuence_font::{Font, Glyph, MAX_POINTS, Measures, Placed, Spot, UNIT};
use std::ffi::OsStr;
use std::fmt::{self, Write as _};
use std::ops::RangeInclusive;
use std::process::ExitCode;

/// The last character that is printed in pairs and with accents.
const LAST_LETTER: u32 = 0x17F;
/// Unicode's block of accents. Every character in it is of the general category `Mn`.
const ACCENTS: RangeInclusive<u32> = 0x300..=0x36F;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(font), list, None) = (arguments.next(), arguments.next(), arguments.next()) else {
        eprintln!("usage: font_lines <font file> [<list of texts>]");
        return ExitCode::from(2);
    };
    // Nothing is printed before all of it is there, so a wrong list leaves no lines behind.
    match read(&font, list.as_deref()) {
        Ok(lines) => {
            print!("{lines}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// All lines for these two files, or why there are none.
fn read(font: &OsStr, list: Option<&OsStr>) -> Result<String, String> {
    let file = std::fs::read(font).map_err(|error| format!("{}: {error}", font.display()))?;
    let list = match list {
        Some(list) => Some(
            std::fs::read_to_string(list)
                .map_err(|error| format!("{}: {error}", list.display()))?,
        ),
        None => None,
    };
    with_texts(&file, list.as_deref())
}

const WRONG_LIST: &str = "the list of texts is refused: it has a line that is no text";

/// The lines of a font file, and after them those of the texts in `list`.
fn with_texts(file: &[u8], list: Option<&str>) -> Result<String, String> {
    let texts = texts(list.unwrap_or_default()).ok_or(WRONG_LIST)?;
    let font = Font::open(file).map_err(|refusal| format!("the font is refused: {refusal:?}"))?;
    let mut out = lines(&font).expect("a string takes every line");
    for text in &texts {
        out.push_str(&text_line(&font, text));
    }
    Ok(out)
}

/// The texts of a list: each line is one and ends with a line feed. `None` if any line is not.
fn texts(list: &str) -> Option<Vec<Vec<char>>> {
    let text = |line: &str| -> Option<Vec<char>> {
        line.strip_suffix('\n')?.split(' ').map(named).collect()
    };
    list.split_inclusive('\n').map(text).collect()
}

/// The character that `name` stands for, if it is written just as it is printed here.
fn named(name: &str) -> Option<char> {
    let number = u32::from_str_radix(name.strip_prefix("U+")?, 16).ok()?;
    char::from_u32(number).filter(|&character| self::name(character) == name)
}

fn name(character: char) -> String {
    format!("U+{:04X}", u32::from(character))
}

/// In a list, only the characters of the block are accents.
fn accent(character: char) -> bool {
    ACCENTS.contains(&u32::from(character))
}

/// The places of all characters of a text that stands in one line, and its width. If the font has
/// no drawing for one of them, there are no places.
fn text_line(font: &Font<'_>, text: &[char]) -> String {
    let names: Vec<String> = text.iter().copied().map(name).collect();
    let names = names.join(" ");
    let line: Option<Vec<Placed>> = text
        .iter()
        .map(|&one| Some(Placed::new(font.glyph(one)?, accent(one))))
        .collect();
    let Some(mut line) = line else {
        return format!("text {names} / wrong\n");
    };
    let mut steps = u32::MAX;
    font.place(&mut line, &mut steps)
        .expect("a text of a list takes fewer steps than that");
    let mut along: i64 = 0;
    let places: Vec<String> = line
        .iter()
        .map(|one| {
            let x = along + i64::from(one.x);
            along += i64::from(one.advance);
            format!("{x},{}", one.y)
        })
        .collect();
    format!("text {names} / {} / {along}\n", places.join(" "))
}

fn lines(font: &Font<'_>) -> Result<String, fmt::Error> {
    let characters: Vec<(u32, Glyph)> = ('\0'..=char::MAX)
        .filter_map(|character| Some((character.into(), font.glyph(character)?)))
        .collect();
    let mut out = String::new();
    let Measures {
        units,
        above,
        below,
        gap,
    } = font.measures();
    writeln!(out, "font {units} {above} {below} {gap}")?;
    for &(character, glyph) in &characters {
        let [alone] = place(font, [letter(glyph)]);
        writeln!(out, "width U+{character:04X} {}", alone.width)?;
    }
    let mut room = vec![Spot::default(); MAX_POINTS];
    for &(character, glyph) in &characters {
        writeln!(
            out,
            "points U+{character:04X} {}",
            points(font, glyph, &mut room)
        )?;
    }
    let letters = characters
        .iter()
        .filter(|(character, _)| *character <= LAST_LETTER);
    let accents = characters
        .iter()
        .filter(|(character, _)| ACCENTS.contains(character));
    for &(left, first) in letters.clone() {
        for &(right, second) in letters.clone() {
            let changes = place(font, [letter(first), letter(second)])
                .map(|one| one.advance - i32::from(one.width));
            if changes != [0, 0] {
                let [first, second] = changes;
                writeln!(out, "pair U+{left:04X} U+{right:04X} {first} {second}")?;
            }
        }
    }
    for &(left, first) in letters {
        for &(right, second) in accents.clone() {
            let [_, accent] = place(font, [letter(first), Placed::new(second, true)]);
            if (accent.x, accent.y) != (0, 0) {
                writeln!(
                    out,
                    "accent U+{left:04X} U+{right:04X} {} {}",
                    accent.x, accent.y
                )?;
            }
        }
    }
    Ok(out)
}

/// A drawing whose character is no accent. There is no accent up to [`LAST_LETTER`], and of a
/// drawing alone only its own width is printed.
const fn letter(glyph: Glyph) -> Placed {
    Placed::new(glyph, false)
}

fn place<const N: usize>(font: &Font<'_>, mut line: [Placed; N]) -> [Placed; N] {
    let mut steps = u32::MAX;
    font.place(&mut line, &mut steps)
        .expect("a line of one or two drawings takes few steps");
    line
}

/// The points of a drawing: `x,y` on the curve, and `(x,y)` for a control point.
fn points(font: &Font<'_>, glyph: Glyph, room: &mut [Spot]) -> String {
    let mut steps = u32::MAX;
    let outline = match font.outline(glyph, room, &mut steps) {
        Ok(outline) => outline,
        Err(flaw) => return format!("wrong {flaw:?}"),
    };
    let contours: Vec<String> = outline
        .contours()
        .map(|contour| {
            let points: Vec<String> = contour
                .map(|(at, on_curve)| {
                    let (x, y) = (whole(at.x), whole(at.y));
                    if on_curve {
                        format!("{x},{y}")
                    } else {
                        format!("({x},{y})")
                    }
                })
                .collect();
            points.join(" ")
        })
        .collect();
    if contours.is_empty() {
        "none".to_owned()
    } else {
        contours.join(" / ")
    }
}

/// To the nearest whole unit, and up from halfway. Only a part that is scaled or turned has places
/// between two units.
fn whole(at: i32) -> i32 {
    (at + UNIT / 2).div_euclid(UNIT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use made_fonts::{self as made, Made, Part};

    #[test]
    fn the_good_font_s_lines() {
        let file = Made::good().write();
        let expected = "\
font 1000 900 250 40
width U+0020 250
width U+0041 600
width U+0056 600
width U+0065 440
width U+006F 440
width U+00E9 440
width U+0300 0
width U+0301 0
points U+0020 none
points U+0041 0,0 300,700 600,0
points U+0056 0,700 600,700 300,0
points U+0065 0,0 0,400 (400,400) 400,0
points U+006F (20,0) (20,400) (420,400) (420,0)
points U+00E9 0,0 0,400 (400,400) 400,0 / 150,450 150,550 250,550 250,450
points U+0300 0,500 0,600 100,600 100,500
points U+0301 0,500 0,600 100,600 100,500
pair U+0041 U+0056 -80 0
pair U+0056 U+0041 -70 0
pair U+0056 U+006F -40 0
accent U+0065 U+0300 -290 -50
accent U+0065 U+0301 -290 -50
";
        assert_eq!(lines(&Font::open(&file).unwrap()).unwrap(), expected);
    }

    /// The letter's drawing stands under a character inside the letters and under one past them, and
    /// the two accents each inside their block and just outside it. The acute goes 40 up and not to
    /// the side: 490 - 50 - 440 = 0 and 540 - 500 = 40. The grave goes to the side and not up:
    /// 490 - 150 - 440 = -100 and 540 - 540 = 0.
    #[test]
    fn accents_are_printed_up_to_the_last_letter_and_in_their_block() {
        let characters = [
            ('\u{17F}', made::O),
            ('\u{180}', made::O),
            ('\u{2FF}', made::ACUTE),
            ('\u{300}', made::ACUTE),
            ('\u{36F}', made::GRAVE),
            ('\u{370}', made::GRAVE),
        ];
        let mut font = Made::new(&made::drawings(), made::segments(&characters), false);
        let on_letters = made::accents(
            &[(made::ACUTE, 0, 50, 500), (made::GRAVE, 0, 150, 540)],
            &[(made::O, &[Some((490, 540))])],
            1,
        );
        *font.table(b"GPOS") = made::rules(
            *b"DFLT",
            &[(*b"mark", &[0])],
            &[made::rule(4, 0, &[on_letters])],
        );
        let file = font.write();
        let all = lines(&Font::open(&file).unwrap()).unwrap();
        let accents: Vec<&str> = all.lines().filter(|l| l.starts_with("accent")).collect();
        assert_eq!(
            accents,
            ["accent U+017F U+0300 0 40", "accent U+017F U+036F -100 0"]
        );
    }

    /// A pair table for one pair. Beside the distance it asks for a shift of 5 to the side and 7 up,
    /// which the reader leaves out.
    fn pair_with_shift(left: u16, right: u16, by: i16) -> Vec<u8> {
        let change = [5, 7, by].map(i16::cast_unsigned);
        made::with(
            made::words([1, 0, 0x0007, 0, 1, 0]),
            [
                (2, made::covers(&[left])),
                (10, made::words([1, right].into_iter().chain(change))),
            ],
        )
    }

    /// A font in which a text of more than two characters has something that no pair of them shows.
    /// - The first rule does not see accents: A and V come together by 80, and V and A by 400. That
    ///   leaves V 200 of its 600, so it keeps 300.
    /// - The second rule sees them: an acute, which is 100 wide here, comes nearer to a V by 80. That
    ///   leaves it 20, so it keeps 50.
    /// - Both accents go on an A by (300 − 50, 700 − 500) = (250, 200).
    /// - The last rule sets a grave on an acute instead, by (0, 650 − 500) = (0, 150).
    fn a_font_for_texts() -> Vec<u8> {
        let mut drawings = made::drawings();
        drawings[usize::from(made::ACUTE)].width = 100;
        let mut font = Made::new(&drawings, made::segments(&made::characters()), false);
        *font.table(b"GDEF") = made::kinds(&[(2, 5, 1), (6, 6, 3), (7, 7, 1), (8, 8, 3)]);
        let points = [(made::ACUTE, 0, 50, 500), (made::GRAVE, 0, 50, 500)];
        let on_letters = made::accents(&points, &[(made::A, &[Some((300, 700))])], 1);
        let on_accents = made::accents(&points, &[(made::ACUTE, &[Some((50, 650))])], 1);
        *font.table(b"GPOS") = made::rules(
            *b"latn",
            &[(*b"kern", &[0, 1]), (*b"mark", &[2]), (*b"mkmk", &[3])],
            &[
                made::rule(
                    2,
                    0x0008,
                    &[
                        pair_with_shift(made::A, made::V, -80),
                        pair_with_shift(made::V, made::A, -400),
                    ],
                ),
                made::rule(2, 0, &[pair_with_shift(made::ACUTE, made::V, -80)]),
                made::rule(4, 0, &[on_letters]),
                made::rule(6, 0, &[on_accents]),
            ],
        );
        font.write()
    }

    /// Worked out by hand, from the left:
    /// 1. A moves the line on by 600 − 80 = 520, the acute by 50, V by 300 and A by 600.
    /// 2. A by 520, the acute by its 100, the grave by 0 and V by 600.
    /// 3. An acute with nothing to stand on stays at its own place, and moves the line on by 100.
    /// 4. The font has no X.
    #[test]
    fn a_text_is_placed_as_a_whole() {
        let list = "\
U+0041 U+0301 U+0056 U+0041
U+0041 U+0301 U+0300 U+0056
U+0301 U+0041
U+0041 U+0058 U+0056
";
        let expected = "\
text U+0041 U+0301 U+0056 U+0041 / 0,0 250,200 570,0 870,0 / 1470
text U+0041 U+0301 U+0300 U+0056 / 0,0 250,200 250,350 620,0 / 1220
text U+0301 U+0041 / 0,0 100,0 / 700
text U+0041 U+0058 U+0056 / wrong
";
        let file = a_font_for_texts();
        let without = with_texts(&file, None).unwrap();
        assert_eq!(without, lines(&Font::open(&file).unwrap()).unwrap());
        // The other lines come first and are the same as without a list.
        let all = with_texts(&file, Some(list)).unwrap();
        assert_eq!(all.strip_prefix(without.as_str()), Some(expected));
    }

    #[test]
    fn a_list_with_any_other_line_is_refused() {
        let file = Made::good().write();
        let with = |list: &str| with_texts(&file, Some(list));
        // The highest character there is can stand in a list, and a list can have no text at all.
        assert!(
            with("U+0041\nU+0041 U+10FFFF\n")
                .unwrap()
                .ends_with("\ntext U+0041 / 0,0 / 600\ntext U+0041 U+10FFFF / wrong\n")
        );
        assert_eq!(with(""), with_texts(&file, None));
        for list in [
            "U+0041",
            "U+0041\nU+0056",
            "\n",
            "U+0041\n\n",
            " U+0041\n",
            "U+0041 \n",
            "U+0041  U+0056\n",
            "U+0041\tU+0056\n",
            "U+0041\r\n",
            "0041\n",
            "u+0041\n",
            "U+41\n",
            "U+00041\n",
            "U++041\n",
            "U+004a\n",
            "U+D800\n",
            "U+110000\n",
            "A\n",
        ] {
            assert_eq!(with(list), Err(WRONG_LIST.to_owned()), "{list:?}");
        }
    }

    /// A part at half its size has places halfway between two units: 25 / 2 = 12.5 and −25 / 2.
    #[test]
    fn places_between_two_units_are_rounded() {
        let mut drawings = made::drawings();
        drawings[usize::from(made::ACUTE)].bytes = made::square(-25, 25, 50);
        drawings[usize::from(made::A)].bytes =
            made::parts(&[Part::moved(made::ACUTE, 0, 0).turned(0x0008, &[0x2000])]);
        let file = Made::new(&drawings, made::segments(&[('A', made::A)]), false).write();
        let font = Font::open(&file).unwrap();
        let mut room = vec![Spot::default(); MAX_POINTS];
        assert_eq!(
            points(&font, font.glyph('A').unwrap(), &mut room),
            "-12,13 -12,38 13,38 13,13"
        );
    }
}
