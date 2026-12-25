//! Prints what this crate reads in a font file, one line for each thing, so that the lines of
//! another reader can be held against them (TASKS items 442 and 447):
//!
//! ```text
//! cargo run --package intuence-font --example font_lines -- <font file>
//! ```
//!
//! First the line `font`: the units of the em square, how far a line of text reaches above and
//! below, and the gap between two lines. Then a line `width` for each character that the font has a
//! drawing for, a line `points` for each of them, and a line `pair` for each two characters up to
//! U+017F whose distance the font changes. Last a line `accent` for each of these characters with
//! each accent from U+0300 to U+036F, if the accent is drawn anywhere but at its own place in the
//! line. All figures are whole font units.
#![forbid(unsafe_code)]

use intuence_font::{Font, Glyph, MAX_POINTS, Measures, Placed, Spot, UNIT};
use std::fmt::{self, Write as _};
use std::ops::RangeInclusive;
use std::process::ExitCode;

/// The last character that is printed in pairs and with accents.
const LAST_LETTER: u32 = 0x17F;
/// Unicode's block of accents. Every character in it is of the general category `Mn`.
const ACCENTS: RangeInclusive<u32> = 0x300..=0x36F;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(path), None) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: font_lines <font file>");
        return ExitCode::from(2);
    };
    let file = match std::fs::read(&path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            return ExitCode::FAILURE;
        }
    };
    match Font::open(&file) {
        Ok(font) => {
            print!("{}", lines(&font).expect("a string takes every line"));
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprintln!("{}: refused: {refusal:?}", path.display());
            ExitCode::FAILURE
        }
    }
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
