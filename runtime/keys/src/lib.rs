//! Keyboard layouts above the kernel (CLAUDE.md §51 input methods, §56 keyboards; ADR-0022 I3;
//! ADR-0024 T11). The kernel gives a program each key as its usage on the HID keyboard and keypad
//! page (page 0x07) with the modifier keys held, and never a character: what a key types depends
//! on the layout, which is chosen here, above the kernel.
//!
//! **A layout is a small machine with a memory:** key events go in, and words come out
//! ([`Keyboard`]). It remembers Num Lock, Caps Lock, and a key that waits for its letter, as an
//! accent does. The layout itself is a table, and nothing loads one from a file.
//!
//! One layout so far, [`US`]. None of its keys waits. A made-up one, in the tests alone, has what
//! the US layout never does.
//!
//! **Nothing that a person typed can be printed for debugging** (ADR-0024, its threats): the types
//! that hold a key or a word show their names and no more.
//!
//! The usage numbers are from the USB HID Usage Tables 1.7, §10 (USB-IF, 2026-01-27), used as
//! reasonably necessary to implement them (owner item 510).
//!
//! **Not here yet:** the Latin letter of each key for shortcuts (T11 (e)), which comes with the
//! first shortcut, in Alpha 3.
//!
//! A plain library: no SDK interface, no `alloc`, no `unsafe`, no dependency, and nothing here
//! depends on the kernel.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::cast_possible_truncation
    )
)]
#![forbid(unsafe_code)]

use core::fmt;

mod us;

pub use us::US;

/// The modifiers byte of an event (ADR-0022 I3): bit n is held when the key of usage `0xE0 + n` is
/// down. Left Control.
pub const LEFT_CTRL: u8 = 1 << 0;
/// Left Shift.
pub const LEFT_SHIFT: u8 = 1 << 1;
/// Left Alt.
pub const LEFT_ALT: u8 = 1 << 2;
/// Left GUI.
pub const LEFT_GUI: u8 = 1 << 3;
/// Right Control.
pub const RIGHT_CTRL: u8 = 1 << 4;
/// Right Shift.
pub const RIGHT_SHIFT: u8 = 1 << 5;
/// Right Alt.
pub const RIGHT_ALT: u8 = 1 << 6;
/// Right GUI.
pub const RIGHT_GUI: u8 = 1 << 7;

/// Either Control key.
pub const CTRL: u8 = LEFT_CTRL | RIGHT_CTRL;
/// Either Shift key.
pub const SHIFT: u8 = LEFT_SHIFT | RIGHT_SHIFT;

/// The usage of Esc, which types nothing in any layout (T7).
pub const ESCAPE: u16 = 0x29;
/// The usage of Backspace, which types nothing in any layout (T7).
pub const BACKSPACE: u16 = 0x2A;
/// The usage of Tab, which types nothing in any layout: it goes from control to control (T7).
pub const TAB: u16 = 0x2B;
/// The usage of Caps Lock.
pub const CAPS_LOCK: u16 = 0x39;
/// The usage of Num Lock.
pub const NUM_LOCK: u16 = 0x53;

/// The usages of the four arrows: Right, Left, Down, Up.
const ARROWS: core::ops::RangeInclusive<u16> = 0x4F..=0x52;
/// The usages of the pad's digits and its full stop, which Num Lock turns off.
const PAD_DIGITS: core::ops::RangeInclusive<u16> = 0x59..=0x63;

/// What a key did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    Pressed,
    Released,
    /// It is held down, and the keyboard says so again.
    Repeated,
}

impl Stroke {
    /// What an event's `kind` says (ADR-0022 I3); `None` for a value this version does not know.
    pub const fn from_kind(kind: u8) -> Option<Self> {
        match kind {
            1 => Some(Self::Pressed),
            2 => Some(Self::Released),
            3 => Some(Self::Repeated),
            _ => None,
        }
    }
}

/// One key event, as far as a layout and a control need it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// The key's usage on page 0x07.
    pub usage: u16,
    pub stroke: Stroke,
    /// The modifier keys that are down after this event.
    pub modifiers: u8,
}

/// Its name alone: a key tells what was typed as well as a letter does.
impl fmt::Debug for Key {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Key { .. }")
    }
}

/// How many characters one key can type (T11 (a)).
const MOST_CHARACTERS: usize = 8;
/// Bytes of the longest words that come out at once: a waiting key's character, and then a key's.
const MOST_BYTES: usize = 4 * (1 + MOST_CHARACTERS);

/// The words that came out of one key, as UTF-8.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Words {
    bytes: [u8; MOST_BYTES],
    length: usize,
}

/// Its name alone.
impl fmt::Debug for Words {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Words { .. }")
    }
}

impl Words {
    fn new(first: Option<char>, rest: &str) -> Self {
        let mut words = Self {
            bytes: [0; MOST_BYTES],
            length: 0,
        };
        for character in first.into_iter().chain(rest.chars()) {
            words.push(character);
        }
        words
    }

    /// Adds a character, if there is room: a layout's own test shows that there always is.
    fn push(&mut self, character: char) {
        // Written into four bytes first, which hold any character: into `room` itself, the compiler
        // could not rule out that it is too short.
        let mut four = [0; 4];
        let bytes = character.encode_utf8(&mut four).as_bytes();
        let end = self.length.saturating_add(bytes.len());
        if let Some(room) = self.bytes.get_mut(self.length..end) {
            for (to, byte) in room.iter_mut().zip(bytes) {
                *to = *byte;
            }
            self.length = end;
        }
    }

    pub fn as_str(&self) -> &str {
        let bytes = self.bytes.get(..self.length).unwrap_or(&[]);
        core::str::from_utf8(bytes).unwrap_or("")
    }
}

/// What came of one key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Typed {
    /// No words. The key may mean something to a control all the same.
    Nothing,
    Words(Words),
    /// Esc or Backspace took back a waiting key. Nobody else may act on it (T11 (c)).
    UsedUp,
    /// A digit or the full stop of the number pad, while Num Lock is off (T12).
    PadIsOff,
}

/// What a key types on one layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Types {
    Nothing,
    /// One to eight characters. A longer string loses its end, and a layout's test refuses it.
    Words(&'static str),
    /// This character waits for the next key (T11 (b)).
    Waits(char),
}

/// One key of a layout.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub usage: u16,
    /// Caps Lock acts on it as Shift does.
    pub letter: bool,
    /// Plain, with Shift, with the right Alt key, and with both (T11 (d)).
    pub layers: [Types; 4],
}

/// A waiting character and the one after it, which come out as one.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    pub waiting: char,
    pub next: char,
    pub gives: char,
}

/// A keyboard layout: a table in the release, and never a file that somebody loads (T11 (f)).
#[derive(Debug)]
pub struct Layout {
    pub rows: &'static [Row],
    pub fits: &'static [Fit],
}

impl Layout {
    fn types(&self, usage: u16, shift: bool, caps_lock: bool, right_alt: bool) -> Types {
        let row = self.rows.iter().find(|row| row.usage == usage);
        row.map_or(Types::Nothing, |row| {
            let [plain, shifted, alt, both] = row.layers;
            match (shift ^ (caps_lock && row.letter), right_alt) {
                (false, false) => plain,
                (true, false) => shifted,
                (false, true) => alt,
                (true, true) => both,
            }
        })
    }

    /// The one character that `waiting` and then `words` give, if they fit.
    fn fit(&self, waiting: char, words: &str) -> Option<char> {
        let mut characters = words.chars();
        let next = characters.next()?;
        if characters.next().is_some() {
            return None;
        }
        let mut fits = self.fits.iter();
        fits.find(|fit| fit.waiting == waiting && fit.next == next)
            .map(|fit| fit.gives)
    }
}

/// A keyboard with a layout, and what it remembers between two keys.
#[derive(Clone)]
pub struct Keyboard {
    layout: &'static Layout,
    num_lock: bool,
    caps_lock: bool,
    waiting: Option<char>,
}

/// Its name alone.
impl fmt::Debug for Keyboard {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Keyboard { .. }")
    }
}

impl Keyboard {
    /// Num Lock counts as on and Caps Lock as off (T12): nothing tells a program how the keys of
    /// the person's own computer stand.
    pub const fn new(layout: &'static Layout) -> Self {
        Self {
            layout,
            num_lock: true,
            caps_lock: false,
            waiting: None,
        }
    }

    /// Takes one key event.
    ///
    /// Shift changes nothing on the number pad. No words come out while a Control key or the left
    /// Alt key is held. A repeat types again, but it switches no lock and starts no waiting.
    pub fn key(&mut self, key: Key) -> Typed {
        let pressed = match key.stroke {
            Stroke::Released => return Typed::Nothing,
            Stroke::Pressed => true,
            Stroke::Repeated => false,
        };
        match key.usage {
            NUM_LOCK => {
                self.num_lock ^= pressed;
                return Typed::Nothing;
            }
            CAPS_LOCK => {
                self.caps_lock ^= pressed;
                return Typed::Nothing;
            }
            ESCAPE | BACKSPACE if self.waiting.is_some() => {
                self.forget();
                return Typed::UsedUp;
            }
            ESCAPE | BACKSPACE => return Typed::Nothing,
            usage if usage == TAB || ARROWS.contains(&usage) => {
                self.forget();
                return Typed::Nothing;
            }
            _ => {}
        }
        if key.modifiers & (CTRL | LEFT_ALT) != 0 {
            return Typed::Nothing;
        }
        if !self.num_lock && PAD_DIGITS.contains(&key.usage) {
            return Typed::PadIsOff;
        }
        let types = self.layout.types(
            key.usage,
            key.modifiers & SHIFT != 0,
            self.caps_lock,
            key.modifiers & RIGHT_ALT != 0,
        );
        match types {
            Types::Nothing => Typed::Nothing,
            Types::Waits(_) if !pressed => Typed::Nothing,
            Types::Waits(character) if self.waiting.is_none() => {
                self.waiting = Some(character);
                Typed::Nothing
            }
            Types::Waits(character) => self.come_out(character.encode_utf8(&mut [0; 4])),
            Types::Words(words) => self.come_out(words),
        }
    }

    /// `words`, joined to a waiting character if the two fit, and after it if they do not. Nothing
    /// typed is lost.
    fn come_out(&mut self, words: &str) -> Typed {
        let waiting = self.waiting.take();
        let joined = waiting.and_then(|character| self.layout.fit(character, words));
        Typed::Words(match joined {
            Some(_) => Words::new(joined, ""),
            None => Words::new(waiting, words),
        })
    }

    /// Clears a waiting key without typing it: when the keyboard goes to another control or
    /// program, when the loan ends, and with a new layout (T11 (c)).
    pub fn forget(&mut self) {
        self.waiting = None;
    }
}

#[cfg(test)]
mod tests;
