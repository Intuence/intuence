//! Unicode's data as the rules ask for it: one byte for every character, and the list of the
//! characters that nobody sees. The three files below this one are written by
//! `developer-tools/text-tables` from Unicode's files, and never by hand.
//!
//! One bit in each of the two tables says something that no rule asks, and that the layout does:
//! which characters are accents, and which are spaces (ADR-0024 T9). A font has no say in either.

pub(crate) mod hidden;
pub(crate) mod letters;
pub(crate) mod lines;

/// What the rules on letters ask of `character`.
pub(crate) fn letter_value(character: char) -> u8 {
    letter_value_of(character as usize)
}

/// What the rules on line breaks ask of `character`.
pub(crate) fn line_value(character: char) -> u8 {
    line_value_of(character as usize)
}

/// Whether nobody sees `character`: whether it is on the list of ADR-0024 T3 (d).
pub(crate) fn is_hidden(character: char) -> bool {
    is_hidden_point(u32::from(character))
}

/// The same as [`is_hidden`] for a code point, which need not be a character.
///
/// **Every range is asked, whatever the answer** (T9). A search that stopped at the first fit, or a
/// short way for ASCII, would make a text cost more by what is in it. This way no character costs
/// more than another.
pub(crate) fn is_hidden_point(point: u32) -> bool {
    let ranges = hidden::RANGES.iter();
    ranges.fold(false, |found, (first, last)| {
        #[cfg(test)]
        count::one_range();
        found | (*first..=*last).contains(&point)
    })
}

/// Whether `character` is an accent: of the general category `Mn` or `Me`, and not hidden. Only
/// such a character may be drawn away from its own place in the line.
#[must_use]
pub fn is_accent(character: char) -> bool {
    letter_value(character) & letters::ACCENT != 0
}

/// Whether `character` is a space: of the general category `Zs`. Only such a character may have an
/// empty drawing. All of them but the ordinary space are hidden, and have a sign before a font is
/// asked for any drawing.
#[must_use]
pub fn is_space(character: char) -> bool {
    line_value(character) & lines::SPACE != 0
}

/// The same as [`letter_value`] for a code point, which need not be a character.
pub(crate) fn letter_value_of(point: usize) -> u8 {
    look_up(&letters::INDEX, &letters::BLOCKS, letters::BLOCK, point)
}

/// The same as [`line_value`] for a code point, which need not be a character.
pub(crate) fn line_value_of(point: usize) -> u8 {
    look_up(&lines::INDEX, &lines::BLOCKS, lines::BLOCK, point)
}

/// Two reads, the same for every code point. Each has a value: a test asks for them all. The 0
/// that stands for "none" is there so that nothing here can panic.
fn look_up(index: &[u8], blocks: &[u8], block: usize, point: usize) -> u8 {
    #[cfg(test)]
    count::one();
    #[cfg(feature = "count-work")]
    crate::cost::one_look_up();
    let within = point.checked_rem(block).unwrap_or(0);
    let number = point.checked_div(block).and_then(|at| index.get(at));
    number
        .and_then(|number| usize::from(*number).checked_mul(block))
        .and_then(|start| start.checked_add(within))
        .and_then(|at| blocks.get(at))
        .copied()
        .unwrap_or(0)
}

/// How many look-ups a test's thread has made, and how many ranges of hidden characters it has
/// asked: what a call costs, whatever the computer.
#[cfg(test)]
pub(crate) mod count {
    use std::cell::Cell;

    thread_local! {
        static LOOK_UPS: Cell<usize> = const { Cell::new(0) };
        static RANGES: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn one() {
        LOOK_UPS.set(LOOK_UPS.get() + 1);
    }

    pub(super) fn one_range() {
        RANGES.set(RANGES.get() + 1);
    }

    /// The look-ups that `work` makes.
    pub(crate) fn during(work: impl FnOnce()) -> usize {
        let before = LOOK_UPS.get();
        work();
        LOOK_UPS.get() - before
    }

    /// The ranges of hidden characters that `work` asks.
    pub(crate) fn ranges_during(work: impl FnOnce()) -> usize {
        let before = RANGES.get();
        work();
        RANGES.get() - before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_tables_reach_the_last_code_point() {
        for (index, blocks, block) in [
            (&letters::INDEX[..], &letters::BLOCKS[..], letters::BLOCK),
            (&lines::INDEX[..], &lines::BLOCKS[..], lines::BLOCK),
        ] {
            assert_eq!(index.len() * block, 0x11_0000);
            let most = index.iter().copied().max().map_or(0, usize::from);
            assert_eq!(blocks.len(), (most + 1) * block);
        }
    }

    #[test]
    fn accents_and_spaces() {
        // U+20DD is a circle around the letter before it (`Me`). The vowel sign U+093F takes room
        // of its own (`Mc`), and a joiner is neither (`Cf`).
        for accent in ['\u{301}', '\u{94D}', '\u{20DD}'] {
            assert!(is_accent(accent), "{accent:?}");
            assert!(!is_space(accent), "{accent:?}");
        }
        for space in [' ', '\u{A0}', '\u{2003}', '\u{3000}'] {
            assert!(is_space(space), "{space:?}");
            assert!(!is_accent(space), "{space:?}");
        }
        // The last two are of the category `Mn`, and nobody sees them: a joiner of accents, and a
        // sign that picks one of two forms of an emoji.
        for other in [
            'a', '\u{93F}', '\u{200D}', '\u{200B}', '\t', '\n', '\u{2028}', '\u{FFFD}', '\u{34F}',
            '\u{FE0F}',
        ] {
            assert!(!is_accent(other) && !is_space(other), "{other:?}");
        }
    }

    #[test]
    fn no_accent_is_hidden() {
        let both = |character: &char| is_accent(*character) && is_hidden(*character);
        let both: Vec<char> = (char::MIN..=char::MAX).filter(both).collect();
        assert!(both.is_empty(), "{both:?}");
    }

    #[test]
    fn every_range_is_asked_for_every_character() {
        for pair in hidden::RANGES.windows(2) {
            assert!(pair[0].1 + 1 < pair[1].0, "{pair:x?}: in order, and apart");
        }
        // The first and the last on the list, and three that are not on it.
        for (character, hidden) in [
            ('\0', true),
            ('\u{E0FFF}', true),
            ('a', false),
            ('\u{600}', false),
            (char::MAX, false),
        ] {
            let asked = count::ranges_during(|| assert_eq!(is_hidden(character), hidden));
            assert_eq!(asked, hidden::RANGES.len(), "{character:?}");
        }
    }
}
