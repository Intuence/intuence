//! The first typing program, without the kernel around it (ADR-0024 T12): the words on its page,
//! what Esc does, and which line of status shows and for how long.
//!
//! - **The page is Intuence UI's controls:** labels, and one text field. What typing, Enter and
//!   Backspace do is theirs.
//! - **It knows the text engine and the screen by their calls alone,** so its tests run on any
//!   computer, with a false engine and a picture in memory.
//! - **It keeps three facts:** the question after Esc, keys that were lost, and a number pad that
//!   is off. Which text of the status holds follows from them and from the field, once a picture.
//! - **It has no timer.** Each key brings its time. The clock is read once after a picture, and
//!   only if a line on it has to stay for a while.
//!
//! **The times are first figures, which nobody has tried with people.**
//!
//! A plain library: no SDK interface, no `alloc`, no `unsafe`, no global state, and nothing here
//! depends on the kernel. Its memory comes from the program.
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

use intuence_controls::{
    Direction, Engine, Event, FieldKind, FieldMemory, Handle, LabelKind, Layer, Own, Refused, What,
    Window, own,
};
use intuence_keys::{ESCAPE, Key, Stroke};

// The tests share the controls' test engines, which look for these names here.
#[cfg(test)]
use intuence_controls::{Canvas, Caret, FontEngine, Length, Place, Position, Side, Text};

mod probe;
#[cfg(test)]
mod tests;

pub use probe::no_panic_probe;

/// How many bytes the page takes (T12).
pub const PAGE_BYTES: usize = 4_096;
/// How many lines [`Memory::lines`] needs: more than the longest text has bytes.
pub const LINES: usize = 256;

/// Microseconds from the question on the screen until an Esc counts as its answer. An Esc that
/// comes earlier was pressed before anybody could read it.
const TO_ANSWER: u64 = 300_000;
/// Microseconds that the line on lost keys stays at least.
const TO_READ: u64 = 2_000_000;

/// The usages of the modifier keys, from the left Control key to the right GUI key.
const MODIFIERS: core::ops::RangeInclusive<u16> = 0xE0..=0xE7;

const HEADING: Own = own!("Type something");
const ABOUT: Own = own!(
    "This is a first test of typing. Your words appear below. \
     The keys work as on a US keyboard. On others, some give another letter or sign. \
     This program does not save what you type, and sends it nowhere."
);
const PASSWORDS: Own = own!("Never type a password here.");
const MORE_ABOVE: Own =
    own!("There is more above. It is not lost, but this version cannot move up to it.");
const THE_WAY_OUT: Own = own!("Esc ends this program.");

/// What the status says, the most important first. It says one thing at a time.
const STATUS: [Own; 5] = [
    own!("Press Esc again to end. Your words will be gone. To go on, keep typing."),
    own!("Some keys did not arrive. The rest of what you typed is here."),
    own!("Some keys did not arrive."),
    own!("This page is full. Backspace makes room."),
    own!("The number pad is off. Num Lock turns it on; on a Mac, the clear key."),
];

/// The memory of a page, which the program gives.
pub struct Memory<'a, L> {
    /// Its words can have [`PAGE_BYTES`].
    pub field: FieldMemory<'a, L>,
    /// Where labels are laid out: at least [`LINES`].
    pub lines: &'a mut [L],
}

/// Its name alone.
impl<L> fmt::Debug for Memory<'_, L> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Memory { .. }")
    }
}

/// Whether the program goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    GoOn,
    /// The person ended it, or the screen or the keyboard is gone. Neither is an error.
    End,
}

/// The question after Esc, while it stands.
#[derive(Clone, Copy, Debug)]
struct Question {
    /// Since when it has been on the screen. `None` until the first picture with it.
    since: Option<u64>,
    /// Keys were lost since then, or since the last Esc after that.
    lost: bool,
}

/// Keys that never arrived, until the person had time to read it.
#[derive(Clone, Copy, Debug)]
struct Loss {
    /// Since when its line has been on the screen. `None` before that, and while the question
    /// covers it.
    since: Option<u64>,
}

/// The page, and what the program knows beside it.
pub struct Page<'a, E: Engine> {
    window: Window<'a, E, 7>,
    more_above: Handle,
    field: Handle,
    status: Handle,
    /// How many bytes the field takes.
    room: usize,
    question: Option<Question>,
    loss: Option<Loss>,
    /// The number pad's last digit typed nothing.
    pad_is_off: bool,
}

/// Its name alone: it holds what was typed.
impl<E: Engine> fmt::Debug for Page<'_, E> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Page { .. }")
    }
}

impl<'a, E: Engine> Page<'a, E> {
    pub fn new(direction: Direction, memory: Memory<'a, E::Line>) -> Result<Self, Refused> {
        let room = memory.field.words.len();
        let mut window = Window::new(HEADING, direction, memory.lines);
        let heading = window.add_label(HEADING, LabelKind::Heading)?;
        window.add_label(ABOUT, LabelKind::Text)?;
        window.add_label(PASSWORDS, LabelKind::Text)?;
        let more_above = window.add_status(&[MORE_ABOVE])?;
        let field = window.add_field(FieldKind::ManyLines, heading, None, memory.field)?;
        let status = window.add_status(&STATUS)?;
        window.add_label(THE_WAY_OUT, LabelKind::Text)?;
        Ok(Self {
            window,
            more_above,
            field,
            status,
            room,
            question: None,
            loss: None,
            pad_is_off: false,
        })
    }

    /// Runs the program until its end. An error means that it can't go on: the page doesn't fit on
    /// the screen, say.
    pub fn run<L: Layer>(&mut self, engine: &mut E, layer: &mut L) -> Result<(), Refused> {
        while self.turn(engine, layer)? == Next::GoOn {}
        Ok(())
    }

    /// Waits for an event, takes all that came with it, and draws one picture for them.
    pub fn turn<L: Layer>(&mut self, engine: &mut E, layer: &mut L) -> Result<Next, Refused> {
        loop {
            let Some(event) = layer.next() else {
                return Ok(Next::End);
            };
            if self.event(engine, &event)? == Next::End {
                return Ok(Next::End);
            }
            if !layer.more() {
                self.show(engine, layer)?;
                return Ok(Next::GoOn);
            }
        }
    }

    /// Takes one event.
    pub fn event(&mut self, engine: &mut E, event: &Event) -> Result<Next, Refused> {
        match event.what {
            What::KeyboardLost | What::ScreenGone => return Ok(Next::End),
            What::Key { key, keys_lost } => {
                if self.key(event.time, key, keys_lost)? == Next::End {
                    return Ok(Next::End);
                }
            }
            What::PadIsOff => self.pad_is_off = true,
            _ => {}
        }
        match self.window.event(engine, event) {
            // A full page takes no more, and its line says so.
            Ok(_) | Err(Refused::Full) => Ok(Next::GoOn),
            Err(refused) => Err(refused),
        }
    }

    /// Since when the question after Esc has been on the screen: the time of its first picture.
    /// `None` if it doesn't stand, or if no picture has shown it yet. After the Esc that ended the
    /// program it is still there.
    ///
    /// The program has no use for it. Its twin for tests shows it, since the answer's time counts
    /// from here.
    pub fn question_since(&self) -> Option<u64> {
        self.question?.since
    }

    /// Draws what changed, and starts the time of a line that a person sees from now on.
    pub fn show<L: Layer>(&mut self, engine: &mut E, layer: &mut L) -> Result<(), Refused> {
        self.say()?;
        self.window.show(engine, layer);
        if let Some(question) = &mut self.question {
            if question.since.is_none() {
                *question = Question {
                    since: Some(layer.now()),
                    lost: false,
                };
            }
            // The question covers this line, and its time starts again when it is back.
            self.loss = self.loss.map(|_| Loss { since: None });
        } else if let Some(loss) = &mut self.loss
            && loss.since.is_none()
        {
            loss.since = Some(layer.now());
        }
        Ok(())
    }

    /// What a key means for the program itself. The words that it types come after it, in an event
    /// of their own.
    fn key(&mut self, time: u64, key: Key, keys_lost: bool) -> Result<Next, Refused> {
        let pressed = key.stroke == Stroke::Pressed;
        if keys_lost {
            // Also if the line is there already: more was lost, so its time starts again.
            self.loss = Some(Loss { since: None });
            if let Some(question) = &mut self.question {
                question.lost = true;
            }
        } else if pressed
            && self
                .loss
                .is_some_and(|loss| after(loss.since, TO_READ, time))
        {
            self.loss = None;
        }
        if pressed && !MODIFIERS.contains(&key.usage) {
            // If this is a digit of the pad and the pad is still off, the event after it says so.
            self.pad_is_off = false;
        }
        if key.usage != ESCAPE {
            if key.stroke != Stroke::Released {
                self.question = None;
            }
            return Ok(Next::GoOn);
        }
        // A held Esc counts once. Which modifier keys are down doesn't matter: none of them may
        // close the way out.
        if !pressed {
            return Ok(Next::GoOn);
        }
        if self.window.bytes(self.field)? == 0 {
            return Ok(Next::End);
        }
        match &mut self.question {
            Some(question) if !question.lost && after(question.since, TO_ANSWER, time) => {
                return Ok(Next::End);
            }
            // Too early, or keys were lost before it. The next one counts.
            Some(question) => question.lost = false,
            None => {
                self.question = Some(Question {
                    since: None,
                    lost: false,
                });
            }
        }
        Ok(Next::GoOn)
    }

    /// Tells the two lines of status what holds now.
    fn say(&mut self) -> Result<(), Refused> {
        let above = self.window.lines_above(self.field)? > 0;
        self.window.status(self.more_above, 0, above)?;

        let full = self.window.bytes(self.field)? >= self.room;
        let lost = self.loss.is_some();
        let facts = [
            (0, self.question.is_some()),
            (1, lost && !full),
            (2, lost && full),
            (3, full),
            (4, self.pad_is_off),
        ];
        // First what holds, and then what doesn't, from the least important on. So the line changes
        // once at most, and it isn't gone in between: a screen reader says each change.
        for (rank, holds) in facts {
            if holds {
                self.window.status(self.status, rank, true)?;
            }
        }
        for (rank, holds) in facts.into_iter().rev() {
            if !holds {
                self.window.status(self.status, rank, false)?;
            }
        }
        Ok(())
    }
}

/// Whether `time` is at least `wait` after `since`. Never, if there is no `since` yet.
fn after(since: Option<u64>, wait: u64, time: u64) -> bool {
    since.is_some_and(|since| time >= since.saturating_add(wait))
}
