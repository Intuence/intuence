//! Any keys into a keyboard layout, and what they type into a text field (`intuence-keys` and
//! `intuence-controls`; ADR-0024 X4, T7 and T11; TASKS item 482).
//!
//! An input is a few choices (3 bytes), and then three bytes for each thing that happens: which it
//! is, a key, and all eight modifier keys. No keyboard sends most of these: keys that come up and
//! were never down, numbers that no key has, held keys that change under way. The layout is the
//! release's US one, or one that holds all that a layout can hold.
//!
//! First the keyboard gets them alone, beside a second form of its rules:
//!
//! - **K1:** nothing panics.
//! - **K2:** nothing comes out of a key that is let go, or while Control or the left Alt key is held,
//!   and never out of Esc or Backspace.
//! - **K3:** what comes out is what the layout's table has for the key and its layer. A character
//!   that waited comes out in front of it, or the two give one.
//! - **K4:** no character waits any longer after Esc, Backspace, Tab or an arrow, lost keys, the loss
//!   of the keyboard or the end of the screen. Esc and Backspace are used up only if they took one
//!   back.
//! - **K5:** a held key switches no lock and starts no waiting.
//! - **K6:** the number pad's digits are silent while Num Lock is off, and say so.
//! - **K7:** the US layout gives one character for a key at most: a visible ASCII sign, a space or a
//!   line feed.
//!
//! Then they go into a window with a field, as the typing program hands them on. The field's memory
//! has between no byte and a whole page, and most of it is full before the first key:
//!
//! - **F1:** the field holds what the keyboard gave alone, less what Backspace took. What has no
//!   room is refused whole.
//! - **F2:** the picture that was drawn change by change is the one of a new window that got the
//!   words at once.
//! - **F3:** so is all of the field's memory. What was removed is in it no longer.
//! - **F4:** that new window shows the last line, with no row empty while lines are out of view. It
//!   has drawn something of each line in view that holds a visible ASCII sign or a hidden one.
//!   Without this, two empty pictures would do.
//! - **F5:** while the window has the keyboard, it is told of each key once, with the mark for lost
//!   keys if there is one, and then what the key typed or that the number pad is off. Of a key that
//!   was used up it is told nothing.
//!
//! **Four things aren't seen here:**
//!
//! - **A wrong letter in the US table.** Both forms read the same table, so it would be wrong in
//!   both. The tests of `intuence-keys` hold the table against a list of their own.
//! - **More than eight characters for one key** (T11 (a)). What is judged is that words are cut after
//!   36 bytes, and never inside a character. The number is held for the US layout by
//!   `each_key_stands_once_and_types_at_most_eight_characters`.
//! - **A rule on which the decision is silent.** Both forms were written by one session, so they
//!   follow one reading there.
//! - **The picture once the screen is gone.** It should stay as it was (T10), and nobody asks yet.
//!
//! **What an input can cost has a limit,** by counts and never by a clock: 1,024 things that happen,
//! [`PICTURES`] pictures, and [`WORK`] bytes that the field holds, added up over its changes.
//!
//! The judge's messages hold the promise's name and which of the input's things it was, and nothing
//! of a key, of words or of a picture. So no type here that holds any of it can be printed.
//!
//! Written from ADR-0024 and the documentation of the two crates.

use crate::devices::Cursor;
use crate::lines::{Memory, PLACES, Page, judge_rows, release, starts_of};
use crate::text::alone;
use intuence_controls::{Event, Input, Layer, Refused, Scale, What};
use intuence_keys::{
    BACKSPACE, CAPS_LOCK, CTRL, ESCAPE, Fit, Key, Keyboard, LEFT_ALT, Layout, NUM_LOCK, RIGHT_ALT,
    Row, SHIFT, Stroke, TAB, Typed, Types, US,
};
use intuence_typography::{Words, backspace};

/// How many things that happen count in one input.
const MOST: usize = 1_024;
/// How many bytes the field can hold.
const ROOMS: [usize; 5] = [0, 1, 16, 48, PLACES];
/// How wide the window's picture is.
const WIDTH: i32 = 640;
/// How high it is: enough for the heading and a few lines of the field, or for a dozen if the input
/// asks for it. Each line in view is drawn several times for an input, so the low one makes more
/// inputs.
const HEIGHTS: [i32; 2] = [240, 400];
/// How many pictures are drawn on the way.
const PICTURES: usize = 16;
/// The bytes that the field holds, added up over all that happens. The rest of the input isn't
/// taken once there are more. That is two dozen keys into a full page, or a hundred if the input
/// asks for it, which takes longer.
const WORK: [usize; 2] = [100_000, 400_000];
/// Bytes of the longest words that come out of one key: a character that waited and eight more.
const MOST_BYTES: usize = 4 * (1 + 8);

/// What fills the field before the first key, over and over: with ends of lines, or without.
const LINES: &str = "Words that stood here before.\n";
const ONE_LINE: &str = "Words that stood here before. ";

/// All that a layout can hold, also what the test of a layout for a release would refuse: keys of
/// several characters and of too many, hidden characters, a key that waits on every layer, two
/// waiting characters that give one, a key that stands twice, of which the first counts, and words
/// for keys that never type any.
static EVERYTHING: Layout = Layout {
    rows: &[
        Row {
            usage: 0x04,
            letter: true,
            layers: [
                Types::Words("e"),
                Types::Words("E"),
                Types::Words("€"),
                Types::Waits('´'),
            ],
        },
        Row {
            usage: 0x05,
            letter: false,
            layers: [Types::Waits('´'); 4],
        },
        Row {
            usage: 0x06,
            letter: false,
            layers: [
                Types::Waits('¨'),
                Types::Waits('´'),
                Types::Nothing,
                Types::Words("¨"),
            ],
        },
        Row {
            usage: 0x07,
            letter: true,
            layers: [
                Types::Words("ab"),
                Types::Words("AB"),
                Types::Words("e\u{301}"),
                Types::Words("\u{301}"),
            ],
        },
        Row {
            usage: 0x08,
            letter: false,
            layers: [
                Types::Words("👩👩👩👩👩👩👩👩"),
                Types::Words("👩👩👩👩👩👩👩👩👩e"),
                Types::Words("eight or more characters, and too many of them"),
                Types::Words(""),
            ],
        },
        Row {
            usage: 0x09,
            letter: false,
            layers: [
                Types::Words("\u{200B}"),
                Types::Words("\u{202E}"),
                Types::Words("\r"),
                Types::Words("\0"),
            ],
        },
        key(0x28, "\n"),
        key(ESCAPE, "x"),
        key(BACKSPACE, "y"),
        key(TAB, "\t"),
        key(0x59, "1"),
        // It stands above already.
        key(0x04, "second"),
        // No key has this number: they end at 0xE7.
        key(0xFFFF, "?"),
    ],
    fits: &[
        Fit {
            waiting: '´',
            next: 'e',
            gives: 'é',
        },
        Fit {
            waiting: '¨',
            next: '´',
            gives: '΅',
        },
    ],
};

/// A key that types the same on every layer.
const fn key(usage: u16, words: &'static str) -> Row {
    Row {
        usage,
        letter: false,
        layers: [Types::Words(words); 4],
    }
}

/// The `keys_layout` target.
pub fn raw(data: &[u8]) {
    let _ = exercise(data);
}

/// The control of `keys_layout`: the same target with a planted failure behind the other layout, a
/// key that waits, one that doesn't fit it, and a field without room for the two. No seed reaches
/// it.
pub fn raw_planted(data: &[u8]) {
    assert!(
        !exercise(data).refused_with_a_waiting,
        "planted (keys_layout_finds): a character that waited is refused together with a key's words"
    );
}

/// What an input brought up, for the control and for the test that the seeds reach it all.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    joined: bool,
    taken_back: bool,
    pad_is_off: bool,
    full: bool,
    removed: bool,
    drawn: bool,
    /// The window was told of a key with the mark for lost keys.
    told_of_lost_keys: bool,
    /// A field of a whole page that is full, and more keys than an input has if it doesn't ask.
    full_page: bool,
    many_keys: bool,
    refused_with_a_waiting: bool,
}

/// One thing that happens.
#[derive(Clone, Copy)]
enum Step {
    Key {
        key: Key,
        keys_lost: bool,
    },
    Other(What),
    /// The window is drawn.
    Draw,
}

/// What an input asks for, beside its keys.
struct Asked {
    layout: &'static Layout,
    /// How many bytes the field can hold, and what stands in it before the first key.
    room: usize,
    before: String,
    /// How wide and how high the window's picture is.
    picture: (i32, i32),
    /// The most bytes that the field holds, added up.
    work: usize,
}

/// Runs one input and judges it.
fn exercise(data: &[u8]) -> Seen {
    let _alone = alone();
    let mut input = Cursor::new(data);
    let (choices, room, spare) = (input.u8(), input.u8(), input.u8());
    let filled_with = if choices & 2 == 0 { LINES } else { ONE_LINE };
    let large = usize::from(choices & 4 != 0);
    let room = ROOMS[usize::from(room) % ROOMS.len()];
    let full = room.saturating_sub(usize::from(spare % 64));
    let asked = Asked {
        layout: if choices & 1 == 0 { &US } else { &EVERYTHING },
        room,
        before: filled_with.chars().cycle().take(full).collect(),
        picture: (WIDTH, HEIGHTS[large]),
        work: WORK[large],
    };
    let mut steps = Vec::new();
    while !input.is_empty() && steps.len() < MOST {
        steps.push(step(input.bytes(), asked.picture));
    }

    let mut seen = Seen::default();
    let given = by_the_keyboard(asked.layout, &steps, &mut seen);
    in_a_field(&asked, &steps, &given, &mut seen);
    seen
}

/// `picture` is how large the window's picture is, for the one thing that says it again.
fn step([what, usage, modifiers]: [u8; 3], picture: (i32, i32)) -> Step {
    let key = |stroke: Stroke| Key {
        usage: usage.into(),
        stroke,
        modifiers,
    };
    let pressed = |key: Key, keys_lost: bool| Step::Key { key, keys_lost };
    match what % 16 {
        8 => pressed(key(Stroke::Released), false),
        9 => pressed(key(Stroke::Repeated), false),
        // Keys were lost before it. That can stand on each of the three (T10).
        10 => {
            let strokes = [Stroke::Pressed, Stroke::Repeated, Stroke::Released];
            let stroke = strokes[usize::from(what >> 4) % strokes.len()];
            pressed(key(stroke), true)
        }
        // Numbers of two bytes, without a modifier key.
        11 => pressed(
            Key {
                usage: u16::from_be_bytes([usage, modifiers]),
                modifiers: 0,
                ..key(Stroke::Pressed)
            },
            false,
        ),
        12 => Step::Other(What::KeyboardLost),
        13 => Step::Other(What::KeyboardGained),
        // Seldom, since nothing is drawn after it.
        14 if usage == 0xFF => Step::Other(What::ScreenGone),
        14 => Step::Other(What::Size {
            width: picture.0,
            height: picture.1,
            scale: Scale::PLAIN,
        }),
        15 => Step::Draw,
        _ => pressed(key(Stroke::Pressed), false),
    }
}

/// What a key gives.
#[derive(Clone, PartialEq)]
enum Gives {
    Nothing,
    Words(String),
    UsedUp,
    PadIsOff,
}

/// What the second form says to one key.
struct Told {
    gives: Gives,
    /// The promise that this is about.
    promise: &'static str,
    /// A character that waited comes out in front of the key's own words.
    with_a_waiting: bool,
}

/// The rules of a keyboard a second time, from the words of `intuence-keys` about itself.
struct Second {
    layout: &'static Layout,
    digits: bool,
    capitals: bool,
    waiting: Option<char>,
    /// The promise that the next words show to be kept or broken. A lock that switched by itself,
    /// or a character that still waits, is seen in them alone.
    next: &'static str,
}

impl Second {
    const fn new(layout: &'static Layout) -> Self {
        Self {
            layout,
            digits: true,
            capitals: false,
            waiting: None,
            next: "K3",
        }
    }

    fn forget(&mut self) {
        if self.waiting.take().is_some() {
            self.next = "K4";
        }
    }

    fn key(&mut self, key: Key) -> Told {
        let told = |gives: Gives, promise: &'static str| Told {
            gives,
            promise,
            with_a_waiting: false,
        };
        let held = |mask: u8| key.modifiers & mask != 0;
        let again = key.stroke == Stroke::Repeated;
        if key.stroke == Stroke::Released {
            return told(Gives::Nothing, "K2");
        }
        if key.usage == NUM_LOCK {
            self.digits ^= !again;
            self.next = "K5";
            return told(Gives::Nothing, "K5");
        }
        if key.usage == CAPS_LOCK {
            self.capitals ^= !again;
            self.next = "K5";
            return told(Gives::Nothing, "K5");
        }
        if [ESCAPE, BACKSPACE].contains(&key.usage) {
            if self.waiting.is_some() {
                self.forget();
                return told(Gives::UsedUp, "K4");
            }
            // Used up once more is a character that still waits. Words are what K2 forbids.
            let promise = if self.next == "K4" { "K4" } else { "K2" };
            return told(Gives::Nothing, promise);
        }
        // Right, Left, Down and Up.
        if [TAB, 0x4F, 0x50, 0x51, 0x52].contains(&key.usage) {
            self.forget();
            return told(Gives::Nothing, "K4");
        }
        if held(CTRL) || held(LEFT_ALT) {
            return told(Gives::Nothing, "K2");
        }
        // The pad's 1 to 9, 0 and full stop.
        if !self.digits && (0x59..=0x63).contains(&key.usage) {
            return told(Gives::PadIsOff, "K6");
        }
        let mut rows = self.layout.rows.iter();
        let Some(row) = rows.find(|row| row.usage == key.usage) else {
            return told(Gives::Nothing, self.next);
        };
        let upper = held(SHIFT) != (self.capitals && row.letter);
        let layer = usize::from(upper) + 2 * usize::from(held(RIGHT_ALT));
        let types = row.layers[layer];
        if types == Types::Nothing {
            return told(Gives::Nothing, self.next);
        }
        if again && matches!(types, Types::Waits(_)) {
            self.next = "K5";
            return told(Gives::Nothing, "K5");
        }
        let promise = std::mem::replace(&mut self.next, "K3");
        let words = match types {
            Types::Waits(character) if self.waiting.is_none() => {
                self.waiting = Some(character);
                return told(Gives::Nothing, promise);
            }
            Types::Waits(character) => character.to_string(),
            Types::Words(words) => words.to_owned(),
            Types::Nothing => String::new(),
        };

        let waited = self.waiting.take();
        let is_only = |next: char| words.chars().eq(std::iter::once(next));
        let mut fits = self.layout.fits.iter();
        let joined = fits.find(|fit| waited == Some(fit.waiting) && is_only(fit.next));
        if let Some(fit) = joined {
            return told(Gives::Words(fit.gives.to_string()), promise);
        }
        let mut all = String::new();
        for character in waited.into_iter().chain(words.chars()) {
            // A character without room is left out whole.
            if all.len() + character.len_utf8() <= MOST_BYTES {
                all.push(character);
            }
        }
        Told {
            with_a_waiting: waited.is_some(),
            ..told(Gives::Words(all), promise)
        }
    }
}

/// What each step gives, by the second form. The keyboard has to say the same.
fn by_the_keyboard(layout: &'static Layout, steps: &[Step], seen: &mut Seen) -> Vec<Told> {
    let mut keyboard = Keyboard::new(layout);
    let mut second = Second::new(layout);
    let mut given = Vec::new();
    for (number, step) in steps.iter().enumerate() {
        let told = match *step {
            Step::Key { key, keys_lost } => {
                if keys_lost {
                    keyboard.forget();
                    second.forget();
                }
                let waits = second.waiting.is_some();
                let typed = keyboard.key(key);
                let told = second.key(key);
                judge_key(number, &typed, &told);
                if std::ptr::eq(layout, &US) {
                    judge_us(number, &typed);
                }
                let came = matches!(told.gives, Gives::Words(_));
                seen.joined |= waits && came && !told.with_a_waiting;
                seen.taken_back |= told.gives == Gives::UsedUp;
                seen.pad_is_off |= told.gives == Gives::PadIsOff;
                told
            }
            Step::Other(what) => {
                if matches!(what, What::KeyboardLost | What::ScreenGone) {
                    keyboard.forget();
                    second.forget();
                }
                nothing()
            }
            Step::Draw => nothing(),
        };
        given.push(told);
    }
    given
}

const fn nothing() -> Told {
    Told {
        gives: Gives::Nothing,
        promise: "K3",
        with_a_waiting: false,
    }
}

/// K2 to K6: the keyboard says what the second form says.
fn judge_key(number: usize, typed: &Typed, told: &Told) {
    let same = match (typed, &told.gives) {
        (Typed::Nothing, Gives::Nothing)
        | (Typed::UsedUp, Gives::UsedUp)
        | (Typed::PadIsOff, Gives::PadIsOff) => true,
        (Typed::Words(words), Gives::Words(expected)) => words.as_str() == expected,
        _ => false,
    };
    let promise = told.promise;
    assert!(same, "{promise}: {number} gives something else");
}

/// K7.
fn judge_us(number: usize, typed: &Typed) {
    let Typed::Words(words) = typed else { return };
    let mut characters = words.as_str().chars();
    let only = characters.next().filter(|_| characters.next().is_none());
    let good = only.is_some_and(|only| only == '\n' || (' '..='~').contains(&only));
    assert!(good, "K7: {number} gives no single visible sign");
}

/// F1 to F5. `given` is what each step gives.
fn in_a_field(asked: &Asked, steps: &[Step], given: &[Told], seen: &mut Seen) {
    let (room, layout) = (asked.room, asked.layout);
    let gained = [Input::Other(event(What::KeyboardGained))];
    let inputs: Vec<Option<Input>> = steps.iter().map(input_of).collect();
    let mut memory = Memory::new(room, asked.picture);
    let mut page = Page::open(&mut memory, release(), layout);
    let mut words = asked.before.clone();
    let filled = page.replace(0, 0, &words);
    assert!(filled.is_ok(), "F1: the field refuses what it has room for");
    let _ = give(&mut page, &gained);

    let (mut has_keyboard, mut gone) = (true, false);
    let (mut work, mut pictures) = (0, 0);
    for (number, (step, told)) in steps.iter().zip(given).enumerate() {
        work += words.len() + 64;
        if work > asked.work {
            break;
        }
        seen.many_keys |= work > WORK[0];
        let Some(input) = &inputs[number] else {
            pictures += 1;
            if pictures <= PICTURES {
                page.show();
            }
            continue;
        };
        let (events, refused) = give(&mut page, std::slice::from_ref(input));
        let mut expected = None;
        match *step {
            Step::Key { key, .. } if has_keyboard => {
                if is_backspace(key) && told.gives != Gives::UsedUp {
                    seen.removed |= !words.is_empty();
                    words.truncate(without_the_last_letter(&words));
                }
                if let Gives::Words(new) = &told.gives {
                    if words.len() + new.len() <= room {
                        words.push_str(new);
                    } else {
                        expected = Some(Refused::Full);
                        seen.full = true;
                        seen.refused_with_a_waiting |= told.with_a_waiting;
                    }
                }
            }
            Step::Other(What::KeyboardGained) => has_keyboard = true,
            Step::Other(What::KeyboardLost) => has_keyboard = false,
            Step::Other(What::ScreenGone) => (has_keyboard, gone) = (false, true),
            _ => {}
        }
        judge_field(number, page.words() == words, refused == expected);
        seen.full_page |= words.len() == PLACES;
        // No key changes who has the keyboard.
        if let Step::Key { key, keys_lost } = *step
            && has_keyboard
        {
            judge_events(number, (key, keys_lost), &told.gives, &events);
            seen.told_of_lost_keys |= keys_lost && told.gives != Gives::UsedUp;
        }
    }

    // A new window that gets the words at once, and draws all of itself.
    let mut new_memory = Memory::new(room, asked.picture);
    let mut new = Page::open(&mut new_memory, release(), layout);
    let empty = new.picture().to_vec();
    let taken = new.replace(0, 0, &words);
    assert!(taken.is_ok(), "F1: a new field refuses the words");
    new.show();
    let view = new.in_view(&empty);
    if has_keyboard {
        let _ = give(&mut new, &gained);
    }
    new.draw_anew();
    page.show();
    assert!(
        gone || page.picture() == new.picture(),
        "F2: the picture isn't the one that is drawn at once"
    );
    judge_memory(&words, &memory.words, memory.lines == new_memory.lines);
    seen.drawn = judge_rows("F4", &words, &starts_of(&new_memory.lines), &view);
}

/// F1.
fn judge_field(number: usize, same_words: bool, same_answer: bool) {
    assert!(same_words, "F1: after {number} the field holds other words");
    assert!(same_answer, "F1: {number} has another answer");
}

/// F5, for a key, with whether keys were lost before it, and the `events` that came of it.
fn judge_events(number: usize, pressed: (Key, bool), gives: &Gives, events: &[What]) {
    let is_it = |what: &What| {
        let What::Key { key, keys_lost } = *what else {
            return false;
        };
        (key, keys_lost) == pressed
    };
    let good = match (gives, events) {
        (Gives::UsedUp, []) => true,
        (Gives::Nothing, [first]) | (Gives::PadIsOff, [first, What::PadIsOff]) => is_it(first),
        (Gives::Words(words), [first, What::Words(typed)]) => {
            is_it(first) && typed.as_str() == words
        }
        _ => false,
    };
    assert!(good, "F5: the window is told something else of {number}");
}

/// F3, for the field's memory with its `words`, and nothing behind them.
fn judge_memory(words: &str, memory: &[u8], same_lines: bool) {
    let (held, rest) = memory.split_at(words.len());
    assert!(held == words.as_bytes(), "F3: the memory holds other words");
    let empty = rest.iter().all(|byte| *byte == 0);
    assert!(empty, "F3: something stands behind the words in the memory");
    assert!(same_lines, "F3: the lines have other records");
}

const fn event(what: What) -> Event {
    Event { time: 0, what }
}

fn input_of(step: &Step) -> Option<Input> {
    match *step {
        Step::Key { key, keys_lost } => Some(Input::Key {
            time: 0,
            key,
            keys_lost,
        }),
        Step::Other(what) => Some(Input::Other(event(what))),
        Step::Draw => None,
    }
}

/// Hands one input to the window, as the typing program does: each event that comes of it, in
/// order. It gives back what they were, and why one was refused.
fn give<'m>(page: &mut Page<'m>, input: &'m [Input]) -> (Vec<What>, Option<Refused>) {
    let (mut events, mut refused) = (Vec::new(), None);
    page.layer.give(input);
    while let Some(event) = page.layer.next() {
        if let Err(why) = page.window.event(&mut page.engine, &event) {
            refused = Some(why);
        }
        events.push(event.what);
    }
    (events, refused)
}

/// Backspace, pressed or held, alone or with Shift (T7).
fn is_backspace(key: Key) -> bool {
    key.usage == BACKSPACE
        && key.stroke != Stroke::Released
        && key.modifiers & (CTRL | LEFT_ALT | RIGHT_ALT) == 0
}

/// Where the last letter of `words` begins. The target `text_engine` judges the engine's answer.
fn without_the_last_letter(words: &str) -> usize {
    let last = backspace(Words::in_many_lines(words.as_bytes()), words.len());
    let last = last.expect("a short text");
    last.map_or(words.len(), |last| last.start)
}

/// The committed seeds of `keys_layout`, in order.
pub fn seeds() -> Vec<Vec<u8>> {
    const OTHER: u8 = 1 << 0;
    const NO_LINES: u8 = 1 << 1;
    const LARGE: u8 = 1 << 2;
    // How the first byte of a step says what happens.
    const PRESSED: u8 = 0;
    const RELEASED: u8 = 8;
    const HELD: u8 = 9;
    const AFTER_LOST_KEYS: u8 = 0x0A;
    const HELD_AFTER_LOST_KEYS: u8 = 0x1A;
    const RELEASED_AFTER_LOST_KEYS: u8 = 0x2A;
    const ANY_NUMBER: u8 = 11;
    const LOST: [u8; 3] = [12, 0, 0];
    const GAINED: [u8; 3] = [13, 0, 0];
    const SIZE: [u8; 3] = [14, 0, 0];
    const GONE: [u8; 3] = [14, 0xFF, 0];
    const DRAW: [u8; 3] = [15, 0, 0];
    const ENTER: [u8; 3] = [PRESSED, 0x28, 0];
    const BACK: [u8; 3] = [PRESSED, 0x2A, 0];
    let seed = |choices: u8, room: u8, spare: u8, steps: &[[u8; 3]]| {
        let mut seed = vec![choices, room, spare];
        seed.extend(steps.concat());
        seed
    };
    // The places in `ROOMS`.
    let (nothing, small, page) = (0, 3, 4);
    let accent = [PRESSED, 0x05, 0];
    vec![
        seed(0, page, 0, &[]),
        // "Hi 5!", with every key let go, a line below it, and two letters taken away.
        seed(
            0,
            small,
            48,
            &[
                [PRESSED, 0x0B, 0x02],
                [RELEASED, 0x0B, 0],
                [PRESSED, 0x0C, 0],
                [RELEASED, 0x0C, 0],
                [PRESSED, 0x2C, 0],
                [PRESSED, 0x22, 0],
                [PRESSED, 0x1E, 0x20],
                DRAW,
                ENTER,
                DRAW,
                BACK,
                BACK,
                DRAW,
            ],
        ),
        // A page that is nearly full: two letters fit, and Backspace makes room for one more.
        seed(
            0,
            page,
            2,
            &[
                [PRESSED, 0x04, 0],
                [HELD, 0x04, 0],
                [HELD, 0x04, 0],
                DRAW,
                BACK,
                [HELD, 0x04, 0],
                [HELD, 0x2A, 0],
            ],
        ),
        // The two locks, pressed and held, and the pad's 7 with each.
        seed(
            NO_LINES,
            page,
            40,
            &[
                [PRESSED, 0x5F, 0],
                [PRESSED, 0x53, 0],
                [HELD, 0x53, 0],
                [PRESSED, 0x5F, 0],
                [PRESSED, 0x53, 0],
                [PRESSED, 0x39, 0],
                [HELD, 0x39, 0],
                [PRESSED, 0x04, 0],
                [PRESSED, 0x04, 0x02],
                [PRESSED, 0x1E, 0],
            ],
        ),
        // Control, Alt and GUI with a letter, and the right Alt key.
        seed(
            0,
            small,
            48,
            &[
                [PRESSED, 0x04, 0x01],
                [PRESSED, 0x04, 0x04],
                [PRESSED, 0x04, 0x08],
                [PRESSED, 0x04, 0x40],
                [PRESSED, 0x2A, 0x01],
                [PRESSED, 0x2A, 0x20],
            ],
        ),
        // An accent and its letter, an accent and one that doesn't fit, two that give one, and an
        // accent that Backspace takes back.
        seed(
            OTHER,
            small,
            48,
            &[
                accent,
                [PRESSED, 0x04, 0],
                accent,
                [PRESSED, 0x07, 0],
                [PRESSED, 0x06, 0],
                accent,
                accent,
                BACK,
                BACK,
                DRAW,
            ],
        ),
        // What clears an accent: Tab, an arrow, Esc, lost keys before each kind of key, and the loss
        // of the keyboard. Esc once more, which has words in this layout and doesn't type them.
        seed(
            OTHER,
            small,
            48,
            &[
                accent,
                [PRESSED, 0x2B, 0],
                [PRESSED, 0x04, 0],
                accent,
                [PRESSED, 0x50, 0],
                [PRESSED, 0x04, 0],
                accent,
                [PRESSED, 0x29, 0],
                [PRESSED, 0x29, 0],
                [PRESSED, 0x04, 0],
                accent,
                [AFTER_LOST_KEYS, 0x04, 0],
                accent,
                [HELD_AFTER_LOST_KEYS, 0x04, 0],
                accent,
                [RELEASED_AFTER_LOST_KEYS, 0x05, 0],
                [PRESSED, 0x04, 0],
                accent,
                LOST,
                [PRESSED, 0x04, 0],
                accent,
                LOST,
                GAINED,
                [PRESSED, 0x04, 0],
            ],
        ),
        // An accent that is held and never pressed, and one in front of more words than have room.
        seed(
            OTHER,
            small,
            48,
            &[
                [HELD, 0x05, 0],
                [PRESSED, 0x04, 0],
                accent,
                [PRESSED, 0x08, 0x02],
                DRAW,
            ],
        ),
        // Long words, hidden characters, and a field without a byte.
        seed(
            OTHER,
            page,
            63,
            &[
                [PRESSED, 0x08, 0],
                [PRESSED, 0x08, 0x02],
                [PRESSED, 0x09, 0],
                [PRESSED, 0x09, 0x02],
                [PRESSED, 0x09, 0x40],
                DRAW,
                BACK,
                BACK,
            ],
        ),
        seed(OTHER, nothing, 0, &[[PRESSED, 0x04, 0], BACK, DRAW]),
        // Numbers that no key has, a new size, and the end of the screen.
        seed(
            OTHER,
            small,
            40,
            &[
                [ANY_NUMBER, 0xFF, 0xFF],
                [ANY_NUMBER, 0x01, 0x04],
                SIZE,
                [PRESSED, 0x04, 0],
                GONE,
                [PRESSED, 0x04, 0],
                GAINED,
                [PRESSED, 0x04, 0],
                DRAW,
            ],
        ),
        // Three lines with a letter each. Two of them go before the next picture.
        seed(
            0,
            small,
            48,
            &[
                [PRESSED, 0x04, 0],
                ENTER,
                [PRESSED, 0x04, 0],
                ENTER,
                [PRESSED, 0x04, 0],
                DRAW,
                BACK,
                BACK,
                BACK,
                DRAW,
            ],
        ),
        // An accent and two letters that fill a field of 16 bytes to its last one.
        seed(OTHER, 2, 4, &[accent, [PRESSED, 0x07, 0], DRAW]),
        // An accent that waits when the screen goes, and then a letter that would fit it.
        seed(
            OTHER,
            small,
            48,
            &[accent, GONE, GAINED, [PRESSED, 0x04, 0]],
        ),
        // Thirty keys into a full page, and the high picture.
        seed(LARGE, page, 0, &[BACK, [PRESSED, 0x04, 0]].repeat(15)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixed_bytes;
    use crate::lines::said;

    #[test]
    fn the_committed_seeds_are_current() {
        crate::devices::check_seeds("keys_layout", &seeds());
    }

    #[test]
    fn every_seed_runs_clean() {
        for (number, seed) in seeds().iter().enumerate() {
            // Shown only if the test fails: which seed it was.
            println!("seed {number}");
            let _ = exercise(seed);
        }
        println!("what no seed is");
        let _ = exercise(&[]);
        let _ = exercise(&[0xFF; 4_096]);
        let _ = exercise(&[1; 4_096]);
    }

    /// A target that only ever types plain letters would pass every other test. And the control has
    /// to be found by the fuzzer, so no seed may bring it along.
    #[test]
    fn the_seeds_reach_everything_but_the_planted_failure() {
        let all: Vec<Seen> = seeds().iter().map(|seed| exercise(seed)).collect();
        let reached = |what: fn(&Seen) -> bool| all.iter().any(what);
        assert!(reached(|seen| seen.joined), "joined");
        assert!(reached(|seen| seen.taken_back), "taken back");
        assert!(reached(|seen| seen.pad_is_off), "the pad is off");
        assert!(reached(|seen| seen.full), "full");
        assert!(reached(|seen| seen.removed), "removed");
        assert!(reached(|seen| seen.drawn), "drawn");
        assert!(reached(|seen| seen.told_of_lost_keys), "lost keys");
        assert!(reached(|seen| seen.full_page), "a full page");
        assert!(reached(|seen| seen.many_keys), "many keys into it");
        let planted = reached(|seen| seen.refused_with_a_waiting);
        assert!(!planted, "the planted failure");
    }

    /// An accent waits, and "ab" doesn't fit it: four bytes, for a field with room for one.
    #[test]
    fn the_planted_failure_is_there() {
        let input = [1, 1, 1, 0, 0x05, 0, 0, 0x07, 0];
        let message = said(|| raw_planted(&input));
        let planted = message.starts_with("planted (keys_layout_finds)");
        assert!(planted, "{message}");
        raw(&input);
    }

    /// A page takes 4,096 bytes and not one more. After Backspace there is room for one again.
    #[test]
    fn a_page_is_filled_and_one_byte_more_is_refused() {
        let (letter, back) = ([0, 0x04, 0], [0, 0x2A, 0]);
        let full = |spare: u8, steps: &[[u8; 3]]| {
            let mut input = vec![0, 4, spare];
            input.extend(steps.concat());
            exercise(&input).full
        };
        assert!(!full(1, &[letter]));
        assert!(full(1, &[letter, letter]));
        assert!(!full(1, &[letter, back, letter]));
        assert!(full(0, &[letter]));
        assert!(!full(0, &[back, letter]));
    }

    /// Bytes from a fixed generator: as they are, and with few keys, so that they meet.
    #[test]
    fn mixed_keys_run_clean() {
        // The other layout's keys, Backspace, the two locks and one of the pad's digits.
        let some = [4, 5, 6, 7, 8, 9, 0x28, 0x29, 0x2A, 0x2B, 0x39, 0x53, 0x59];
        for seed in 0..100 {
            let bytes = fixed_bytes(seed, 3 + 3 * 80);
            let _ = exercise(&bytes);
            let mut mixed = bytes;
            mixed[0] |= 1;
            for step in mixed[3..].as_chunks_mut::<3>().0 {
                step[1] = some[usize::from(step[1]) % some.len()];
                // Shift and the right Alt key alone.
                step[2] &= 0x62;
            }
            let _ = exercise(&mixed);
        }
    }

    /// "Any layout" is this one table. So it has to have all that the type of a layout can hold.
    #[test]
    fn the_other_layout_holds_all_that_a_layout_can() {
        let rows = EVERYTHING.rows;
        let each = || rows.iter().flat_map(|row| row.layers);
        let any_words = |is: fn(&str) -> bool| {
            each().any(|types| matches!(types, Types::Words(words) if is(words)))
        };
        assert!(each().any(|types| types == Types::Nothing));
        let waits = |types: &Types| matches!(types, Types::Waits(_));
        assert!(rows.iter().any(|row| row.layers.iter().all(waits)));
        assert!(rows.iter().any(|row| row.letter) && rows.iter().any(|row| !row.letter));

        assert!(any_words(str::is_empty));
        assert!(any_words(|words| words.chars().count() == 8));
        assert!(any_words(|words| words.chars().count() > 8));
        // Longer than all the bytes that can come out, and characters of four bytes among them.
        assert!(any_words(|words| words.len() > MOST_BYTES));
        assert!(any_words(|words| words.contains('👩')));
        assert!(any_words(|words| words.contains('\u{200B}')));

        let times = |usage: u16| rows.iter().filter(|row| row.usage == usage).count();
        assert!(rows.iter().any(|row| times(row.usage) == 2));
        // A character that waits joins a letter, and one joins another that waits.
        let can_wait = |character: char| each().any(|types| types == Types::Waits(character));
        assert!(EVERYTHING.fits.iter().all(|fit| can_wait(fit.waiting)));
        assert!(EVERYTHING.fits.iter().any(|fit| can_wait(fit.next)));
        assert!(EVERYTHING.fits.iter().any(|fit| !can_wait(fit.next)));
    }

    /// What the second form says to a few keys, worked out by hand from ADR-0024 T11.
    #[test]
    fn the_second_form_knows_the_rules() {
        let press = |usage: u16, modifiers: u8| Key {
            usage,
            stroke: Stroke::Pressed,
            modifiers,
        };
        let all = |keys: &[Key]| {
            let mut second = Second::new(&EVERYTHING);
            let mut all = String::new();
            for key in keys {
                match second.key(*key).gives {
                    Gives::Words(words) => all.push_str(&words),
                    Gives::UsedUp => all.push('<'),
                    Gives::PadIsOff => all.push('-'),
                    Gives::Nothing => {}
                }
            }
            all
        };
        let (accent, letter, two) = (press(0x05, 0), press(0x04, 0), press(0x07, 0));
        let (lock, pad) = (press(NUM_LOCK, 0), press(0x59, 0));
        let cases: [(&[Key], &str); 10] = [
            (&[letter, press(0x04, SHIFT), press(0x04, RIGHT_ALT)], "eE€"),
            (&[press(CAPS_LOCK, 0), letter, press(0x04, SHIFT)], "Ee"),
            (&[accent, letter, letter], "ée"),
            (&[accent, two], "´ab"),
            (&[accent, accent], "´´"),
            (&[press(0x06, 0), accent, letter], "΅e"),
            (&[accent, press(BACKSPACE, 0), letter], "<e"),
            (&[accent, press(TAB, 0), letter], "e"),
            (&[lock, pad, lock, pad], "-1"),
            (&[press(0x04, CTRL), press(0x04, LEFT_ALT)], ""),
        ];
        for (keys, expected) in cases {
            assert_eq!(all(keys), expected);
        }
        let held = Key {
            stroke: Stroke::Repeated,
            ..accent
        };
        assert_eq!(all(&[held, letter]), "e");
        // 36 bytes: nine characters of four. The tenth is left out, and the small one after it too.
        let long = second_of(press(0x08, SHIFT));
        assert_eq!(long.chars().count(), 9);
    }

    fn second_of(key: Key) -> String {
        match Second::new(&EVERYTHING).key(key).gives {
            Gives::Words(words) => words,
            _ => String::new(),
        }
    }

    /// Each promise has an answer that breaks it, and the judge names that promise. No message holds
    /// a key or words: `Q` was typed, and it stands in none of them.
    #[test]
    fn each_broken_promise_is_named() {
        let typed = |usage: u16, modifiers: u8| {
            Keyboard::new(&US).key(Key {
                usage,
                stroke: Stroke::Pressed,
                modifiers,
            })
        };
        let told = |gives: Gives, promise: &'static str| Told {
            gives,
            promise,
            with_a_waiting: false,
        };
        let q = typed(0x14, SHIFT);
        let words = |words: &str| Gives::Words(words.to_owned());
        judge_key(0, &q, &told(words("Q"), "K3"));
        judge_us(0, &q);
        judge_field(0, true, true);
        judge_memory("QQ", b"QQ\0\0", true);
        let hidden = Keyboard::new(&EVERYTHING).key(Key {
            usage: 0x09,
            stroke: Stroke::Pressed,
            modifiers: 0,
        });
        let key = |gives: Gives, promise| said(|| judge_key(7, &q, &told(gives, promise)));

        // What the window is told of a key, once with the mark for lost keys and once without.
        let Typed::Words(typed) = q else {
            panic!("the key has words");
        };
        let of_a_key = |stroke: Stroke| Key {
            usage: 0x14,
            stroke,
            modifiers: SHIFT,
        };
        let pressed = (of_a_key(Stroke::Pressed), true);
        let event = |(key, keys_lost): (Key, bool)| What::Key { key, keys_lost };
        let it = event(pressed);
        let without_its_mark = event((pressed.0, false));
        let another = event((of_a_key(Stroke::Repeated), true));
        let window = |gives: &Gives, events: &[What]| judge_events(7, pressed, gives, events);
        window(&words("Q"), &[it, What::Words(typed)]);
        window(&Gives::Nothing, &[it]);
        window(&Gives::PadIsOff, &[it, What::PadIsOff]);
        window(&Gives::UsedUp, &[]);
        let wrong: [(Gives, &[What]); 9] = [
            (words("Q"), &[without_its_mark, What::Words(typed)]),
            (words("Q"), &[it]),
            (words("Q"), &[What::Words(typed), it]),
            (words("QQ"), &[it, What::Words(typed)]),
            (Gives::Nothing, &[another]),
            (Gives::Nothing, &[it, it]),
            (Gives::Nothing, &[]),
            (Gives::PadIsOff, &[it]),
            (Gives::UsedUp, &[it]),
        ];
        for (gives, events) in &wrong {
            let message = said(|| window(gives, events));
            assert!(message.starts_with("F5: "), "{message}");
            assert!(!message.contains('Q'), "{message}");
        }

        for (name, message) in [
            ("K2", key(Gives::Nothing, "K2")),
            ("K3", key(words("QQ"), "K3")),
            ("K4", key(Gives::UsedUp, "K4")),
            ("K5", key(Gives::Nothing, "K5")),
            ("K6", key(Gives::PadIsOff, "K6")),
            ("K7", said(|| judge_us(7, &hidden))),
            ("F1", said(|| judge_field(7, false, true))),
            ("F1", said(|| judge_field(7, true, false))),
            ("F3", said(|| judge_memory("QQ", b"Qq\0\0", true))),
            ("F3", said(|| judge_memory("QQ", b"QQ\0Q", true))),
            ("F3", said(|| judge_memory("QQ", b"QQ\0\0", false))),
        ] {
            let named = message.starts_with(&format!("{name}: "));
            assert!(named, "{name}: {message}");
            assert!(!message.contains('Q'), "{message}");
        }
    }
}
