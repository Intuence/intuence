//! The table for letters as a reader sees them (UAX #29): one byte for each code point, made of
//! the three properties the rules ask about, and of one that drawing asks about (ADR-0024 T9).
//!
//! | Bits | Property | From |
//! |---|---|---|
//! | 0 to 3 | Grapheme_Cluster_Break | `auxiliary/GraphemeBreakProperty.txt` |
//! | 4 and 5 | Indic_Conjunct_Break | `DerivedCoreProperties.txt` |
//! | 6 | Extended_Pictographic | `emoji/emoji-data.txt` |
//! | 7 | An accent: General_Category is `Mn` or `Me`, and it is not hidden | `UnicodeData.txt` |
//!
//! **What is hidden comes from the one list of [`hidden`].** So a character can't be an accent here
//! and on that list as well, in this version of Unicode or in a later one.

use crate::Written;
use crate::heading::{constant, head};
use crate::hidden;
use crate::sources::{DERIVED_CORE, EMOJI, GRAPHEME_BREAK, LICENCE, UNICODE_DATA};
use crate::table::Table;
use crate::ucd::{PropertyFile, general_categories};

/// Grapheme_Cluster_Break's values: Unicode's word, and the constant the engine reads. The number
/// of each is its place here. The first has none: no rule names it.
const CLUSTER: [(&str, &str); 14] = [
    ("Other", ""),
    ("CR", "CR"),
    ("LF", "LF"),
    ("Control", "CONTROL"),
    ("Extend", "EXTEND"),
    ("ZWJ", "ZWJ"),
    ("Regional_Indicator", "REGIONAL_INDICATOR"),
    ("Prepend", "PREPEND"),
    ("SpacingMark", "SPACING_MARK"),
    ("L", "HANGUL_L"),
    ("V", "HANGUL_V"),
    ("T", "HANGUL_T"),
    ("LV", "HANGUL_LV"),
    ("LVT", "HANGUL_LVT"),
];
const CLUSTER_BITS: u8 = 0x0F;

/// Indic_Conjunct_Break's values, in the same way, two bits further up.
const CONJUNCT: [(&str, &str); 4] = [
    ("None", ""),
    ("Linker", "CONJUNCT_LINKER"),
    ("Consonant", "CONJUNCT_CONSONANT"),
    ("Extend", "CONJUNCT_EXTEND"),
];
const CONJUNCT_SHIFT: u8 = 4;
const CONJUNCT_BITS: u8 = 0x30;

const PICTOGRAPHIC: u8 = 0x40;
const ACCENT: u8 = 0x80;

/// The number of Unicode's word in `list`.
fn number(list: &[(&str, &str)], word: &str) -> Option<u8> {
    let at = list.iter().position(|(unicode, _)| *unicode == word)?;
    u8::try_from(at).ok()
}

/// The written file for letters. `given` hands over a source's checked bytes.
pub(crate) fn write(
    given: &mut impl FnMut(&str) -> Result<Vec<u8>, String>,
) -> Result<Written, String> {
    let licence = given(LICENCE)?;
    let cluster = PropertyFile::read(GRAPHEME_BREAK, &given(GRAPHEME_BREAK)?)?
        .values(None, |word| number(&CLUSTER, word))?;
    let core = PropertyFile::read(DERIVED_CORE, &given(DERIVED_CORE)?)?;
    let conjunct = core.values(Some("InCB"), |word| number(&CONJUNCT, word))?;
    let pictographic = PropertyFile::read(EMOJI, &given(EMOJI)?)?.holds("Extended_Pictographic")?;
    let categories = general_categories(UNICODE_DATA, &given(UNICODE_DATA)?)?;
    let hidden = hidden::points(&core.holds(hidden::IGNORABLE)?, &categories);

    let mut values = Vec::with_capacity(cluster.len());
    for (point, cluster) in cluster.into_iter().enumerate() {
        let picture = if pictographic[point] { PICTOGRAPHIC } else { 0 };
        let accent = match &categories[point] {
            b"Mn" | b"Me" if !hidden[point] => ACCENT,
            _ => 0,
        };
        values.push(cluster | (conjunct[point] << CONJUNCT_SHIFT) | picture | accent);
    }
    let table = Table::new(&values)?;

    let mut text = head(
        "What UAX #29's rules on letters ask of every character, and which are accents",
        &licence,
        &[GRAPHEME_BREAK, DERIVED_CORE, EMOJI, UNICODE_DATA],
    )?;
    text.push('\n');
    let says = "The bits that hold Grapheme_Cluster_Break";
    constant(&mut text, "CLUSTER_BITS", says, CLUSTER_BITS);
    for (at, (unicode, name)) in (0_u8..).zip(CLUSTER) {
        if !name.is_empty() {
            constant(&mut text, name, &format!("`{unicode}`"), at);
        }
    }
    text.push('\n');
    let says = "The bits that hold Indic_Conjunct_Break";
    constant(&mut text, "CONJUNCT_BITS", says, CONJUNCT_BITS);
    for (at, (unicode, name)) in (0_u8..).zip(CONJUNCT) {
        if !name.is_empty() {
            let value = at << CONJUNCT_SHIFT;
            constant(&mut text, name, &format!("`{unicode}`"), value);
        }
    }
    text.push('\n');
    let says = "The bit for Extended_Pictographic";
    constant(&mut text, "PICTOGRAPHIC", says, PICTOGRAPHIC);
    text.push('\n');
    let says = "The bit for an accent: a General_Category of `Mn` or `Me`, and not hidden";
    constant(&mut text, "ACCENT", says, ACCENT);
    text.push('\n');
    text.push_str(&table.rust());
    Ok(Written {
        path: "letters.rs",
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
            GRAPHEME_BREAK => {
                "# @missing: 0000..10FFFF; Other\n000D ; CR\n0300..036F ; Extend\n200D ; ZWJ\n"
            }
            DERIVED_CORE => {
                "# @missing: 0000..10FFFF; InCB; None\n0041 ; Alphabetic\n\
                 0915 ; InCB; Consonant\n094D ; InCB; Linker\n0300..036F ; InCB; Extend\n\
                 200D ; InCB; Extend\nFE00 ; Default_Ignorable_Code_Point\n"
            }
            EMOJI => "00A9 ; Emoji\n00A9 ; Extended_Pictographic\n",
            UNICODE_DATA => {
                "0041;A;Lu;0\n0300;G;Mn;230\n0903;V;Mc;0\n0915;K;Lo;0\n094D;V;Mn;9\n\
                 20DD;C;Me;0\nFE00;S;Mn;0\n"
            }
            _ => return Err(format!("{path}: not asked for")),
        };
        Ok(text.as_bytes().to_vec())
    }

    #[test]
    fn the_four_properties_stand_in_one_byte() {
        let text = write(&mut given).expect("a table").text;
        let value = made_up::values(&text);
        let of = |name| made_up::constant(&text, name);
        let extend = of("EXTEND") | of("CONJUNCT_EXTEND");
        assert_eq!(value(0x41), 0, "a property of another name changes nothing");
        assert_eq!(value(0x0D), of("CR"));
        assert_eq!(value(0x300), extend | of("ACCENT"));
        assert_eq!(value(0x301), extend, "no category: no accent");
        assert_eq!(value(0x200D), of("ZWJ") | of("CONJUNCT_EXTEND"));
        assert_eq!(value(0x903), 0, "a mark with room of its own is no accent");
        assert_eq!(value(0x915), of("CONJUNCT_CONSONANT"));
        assert_eq!(value(0x94D), of("CONJUNCT_LINKER") | of("ACCENT"));
        assert_eq!(value(0x20DD), of("ACCENT"));
        assert_eq!(value(0xFE00), 0, "nobody sees it, so it is no accent");
        assert_eq!(value(0xA9), of("PICTOGRAPHIC"));
    }
}
