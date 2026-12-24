//! The table for line breaks (UAX #14): one byte for each code point. Six bits hold its class, and
//! one says whether it is East Asian in the annex's sense: Fullwidth, Wide or Halfwidth. The last
//! is for drawing alone (ADR-0024 T9): whether it is a space, of the general category `Zs`.
//!
//! The class is Line_Break after rule LB1, which replaces five classes by others. Five sets that a
//! rule names by another property get a class of their own here, so that the engine asks one table
//! and one number: initial and final quotation marks (LB15a to LB19), the dotted circle (LB28a),
//! and code points kept free for emoji (LB30b), which are `ID` or `AL` to every other rule.

use crate::Written;
use crate::heading::{constant, head};
use crate::sources::{EAST_ASIAN_WIDTH, EMOJI, LICENCE, LINE_BREAK, UNICODE_DATA};
use crate::table::Table;
use crate::ucd::{PropertyFile, general_categories};

/// The classes, by Unicode's short names. The number of each is its place here.
const CLASSES: [&str; 44] = [
    "BK", "CR", "LF", "NL", "SP", "ZW", "WJ", "GL", "ZWJ", "CM", "CL", "CP", "EX", "SY", "OP",
    "QU", "IS", "NS", "B2", "CB", "HY", "HH", "BA", "BB", "HL", "AL", "NU", "IN", "PR", "PO", "ID",
    "EB", "EM", "JL", "JV", "JT", "H2", "H3", "AP", "AK", "AS", "VF", "VI", "RI",
];

/// The five sets with a class of their own, after the others: the constant, and what it is.
const SETS: [(&str, &str); 5] = [
    ("QU_INITIAL", "`QU` with the general category Pi"),
    ("QU_FINAL", "`QU` with the general category Pf"),
    ("DOTTED_CIRCLE", "U+25CC, which is `AL`"),
    (
        "EMOJI_RESERVED",
        "`ID`, unassigned, and Extended_Pictographic",
    ),
    (
        "EMOJI_RESERVED_AL",
        "`AL`, unassigned, and Extended_Pictographic",
    ),
];

const CLASS_BITS: u8 = 0x3F;
const EAST_ASIAN: u8 = 0x40;
const SPACE: u8 = 0x80;

/// Line_Break's class as the file gives it, before rule LB1.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Given {
    Class(&'static str),
    /// `SA`: which class it becomes hangs on the general category.
    ComplexContext,
}

fn given_class(word: &str) -> Option<Given> {
    Some(match word {
        // LB1, for what has no better information.
        "AI" | "SG" | "XX" => Given::Class("AL"),
        "CJ" => Given::Class("NS"),
        "SA" => Given::ComplexContext,
        _ => Given::Class(CLASSES.into_iter().find(|class| *class == word)?),
    })
}

/// The class of one code point, as the engine's table has it.
fn class(
    point: usize,
    given: Given,
    category: [u8; 2],
    pictographic: bool,
) -> Result<&'static str, String> {
    let class = match given {
        Given::Class(class) => class,
        Given::ComplexContext if matches!(&category, b"Mn" | b"Mc") => "CM",
        Given::ComplexContext => "AL",
    };
    let own = match (class, &category) {
        ("QU", b"Pi") => "QU_INITIAL",
        ("QU", b"Pf") => "QU_FINAL",
        ("AL", _) if point == 0x25CC => "DOTTED_CIRCLE",
        ("ID", b"Cn") if pictographic => "EMOJI_RESERVED",
        // Unicode's tests treat one of these as a letter that takes a skin tone. In version 18.0.0
        // there are 85, from U+1F80C to U+1F8FF, and `LineBreak.txt` disagrees with itself on them:
        // by the words at its head they are `ID`, and by its `@missing` line `XX`, which is `AL`.
        ("AL", b"Cn") if pictographic => "EMOJI_RESERVED_AL",
        // The engine would miss LB28a or LB30b for these. Neither is expected.
        (_, _) if point == 0x25CC => return Err(format!("U+25CC has the class {class}")),
        (_, b"Cn") if pictographic => {
            return Err(format!("U+{point:04X} is reserved for emoji, with {class}"));
        }
        _ => class,
    };
    Ok(own)
}

/// The number of a class or of one of the five sets.
fn number(name: &str) -> Result<u8, String> {
    CLASSES
        .into_iter()
        .chain(SETS.map(|(name, _)| name))
        .position(|known| known == name)
        .and_then(|at| u8::try_from(at).ok())
        .filter(|at| *at <= CLASS_BITS)
        .ok_or_else(|| format!("no number for the class {name}"))
}

/// The written file for line breaks. `given` hands over a source's checked bytes.
pub(crate) fn write(
    given: &mut impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Written, String> {
    let licence = given(LICENCE)?;
    let classes = PropertyFile::read(LINE_BREAK, &given(LINE_BREAK)?)?.values(None, given_class)?;
    let wide =
        PropertyFile::read(EAST_ASIAN_WIDTH, &given(EAST_ASIAN_WIDTH)?)?.values(None, |word| {
            match word {
                "F" | "W" | "H" => Some(true),
                "N" | "Na" | "A" => Some(false),
                _ => None,
            }
        })?;
    let pictographic = PropertyFile::read(EMOJI, &given(EMOJI)?)?.holds("Extended_Pictographic")?;
    let categories = general_categories(UNICODE_DATA, &given(UNICODE_DATA)?)?;

    let mut values = Vec::with_capacity(classes.len());
    for (point, given) in classes.into_iter().enumerate() {
        let class = class(point, given, categories[point], pictographic[point])?;
        let east_asian = if wide[point] { EAST_ASIAN } else { 0 };
        let space = if categories[point] == *b"Zs" {
            SPACE
        } else {
            0
        };
        values.push(number(class)? | east_asian | space);
    }
    let table = Table::new(&values)?;

    let mut text = head(
        "What UAX #14's rules on line breaks ask of every character, and which are spaces",
        &licence,
        &[LINE_BREAK, EAST_ASIAN_WIDTH, EMOJI, UNICODE_DATA],
    )?;
    text.push('\n');
    constant(
        &mut text,
        "CLASS_BITS",
        "The bits that hold the class",
        CLASS_BITS,
    );
    for name in CLASSES {
        constant(&mut text, name, &format!("`{name}`"), number(name)?);
    }
    for (name, says) in SETS {
        constant(&mut text, name, says, number(name)?);
    }
    text.push('\n');
    let says = "The bit for an East_Asian_Width of `F`, `W` or `H`";
    constant(&mut text, "EAST_ASIAN", says, EAST_ASIAN);
    text.push('\n');
    let says = "The bit for a General_Category of `Zs`";
    constant(&mut text, "SPACE", says, SPACE);
    text.push('\n');
    text.push_str(&table.rust());
    Ok(Written {
        path: "lines.rs",
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heading::made_up;

    /// Made-up sources, small enough to work out by hand.
    fn given(path: &str) -> Result<Vec<u8>, String> {
        let text = match path {
            LICENCE => made_up::LICENCE,
            LINE_BREAK => {
                "# @missing: 0000..10FFFF; XX\n# @missing: 1F000..1F7FF; ID\n\
                 0020;SP\n0041;AL\n00A0;GL\n00AB;QU\n00BB;QU\n0022;QU\n0E01;SA\n0E31;SA\n\
                 200B;ZW\n25CC;AL\n3000;BA\n3041;CJ\n4E00;ID\n"
            }
            EAST_ASIAN_WIDTH => "# @missing: 0000..10FFFF; N\n0041;Na\n3000;F\n3041;W\n4E00;W\n",
            EMOJI => "1F000..1F001 ; Extended_Pictographic\n1F80C ; Extended_Pictographic\n",
            UNICODE_DATA => {
                "0020;S;Zs;0\n0022;Q;Po;0\n0041;A;Lu;0\n00A0;N;Zs;0\n00AB;L;Pi;0\n00BB;R;Pf;0\n\
                 0E01;K;Lo;0\n0E31;I;Mn;0\n200B;Z;Cf;0\n25CC;D;So;0\n3000;I;Zs;0\n3041;S;Lo;0\n\
                 4E00;<I, First>;Lo;0\n4E02;<I, Last>;Lo;0\n1F000;M;So;0\n"
            }
            _ => return Err(format!("{path}: not asked for")),
        };
        Ok(text.as_bytes().to_vec())
    }

    #[test]
    fn rule_lb1_and_the_five_sets() {
        let text = write(&mut given).expect("a table").text;
        let value = made_up::values(&text);
        let of = |name| made_up::constant(&text, name);
        assert_eq!(value(0x41), of("AL"));
        assert_eq!(
            value(0x378),
            of("AL"),
            "a code point with no class of its own"
        );
        assert_eq!(value(0x22), of("QU"));
        assert_eq!(value(0xAB), of("QU_INITIAL"));
        assert_eq!(value(0xBB), of("QU_FINAL"));
        assert_eq!(value(0x0E01), of("AL"));
        assert_eq!(value(0x0E31), of("CM"));
        assert_eq!(value(0x25CC), of("DOTTED_CIRCLE"));
        assert_eq!(value(0x3041), of("NS") | of("EAST_ASIAN"));
        assert_eq!(value(0x4E00), of("ID") | of("EAST_ASIAN"));
        assert_eq!(value(0x1F000), of("ID"), "an emoji that is assigned");
        assert_eq!(value(0x1F001), of("EMOJI_RESERVED"));
        assert_eq!(value(0x1F80C), of("EMOJI_RESERVED_AL"));
    }

    #[test]
    fn only_a_space_has_the_bit_for_one() {
        let text = write(&mut given).expect("a table").text;
        let value = made_up::values(&text);
        let of = |name| made_up::constant(&text, name);
        assert_eq!(value(0x20), of("SP") | of("SPACE"));
        assert_eq!(value(0xA0), of("GL") | of("SPACE"));
        assert_eq!(value(0x3000), of("BA") | of("EAST_ASIAN") | of("SPACE"));
        assert_eq!(value(0x200B), of("ZW"), "a break without a width");
    }

    #[test]
    fn a_set_with_another_class_is_refused() {
        assert!(class(0x25CC, Given::Class("ID"), *b"So", false).is_err());
        assert!(class(0x1F0FF, Given::Class("PR"), *b"Cn", true).is_err());
    }

    #[test]
    fn every_class_fits_its_bits() {
        assert_eq!(number("BK"), Ok(0));
        assert_eq!(number("EMOJI_RESERVED_AL"), Ok(48));
        assert!(number("XX").is_err());
    }
}
