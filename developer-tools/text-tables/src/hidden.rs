//! The characters that nobody sees, as a list of ranges (ADR-0024 T3 (d)). The engine shows a sign
//! for each of them in words from outside.
//!
//! **What is hidden,** by Unicode's own names:
//!
//! - the categories `Cc` (control characters), `Zl` and `Zp` (the ends of a line and of a
//!   paragraph), and `Zs` (spaces) without the ordinary space;
//! - the category `Cf` (format characters), without the [`VISIBLE`] ones;
//! - what has the property Default_Ignorable_Code_Point: the variation selectors are among it, and
//!   so are places without a character that Unicode keeps free for hidden ones;
//! - the block Tags.

use std::fmt::Write;
use std::ops::RangeInclusive;

use crate::Written;
use crate::heading::head;
use crate::sources::{DERIVED_CORE, GRAPHEME_BREAK, LICENCE, UNICODE_DATA};
use crate::ucd::{PropertyFile, general_categories};

/// The property of `DerivedCoreProperties.txt` that the list takes.
pub(crate) const IGNORABLE: &str = "Default_Ignorable_Code_Point";

/// The format characters that a reader sees, and that need no sign: Arabic, Syriac and Kaithi signs
/// which stand with numbers or words.
///
/// They stand here by number, so that a later version of Unicode can't add one and take a sign away
/// without anybody deciding it. [`check_the_visible`] stops the tool if the files say otherwise.
const VISIBLE: [usize; 13] = [
    0x0600, 0x0601, 0x0602, 0x0603, 0x0604, 0x0605, 0x06DD, 0x070F, 0x0890, 0x0891, 0x08E2,
    0x110BD, 0x110CD,
];

/// The format characters without the property that are hidden all the same: the marks around notes
/// between the lines, and those that place Egyptian hieroglyphs. The head of
/// `DerivedCoreProperties.txt` names both groups.
const HIDDEN_WITHOUT_THE_PROPERTY: [RangeInclusive<usize>; 2] =
    [0xFFF9..=0xFFFB, 0x13430..=0x13440];

const TAGS: RangeInclusive<usize> = 0xE0000..=0xE007F;

/// Which code points are hidden. `ignorable` says which have the property [`IGNORABLE`].
pub(crate) fn points(ignorable: &[bool], categories: &[[u8; 2]]) -> Vec<bool> {
    let each = ignorable.iter().zip(categories).enumerate();
    each.map(|(point, (ignorable, category))| {
        let by_category = match category {
            b"Cc" | b"Zl" | b"Zp" => true,
            b"Zs" => point != 0x20,
            b"Cf" => !VISIBLE.contains(&point),
            _ => false,
        };
        by_category || *ignorable || TAGS.contains(&point)
    })
    .collect()
}

/// Stops unless three ways find the same visible format characters: the numbers above; those of the
/// category `Cf` that `GraphemeBreakProperty.txt` gives the value Prepend; and those of `Cf` that
/// the head of `DerivedCoreProperties.txt` leaves over, and calls visible.
fn check_the_visible(
    prepend: &[bool],
    ignorable: &[bool],
    categories: &[[u8; 2]],
) -> Result<(), String> {
    for (point, category) in categories.iter().enumerate() {
        let format = category == b"Cf";
        let by_number = VISIBLE.contains(&point);
        let by_value = format && prepend[point];
        let hidden = HIDDEN_WITHOUT_THE_PROPERTY
            .iter()
            .any(|group| group.contains(&point));
        let left_over = format && !ignorable[point] && !hidden;
        if by_value != by_number || left_over != by_number {
            return Err(format!(
                "U+{point:04X}: whether a reader sees this format character has to be decided \
                 (ADR-0024 T3 (d)). By the tool's numbers: {by_number}. By {GRAPHEME_BREAK}: \
                 {by_value}. By the head of {DERIVED_CORE}: {left_over}"
            ));
        }
    }
    Ok(())
}

/// The first and the last code point of each range in `hidden`, in order.
fn ranges(hidden: &[bool]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (point, hidden) in hidden.iter().enumerate() {
        match ranges.last_mut() {
            _ if !hidden => {}
            Some((_, last)) if *last + 1 == point => *last = point,
            _ => ranges.push((point, point)),
        }
    }
    ranges
}

/// The general categories in one range, each once, in the order of the alphabet.
fn within(categories: &[[u8; 2]]) -> String {
    let mut names: Vec<&str> = categories
        .iter()
        .map(|category| match category {
            b"Cn" => "free",
            other => str::from_utf8(other).unwrap_or("?"),
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    names.join(", ")
}

/// The written file for hidden characters. `given` hands over a source's checked bytes.
pub(crate) fn write(
    given: &mut impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Written, String> {
    let licence = given(LICENCE)?;
    let prepend = PropertyFile::read(GRAPHEME_BREAK, &given(GRAPHEME_BREAK)?)?
        .values(None, |word| Some(word == "Prepend"))?;
    let ignorable = PropertyFile::read(DERIVED_CORE, &given(DERIVED_CORE)?)?.holds(IGNORABLE)?;
    let categories = general_categories(UNICODE_DATA, &given(UNICODE_DATA)?)?;
    check_the_visible(&prepend, &ignorable, &categories)?;
    let ranges = ranges(&points(&ignorable, &categories));

    let mut text = head(
        "The characters that nobody sees: ADR-0024 T3 (d)'s list, as ranges",
        &licence,
        &[GRAPHEME_BREAK, DERIVED_CORE, UNICODE_DATA],
    )?;
    let _ = write!(
        text,
        "\n/// The first and the last code point of each range, in order. Behind it stands what is \
         in it, by\n/// general category: `free` is a place without a character, which Unicode \
         keeps for hidden ones.\n\
         #[rustfmt::skip]\n\
         pub(crate) static RANGES: [(u32, u32); {}] = [\n",
        ranges.len()
    );
    for (first, last) in ranges {
        let what = within(&categories[first..=last]);
        let _ = writeln!(text, "    (0x{first:04X}, 0x{last:04X}), // {what}");
    }
    text.push_str("];\n");
    Ok(Written {
        path: "hidden.rs",
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heading::made_up;

    /// Made-up sources, small enough to work out by hand. The 13 visible characters are in them,
    /// since the tool stops without them.
    const DATA: &str = "\
0009;TAB;Cc;0
0020;SPACE;Zs;0
0041;A;Lu;0
00A0;NO-BREAK;Zs;0
0301;ACCENT;Mn;230
0600;<SIGN, First>;Cf;0
0605;<SIGN, Last>;Cf;0
06DD;SIGN;Cf;0
070F;SIGN;Cf;0
0890;SIGN;Cf;0
0891;SIGN;Cf;0
08E2;SIGN;Cf;0
200D;JOINER;Cf;0
2028;LINE END;Zl;0
2029;PARAGRAPH END;Zp;0
3164;FILLER;Lo;0
FE00;SELECTOR;Mn;0
FFF9;NOTE;Cf;0
110BD;SIGN;Cf;0
110CD;SIGN;Cf;0
13430;PLACE;Cf;0
E0001;TAG;Cf;0
";
    const BREAKS: &str = "\
# @missing: 0000..10FFFF; Other
0009 ; Control
0600..0605 ; Prepend
06DD ; Prepend
070F ; Prepend
0890..0891 ; Prepend
08E2 ; Prepend
0D4E ; Prepend
110BD ; Prepend
110CD ; Prepend
";
    const CORE: &str = "\
0041 ; Alphabetic
200D ; Default_Ignorable_Code_Point
3164 ; Default_Ignorable_Code_Point
FE00 ; Default_Ignorable_Code_Point
E0001 ; Default_Ignorable_Code_Point
E0080..E0FFF ; Default_Ignorable_Code_Point
";

    fn written(data: &str, breaks: &str, core: &str) -> Result<String, String> {
        let mut given = |path: &str| {
            let text = match path {
                LICENCE => made_up::LICENCE,
                UNICODE_DATA => data,
                GRAPHEME_BREAK => breaks,
                DERIVED_CORE => core,
                _ => return Err(format!("{path}: not asked for")),
            };
            Ok(text.as_bytes().to_vec())
        };
        write(&mut given).map(|written| written.text)
    }

    #[test]
    fn each_group_is_on_the_list_and_nothing_else() {
        let text = written(DATA, BREAKS, CORE).expect("a list");
        let (_, list) = text.split_once("= [\n").expect("its start");
        // The ordinary space, a letter, an accent and the visible ones are not there. The block
        // Tags is, although only one of its places has the property above.
        let wanted = "    (0x0009, 0x0009), // Cc
    (0x00A0, 0x00A0), // Zs
    (0x200D, 0x200D), // Cf
    (0x2028, 0x2029), // Zl, Zp
    (0x3164, 0x3164), // Lo
    (0xFE00, 0xFE00), // Mn
    (0xFFF9, 0xFFF9), // Cf
    (0x13430, 0x13430), // Cf
    (0xE0000, 0xE0FFF), // Cf, free
];
";
        assert_eq!(list, wanted);
        assert!(text.contains("static RANGES: [(u32, u32); 9] = [\n"));
        assert!(text.lines().all(|line| line.len() <= 100));
    }

    #[test]
    fn another_visible_character_stops_the_tool() {
        // A fourteenth by both files, one by either file alone, and one of the 13 gone.
        let data = DATA.replace("3164;", "2FFF;NEW;Cf;0\n3164;");
        let breaks = format!("{BREAKS}2FFF ; Prepend\n");
        let core = format!("{CORE}2FFF ; Default_Ignorable_Code_Point\n");
        let gone = DATA.replace("08E2;SIGN;Cf;0\n", "");
        let cases: [(&str, &str, &str, &str); 4] = [
            (&data, &breaks, CORE, "U+2FFF"),
            (&data, BREAKS, CORE, "U+2FFF"),
            (&data, &breaks, &core, "U+2FFF"),
            (&gone, BREAKS, CORE, "U+08E2"),
        ];
        for (data, breaks, core, point) in cases {
            let error = written(data, breaks, core).expect_err("a refusal");
            assert!(error.starts_with(point), "{error}");
            assert!(error.contains("has to be decided"), "{error}");
        }
        // A new hidden one, with the property and without the value, needs no decision.
        assert!(written(&data, BREAKS, &core).is_ok());
    }
}
