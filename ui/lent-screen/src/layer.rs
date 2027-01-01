//! The [`Layer`] of a lent screen and a lent keyboard.

use core::fmt;

use intuence_controls::{Event, Layer, Picture, Scale, Typing, What};
use intuence_keys::{Key, Layout, Stroke};
use intuence_rendering::Rect;

use crate::memory::Screen;
use crate::screen::Form;

/// How many keys one read takes at most: the kernel's whole queue (ADR-0022 I7).
pub const KEYS: usize = 64;

/// The usage page of keyboards and keypads.
const KEYBOARD_PAGE: u16 = 0x07;
/// The flag of a key event: keys before it were dropped. The other flags are zero.
const KEYS_LOST: u8 = 1;
/// The kernel's clock counts nanoseconds, and a key's time is in microseconds.
const NANOSECONDS: u64 = 1_000;

/// A key as the kernel tells it (ADR-0022 I3), field for field.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct RawKey {
    pub time: u64,
    pub page: u16,
    pub usage: u16,
    pub kind: u8,
    pub modifiers: u8,
    pub flags: u8,
    pub reserved: u8,
}

/// Its name alone: a key tells what was typed.
impl fmt::Debug for RawKey {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("RawKey { .. }")
    }
}

/// What a read of the keyboard brought.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Read {
    /// So many keys, the oldest first.
    Keys(usize),
    /// The loan is on, and no key waits.
    Nothing,
    /// The kernel has taken the keyboard back, and the screen with it.
    LoanEnded,
}

/// Which of the three it is, and not how many keys: a count tells something of what was typed.
impl fmt::Debug for Read {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(match self {
            Self::Keys(_) => "Keys(..)",
            Self::Nothing => "Nothing",
            Self::LoanEnded => "LoanEnded",
        })
    }
}

/// A call of the kernel failed, or the program couldn't make out its answer. A key that can't be
/// read is neither: it counts as a key that was lost, and the program goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallFailed;

/// The calls of the kernel that the layer needs. The program makes them.
pub trait Kernel {
    /// Waits until the keyboard has something to say, however long that takes.
    fn wait(&mut self) -> Result<(), CallFailed>;

    /// Takes the keys that wait, [`KEYS`] at most, and doesn't wait for one.
    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed>;

    /// The clock that a key's time comes from, in nanoseconds.
    fn clock(&mut self) -> Result<u64, CallFailed>;
}

/// A lent screen with its keyboard, before the program runs on them.
pub struct LentScreen<'m, K>(LentLayer<'m, K>);

/// Its name alone, as with the layer in it.
impl<K> fmt::Debug for LentScreen<'_, K> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("LentScreen { .. }")
    }
}

impl<'m, K: Kernel> LentScreen<'m, K> {
    /// `None` if `picture`, the program's own, is smaller than the screen.
    pub fn new(
        kernel: K,
        screen: Screen,
        form: Form,
        scale: Scale,
        layout: &'static Layout,
        picture: &'m mut [u32],
    ) -> Option<Self> {
        Picture::new(picture, form.width(), form.height())?;
        Some(Self(LentLayer {
            kernel,
            screen,
            form,
            scale,
            picture,
            typing: Typing::new(layout),
            keys: [RawKey::default(); KEYS],
            taken: 0,
            read: 0,
            waiting: [None; 2],
            keys_lost: false,
            time: 0,
            over: false,
            failed: false,
        }))
    }

    /// Runs `program` on the layer, and says afterwards whether every call of the kernel did what
    /// it should. To the program, a failed call looks as if no more events came, so it can't tell.
    /// There is no other way to a layer, so nobody can forget to ask.
    pub fn run<R>(self, program: impl FnOnce(&mut LentLayer<'m, K>) -> R) -> Result<R, CallFailed> {
        let Self(mut layer) = self;
        layer.begin();
        let result = program(&mut layer);
        if layer.failed {
            Err(CallFailed)
        } else {
            Ok(result)
        }
    }
}

/// The layer, inside of [`LentScreen::run`].
pub struct LentLayer<'m, K> {
    kernel: K,
    screen: Screen,
    form: Form,
    scale: Scale,
    picture: &'m mut [u32],
    typing: Typing,
    /// What the last read brought. A key that was taken leaves an empty one in its place.
    keys: [RawKey; KEYS],
    /// How many of them were taken.
    taken: usize,
    /// How many there were.
    read: usize,
    /// What came of the key that was taken last, and wasn't asked for yet.
    waiting: [Option<Event>; 2],
    /// Keys were lost before the next one.
    keys_lost: bool,
    /// The clock when it was read last, in microseconds.
    time: u64,
    /// The loan has ended, or a call failed. From here on there is no call of the kernel, no pixel,
    /// and no event but one that waits.
    over: bool,
    failed: bool,
}

/// Its name alone: it holds what was typed.
impl<K> fmt::Debug for LentLayer<'_, K> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("LentLayer { .. }")
    }
}

impl<K: Kernel> LentLayer<'_, K> {
    /// What the screen shows, word by word.
    #[cfg(test)]
    pub(crate) fn on_the_screen(&self) -> Vec<u32> {
        self.screen.words()
    }

    /// How many keys are still in the layer's memory.
    #[cfg(test)]
    pub(crate) fn keys_in_memory(&self) -> usize {
        let empty = RawKey::default();
        self.keys.iter().filter(|key| **key != empty).count()
    }

    /// What a program gets first: the size of its picture, and the keyboard.
    fn begin(&mut self) {
        let time = self.now();
        if self.over {
            return;
        }
        let size = What::Size {
            width: self.form.width(),
            height: self.form.height(),
            scale: self.scale,
        };
        let event = |what| Some(Event { time, what });
        self.waiting = [event(size), event(What::KeyboardGained)];
    }

    /// The first call that fails is the end.
    fn fail(&mut self) {
        self.failed = true;
        self.over = true;
        self.waiting = [None; 2];
        self.taken = self.read;
    }

    /// Waits, and reads once.
    fn read(&mut self) {
        let waited = self.kernel.wait();
        match waited.and_then(|()| self.kernel.read(&mut self.keys)) {
            Ok(Read::Keys(count)) => {
                self.read = count;
                self.taken = 0;
            }
            Ok(Read::Nothing) => {}
            Ok(Read::LoanEnded) => {
                let time = self.now();
                if !self.over {
                    self.over = true;
                    let what = What::KeyboardLost;
                    self.waiting = [Some(Event { time, what }), None];
                }
            }
            Err(CallFailed) => self.fail(),
        }
    }

    /// Takes keys from the last read until an event waits, if there is one.
    fn take(&mut self) {
        while let [None, _] = self.waiting {
            if self.taken >= self.read {
                return;
            }
            let Some(key) = self.keys.get_mut(self.taken).map(core::mem::take) else {
                return;
            };
            self.taken = self.taken.saturating_add(1);
            self.waiting = self.events(&key);
        }
    }

    fn events(&mut self, raw: &RawKey) -> [Option<Event>; 2] {
        self.keys_lost |= raw.flags & KEYS_LOST != 0;
        if raw.page != KEYBOARD_PAGE {
            // A kind of key that this version has no use for. What it says of lost keys stays true.
            return [None, None];
        }
        let known = raw.flags & !KEYS_LOST == 0 && raw.reserved == 0;
        let Some(stroke) = Stroke::from_kind(raw.kind).filter(|_| known) else {
            // The kernel never sends this. For the person it is a key that did not arrive.
            self.keys_lost = true;
            return [None, None];
        };
        let key = Key {
            usage: raw.usage,
            stroke,
            modifiers: raw.modifiers,
        };
        let keys_lost = core::mem::take(&mut self.keys_lost);
        self.typing.key(raw.time, key, keys_lost)
    }
}

impl<K: Kernel> Layer for LentLayer<'_, K> {
    fn picture(&mut self) -> Option<Picture<'_>> {
        if self.over {
            return None;
        }
        Picture::new(self.picture, self.form.width(), self.form.height())
    }

    fn show(&mut self, changed: Rect) {
        if !self.over {
            self.screen.show(&self.form, self.picture, changed);
        }
    }

    fn next(&mut self) -> Option<Event> {
        loop {
            self.take();
            let [first, second] = self.waiting;
            if first.is_some() {
                self.waiting = [second, None];
                return first;
            }
            if self.over {
                return None;
            }
            self.read();
        }
    }

    /// Asks the kernel nothing. So a program draws after [`KEYS`] keys at the latest, however fast
    /// more of them come.
    fn more(&mut self) -> bool {
        self.take();
        let [first, _] = self.waiting;
        first.is_some()
    }

    fn now(&mut self) -> u64 {
        if !self.over {
            match self.kernel.clock() {
                Ok(nanoseconds) => self.time = nanoseconds / NANOSECONDS,
                Err(CallFailed) => self.fail(),
            }
        }
        self.time
    }
}
