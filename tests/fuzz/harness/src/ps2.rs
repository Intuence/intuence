//! The keyboard's bytes, for the fuzz targets `ps2` and `ps2_finds` (TASKS item 307; ADR-0022
//! KB11): the kernel's real decoder and the interrupt's real step, each held against a second
//! reading of the same bytes that is written here from the ADR's words.
//!
//! **The input** is what an i8042 controller gives, byte for byte. Only the first byte is the
//! harness's: how many bytes come between two reads of the program, or none if it is 0.
//!
//! **Judge 1, the decoder** (`framekernel::ps2`). [`Reader`] knows where a key begins and ends, and
//! no table of keys. After each byte:
//! - an event comes with the last byte of a whole key and nowhere else;
//! - what came before changes nothing: the event is the one that a new decoder gives for that
//!   key's bytes alone;
//! - the decoder is at rest where the reader holds nothing, and has counted what it counted;
//! - a key's make and its break name the same key;
//! - a whole key that `E1` begins is Pause (I5). It is the one key that is known here by name.
//!
//! **Judge 2, the keyboard's step** (`framekernel::keystroke` into `framekernel::keyboard`), with
//! the screen and the keyboard lent to a program:
//! - the secure attention key ends the loan when a Delete comes while a Control and an Alt are
//!   held, or goes up while they are, if it wasn't the secure attention key's already; and for no
//!   other byte;
//! - no Delete that carries both reaches the program;
//! - each repeat and each release that the program reads has a press before it, and one press has
//!   one release at most. That is the core's work: the decoder keeps no memory of keys, so it tells
//!   a release as often as its byte comes;
//! - an event's modifiers are the modifier keys that its own loan holds down, and no others (I6);
//! - once the program has read all that is there, it holds no key down that has come up (I7);
//! - a loan that has ended leaves nothing for the next one;
//! - at the end of any input, Control, Alt and Delete are typed. They are seen the first time,
//!   except after a lone `E1`, where Left Control's byte is Pause's next one (Amendment 2, accepted
//!   by name). They are seen the second time without an exception.
//!
//! **What a failure says.** A failing job's words are public, and a find of this target stays
//! private until it is mended. So each promise is a [`Rule`], and a broken one ends the run with
//! its name and the number of the byte alone ([`hold`]): never a byte, a key or what was held.

use framekernel::keyboard::{CAPACITY, Event, Keyboard, Kind, Loan, Read, Write};
use framekernel::keystroke::write_byte;
use framekernel::ps2::{self, Decoder};

/// Set 1's two prefixes: an extended key, and Pause.
const EXTENDED: u8 = 0xE0;
const PAUSE: u8 = 0xE1;
/// A break is the make with this bit.
const BREAK: u8 = 0x80;
/// What Pause has behind its prefix, as a make.
const PAUSE_BYTES: [u8; 2] = [0x1D, 0x45];

/// Page 0x07's usages that the secure attention key needs: either Control, either Alt, and Delete.
const CONTROLS: [u16; 2] = [0xE0, 0xE4];
const ALTS: [u16; 2] = [0xE2, 0xE6];
const DELETE: u16 = 0x4C;
/// The same page's usage of Pause.
const PAUSE_KEY: u16 = 0x48;
/// The same page's first modifier key. An event's `modifiers` has bit *n* for the *n*th behind it.
const FIRST_MODIFIER: u16 = 0xE0;
/// Either Control and either Alt, as those bits.
const CONTROL_BITS: u8 = 0b0001_0001;
const ALT_BITS: u8 = 0b0100_0100;

/// Left Control, Left Alt and Delete going down, and the same keys going up.
const TYPED: [u8; 4] = [0x1D, 0x38, 0xE0, 0x53];
const LET_GO: [u8; 4] = [0xE0, 0xD3, 0xB8, 0x9D];

/// What must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    EventWithTheLastByte,
    ReadAsAlone,
    Direction,
    MakeAndBreak,
    AtRest,
    Count,
    PauseIsPause,
    KeyAndWrite,
    AttentionSeen,
    AttentionKept,
    AttentionAlone,
    LoanOver,
    NothingLeft,
    Marked,
    Lent,
    LoanOn,
    IsKey,
    Time,
    NoDelete,
    Repeat,
    Release,
    OwnModifiers,
    NoneStaysDown,
    SeenBehindAnything,
    SeenTheSecondTime,
}

impl Rule {
    const fn name(self) -> &'static str {
        match self {
            Self::EventWithTheLastByte => "an event comes with a key's last byte and nowhere else",
            Self::ReadAsAlone => "a key is read as it is alone, whatever came before",
            Self::Direction => "a make goes down and a break goes up",
            Self::MakeAndBreak => "a make and its break name one key",
            Self::AtRest => "the decoder is at rest between two keys and nowhere else",
            Self::Count => "what named no key is counted once",
            Self::PauseIsPause => "Pause's own bytes are the key Pause",
            Self::KeyAndWrite => "each key is written once, and nothing else is",
            Self::AttentionSeen => "the secure attention key ends the present loan",
            Self::AttentionKept => "the secure attention key's own Delete goes to nobody",
            Self::AttentionAlone => "no other key is taken for the secure attention key",
            Self::LoanOver => "a loan that has ended gives its holder nothing more",
            Self::NothingLeft => "a loan that has ended leaves nothing in the queue",
            Self::Marked => "the process that the keys were taken from is marked, and told once",
            Self::Lent => "the next process gets the screen and the keyboard",
            Self::LoanOn => "a loan doesn't end by itself",
            Self::IsKey => "what a program reads is a key",
            Self::Time => "what a program reads is in the order of its coming",
            Self::NoDelete => "no Delete with a Control and an Alt reaches a program",
            Self::Repeat => "a repeat has a press before it",
            Self::Release => "one press has one release at most",
            Self::OwnModifiers => "an event's modifiers are its own loan's keys and no others",
            Self::NoneStaysDown => "no key stays down once the program has read all",
            Self::SeenBehindAnything => "Control, Alt and Delete are seen behind any other bytes",
            Self::SeenTheSecondTime => "Control, Alt and Delete are seen the second time",
        }
    }
}

/// How the words of the control `ps2_finds` begin. `cargo xtask fuzz` knows a control by them. They
/// stand before [`Rule::Count`] alone, the one promise that the planted fault can break. So a fault
/// of the kernel's own isn't taken for the planted one, unless it breaks that promise too.
const PLANTED: &str = "planted (ps2_finds): ";

/// Where a run is: the number of the byte, and whether it is the control's.
#[derive(Clone, Copy)]
struct At {
    byte: u64,
    planted: bool,
}

impl From<u64> for At {
    fn from(byte: u64) -> Self {
        Self {
            byte,
            planted: false,
        }
    }
}

/// Ends the run if `rule` doesn't hold at `at`. Nothing else of the input can come in here.
fn hold(rule: Rule, at: impl Into<At>, holds: bool) {
    let At { byte, planted } = at.into();
    let control = if planted && rule == Rule::Count {
        PLANTED
    } else {
        ""
    };
    assert!(holds, "{control}{} (byte {byte})", rule.name());
}

/// The second reading of the bytes: which of them make one key.
#[derive(Default)]
struct Reader {
    /// The bytes of the key that has begun.
    held: Vec<u8>,
    /// Keys that were broken off.
    broken: u32,
    /// The planted fault of `ps2_finds` (control C289-3).
    planted: bool,
}

impl Reader {
    /// Whether `byte` can go on what is held.
    fn belongs(&self, byte: u8) -> bool {
        match *self.held.as_slice() {
            [EXTENDED] => byte != EXTENDED && byte != PAUSE,
            [PAUSE] => byte & !BREAK == PAUSE_BYTES[0],
            // Planted: the last byte may be a make where the one before was a break, and turned.
            [PAUSE, _] if self.planted => byte & !BREAK == PAUSE_BYTES[1],
            [PAUSE, first] => byte == PAUSE_BYTES[1] | (first & BREAK),
            _ => true,
        }
    }

    /// Takes one byte, and gives a whole key's bytes with the last of them.
    fn read(&mut self, byte: u8) -> Option<Vec<u8>> {
        if !self.belongs(byte) {
            self.broken += 1;
            self.held.clear();
        }
        self.held.push(byte);
        match *self.held.as_slice() {
            [EXTENDED | PAUSE] | [PAUSE, _] => None,
            _ => Some(std::mem::take(&mut self.held)),
        }
    }
}

/// What a new decoder gives with the last of one whole key's bytes.
fn alone(bytes: &[u8]) -> Option<ps2::Event> {
    let mut decoder = Decoder::new();
    let mut event = None;
    for &byte in bytes {
        event = decoder.feed(byte);
    }
    event
}

/// The same key's bytes with a make for its break, and a break for its make.
fn turned(bytes: &[u8]) -> Vec<u8> {
    let prefix = usize::from(bytes.len() > 1);
    let (first, rest) = bytes.split_at(prefix);
    let mut turned = first.to_vec();
    turned.extend(rest.iter().map(|byte| byte ^ BREAK));
    turned
}

/// What the decoder showed after one byte.
struct Shown {
    event: Option<ps2::Event>,
    at_rest: bool,
    unknown: u32,
}

/// Judge 1.
#[derive(Default)]
struct Reading {
    reader: Reader,
    /// Whole keys that no table has.
    nameless: u32,
    at: u64,
}

impl Reading {
    fn judge(&mut self, byte: u8, shown: &Shown) {
        self.at += 1;
        let at = At {
            byte: self.at,
            planted: self.reader.planted,
        };
        let whole = self.reader.read(byte);
        match &whole {
            None => hold(Rule::EventWithTheLastByte, at, shown.event.is_none()),
            Some(key) => {
                hold(Rule::ReadAsAlone, at, shown.event == alone(key));
                match shown.event {
                    None => self.nameless += 1,
                    Some(event) => pair(at, byte, event, alone(&turned(key))),
                }
            }
        }
        let count = self.reader.broken + self.nameless;
        hold(
            Rule::AtRest,
            at,
            shown.at_rest == self.reader.held.is_empty(),
        );
        hold(Rule::Count, at, shown.unknown == count);
        // Behind the count, which has to be what the control's planted fault breaks.
        if let Some(key) = whole {
            pause(at, &key, shown.event);
        }
    }
}

/// What a whole key's bytes `key` gave, held against the one name that is known without a table.
fn pause(at: At, key: &[u8], event: Option<ps2::Event>) {
    let named = event.is_some_and(|event| event.key.usage() == PAUSE_KEY);
    hold(Rule::PauseIsPause, at, named || !key.starts_with(&[PAUSE]));
}

/// A key's event, which came with `byte`, and what the same key gives the other way.
fn pair(at: At, byte: u8, event: ps2::Event, other: Option<ps2::Event>) {
    hold(Rule::Direction, at, event.pressed == (byte & BREAK == 0));
    let same = other.is_some_and(|it| it.key == event.key && it.pressed != event.pressed);
    hold(Rule::MakeAndBreak, at, same);
}

fn judge_decoder(bytes: &[u8], reader: Reader) {
    let mut decoder = Decoder::new();
    let mut reading = Reading {
        reader,
        ..Reading::default()
    };
    for &byte in bytes {
        let event = decoder.feed(byte);
        let shown = Shown {
            event,
            at_rest: decoder.at_rest(),
            unknown: decoder.unknown(),
        };
        reading.judge(byte, &shown);
    }
}

/// What an event's place holds before the core fills it.
const NOTHING: Event = Event {
    time: 0,
    usage: 0,
    kind: Kind::Released,
    modifiers: 0,
    dropped_before: false,
};

/// Lends the screen and then the keyboard to the process of the same number, as the two lenders do.
fn lend(keyboard: &mut Keyboard<CAPACITY>, number: u64, at: u64) -> Loan {
    let begun = keyboard.begin_screen(number, number, false, || Ok::<(), ()>(()));
    hold(
        Rule::Lent,
        at,
        begun.is_ok() && keyboard.give_screen(number),
    );
    let loan = keyboard.begin_loan(number, false);
    hold(Rule::Lent, at, loan.is_ok());
    loan.unwrap_or(Loan {
        number: 0,
        holder: 0,
    })
}

/// What the core shows of a loan that the secure attention key has just ended.
struct Ended {
    over: bool,
    queued: usize,
    marked: bool,
}

impl Ended {
    fn judge(&self, at: u64) {
        hold(Rule::LoanOver, at, self.over);
        hold(Rule::NothingLeft, at, self.queued == 0);
        hold(Rule::Marked, at, self.marked);
    }
}

/// Judge 2: a program that has the screen and the keyboard, and the keys that reach it.
#[derive(Clone)]
struct Program {
    keyboard: Keyboard<CAPACITY>,
    decoder: Decoder,
    /// A second decoder, which judge 1 judges: which key a byte ends.
    keys: Decoder,
    loan: Loan,
    /// The number of the screen's loan, and the holder's process, which grow together.
    screen: u64,
    /// The keys that are down, by every key that came, whichever loan it came under.
    down: Vec<u16>,
    /// The Delete that is down is the secure attention key's.
    noted: bool,
    /// The keys whose press the program has read, and not their release.
    told: Vec<u16>,
    /// The clock, one step a byte, and the time of the last event read.
    now: u64,
    read_at: u64,
}

impl Program {
    fn new() -> Self {
        let mut keyboard = Keyboard::new();
        let loan = lend(&mut keyboard, 1, 0);
        Self {
            keyboard,
            decoder: Decoder::new(),
            keys: Decoder::new(),
            loan,
            screen: 1,
            down: Vec::new(),
            noted: false,
            told: Vec::new(),
            now: 0,
            read_at: 0,
        }
    }

    fn held(&self, keys: [u16; 2]) -> bool {
        keys.iter().any(|key| self.down.contains(key))
    }

    /// One byte through the interrupt's step. True if it was the secure attention key.
    fn byte(&mut self, byte: u8) -> bool {
        self.now += 1;
        let key = self.keys.feed(byte);
        let write = write_byte(&mut self.decoder, &mut self.keyboard, byte, self.now);
        let seen = self.wrote(key, write);
        if seen {
            self.taken();
        }
        seen
    }

    /// Judges what the core did with the key that a byte ended.
    fn wrote(&mut self, key: Option<ps2::Event>, write: Option<Write>) -> bool {
        hold(
            Rule::KeyAndWrite,
            self.now,
            key.is_some() == write.is_some(),
        );
        let (Some(key), Some(write)) = (key, write) else {
            return false;
        };
        let usage = key.key.usage();
        self.down.retain(|&other| other != usage);
        if key.pressed {
            self.down.push(usage);
        }
        let both = self.held(CONTROLS) && self.held(ALTS);
        let noted = self.noted && usage == DELETE;
        let seen = usage == DELETE && both && (key.pressed || !noted);
        if seen {
            let ended = write == Write::Chord(Some(self.loan));
            hold(Rule::AttentionSeen, self.now, ended);
        } else if noted {
            hold(Rule::AttentionKept, self.now, write == Write::ChordKey);
        } else {
            let taken = matches!(write, Write::Chord(_) | Write::ChordKey);
            hold(Rule::AttentionAlone, self.now, !taken);
        }
        if seen || noted {
            self.noted = key.pressed;
        }
        seen
    }

    /// The loan has just been ended by the secure attention key. The next program gets another one.
    fn taken(&mut self) {
        let Loan { number, holder } = self.loan;
        let over = self.keyboard.present().is_none()
            && self.keyboard.read(number, &mut [NOTHING]) == Read::LoanEnded;
        let marked = self.keyboard.mark() == Some(holder)
            && self.keyboard.take_notice() == Some(Some(holder));
        let queued = self.keyboard.queued();
        let mut flagged = false;
        let _ = self
            .keyboard
            .end_screen(self.screen, false, self.now, || flagged = true);
        let ended = Ended {
            over,
            queued,
            marked: marked && flagged,
        };
        ended.judge(self.now);
        self.screen += 1;
        self.loan = lend(&mut self.keyboard, self.screen, self.now);
        self.told.clear();
    }

    /// The program reads what is there.
    fn read(&mut self) {
        let mut events = [NOTHING; 8];
        loop {
            let read = self.keyboard.read(self.loan.number, &mut events);
            hold(Rule::LoanOn, self.now, read != Read::LoanEnded);
            let Read::Events(count) = read else {
                break;
            };
            for event in events.iter().take(count) {
                self.event(event);
            }
        }
        let still = self.told.iter().all(|key| self.down.contains(key));
        hold(Rule::NoneStaysDown, self.now, still);
    }

    /// Judges one event that the program has read.
    fn event(&mut self, event: &Event) {
        let (usage, bits) = (event.usage, event.modifiers);
        hold(Rule::IsKey, self.now, (0x04..=0xE7).contains(&usage));
        let in_order = event.time > self.read_at && event.time <= self.now;
        hold(Rule::Time, self.now, in_order);
        self.read_at = event.time;
        let both = bits & CONTROL_BITS != 0 && bits & ALT_BITS != 0;
        hold(Rule::NoDelete, self.now, usage != DELETE || !both);
        let pressed = self.told.contains(&usage);
        match event.kind {
            // After a lost byte a key that is still down is a press again (ADR-0022, T1).
            Kind::Pressed if pressed => {}
            Kind::Pressed => self.told.push(usage),
            Kind::Repeated => hold(Rule::Repeat, self.now, pressed),
            Kind::Released => {
                hold(Rule::Release, self.now, pressed);
                self.told.retain(|&other| other != usage);
            }
        }
        // The modifiers are those after the event (I3), and the program knows its own loan's keys.
        let own = (0..8).filter(|bit| self.told.contains(&(FIRST_MODIFIER + bit)));
        let own = own.fold(0, |bits, bit| bits | (1 << bit));
        hold(Rule::OwnModifiers, self.now, bits == own);
    }

    /// Control, Alt and Delete going down. True if they were seen with the last byte.
    fn typed(&mut self) -> bool {
        let mut seen = false;
        for byte in TYPED {
            seen = self.byte(byte);
        }
        seen
    }
}

/// Whether Control, Alt and Delete were seen where they have to be, behind what the reader held.
fn at_the_end(at: u64, held: &[u8], first: bool, second: bool) {
    hold(Rule::SeenBehindAnything, at, first || *held == [PAUSE]);
    hold(Rule::SeenTheSecondTime, at, second);
}

fn judge_keyboard(every: u8, bytes: &[u8]) {
    let mut program = Program::new();
    let mut reader = Reader::default();
    for (at, &byte) in bytes.iter().enumerate() {
        program.byte(byte);
        reader.read(byte);
        if every != 0 && (at + 1) % usize::from(every) == 0 {
            program.read();
        }
    }
    // A copy of the program reads what is left. So a full queue is read too, and the keys that are
    // typed next still come to one.
    program.clone().read();
    let first = program.typed();
    for byte in LET_GO {
        program.byte(byte);
    }
    let second = program.typed();
    at_the_end(program.now, &reader.held, first, second);
    program.read();
}

/// The target `ps2`.
pub fn exercise(data: &[u8]) {
    if let Some((&every, bytes)) = data.split_first() {
        judge_decoder(bytes, Reader::default());
        judge_keyboard(every, bytes);
    }
}

/// The control `ps2_finds` (C289-3): judge 1 with a second reader that forgets one rule, which
/// counts only behind two right bytes of Pause. The fuzzer must reach the third within its time.
/// What it then ends with begins with [`PLANTED`]. A fault of the kernel's own doesn't, unless it
/// is one of that same promise.
pub fn exercise_planted(data: &[u8]) {
    if let Some((_, bytes)) = data.split_first() {
        let reader = Reader {
            planted: true,
            ..Reader::default()
        };
        judge_decoder(bytes, reader);
    }
}

/// The committed seeds, each as a keyboard sends it. The example `seeds_devices` writes them.
pub fn seeds() -> Vec<Vec<u8>> {
    // Read after each byte: a letter, a letter with Shift, and Enter.
    let letters = vec![1, 0x23, 0xA3, 0x2A, 0x17, 0x97, 0xAA, 0x1C, 0x9C];
    // The secure attention key with the left keys and then with the right ones, and a letter after.
    let mut attention = vec![2];
    attention.extend(TYPED);
    attention.extend(LET_GO);
    attention.extend([0xE0, 0x1D, 0xE0, 0x38, 0xE0, 0x53, 0xE0, 0xD3, 0xE0, 0xB8]);
    attention.extend([0xE0, 0x9D, 0x1E, 0x9E]);
    // Pause, an arrow, Print Screen, and an extended byte that no table has.
    let extended = vec![
        3, 0xE1, 0x1D, 0x45, 0xE1, 0x9D, 0xC5, 0xE0, 0x48, 0xE0, 0xC8, 0xE0, 0x37, 0xE0, 0xB7,
        0xE0, 0x2A,
    ];
    // Lost bytes: in Pause, behind a prefix, and a release that never came.
    let lost = vec![
        1, 0x1E, 0xE1, 0x1D, 0x30, 0xB0, 0xE0, 0xE0, 0x50, 0xE1, 0xE0, 0xD0, 0x1E, 0x9E, 0xE1,
    ];
    // Keys that nobody reads, until the queue is full, and one held down.
    let mut unread = vec![0];
    for code in 0x10..0x35 {
        unread.extend([code, code | BREAK]);
    }
    unread.extend([0x1E; 12]);
    vec![letters, attention, extended, lost, unread]
}

#[cfg(test)]
mod tests {
    use super::*;
    use framekernel::ps2::Key;

    #[test]
    fn the_committed_seeds_are_current() {
        crate::devices::check_seeds("ps2", &seeds());
    }

    #[test]
    fn every_seed_runs_clean() {
        for seed in seeds() {
            exercise(&seed);
            exercise_planted(&seed);
        }
        exercise(&[]);
        exercise(&[7]);
        exercise(&[0xFF; 1200]);
    }

    /// Every three bytes out of those that mean something to the decoder's state, with each way to
    /// read. Longer inputs are the fuzzer's.
    #[test]
    fn short_inputs_pass_both_judges() {
        let some = [
            0x00, 0x1D, 0x1E, 0x38, 0x45, 0x53, 0x9D, 0x9E, 0xB8, 0xC5, 0xD3, 0xE0, 0xE1, 0xFF,
        ];
        for one in some {
            for two in some {
                for three in some {
                    for every in [0, 1, 2] {
                        exercise(&[every, one, two, three]);
                    }
                }
            }
        }
    }

    /// The secure attention key behind each byte that can stand before it: a lone `E1` alone
    /// hides it.
    #[test]
    fn the_secure_attention_key_is_seen_behind_anything() {
        for before in 0..=0xFF {
            let mut program = Program::new();
            program.byte(before);
            assert_eq!(program.typed(), before != PAUSE, "{before:02x}");
        }
    }

    /// The planted reader is wrong for a Pause of two halves, and for nothing shorter. A new decoder
    /// reads the three bytes as this one did, so the count alone tells. The target itself passes the
    /// same bytes.
    #[test]
    fn the_planted_fault_needs_three_right_bytes() {
        for one in 0..=0xFF {
            for two in 0..=0xFF {
                exercise_planted(&[0, one, two]);
            }
        }
        for whole in [[0, PAUSE, 0x1D, 0x45], [0, PAUSE, 0x9D, 0xC5]] {
            exercise_planted(&whole);
        }
        for halves in [[0, PAUSE, 0x1D, 0xC5], [0, PAUSE, 0x9D, 0x45]] {
            exercise(&halves);
            let said = said(|| exercise_planted(&halves));
            assert_eq!(
                said,
                format!("planted (ps2_finds): {}", words(Rule::Count, 3))
            );
        }
    }

    /// In the control's run a promise that the planted fault can't break is broken by the kernel, and
    /// its words don't begin as the planted fault's do.
    #[test]
    fn a_fault_of_the_kernels_in_the_controls_run_is_not_the_planted_one() {
        for (event, rule) in [
            (Some(key(Key::B, true)), Rule::ReadAsAlone),
            (Some(key(Key::A, true)), Rule::Count),
        ] {
            let said = said(move || {
                let reader = Reader {
                    planted: true,
                    ..Reader::default()
                };
                let mut reading = Reading {
                    reader,
                    ..Reading::default()
                };
                let shown = Shown {
                    event,
                    at_rest: true,
                    unknown: 1,
                };
                reading.judge(0x1E, &shown);
            });
            let planted = if rule == Rule::Count { PLANTED } else { "" };
            assert_eq!(said, format!("{planted}{}", words(rule, 1)));
        }
    }

    /// Two states that matter to what a program reads are reached, and the core is right in both: a
    /// queue that is full while a key is down, and a key that is down while the loan changes.
    #[test]
    fn a_full_queue_and_a_key_from_the_loan_before_are_judged() {
        let mut full = vec![0x39];
        for code in 0x10..0x35 {
            full.extend([code, code | BREAK]);
        }
        let mut program = Program::new();
        for &byte in &full {
            program.byte(byte);
        }
        assert!(program.keyboard.dropped() > 0);
        program.read();
        assert_eq!(program.told, [0x2C], "the space bar alone is still down");
        full.insert(0, 0);
        exercise(&full);

        let mut program = Program::new();
        program.byte(0x2A);
        assert!(program.typed());
        program.byte(0x1E);
        program.read();
        assert_eq!(program.told, [0x04], "Shift is the loan's before");
        assert!(program.down.contains(&0xE1));
    }

    /// The words that a run ends with.
    fn said(run: impl FnOnce() + std::panic::UnwindSafe) -> String {
        let Err(words) = std::panic::catch_unwind(run) else {
            return "nothing".to_owned();
        };
        words
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_else(|| "words of another kind".to_owned())
    }

    /// All that a broken promise may say: its name, and the number of the byte.
    fn words(rule: Rule, at: u64) -> String {
        format!("{} (byte {at})", rule.name())
    }

    fn key(key: Key, pressed: bool) -> ps2::Event {
        ps2::Event { key, pressed }
    }

    /// One byte that a new decoder is said to have shown so.
    fn shown(byte: u8, event: Option<ps2::Event>, at_rest: bool, unknown: u32) {
        let shown = Shown {
            event,
            at_rest,
            unknown,
        };
        Reading::default().judge(byte, &shown);
    }

    fn ended(over: bool, queued: usize, marked: bool) {
        let ended = Ended {
            over,
            queued,
            marked,
        };
        ended.judge(5);
    }

    /// A program that is said to have read these events, each with its time, in that order.
    fn reads(events: &[(u64, u16, Kind, u8)]) {
        let mut program = Program::new();
        program.now = 9;
        for &(time, usage, kind, modifiers) in events {
            program.event(&Event {
                time,
                usage,
                kind,
                modifiers,
                dropped_before: false,
            });
        }
    }

    /// A program at its byte 4, whose core is said to have done this with these keys.
    fn writes(steps: &[(Option<ps2::Event>, Option<Write>)]) {
        let mut program = Program::new();
        program.now = 4;
        for &(key, write) in steps {
            program.wrote(key, write);
        }
    }

    /// A promise, the byte at which it is broken, and what breaks it.
    type Broken = (Rule, u64, Box<dyn FnOnce() + std::panic::UnwindSafe>);

    /// Each promise, broken once: the run ends with that promise's own words, and with no byte, key
    /// or usage in them. What is broken here is what the judges are told, not the kernel's code.
    #[test]
    fn each_broken_promise_gives_its_name_and_no_byte() {
        use Kind::{Pressed, Released, Repeated};
        let down = |it| Some(key(it, true));
        let up = |it| Some(key(it, false));
        let on = Some(Write::Queued);
        let chord = Some(Write::Chord(Some(Loan {
            number: 1,
            holder: 1,
        })));
        let both = [(down(Key::LeftCtrl), on), (down(Key::RightAlt), on)];
        let broken: [Broken; 25] = [
            (
                Rule::EventWithTheLastByte,
                1,
                Box::new(move || shown(EXTENDED, down(Key::A), false, 0)),
            ),
            (
                Rule::ReadAsAlone,
                1,
                Box::new(move || shown(0x1E, down(Key::B), true, 0)),
            ),
            (
                Rule::Direction,
                6,
                Box::new(move || pair(6.into(), 0x1E, key(Key::A, false), down(Key::A))),
            ),
            (
                Rule::MakeAndBreak,
                6,
                Box::new(move || pair(6.into(), 0x1E, key(Key::A, true), up(Key::B))),
            ),
            (
                Rule::AtRest,
                1,
                Box::new(move || shown(0x1E, down(Key::A), false, 0)),
            ),
            (
                Rule::Count,
                1,
                Box::new(move || shown(0x1E, down(Key::A), true, 1)),
            ),
            (
                Rule::PauseIsPause,
                6,
                Box::new(move || pause(6.into(), &[PAUSE, 0x1D, 0x45], down(Key::NumLock))),
            ),
            (
                Rule::KeyAndWrite,
                4,
                Box::new(move || writes(&[(down(Key::A), None)])),
            ),
            (
                Rule::AttentionSeen,
                4,
                Box::new(move || writes(&[both[0], both[1], (down(Key::Delete), on)])),
            ),
            (
                Rule::AttentionKept,
                4,
                Box::new(move || {
                    writes(&[
                        both[0],
                        both[1],
                        (down(Key::Delete), chord),
                        (up(Key::Delete), on),
                    ]);
                }),
            ),
            (
                Rule::AttentionAlone,
                4,
                Box::new(move || writes(&[both[0], (down(Key::Delete), chord)])),
            ),
            (Rule::LoanOver, 5, Box::new(|| ended(false, 0, true))),
            (Rule::NothingLeft, 5, Box::new(|| ended(true, 213, true))),
            (Rule::Marked, 5, Box::new(|| ended(true, 0, false))),
            (
                Rule::Lent,
                8,
                Box::new(|| {
                    let mut keyboard = Keyboard::new();
                    lend(&mut keyboard, 1, 7);
                    lend(&mut keyboard, 2, 8);
                }),
            ),
            (
                Rule::LoanOn,
                0,
                Box::new(|| {
                    let mut program = Program::new();
                    program.loan.number += 1;
                    program.read();
                }),
            ),
            (Rule::IsKey, 9, Box::new(|| reads(&[(1, 0x03, Pressed, 0)]))),
            (
                Rule::Time,
                9,
                Box::new(|| reads(&[(2, 0x04, Pressed, 0), (2, 0x04, Released, 0)])),
            ),
            (
                Rule::NoDelete,
                9,
                Box::new(|| reads(&[(1, DELETE, Pressed, 0b0100_0001)])),
            ),
            (
                Rule::Repeat,
                9,
                Box::new(|| reads(&[(1, 0x04, Repeated, 0)])),
            ),
            (
                Rule::Release,
                9,
                Box::new(|| {
                    reads(&[
                        (1, 0x04, Pressed, 0),
                        (2, 0x04, Released, 0),
                        (3, 0x04, Released, 0),
                    ]);
                }),
            ),
            (
                Rule::OwnModifiers,
                9,
                Box::new(|| reads(&[(1, 0xE1, Pressed, 0b10), (2, 0x04, Pressed, 0)])),
            ),
            (
                Rule::NoneStaysDown,
                0,
                Box::new(|| {
                    let mut program = Program::new();
                    program.told.push(0x04);
                    program.read();
                }),
            ),
            (
                Rule::SeenBehindAnything,
                3,
                Box::new(|| at_the_end(3, &[EXTENDED], false, true)),
            ),
            (
                Rule::SeenTheSecondTime,
                3,
                Box::new(|| at_the_end(3, &[PAUSE], false, false)),
            ),
        ];
        let mut before: Vec<Rule> = Vec::new();
        for (rule, at, run) in broken {
            assert_eq!(said(run), words(rule, at));
            assert!(!before.contains(&rule), "{rule:?} is broken twice");
            assert!(
                before.iter().all(|other| other.name() != rule.name()),
                "{rule:?} has another's name"
            );
            assert!(
                !rule.name().chars().any(|sign| sign.is_ascii_digit()),
                "{rule:?} has a number in its name"
            );
            before.push(rule);
        }
        // `Rule` has as many promises as are broken here: the last one's place says so.
        assert_eq!(before.len(), Rule::SeenTheSecondTime as usize + 1);
    }
}
