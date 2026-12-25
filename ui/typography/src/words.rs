//! A text as the calls of this crate take it, and which of its characters keep their power
//! (ADR-0024 T3 (d)).

use core::fmt;
use core::ops::Range;

use crate::tables::is_hidden;

/// A text, for every call of this crate that reads one.
///
/// **It counts as words from outside, whoever hands it over.** A sign stands for each character
/// that nobody sees, and for the rules on letters and lines the sign is what U+FFFD is. No line
/// ends because of it. The bytes stay as they are, and every place is still a count of them.
///
/// By itself a sign is one letter: the cursor goes over it, and Backspace removes that character
/// alone. Two things make a longer letter of it: a mark after it, and before it a character that
/// reaches over the next one, such as an Arabic number sign (rule GB9b). Backspace then takes the
/// whole letter, as it does with any other. The sign is still there to be drawn.
///
/// There is no kind for a program's own words. So nobody can pass a name off as one, and a program
/// that says nothing gets the careful treatment.
#[derive(Clone, Copy)]
pub struct Words<'t> {
    bytes: &'t [u8],
    kind: Kind,
}

/// Which hidden characters are read as they are, and not as a sign.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// None.
    OneLine,
    /// The line feed alone.
    ManyLines,
    /// All of them. Unicode's own test files want its rules like this, and so do the examples that
    /// are worked out by hand from the annexes.
    #[cfg(test)]
    NoSigns,
}

/// Its name alone, and nothing of the text: somebody may have typed it (ADR-0024, its threats).
impl fmt::Debug for Words<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Words { .. }")
    }
}

impl<'t> Words<'t> {
    /// A text in one line: a name, a label, a message. No character in it ends the line.
    #[must_use]
    pub const fn new(bytes: &'t [u8]) -> Self {
        Self {
            bytes,
            kind: Kind::OneLine,
        }
    }

    /// The text of a field with many lines. A line feed ends a line there, and nothing else does:
    /// a carriage return, a tab and U+2028 are signs, as everywhere.
    #[must_use]
    pub const fn in_many_lines(bytes: &'t [u8]) -> Self {
        Self {
            bytes,
            kind: Kind::ManyLines,
        }
    }

    /// See [`Kind::NoSigns`].
    #[cfg(test)]
    pub(crate) const fn without_signs(bytes: &'t [u8]) -> Self {
        Self {
            bytes,
            kind: Kind::NoSigns,
        }
    }

    pub(crate) const fn bytes(self) -> &'t [u8] {
        self.bytes
    }

    pub(crate) const fn len(self) -> usize {
        self.bytes.len()
    }

    pub(crate) const fn kind(self) -> Kind {
        self.kind
    }

    /// The part of the text at `range`, of the same kind. The caller cuts at the edges of letters
    /// alone, so each character is the same one in the part.
    pub(crate) fn part(self, range: Range<usize>) -> Self {
        Self {
            bytes: self.bytes.get(range).unwrap_or(&[]),
            kind: self.kind,
        }
    }
}

impl Kind {
    /// Whether a sign stands for `character`. The rules get U+FFFD in its place then, as for bytes
    /// that are not UTF-8.
    ///
    /// Whether it is hidden is asked first, of every character. So a line feed costs what any other
    /// character does (T9).
    pub(crate) fn has_a_sign(self, character: char) -> bool {
        let hidden = is_hidden(character);
        let keeps_its_power = match self {
            Self::OneLine => false,
            Self::ManyLines => character == '\n',
            #[cfg(test)]
            Self::NoSigns => true,
        };
        hidden && !keeps_its_power
    }
}

/// The six calls on Unicode's rules alone, with no sign in any text. The tests of those rules use
/// them, under the calls' own names.
#[cfg(test)]
pub(crate) mod without_signs {
    use core::ops::Range;

    use super::Words;
    use crate::{Letters, LinePlaces, TooLong};

    pub(crate) fn letters(text: &[u8]) -> Result<Letters<'_>, TooLong> {
        crate::letters(Words::without_signs(text))
    }

    pub(crate) fn letter_start(text: &[u8], place: usize) -> Result<usize, TooLong> {
        crate::letter_start(Words::without_signs(text), place)
    }

    pub(crate) fn next_edge(text: &[u8], place: usize) -> Result<Option<usize>, TooLong> {
        crate::next_edge(Words::without_signs(text), place)
    }

    pub(crate) fn previous_edge(text: &[u8], place: usize) -> Result<Option<usize>, TooLong> {
        crate::previous_edge(Words::without_signs(text), place)
    }

    pub(crate) fn backspace(text: &[u8], place: usize) -> Result<Option<Range<usize>>, TooLong> {
        crate::backspace(Words::without_signs(text), place)
    }

    pub(crate) fn line_places(text: &[u8]) -> Result<LinePlaces<'_>, TooLong> {
        crate::line_places(Words::without_signs(text))
    }
}

#[cfg(test)]
mod tests;
