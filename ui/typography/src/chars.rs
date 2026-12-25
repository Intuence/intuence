//! The characters of a text, each with its place in the bytes.

use core::fmt;
use core::str::{Chars, from_utf8};

use crate::words::{Kind, Words};

/// One character as the rules get it, and the bytes `start..end` it was read from. It is U+FFFD
/// where the text has a hidden one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Placed {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) character: char,
    /// The text has a hidden character here, and a sign is shown. The rules don't ask: to them it
    /// is the same U+FFFD that a text can hold itself, and that stands for bytes that are not
    /// UTF-8. Those two are shown as any other character is.
    pub(crate) sign: bool,
}

/// Its name alone: somebody may have typed the character (ADR-0024, its threats). So whatever holds
/// one can't print it either.
impl fmt::Debug for Placed {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Placed { .. }")
    }
}

/// Every character of `words`, in order.
///
/// **Every call of this crate reads a text through this function, and none looks at the bytes by
/// itself.** The signs for hidden characters come in here (ADR-0024 T3 (d)). A call that went
/// around it would still find what a reader no longer sees: Backspace could remove something else
/// than the screen shows.
///
/// Bytes that are not UTF-8 give U+FFFD, one for each longest piece that could have begun a
/// character: the rule of the Unicode Standard, chapter 3, which `core` follows. Together the
/// characters cover every byte once.
///
/// `core` has `utf8_chunks` for this, but that is a call out of the library which the no-panic
/// check doesn't know. [`from_utf8`] is one that it does.
pub(crate) fn characters(words: Words<'_>) -> Characters<'_> {
    Characters {
        rest: words.bytes(),
        kind: words.kind(),
        good: "".chars(),
        bad: 0,
        place: 0,
    }
}

/// See [`characters`].
#[derive(Clone)]
pub(crate) struct Characters<'a> {
    /// What no look at the bytes has reached yet.
    rest: &'a [u8],
    /// Which hidden characters get no sign.
    kind: Kind,
    /// What is left of the good part being read.
    good: Chars<'a>,
    /// The length of the bad piece after it; 0 if there is none.
    bad: usize,
    place: usize,
}

/// Its name alone, as for [`Placed`]: it holds the rest of the text.
impl fmt::Debug for Characters<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Characters { .. }")
    }
}

impl Characters<'_> {
    /// Takes the next good part, and the length of the bad piece after it, out of the rest. `None`
    /// if nothing is left.
    ///
    /// Each look stops at the first bad byte, and goes on behind it. So bad bytes make no byte be
    /// looked at again and again, however many there are.
    fn take_a_part(&mut self) -> Option<()> {
        if self.rest.is_empty() {
            return None;
        }
        let good = match from_utf8(self.rest) {
            Ok(good) => good,
            Err(error) => {
                let good = self.rest.get(..error.valid_up_to()).unwrap_or(&[]);
                // Without a length, the text ends inside a character.
                let left = self.rest.len().saturating_sub(good.len());
                self.bad = error.error_len().unwrap_or(left);
                from_utf8(good).unwrap_or("")
            }
        };
        let taken = good.len().saturating_add(self.bad);
        #[cfg(test)]
        reads::looked_at(taken);
        self.rest = self.rest.get(taken..).unwrap_or(&[]);
        self.good = good.chars();
        Some(())
    }

    fn placed(&mut self, character: char, length: usize) -> Placed {
        #[cfg(test)]
        reads::one();
        #[cfg(feature = "count-work")]
        crate::cost::one_character();
        let start = self.place;
        // A text's length fits, so its places do.
        self.place = start.saturating_add(length);
        let sign = self.kind.has_a_sign(character);
        Placed {
            start,
            end: self.place,
            character: if sign {
                char::REPLACEMENT_CHARACTER
            } else {
                character
            },
            sign,
        }
    }
}

impl Iterator for Characters<'_> {
    type Item = Placed;

    fn next(&mut self) -> Option<Placed> {
        loop {
            if let Some(character) = self.good.next() {
                return Some(self.placed(character, character.len_utf8()));
            }
            if self.bad != 0 {
                let length = core::mem::take(&mut self.bad);
                return Some(self.placed(char::REPLACEMENT_CHARACTER, length));
            }
            self.take_a_part()?;
        }
    }
}

/// Counts the characters that are read, for the tests of what a text costs. A rule that looked back
/// over the text would read them again, and it would show here. The count of the look-ups in the
/// tables would not show it.
///
/// It counts the bytes that were looked at as well. A call that began again and again inside a text
/// would read few characters each time, but look at all the bytes after them.
#[cfg(test)]
pub(crate) mod reads {
    use std::cell::Cell;

    thread_local! {
        static READS: Cell<usize> = const { Cell::new(0) };
        static BYTES: Cell<usize> = const { Cell::new(0) };
    }

    pub(super) fn one() {
        READS.set(READS.get() + 1);
    }

    pub(super) fn looked_at(bytes: usize) {
        BYTES.set(BYTES.get() + bytes);
    }

    /// The characters that `work` reads, and the bytes that it looks at.
    pub(crate) fn during(work: impl FnOnce()) -> (usize, usize) {
        let before = (READS.get(), BYTES.get());
        work();
        (READS.get() - before.0, BYTES.get() - before.1)
    }

    /// Texts that tempt a rule to look back: a name, how the text begins, and the piece that comes
    /// again and again after it.
    const LONG: [(&str, &str, &str); 7] = [
        ("accents on one letter", "a", "\u{301}"),
        ("emoji joined in one chain", "", "\u{1F469}\u{200D}"),
        ("flags in a row", "", "\u{1F1EE}"),
        ("joined consonants", "", "\u{915}\u{94D}"),
        ("no place to break", "", "a"),
        ("spaces after a bracket", "(", " "),
        ("a number that goes on", "1", ","),
    ];

    /// Fails unless `work` reads each character of every long text `times` times, for 1,000 pieces
    /// and for 2,000. So twice the text costs twice the reading.
    pub(crate) fn each_character(times: usize, work: impl Fn(&[u8]) -> bool) {
        for (name, begin, piece) in LONG {
            for pieces in [1_000, 2_000] {
                let text = begin.to_owned() + &piece.repeat(pieces);
                READS.set(0);
                assert!(work(text.as_bytes()), "{name}, {pieces} pieces");
                let wanted = times * text.chars().count();
                assert_eq!(READS.get(), wanted, "{name}, {pieces} pieces");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Good and bad UTF-8: a stray byte, an overlong form, a half of a pair, a value past the last
    /// code point, and characters of each length.
    const MIXED: &[u8] =
        b"a\x80b\xC0\xAFc\xED\xA0\x80d\xF4\x90\x80\x80e\xC3\xA9\xE0\xA4\x95\xF0\x9F\x91\xA9\xE2\x82";

    #[test]
    fn every_byte_once_cut_off_at_each_length() {
        for length in 0..=MIXED.len() {
            let text = &MIXED[..length];
            let mut place = 0;
            for placed in characters(Words::new(text)) {
                assert_eq!(placed.start, place, "cut at {length}");
                assert!(placed.end > placed.start);
                place = placed.end;
            }
            assert_eq!(place, length);
        }
    }

    #[test]
    fn the_characters_are_the_standard_ones() {
        for length in 0..=MIXED.len() {
            let text = &MIXED[..length];
            // None of them is hidden, so the signs change nothing here.
            for words in [Words::new(text), Words::without_signs(text)] {
                let read: String = characters(words).map(|placed| placed.character).collect();
                assert_eq!(read, String::from_utf8_lossy(text), "cut at {length}");
            }
        }
    }
}
