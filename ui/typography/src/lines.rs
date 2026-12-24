//! Where a line may end and where it must: the algorithm of UAX #14, revision 57 (Unicode
//! 18.0.0), section 6.
//!
//! [`rules::Places`] gives what the annex's rules give, with no change. [`line_places`] leaves out
//! each place that is not the edge of a letter: a line never breaks inside one (ADR-0024 T4).
//! A place where a line must end is always such an edge, since a letter always ends there.
//!
//! Thai, Lao, Khmer and similar scripts need a list of words to find their breaks. There is none
//! here, so rule LB1 treats their letters as any others: their lines break at spaces only.

use core::fmt;
use core::iter::FusedIterator;

use crate::letters::Letters;
use crate::words::Words;
use crate::{TooLong, within_limit};

mod rules;

/// What holds at a place where a line can end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnd {
    /// The line may end here, if the next word does not fit.
    May,
    /// The line ends here, whatever fits.
    Must,
}

/// The places where a line of a text can end. See [`line_places`].
#[derive(Clone)]
pub struct LinePlaces<'a> {
    rules: rules::Places<'a>,
    letters: Letters<'a>,
    /// The end of the last letter that was read.
    edge: usize,
}

/// Its name alone, as for [`Letters`]: here the hyphen, the slash and the space have a class of
/// their own.
impl fmt::Debug for LinePlaces<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("LinePlaces { .. }")
    }
}

impl<'a> LinePlaces<'a> {
    pub(crate) fn new(words: Words<'a>) -> Self {
        Self {
            rules: rules::Places::new(words),
            letters: Letters::new(words),
            edge: 0,
        }
    }
}

impl Iterator for LinePlaces<'_> {
    type Item = (usize, LineEnd);

    fn next(&mut self) -> Option<(usize, LineEnd)> {
        loop {
            let (place, end) = self.rules.next()?;
            while self.edge < place {
                self.edge = self.letters.next()?.end;
            }
            if self.edge == place {
                return Some((place, end));
            }
        }
    }
}

impl FusedIterator for LinePlaces<'_> {}

/// Every place where a line of `words` may or must end, in order. Each is the edge of a letter, so
/// none is inside a character's bytes. The last is always the text's end, where the line must end.
/// An empty text has that one alone: the place 0.
///
/// Before that end, a line must end after a line feed in a field of many lines, and nowhere else
/// (T3 (d)).
pub fn line_places(words: Words<'_>) -> Result<LinePlaces<'_>, TooLong> {
    Ok(LinePlaces::new(within_limit(words)?))
}

#[cfg(test)]
mod slow;
#[cfg(test)]
mod tests;
