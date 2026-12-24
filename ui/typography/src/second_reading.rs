//! Both tables and the list of hidden characters against Unicode's files, for every one of the
//! 1,114,112 code points.
//!
//! `text-tables` writes them, and its own test shows that they are what it writes. That says
//! nothing about whether it reads Unicode's files rightly: a range that ended one code point too
//! early would stand in the tool and in the tables alike. So the files are read here a second
//! time, by other and simpler code that shares nothing with the tool, and each value is compared.
//!
//! The same session wrote both readings. So this finds a slip in either, and not a file that both
//! understand wrongly.

use std::ops::RangeInclusive;

use crate::tables::{is_hidden_point, letter_value_of, letters, line_value_of, lines};

const CODE_POINTS: usize = 0x11_0000;

const GRAPHEME_BREAK: &str = include_str!(
    "../../../developer-tools/text-tables/data/ucd-18.0.0/auxiliary/GraphemeBreakProperty.txt"
);
const DERIVED_CORE: &str =
    include_str!("../../../developer-tools/text-tables/data/ucd-18.0.0/DerivedCoreProperties.txt");
const EMOJI: &str =
    include_str!("../../../developer-tools/text-tables/data/ucd-18.0.0/emoji/emoji-data.txt");
const LINE_BREAK: &str =
    include_str!("../../../developer-tools/text-tables/data/ucd-18.0.0/LineBreak.txt");
const EAST_ASIAN_WIDTH: &str =
    include_str!("../../../developer-tools/text-tables/data/ucd-18.0.0/EastAsianWidth.txt");
const UNICODE_DATA: &str =
    include_str!("../../../developer-tools/text-tables/data/ucd-18.0.0/UnicodeData.txt");

fn hexadecimal(word: &str) -> usize {
    usize::from_str_radix(word.trim(), 16).expect("a code point")
}

/// What each line of `file` says: its range of code points, and the words after it. The defaults
/// of `# @missing:` come first, in their order, so that every other line is written over them.
fn statements(file: &str) -> impl Iterator<Item = (RangeInclusive<usize>, Vec<&str>)> {
    let defaults = file
        .lines()
        .filter_map(|line| line.strip_prefix("# @missing:"));
    let others = file.lines().filter(|line| !line.starts_with('#'));
    defaults.chain(others).filter_map(|line| {
        let said = line.split('#').next()?;
        let (range, words) = said.split_once(';')?;
        let (first, last) = range.split_once("..").unwrap_or((range, range));
        let words = words.split(';').map(str::trim).collect();
        Some((hexadecimal(first)..=hexadecimal(last), words))
    })
}

/// The one word that `file` gives to each code point.
fn only_word(file: &str) -> Vec<&str> {
    let mut all = vec![""; CODE_POINTS];
    for (range, words) in statements(file) {
        assert_eq!(words.len(), 1, "{range:x?}: {words:?}");
        all[range].fill(words[0]);
    }
    all
}

/// Which code points are consonants, joiners of them, or signs between (Indic_Conjunct_Break).
fn conjuncts() -> Vec<&'static str> {
    let mut all = vec![""; CODE_POINTS];
    for (range, words) in statements(DERIVED_CORE) {
        if words[0] == "InCB" {
            all[range].fill(words[1]);
        }
    }
    all
}

/// Which code points are emoji in the sense of the rules.
fn pictures() -> Vec<bool> {
    let mut all = vec![false; CODE_POINTS];
    for (range, words) in statements(EMOJI) {
        if words == ["Extended_Pictographic"] {
            all[range].fill(true);
        }
    }
    all
}

/// The general category of each code point: the third part of a line of `UnicodeData.txt`. The
/// names of a long range's two lines end in `First>` and `Last>`.
fn categories() -> Vec<&'static str> {
    let mut all = vec!["Cn"; CODE_POINTS];
    let mut before = 0;
    for line in UNICODE_DATA.lines() {
        let parts: Vec<&str> = line.split(';').collect();
        let point = hexadecimal(parts[0]);
        let first = if parts[1].ends_with("Last>") {
            before
        } else {
            point
        };
        all[first..=point].fill(parts[2]);
        before = point;
    }
    all
}

/// Which characters nobody sees, by ADR-0024 T3 (d) in its own words. A format character that joins
/// the one behind it to its own letter is visible: it stands with numbers or words.
fn hidden(clusters: &[&str], categories: &[&str]) -> Vec<bool> {
    let mut all: Vec<bool> = (0..CODE_POINTS)
        .map(|point| match categories[point] {
            "Cc" | "Zl" | "Zp" => true,
            "Zs" => point != usize::from(b' '),
            "Cf" => clusters[point] != "Prepend",
            _ => false,
        })
        .collect();
    for (range, words) in statements(DERIVED_CORE) {
        if words == ["Default_Ignorable_Code_Point"] {
            all[range].fill(true);
        }
    }
    // The block Tags.
    all[0xE0000..0xE0080].fill(true);
    all
}

/// Fails if a value of the table called `name` is not the one read here, and shows the first few.
fn compare(name: &str, table: fn(usize) -> u8, here: impl Fn(usize) -> u8) {
    let wrong: Vec<usize> = (0..CODE_POINTS)
        .filter(|point| table(*point) != here(*point))
        .collect();
    let shown: Vec<String> = wrong
        .iter()
        .take(20)
        .map(|point| {
            let (table, here) = (table(*point), here(*point));
            format!("U+{point:04X}: {table:#04x} in the table, {here:#04x} by the second reading")
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{name}: {} code points differ: {shown:#?}",
        wrong.len()
    );
}

#[test]
fn the_table_for_letters_is_what_unicodes_files_say() {
    let (clusters, conjuncts) = (only_word(GRAPHEME_BREAK), conjuncts());
    let (pictures, categories) = (pictures(), categories());
    let hidden = hidden(&clusters, &categories);
    compare("letters", letter_value_of, |point| {
        let cluster = match clusters[point] {
            "Other" => 0,
            "CR" => letters::CR,
            "LF" => letters::LF,
            "Control" => letters::CONTROL,
            "Extend" => letters::EXTEND,
            "ZWJ" => letters::ZWJ,
            "Regional_Indicator" => letters::REGIONAL_INDICATOR,
            "Prepend" => letters::PREPEND,
            "SpacingMark" => letters::SPACING_MARK,
            "L" => letters::HANGUL_L,
            "V" => letters::HANGUL_V,
            "T" => letters::HANGUL_T,
            "LV" => letters::HANGUL_LV,
            "LVT" => letters::HANGUL_LVT,
            other => panic!("U+{point:04X}: {other:?}"),
        };
        let conjunct = match conjuncts[point] {
            "None" => 0,
            "Linker" => letters::CONJUNCT_LINKER,
            "Consonant" => letters::CONJUNCT_CONSONANT,
            "Extend" => letters::CONJUNCT_EXTEND,
            other => panic!("U+{point:04X}: {other:?}"),
        };
        let mut value = cluster + conjunct;
        if pictures[point] {
            value += letters::PICTOGRAPHIC;
        }
        if ["Mn", "Me"].contains(&categories[point]) && !hidden[point] {
            value += letters::ACCENT;
        }
        value
    });
}

#[test]
fn the_list_of_hidden_characters_is_what_unicodes_files_say() {
    let (clusters, categories) = (only_word(GRAPHEME_BREAK), categories());
    let hidden = hidden(&clusters, &categories);
    let listed = |point: usize| u8::from(u32::try_from(point).is_ok_and(is_hidden_point));
    compare("hidden characters", listed, |point| u8::from(hidden[point]));

    // The format characters that have no sign, by number (T3 (d)).
    let visible: Vec<usize> = (0..CODE_POINTS)
        .filter(|point| categories[*point] == "Cf" && !hidden[*point])
        .collect();
    let decided = [
        0x600, 0x601, 0x602, 0x603, 0x604, 0x605, 0x6DD, 0x70F, 0x890, 0x891, 0x8E2, 0x110BD,
        0x110CD,
    ];
    assert_eq!(visible, decided, "{visible:x?}");
}

/// Each class by its own name, with the engine's constant of the same name.
macro_rules! classes {
    ($($name:ident)*) => {
        [$((stringify!($name), lines::$name)),*]
    };
}

#[test]
fn the_table_for_line_breaks_is_what_unicodes_files_say() {
    let named = classes![
        AK AL AP AS B2 BA BB BK CB CL CM CP CR EB EM EX GL H2 H3 HH HL HY ID IN IS JL JT JV LF NL
        NS NU OP PO PR QU RI SP SY VF VI WJ ZW ZWJ
    ];
    let (given, widths) = (only_word(LINE_BREAK), only_word(EAST_ASIAN_WIDTH));
    let (pictures, categories) = (pictures(), categories());
    compare("line breaks", line_value_of, |point| {
        let category = categories[point];
        // Rule LB1, and then the five sets that have a class of their own.
        let class = match given[point] {
            "AI" | "SG" | "XX" => "AL",
            "SA" if category == "Mn" || category == "Mc" => "CM",
            "SA" => "AL",
            "CJ" => "NS",
            other => other,
        };
        let mut value = if class == "QU" && category == "Pi" {
            lines::QU_INITIAL
        } else if class == "QU" && category == "Pf" {
            lines::QU_FINAL
        } else if point == 0x25CC {
            lines::DOTTED_CIRCLE
        } else if pictures[point] && category == "Cn" && class == "ID" {
            lines::EMOJI_RESERVED
        } else if pictures[point] && category == "Cn" && class == "AL" {
            lines::EMOJI_RESERVED_AL
        } else {
            match named.iter().find(|(name, _)| *name == class) {
                Some((_, value)) => *value,
                None => panic!("U+{point:04X}: {class:?}"),
            }
        };
        match widths[point] {
            "F" | "W" | "H" => value += lines::EAST_ASIAN,
            "N" | "Na" | "A" => {}
            other => panic!("U+{point:04X}: {other:?}"),
        }
        if category == "Zs" {
            value += lines::SPACE;
        }
        value
    });
}
