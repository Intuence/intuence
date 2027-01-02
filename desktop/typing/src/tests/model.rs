//! What the program must do, written from the tables of ADR-0024 T12 alone, before the program's own
//! rules were written.
//!
//! It works in another way than they do, so that one mistake is not made twice. The program keeps a
//! few facts and changes them with each key. This model keeps everything that happened, and answers
//! each question by looking back. It is slow, and nobody minds.

use std::string::String;
use std::vec::Vec;

/// Microseconds from the question on the screen until an Esc counts as its answer.
const TO_ANSWER: u64 = 300_000;
/// Microseconds that the line on lost keys stays at least.
const TO_READ: u64 = 2_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Key {
    /// A key that types this letter.
    Letter(char),
    Enter,
    Backspace,
    Esc,
    Shift,
    NumLock,
    /// The number pad's 5.
    PadFive,
    /// The number pad's plus sign, which types with Num Lock on or off.
    PadPlus,
    /// A key that this version has no use for.
    Arrow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    Pressed,
    Held,
    LetGo,
}

/// What the kernel says of one key.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stroke {
    pub time: u64,
    pub key: Key,
    pub how: How,
    /// Keys before this one never arrived.
    pub lost: bool,
}

#[derive(Clone, Copy, Debug)]
enum Moment {
    Key(Stroke),
    /// A picture was on the screen from this time on.
    Shown(u64),
}

/// Everything that happened, the oldest first.
#[derive(Debug)]
pub(super) struct Model {
    /// The most bytes that the page takes.
    room: usize,
    past: Vec<Moment>,
}

impl Model {
    pub(super) fn new(room: usize) -> Self {
        let past = Vec::new();
        Self { room, past }
    }

    /// A key arrives. Says whether the program ends with it.
    pub(super) fn key(&mut self, stroke: Stroke) -> bool {
        let at = self.past.len();
        self.past.push(Moment::Key(stroke));
        self.ends(at)
    }

    pub(super) fn shown(&mut self, time: u64) {
        self.past.push(Moment::Shown(time));
    }

    /// The words on the page now.
    pub(super) fn words(&self) -> String {
        self.words_before(self.past.len())
    }

    /// The status line now. Empty if it has nothing to say.
    pub(super) fn says(&self) -> &'static str {
        let now = self.past.len();
        let full = self.words().len() == self.room;
        if self.question(now).is_some() {
            "Press Esc again to end. Your words will be gone. To go on, keep typing."
        } else if self.keys_lost(now) && full {
            "Some keys did not arrive."
        } else if self.keys_lost(now) {
            "Some keys did not arrive. The rest of what you typed is here."
        } else if full {
            "This page is full. Backspace makes room."
        } else if self.pad_is_off(now) {
            "The number pad is off. Num Lock turns it on; on a Mac, the clear key."
        } else {
            ""
        }
    }

    /// The key at this place, if a key is there.
    fn stroke(&self, at: usize) -> Option<Stroke> {
        match self.past[at] {
            Moment::Key(stroke) => Some(stroke),
            Moment::Shown(_) => None,
        }
    }

    fn pressed(&self, at: usize) -> Option<Key> {
        let stroke = self.stroke(at)?;
        (stroke.how == How::Pressed).then_some(stroke.key)
    }

    /// The key at this place if it was pressed or held.
    fn down(&self, at: usize) -> Option<Key> {
        let stroke = self.stroke(at)?;
        (stroke.how != How::LetGo).then_some(stroke.key)
    }

    fn lost(&self, at: usize) -> bool {
        self.stroke(at).is_some_and(|stroke| stroke.lost)
    }

    /// The first picture after the place `after` and before the place `to`: its place and its time.
    fn picture(&self, after: usize, to: usize) -> Option<(usize, u64)> {
        (after + 1..to).find_map(|at| match self.past[at] {
            Moment::Shown(time) => Some((at, time)),
            Moment::Key(_) => None,
        })
    }

    /// Num Lock counts as on at the start, and each press of its key turns it over.
    fn num_lock_is_on(&self, before: usize) -> bool {
        let presses = (0..before).filter(|at| self.pressed(*at) == Some(Key::NumLock));
        presses.count() % 2 == 0
    }

    fn words_before(&self, to: usize) -> String {
        let mut words = String::new();
        for at in 0..to {
            let typed = match self.down(at) {
                Some(Key::Letter(letter)) => letter,
                Some(Key::Enter) => '\n',
                Some(Key::PadPlus) => '+',
                Some(Key::PadFive) if self.num_lock_is_on(at) => '5',
                Some(Key::Backspace) => {
                    words.pop();
                    continue;
                }
                _ => continue,
            };
            if words.len() < self.room {
                words.push(typed);
            }
        }
        words
    }

    /// Where the question came that stands before the place `to`: the first Esc after the last other
    /// key. There were words then, or the program would have ended with it.
    fn question(&self, to: usize) -> Option<usize> {
        let other = |at: &usize| self.down(*at).is_some_and(|key| key != Key::Esc);
        let from = (0..to).rev().find(other).map_or(0, |at| at + 1);
        (from..to).find(|at| self.pressed(*at) == Some(Key::Esc))
    }

    /// Whether the program ends with the key at this place.
    fn ends(&self, at: usize) -> bool {
        if self.pressed(at) != Some(Key::Esc) {
            return false;
        }
        if self.words_before(at).is_empty() {
            return true;
        }
        let Some(question) = self.question(at) else {
            return false;
        };
        let Some((picture, shown)) = self.picture(question, at) else {
            return false;
        };
        // Lost since the question was shown, or since the last Esc after that.
        let esc = |at: &usize| self.pressed(*at) == Some(Key::Esc);
        let since = (picture..at).rev().find(esc).unwrap_or(picture);
        let lost = (since + 1..=at).any(|at| self.lost(at));
        let time = self.stroke(at).map_or(0, |stroke| stroke.time);
        time >= shown + TO_ANSWER && !lost
    }

    /// Whether the line on lost keys still has to be said: no key was pressed long enough after a
    /// person could see it.
    fn keys_lost(&self, to: usize) -> bool {
        let Some(loss) = (0..to).rev().find(|at| self.lost(*at)) else {
            return false;
        };
        let taken_away = (loss + 1..to).any(|at| {
            let Some(stroke) = self.stroke(at) else {
                return false;
            };
            let read = |since| stroke.time >= since + TO_READ;
            stroke.how == How::Pressed && self.line_shown_since(loss, at).is_some_and(read)
        });
        !taken_away
    }

    /// Since when the line on the keys lost at `loss` has been on the screen without a break, just
    /// before the place `to`.
    fn line_shown_since(&self, loss: usize, to: usize) -> Option<u64> {
        let mut covered = loss;
        let mut from = loss;
        while let Some((picture, _)) = self.picture(from, to) {
            if self.question(picture).is_some() {
                covered = picture;
            }
            from = picture;
        }
        self.picture(covered, to).map(|(_, time)| time)
    }

    /// Whether the line on the number pad holds: since a digit of the pad typed nothing, only the
    /// pad's digits and Shift were pressed.
    fn pad_is_off(&self, to: usize) -> bool {
        let nothing =
            |at: &usize| self.down(*at) == Some(Key::PadFive) && !self.num_lock_is_on(*at);
        let Some(digit) = (0..to).rev().find(nothing) else {
            return false;
        };
        (digit + 1..to).all(|at| matches!(self.pressed(at), None | Some(Key::PadFive | Key::Shift)))
    }
}
