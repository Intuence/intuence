//! Letters as a reader sees them: the extended grapheme clusters of UAX #29, revision 49 (Unicode
//! 18.0.0), section 3.1.1. A letter is the unit for the cursor, for deleting and for selecting
//! (ADR-0024 T4 and T5).

use core::fmt;
use core::iter::FusedIterator;
use core::ops::Range;

use crate::chars::{Characters, Placed, characters};
use crate::tables::letter_value;
use crate::tables::letters::{
    CLUSTER_BITS, CONJUNCT_BITS, CONJUNCT_CONSONANT, CONJUNCT_EXTEND, CONJUNCT_LINKER, CONTROL, CR,
    EXTEND, HANGUL_L, HANGUL_LV, HANGUL_LVT, HANGUL_T, HANGUL_V, LF, PICTOGRAPHIC, PREPEND,
    REGIONAL_INDICATOR, SPACING_MARK, ZWJ,
};
use crate::words::Words;
use crate::{TooLong, within_limit};

/// How far the text before a place matches the start of a joined emoji (rule GB11).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Emoji {
    #[default]
    No,
    /// An emoji, and marks on it.
    Seen,
    /// The same, and then the joiner.
    Joined,
}

/// What the rules need to know of the text before a place. Its size is fixed, and it goes forward
/// with the text, so no rule looks back.
///
/// | Rules | What they ask about the text before | Field |
/// |---|---|---|
/// | GB3 to GB9b | the last character: line ends, Korean syllables, marks | `last` |
/// | GB9c | whether a sign that joins consonants came, with only marks after it | `linked` |
/// | GB11 | whether an emoji came, with only marks and then a joiner after it | `emoji` |
/// | GB12, GB13 | whether the flag halves in a row are an odd number | `odd_flag` |
#[derive(Clone, Copy, Default)]
struct Past {
    /// The last character's Grapheme_Cluster_Break; `None` at the text's start.
    last: Option<u8>,
    /// A sign that joins consonants came last, or only marks came after it (rule GB9c).
    linked: bool,
    emoji: Emoji,
    /// The run of flag halves that ends here has an odd number of them (rules GB12 and GB13).
    odd_flag: bool,
}

impl Past {
    /// Whether the character with the value `next` belongs to the same letter as the one before.
    /// The rules are asked in the annex's order, and the first that fits decides.
    fn joins(&self, next: u8) -> bool {
        let Some(last) = self.last else {
            return false; // GB1
        };
        let cluster = next & CLUSTER_BITS;
        // GB3
        if last == CR && cluster == LF {
            return true;
        }
        // GB4 and GB5
        if matches!(last, CONTROL | CR | LF) || matches!(cluster, CONTROL | CR | LF) {
            return false;
        }
        // GB6 to GB8: the parts of a Korean syllable.
        let syllable = match last {
            HANGUL_L => matches!(cluster, HANGUL_L | HANGUL_V | HANGUL_LV | HANGUL_LVT),
            HANGUL_LV | HANGUL_V => matches!(cluster, HANGUL_V | HANGUL_T),
            HANGUL_LVT | HANGUL_T => cluster == HANGUL_T,
            _ => false,
        };
        syllable
            // GB9 and GB9a
            || matches!(cluster, EXTEND | ZWJ | SPACING_MARK)
            // GB9b
            || last == PREPEND
            // GB9c
            || (self.linked && next & CONJUNCT_BITS == CONJUNCT_CONSONANT)
            // GB11
            || (self.emoji == Emoji::Joined && next & PICTOGRAPHIC != 0)
            // GB12 and GB13
            || (self.odd_flag && cluster == REGIONAL_INDICATOR)
        // GB999: otherwise a new letter begins.
    }

    /// Takes the character with the value `next` into the past.
    fn take(&mut self, next: u8) {
        let cluster = next & CLUSTER_BITS;
        self.linked = match next & CONJUNCT_BITS {
            CONJUNCT_LINKER => true,
            CONJUNCT_EXTEND => self.linked,
            _ => false,
        };
        self.emoji = match (self.emoji, cluster) {
            _ if next & PICTOGRAPHIC != 0 => Emoji::Seen,
            (Emoji::Seen, EXTEND) => Emoji::Seen,
            (Emoji::Seen, ZWJ) => Emoji::Joined,
            _ => Emoji::No,
        };
        self.odd_flag = cluster == REGIONAL_INDICATOR && !self.odd_flag;
        self.last = Some(cluster);
    }
}

/// One letter: its bytes `start..end`, and what the layout asks of its characters.
#[derive(Clone, Copy)]
pub(crate) struct Letter {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) first: Placed,
    /// How many characters it has.
    pub(crate) count: usize,
}

/// The letters of a text, each as its range of bytes. See [`letters`].
#[derive(Clone)]
pub struct Letters<'a> {
    characters: Characters<'a>,
    past: Past,
    /// The first character of the next letter, if it has been read, and its value.
    held: Option<(Placed, u8)>,
}

/// Its name alone (ADR-0024, its threats). What the rules keep of a character can tell which one it
/// was: a line feed, for example, has a value of its own.
impl fmt::Debug for Letters<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Letters { .. }")
    }
}

impl<'a> Letters<'a> {
    pub(crate) fn new(words: Words<'a>) -> Self {
        Self {
            characters: characters(words),
            past: Past::default(),
            held: None,
        }
    }

    fn read(&mut self) -> Option<(Placed, u8)> {
        let placed = self.characters.next()?;
        Some((placed, letter_value(placed.character)))
    }

    pub(crate) fn next_letter(&mut self) -> Option<Letter> {
        let (first, value) = match self.held.take() {
            Some(held) => held,
            None => self.read()?,
        };
        self.past.take(value);
        let mut letter = Letter {
            start: first.start,
            end: first.end,
            first,
            count: 1,
        };
        while let Some((placed, value)) = self.read() {
            if !self.past.joins(value) {
                self.held = Some((placed, value));
                break;
            }
            self.past.take(value);
            letter.end = placed.end;
            letter.count = letter.count.saturating_add(1);
        }
        Some(letter)
    }
}

impl Iterator for Letters<'_> {
    type Item = Range<usize>;

    fn next(&mut self) -> Option<Range<usize>> {
        self.next_letter().map(|letter| letter.start..letter.end)
    }
}

impl FusedIterator for Letters<'_> {}

/// Every letter of `words`, in order, as its range of bytes. Together they cover every byte once,
/// so no edge is ever inside a character's bytes. An empty text has no letter.
pub fn letters(words: Words<'_>) -> Result<Letters<'_>, TooLong> {
    Ok(Letters::new(within_limit(words)?))
}

/// The letter that holds the byte at `place`; `None` at the text's end and after it.
///
/// It reads from the text's start. To begin at the last line feed before `place` would be shorter,
/// and would be a look at the bytes past the one function that reads them.
fn letter_at(words: Words<'_>, place: usize) -> Option<Range<usize>> {
    Letters::new(words).find(|letter| place < letter.end)
}

/// The start of the letter that holds `place` (ADR-0024 T5 (b)): what every other call makes of a
/// place that is no edge.
///
/// A place between two letters stays. One inside a letter goes back to the letter's start, also
/// from the middle of a character's bytes. One past the text's end becomes its end, which is 0 in
/// an empty text.
///
/// **This call, [`next_edge`], [`previous_edge`] and [`backspace`] are for one place.** Each reads
/// the text from its start, and Backspace does so twice. To ask them for every place in turn would
/// cost the square of the text's length. [`letters`] gives all the edges in one pass.
pub fn letter_start(words: Words<'_>, place: usize) -> Result<usize, TooLong> {
    let words = within_limit(words)?;
    Ok(letter_at(words, place).map_or(words.len(), |letter| letter.start))
}

/// The first edge of a letter after `place`. From inside a letter that is the letter's own end.
/// `None` at the text's end, past it, and in an empty text.
pub fn next_edge(words: Words<'_>, place: usize) -> Result<Option<usize>, TooLong> {
    let words = within_limit(words)?;
    Ok(letter_at(words, place).map(|letter| letter.end))
}

/// The last edge of a letter before `place`. From inside a letter that is the letter's own start. A
/// place past the text's end counts as the end. `None` at the text's start, and in an empty text.
pub fn previous_edge(words: Words<'_>, place: usize) -> Result<Option<usize>, TooLong> {
    let words = within_limit(words)?;
    let before = place.min(words.len()).checked_sub(1);
    Ok(before
        .and_then(|byte| letter_at(words, byte))
        .map(|letter| letter.start))
}

/// The bytes that Backspace removes with the cursor at `place`: one whole letter (ADR-0024 T5 (c)).
///
/// The cursor counts as standing at [`letter_start`] of `place`. So past the text's end the last
/// letter goes, and from inside a letter the one before it. `None` at the text's start, inside its
/// first letter, and in an empty text: there is nothing to remove.
///
/// Whether a person who writes Hindi or Telugu expects the last sign alone to go is asked of them
/// when those languages are built. The answer changes this function and no control.
pub fn backspace(words: Words<'_>, place: usize) -> Result<Option<Range<usize>>, TooLong> {
    let end = letter_start(words, place)?;
    Ok(previous_edge(words, end)?.map(|start| start..end))
}

#[cfg(test)]
mod slow;
#[cfg(test)]
mod tests;
