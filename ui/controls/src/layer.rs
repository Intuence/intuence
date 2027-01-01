//! The thin layer between the controls and a screen with a keyboard (ADR-0024 T10), and the one
//! that draws into memory. The lent screen's layer is a crate of its own, and a window at M8 will
//! be a third. No control can tell which it has.

use core::fmt;

use intuence_keys::{Key, Layout};
use intuence_rendering::Rect;

use crate::canvas::{Picture, meet, pixel_index};
use crate::events::{Event, Typing, What};

/// Where the picture goes, and where the events come from.
pub trait Layer {
    /// The program's own picture, to draw on. `None` once the screen is gone.
    fn picture(&mut self) -> Option<Picture<'_>>;

    /// Shows the pixels of `changed`, and no others. The screen is never read back.
    ///
    /// Whoever keeps `changed` doesn't print it: it can be the box of one letter.
    fn show(&mut self, changed: Rect);

    /// The next event. `None` when no more will come.
    fn next(&mut self) -> Option<Event>;

    /// Whether [`next`](Self::next) has an event at once, among those that came together with the
    /// last one. A program draws once this is false. So it draws one picture for all of them, and
    /// a person who types faster than it draws doesn't wait longer and longer.
    fn more(&mut self) -> bool;

    /// The time now, on the clock that an [`Event`]'s time comes from.
    fn now(&mut self) -> u64;
}

/// What a test gives to a [`MemoryLayer`].
#[derive(Clone, Copy, Debug)]
pub enum Input {
    Key {
        time: u64,
        key: Key,
        keys_lost: bool,
    },
    Other(Event),
}

/// The layer that draws into memory. It has two pictures, as the lent screen's layer does: the
/// program's own, and the one that shows. Where they differ after a turn, a control changed
/// something and did not say so.
pub struct MemoryLayer<'m> {
    drawn: &'m mut [u32],
    shown: &'m mut [u32],
    width: i32,
    height: i32,
    input: &'m [Input],
    typing: Typing,
    /// What came of the input that was taken last, and wasn't asked for yet.
    waiting: [Option<Event>; 2],
    now: u64,
    gone: bool,
}

impl<'m> MemoryLayer<'m> {
    /// `None` if a side isn't positive or one of the two pictures is too small.
    pub fn new(
        drawn: &'m mut [u32],
        shown: &'m mut [u32],
        (width, height): (i32, i32),
        layout: &'static Layout,
    ) -> Option<Self> {
        Picture::new(drawn, width, height)?;
        Picture::new(shown, width, height)?;
        Some(Self {
            drawn,
            shown,
            width,
            height,
            input: &[],
            typing: Typing::new(layout),
            waiting: [None; 2],
            now: 0,
            gone: false,
        })
    }

    /// What happens next, all of it at once. Anything that is left of an earlier input is dropped.
    pub fn give(&mut self, input: &'m [Input]) {
        self.input = input;
        self.waiting = [None; 2];
    }

    /// Sets the clock.
    pub const fn set_clock(&mut self, now: u64) {
        self.now = now;
    }

    /// Takes input until an event waits, if there is one.
    fn take(&mut self) {
        while let [None, _] = self.waiting {
            let Some((input, rest)) = self.input.split_first() else {
                return;
            };
            self.input = rest;
            self.waiting = match *input {
                Input::Key {
                    time,
                    key,
                    keys_lost,
                } => self.typing.key(time, key, keys_lost),
                Input::Other(event) => {
                    self.typing.other(&event.what);
                    [Some(event), None]
                }
            };
        }
    }

    /// The program's own picture.
    pub fn drawn(&self) -> &[u32] {
        self.drawn
    }

    /// What a person would see.
    pub fn shown(&self) -> &[u32] {
        self.shown
    }
}

/// Its name alone: the pictures show what was typed.
impl fmt::Debug for MemoryLayer<'_> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("MemoryLayer { .. }")
    }
}

impl Layer for MemoryLayer<'_> {
    fn picture(&mut self) -> Option<Picture<'_>> {
        if self.gone {
            return None;
        }
        Picture::new(self.drawn, self.width, self.height)
    }

    fn show(&mut self, changed: Rect) {
        let rect = meet(changed, Rect::new(0, 0, self.width, self.height));
        let length = usize::try_from(rect.w).unwrap_or(0);
        for y in rect.y..rect.y.saturating_add(rect.h) {
            let Some(first) = pixel_index(self.width, rect.x, y) else {
                continue;
            };
            let row = first..first.saturating_add(length);
            if let (Some(to), Some(from)) = (self.shown.get_mut(row.clone()), self.drawn.get(row)) {
                for (to, from) in to.iter_mut().zip(from) {
                    *to = *from;
                }
            }
        }
    }

    fn next(&mut self) -> Option<Event> {
        self.take();
        let [first, second] = self.waiting;
        self.waiting = [second, None];
        let gone = first.is_some_and(|event| matches!(event.what, What::ScreenGone));
        self.gone |= gone;
        first
    }

    fn more(&mut self) -> bool {
        self.take();
        let [first, _] = self.waiting;
        first.is_some()
    }

    fn now(&mut self) -> u64 {
        self.now
    }
}
