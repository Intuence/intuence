//! What the program's twin has beside the program: a strip of small squares below the page, which
//! a test's tool can read from a picture. **It is for tests alone, and no package that leaves a
//! test has it.** Only `twin.rs` compiles this file, and the tests in
//! `desktop/typing/tests/program.rs`.
//!
//! **Why:** a key that never arrived looks like a key that rightly did nothing. And the program can
//! tell nobody a time.
//!
//! **The strip has 140 squares** in one row, each of them black for a 1 and white for a 0, the
//! highest bit of each number first:
//!
//! | Bits | What |
//! |--:|---|
//! | 16 | How many key events have arrived, from 0 again after 65,535 |
//! | 8 | The last one's key, by its usage on page 0x07 |
//! | 2 | What it did: 1 pressed, 2 released, 3 held |
//! | 8 | The modifier keys that were down after it |
//! | 1 | Whether keys were lost before it |
//! | 32 | When it happened, by the kernel, in microseconds: the low 32 bits |
//! | 1 | Whether the question after Esc stands, and has been drawn |
//! | 32 | Since when it has been on the screen, as above. 0 if it doesn't stand |
//! | 24 | How long the picture took, in microseconds. All ones for anything longer |
//! | 16 | The check sum |
//!
//! **How long the picture took** is the time from its oldest key until it was on the screen. If no
//! key came yet, it is the time from the twin's start.
//!
//! **The check sum** is a CRC with 16 bits: the polynomial 0x1021, 0xFFFF at the start, the highest
//! bit of each byte first, and nothing changed at the end. It counts [`MARK`] and then the 124 bits
//! before it. So a picture that was taken while the strip was being drawn doesn't pass for an
//! answer, and neither does one without a strip.
//!
//! **Where it is:** each square is 4 pixels wide and 8 high. The first one's left edge is 12 pixels
//! from the picture's left edge. Below the row two pixels are left. That is in the margin of the
//! page, which is 12 pixels high at least.

use core::cell::Cell;
use core::fmt;
use core::hint::black_box;

use intuence_controls::{
    Canvas, Direction, Event, Layer, Length, Picture, Place, Refused, Scale, View, What,
};
use intuence_keys::{ESCAPE, Key, Stroke};
use intuence_lent_screen::{CallFailed, Form, KEYS, Kernel, RawKey, Read, ReportedScreen, Screen};
use intuence_rendering::Rect;
use intuence_typing_rules::Next;

use crate::program::{self, Start, Store, TextEngine, TypingPage};

/// A text that stands in the twin's file and in no other, so that a test can tell the two apart.
/// The check sum counts it, so the strip can't be there without it. One package has the twin: the
/// one for the project's own tests of typing, which is handed to nobody else.
const MARK: &[u8] = b"typing-twin: for tests alone, and in no package for testers";

/// One square, in pixels.
const WIDE: i32 = 4;
const HIGH: i32 = 8;
const SQUARES: i32 = 140;
/// From the picture's left edge.
const LEFT: i32 = 12;
/// What is left below the strip.
const BELOW: i32 = 2;

const BLACK: u32 = 0xFF00_0000;
const WHITE: u32 = 0xFFFF_FFFF;

/// The kernel's clock counts nanoseconds, and the strip's times are in microseconds.
const NANOSECONDS: u64 = 1_000;
/// How long the last strip stays, in nanoseconds.
const LAST_SECOND: u64 = 1_000_000_000;

/// What the strip says.
struct Strip {
    count: u16,
    last: Option<LastKey>,
    asked: Option<u64>,
    took: u64,
}

#[derive(Clone, Copy)]
struct LastKey {
    time: u64,
    key: Key,
    keys_lost: bool,
}

impl Strip {
    /// Each number, and how many squares it has.
    fn numbers(&self) -> [(u32, u32); 9] {
        let [usage, stroke, modifiers, lost, time] = match self.last {
            None => [0; 5],
            Some(LastKey {
                time,
                key,
                keys_lost,
            }) => [
                u32::from(key.usage),
                match key.stroke {
                    Stroke::Pressed => 1,
                    Stroke::Released => 2,
                    Stroke::Repeated => 3,
                },
                u32::from(key.modifiers),
                u32::from(keys_lost),
                low(time),
            ],
        };
        let longest = 0x00FF_FFFF;
        let took = u32::try_from(self.took).unwrap_or(longest).min(longest);
        [
            (u32::from(self.count), 16),
            (usage, 8),
            (stroke, 2),
            (modifiers, 8),
            (lost, 1),
            (time, 32),
            (u32::from(self.asked.is_some()), 1),
            (low(self.asked.unwrap_or(0)), 32),
            (took, 24),
        ]
    }

    /// Draws it in its place, and shows that place alone.
    fn draw(&self, layer: &mut impl Layer) {
        let Some(mut picture) = layer.picture() else {
            return;
        };
        let top = picture.height().saturating_sub(BELOW.saturating_add(HIGH));
        self.fill(&mut picture, top);
        layer.show(Rect::new(LEFT, top, SQUARES.saturating_mul(WIDE), HIGH));
    }

    fn fill(&self, picture: &mut Picture<'_>, top: i32) {
        let numbers = self.numbers();
        let said = || {
            numbers
                .into_iter()
                .flat_map(|(number, bits)| each_bit(number, bits))
        };
        let sum = u32::from(check_sum(said()));

        // At the plain scale, and with lines from left to right, a unit is a pixel.
        let direction = Direction::LeftToRight;
        let view = View::new(picture.width(), picture.height(), Scale::PLAIN, direction);
        let mut canvas = Canvas::new(picture, view, view.whole());
        let mut left = LEFT;
        for bit in said().chain(each_bit(sum, 16)) {
            let square = Place {
                start: pixels(left),
                top: pixels(top),
                length: pixels(WIDE),
                height: pixels(HIGH),
            };
            canvas.fill(square, if bit { BLACK } else { WHITE });
            left = left.saturating_add(WIDE);
        }
    }
}

fn pixels(count: i32) -> Length {
    Length::units(1).times(usize::try_from(count).unwrap_or(0))
}

/// The low 32 bits of a time: the strip has room for no more.
fn low(time: u64) -> u32 {
    u32::try_from(time & 0xFFFF_FFFF).unwrap_or(0)
}

/// The `bits` lowest bits of a number, the highest of them first.
fn each_bit(number: u32, bits: u32) -> impl Iterator<Item = bool> {
    (0..bits)
        .rev()
        .map(move |bit| number.wrapping_shr(bit) & 1 == 1)
}

fn check_sum(said: impl Iterator<Item = bool>) -> u16 {
    // The mark has to stand in the program's file as it is. Without `black_box` the compiler may
    // work out its part of the sum and leave the text out.
    let mark = black_box(MARK).iter();
    let mark = mark.flat_map(|byte| each_bit(u32::from(*byte), 8));
    mark.chain(said).fold(0xFFFF, |sum: u16, bit| {
        let highest = sum & 0x8000 != 0;
        let moved = sum.wrapping_shl(1);
        if highest == bit {
            moved
        } else {
            moved ^ 0x1021
        }
    })
}

/// The lent screen's layer, with a look at each event on its way to the rules. It changes none of
/// them.
struct Watched<'l, L> {
    layer: &'l mut L,
    count: u16,
    last: Option<LastKey>,
    /// When the oldest key of the next picture happened.
    oldest: Option<u64>,
    /// The event that was given last is an Esc that was pressed.
    esc_was_last: bool,
}

/// Its name alone: it holds a key.
impl<L> fmt::Debug for Watched<'_, L> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Watched { .. }")
    }
}

impl<L: Layer> Layer for Watched<'_, L> {
    fn picture(&mut self) -> Option<Picture<'_>> {
        self.layer.picture()
    }

    fn show(&mut self, changed: Rect) {
        self.layer.show(changed);
    }

    fn next(&mut self) -> Option<Event> {
        let event = self.layer.next();
        self.esc_was_last = false;
        if let Some(Event { time, what }) = event
            && let What::Key { key, keys_lost } = what
        {
            self.count = self.count.wrapping_add(1);
            self.oldest = self.oldest.or(Some(time));
            self.last = Some(LastKey {
                time,
                key,
                keys_lost,
            });
            self.esc_was_last = key.usage == ESCAPE && key.stroke == Stroke::Pressed;
        }
        event
    }

    fn more(&mut self) -> bool {
        self.layer.more()
    }

    fn now(&mut self) -> u64 {
        self.layer.now()
    }
}

/// The kernel's calls, and one more: a wait that ends by itself.
pub(crate) trait WaitUntil: Kernel {
    /// Waits as [`Kernel::wait`] does, but no longer than until `deadline`, by the kernel's clock,
    /// in nanoseconds.
    fn wait_until(&mut self, deadline: u64) -> Result<(), CallFailed>;
}

/// The kernel's calls, with an end that the twin can set. After it, the keyboard counts as taken
/// back, so no more events come.
pub(crate) struct Ending<'e, K> {
    calls: K,
    end: &'e Cell<Option<u64>>,
}

impl<K: WaitUntil> Kernel for Ending<'_, K> {
    fn wait(&mut self) -> Result<(), CallFailed> {
        match self.end.get() {
            None => self.calls.wait(),
            Some(end) => self.calls.wait_until(end),
        }
    }

    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed> {
        if let Some(end) = self.end.get()
            && self.calls.clock()? >= end
        {
            return Ok(Read::LoanEnded);
        }
        self.calls.read(keys)
    }

    fn clock(&mut self) -> Result<u64, CallFailed> {
        self.calls.clock()
    }
}

/// The program's start, with these calls.
pub(crate) struct Ended<'e, S> {
    pub(crate) start: S,
    pub(crate) end: &'e Cell<Option<u64>>,
}

impl<'e, S: Start<Kernel: WaitUntil>> Start for Ended<'e, S> {
    type Kernel = Ending<'e, S::Kernel>;

    fn screen(&mut self) -> Result<ReportedScreen, CallFailed> {
        self.start.screen()
    }

    fn map(self, form: &Form) -> Result<(Screen, Self::Kernel), CallFailed> {
        let (screen, calls) = self.start.map(form)?;
        let end = self.end;
        Ok((screen, Ending { calls, end }))
    }
}

/// Runs the twin to its end, and gives its exit code: the program's, for the same ends. `began` is
/// the kernel's clock at the twin's start, in nanoseconds.
pub(crate) fn run(
    start: impl Start<Kernel: WaitUntil>,
    store: Option<Store>,
    font: &'static [u8],
    began: u64,
) -> u64 {
    let end = Cell::new(None);
    let start = Ended { start, end: &end };
    program::run(start, store, font, |page, engine, layer| {
        rounds(page, engine, layer, began, &end)
    })
}

/// Each round is one turn of the rules, one look at the clock, and the strip. So the strip is drawn
/// after the turn and before the next wait. The rules know since when their question is on the
/// screen only once the turn is over.
pub(crate) fn rounds(
    page: &mut TypingPage,
    engine: &mut TextEngine,
    layer: &mut impl Layer,
    began: u64,
    end: &Cell<Option<u64>>,
) -> Result<(), Refused> {
    let began = began / NANOSECONDS;
    let mut watched = Watched {
        layer,
        count: 0,
        last: None,
        oldest: None,
        esc_was_last: false,
    };
    loop {
        let next = page.turn(engine, &mut watched)?;
        if next == Next::End && !watched.esc_was_last {
            // The kernel took the screen or the keyboard back, or a call failed.
            return Ok(());
        }
        let from = watched.oldest.take().unwrap_or(began);
        let strip = Strip {
            count: watched.count,
            last: watched.last,
            asked: page.question_since(),
            took: watched.now().saturating_sub(from),
        };
        strip.draw(watched.layer);
        if next == Next::End {
            last_second(watched.layer, end);
            return Ok(());
        }
    }
}

/// Lets the last strip stay for one second, so that a tool can read what ended the twin. Whatever
/// comes in it changes nothing, but for the end of the loan or a call that fails: then it is over
/// at once.
fn last_second(layer: &mut impl Layer, end: &Cell<Option<u64>>) {
    let now = layer.now().saturating_mul(NANOSECONDS);
    end.set(Some(now.saturating_add(LAST_SECOND)));
    while layer.next().is_some() {}
}
