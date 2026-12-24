//! Unicode's data as the rules ask for it: one byte for every character. The two files below this
//! one are written by `developer-tools/text-tables` from Unicode's files, and never by hand.
//!
//! One bit in each says something that no rule asks, and that drawing will: which characters are
//! accents, and which are spaces (ADR-0024 T9). A font has no say in either.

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

/// Whether `character` is an accent: of the general category `Mn` or `Me`. Only such a character
/// may be drawn away from its own place in the line.
#[must_use]
pub fn is_accent(character: char) -> bool {
    letter_value(character) & letters::ACCENT != 0
}

/// Whether `character` is a space: of the general category `Zs`. Only such a character may have an
/// empty drawing.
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
    let within = point.checked_rem(block).unwrap_or(0);
    let number = point.checked_div(block).and_then(|at| index.get(at));
    number
        .and_then(|number| usize::from(*number).checked_mul(block))
        .and_then(|start| start.checked_add(within))
        .and_then(|at| blocks.get(at))
        .copied()
        .unwrap_or(0)
}

/// How many look-ups a test's thread has made: what a call costs, whatever the computer.
#[cfg(test)]
pub(crate) mod count {
    use std::cell::Cell;

    thread_local! {
        static LOOK_UPS: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn one() {
        LOOK_UPS.set(LOOK_UPS.get() + 1);
    }

    /// The look-ups that `work` makes.
    pub(crate) fn during(work: impl FnOnce()) -> usize {
        let before = LOOK_UPS.get();
        work();
        LOOK_UPS.get() - before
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
        for other in [
            'a', '\u{93F}', '\u{200D}', '\u{200B}', '\t', '\n', '\u{2028}', '\u{FFFD}',
        ] {
            assert!(!is_accent(other) && !is_space(other), "{other:?}");
        }
    }
}
