//! The events that a program's controls get, in order and each with its time (ADR-0024 T10), and how
//! a key becomes one or two of them.

use intuence_keys::{Key, Keyboard, Layout, Typed, Words};

use crate::units::Scale;

/// Something that happened.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// Microseconds since the start, from the kernel's own event where there is one.
    pub time: u64,
    pub what: What,
}

/// What happened. A control skips what it does not know, and never calls it an error.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum What {
    /// A key. It comes before the words that it types.
    Key {
        key: Key,
        /// Some keys before this one never arrived (ADR-0022 I7).
        keys_lost: bool,
    },
    /// Words that were typed. A control takes words from here, and never from a key.
    Words(Words),
    /// A digit or the full stop of the number pad was pressed while Num Lock is off (T12).
    PadIsOff,
    /// The program has the keyboard from now on.
    KeyboardGained,
    KeyboardLost,
    /// How large the picture is, in pixels, and its scales. The first event of all.
    Size {
        width: i32,
        height: i32,
        scale: Scale,
    },
    /// The screen is gone: nothing more is drawn, and every key counts as released.
    ScreenGone,
}

/// Turns keys into events, with a keyboard layout. Every [`Layer`](crate::Layer) has one.
#[derive(Clone, Debug)]
pub struct Typing {
    keyboard: Keyboard,
}

impl Typing {
    pub const fn new(layout: &'static Layout) -> Self {
        Self {
            keyboard: Keyboard::new(layout),
        }
    }

    /// The events of one key: the key, and then what it typed. None at all if the key only took
    /// back an accent that waited, since nobody else may act on it (T11 (c)).
    ///
    /// Where keys were lost, an accent that waits is cleared first: its letter may be among them,
    /// and it would join the wrong one.
    pub fn key(&mut self, time: u64, key: Key, keys_lost: bool) -> [Option<Event>; 2] {
        if keys_lost {
            self.keyboard.forget();
        }
        let typed = match self.keyboard.key(key) {
            Typed::UsedUp => return [None, None],
            Typed::Nothing => None,
            Typed::Words(words) => Some(What::Words(words)),
            Typed::PadIsOff => Some(What::PadIsOff),
        };
        let event = |what| Event { time, what };
        [Some(event(What::Key { key, keys_lost })), typed.map(event)]
    }

    /// Takes notice of any other event: an accent does not outlive the loss of the keyboard.
    pub fn other(&mut self, what: &What) {
        if matches!(what, What::KeyboardLost | What::ScreenGone) {
            self.keyboard.forget();
        }
    }
}
