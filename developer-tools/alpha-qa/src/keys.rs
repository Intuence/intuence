//! The keys of a US keyboard, typed through QEMU's own monitor (TASKS items 258 and 425).
//!
//! **What this way shows, and what it can't.** `sendkey` presses a key of the machine's own keyboard.
//! QEMU's window, the computer's keyboard and its layout have no part in it. So a result says "typed
//! through QEMU's control line", and never only "typed". A key that has to stay down while others come goes
//! out on QEMU's second line instead ([`crate::events`]), and the result says that too.
//!
//! **`sendkey` only queues a key.** Its empty answer comes at once, whether the key is down yet or not. So the
//! tool names the time for which each key is held, and never relies on QEMU's own: the help of version 11.2.0
//! says 100 ms, and its trace showed about 10. And it waits after each key until the queue is empty by QEMU's
//! rule ([`queue_empties_after`]). So the time noted for a key is the one at which it went down.
//!
//! **A key counts as taken only if QEMU says nothing about it.** Any word back means that it refused the
//! key. No answer in time means that nobody knows whether it was pressed. In both cases the test is "not
//! run", and no later key is sent: a text with a hole in it would be judged as if it were whole.
//!
//! **"Taken" isn't "arrived".** The machine's keyboard may hold only so many keys, and QEMU may drop the
//! next one without a word to its control line. So no test passes on what is counted here alone. It also
//! needs what showed the text on the program's page, or the keys in the test program that shows each one.
//!
//! **What was typed is private.** A result names a key by its number alone. Its name stands in the key
//! log, which is never written into the package's folder: the search for a typed word (J10) would find
//! the tool's own file there.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::events::Events;
use crate::monitor::Monitor;
use crate::{Error, Result, error};

/// How long QEMU may take to answer, beyond the time that a key is held.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(2);
/// How long a key is held if nothing else is asked for. This isn't settled: the strip of the typing program's
/// test twin has to show that each key arrives at this pace.
pub const HELD: Duration = Duration::from_millis(20);
/// How much later than asked QEMU's timers may come. On the development Mac 50 keys took 1.4 ms each beyond their
/// time, so this leaves room for a busy computer.
const LATE: Duration = Duration::from_millis(10);

/// How long after QEMU's answer the queue of `sendkey` is empty again, if it was empty before a key that is held
/// for `held`. QEMU 11.2.0 lets the key go after that time, and takes the next one from the queue once the same
/// time is over again. The answer itself doesn't say so, and nothing else on the control line does.
#[must_use]
pub fn queue_empties_after(held: Duration) -> Duration {
    held * 2 + LATE
}

/// What a key types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Types {
    /// A sign, and the one with Shift.
    Sign(char, char),
    /// The end of a line.
    Line,
    /// A sign of the number pad. The digits and the point need Num Lock on, and `/ * - +` do not.
    Pad(char),
    /// Nothing.
    Nothing,
}

/// One key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// Its name for QEMU's `sendkey`.
    pub name: &'static str,
    /// Its number on the keyboard page of USB's usage tables, which the kernel gives a program
    /// (ADR-0022, I3).
    pub usage: u8,
    /// What it types.
    pub types: Types,
}

const fn sign(name: &'static str, usage: u8, plain: char, shifted: char) -> Key {
    Key {
        name,
        usage,
        types: Types::Sign(plain, shifted),
    }
}

const fn pad(name: &'static str, usage: u8, types: char) -> Key {
    Key {
        name,
        usage,
        types: Types::Pad(types),
    }
}

const fn other(name: &'static str, usage: u8) -> Key {
    Key {
        name,
        usage,
        types: Types::Nothing,
    }
}

/// The keys. The names are those of QEMU's manual as I know them, and QEMU refuses one that it doesn't
/// have. A name that belongs to another key is seen only where the machine shows what arrived.
///
/// Left out: the key with the menu on it, whose name I am not sure of.
pub const KEYS: &[Key] = &[
    sign("a", 0x04, 'a', 'A'),
    sign("b", 0x05, 'b', 'B'),
    sign("c", 0x06, 'c', 'C'),
    sign("d", 0x07, 'd', 'D'),
    sign("e", 0x08, 'e', 'E'),
    sign("f", 0x09, 'f', 'F'),
    sign("g", 0x0A, 'g', 'G'),
    sign("h", 0x0B, 'h', 'H'),
    sign("i", 0x0C, 'i', 'I'),
    sign("j", 0x0D, 'j', 'J'),
    sign("k", 0x0E, 'k', 'K'),
    sign("l", 0x0F, 'l', 'L'),
    sign("m", 0x10, 'm', 'M'),
    sign("n", 0x11, 'n', 'N'),
    sign("o", 0x12, 'o', 'O'),
    sign("p", 0x13, 'p', 'P'),
    sign("q", 0x14, 'q', 'Q'),
    sign("r", 0x15, 'r', 'R'),
    sign("s", 0x16, 's', 'S'),
    sign("t", 0x17, 't', 'T'),
    sign("u", 0x18, 'u', 'U'),
    sign("v", 0x19, 'v', 'V'),
    sign("w", 0x1A, 'w', 'W'),
    sign("x", 0x1B, 'x', 'X'),
    sign("y", 0x1C, 'y', 'Y'),
    sign("z", 0x1D, 'z', 'Z'),
    sign("1", 0x1E, '1', '!'),
    sign("2", 0x1F, '2', '@'),
    sign("3", 0x20, '3', '#'),
    sign("4", 0x21, '4', '$'),
    sign("5", 0x22, '5', '%'),
    sign("6", 0x23, '6', '^'),
    sign("7", 0x24, '7', '&'),
    sign("8", 0x25, '8', '*'),
    sign("9", 0x26, '9', '('),
    sign("0", 0x27, '0', ')'),
    Key {
        name: "ret",
        usage: 0x28,
        types: Types::Line,
    },
    other("esc", 0x29),
    other("backspace", 0x2A),
    other("tab", 0x2B),
    sign("spc", 0x2C, ' ', ' '),
    sign("minus", 0x2D, '-', '_'),
    sign("equal", 0x2E, '=', '+'),
    sign("bracket_left", 0x2F, '[', '{'),
    sign("bracket_right", 0x30, ']', '}'),
    sign("backslash", 0x31, '\\', '|'),
    sign("semicolon", 0x33, ';', ':'),
    sign("apostrophe", 0x34, '\'', '"'),
    sign("grave_accent", 0x35, '`', '~'),
    sign("comma", 0x36, ',', '<'),
    sign("dot", 0x37, '.', '>'),
    sign("slash", 0x38, '/', '?'),
    other("caps_lock", 0x39),
    other("f1", 0x3A),
    other("f2", 0x3B),
    other("f3", 0x3C),
    other("f4", 0x3D),
    other("f5", 0x3E),
    other("f6", 0x3F),
    other("f7", 0x40),
    other("f8", 0x41),
    other("f9", 0x42),
    other("f10", 0x43),
    other("f11", 0x44),
    other("f12", 0x45),
    other("print", 0x46),
    other("scroll_lock", 0x47),
    other("pause", 0x48),
    other("insert", 0x49),
    other("home", 0x4A),
    other("pgup", 0x4B),
    other("delete", 0x4C),
    other("end", 0x4D),
    other("pgdn", 0x4E),
    other("right", 0x4F),
    other("left", 0x50),
    other("down", 0x51),
    other("up", 0x52),
    other("num_lock", 0x53),
    pad("kp_divide", 0x54, '/'),
    pad("kp_multiply", 0x55, '*'),
    pad("kp_subtract", 0x56, '-'),
    pad("kp_add", 0x57, '+'),
    Key {
        name: "kp_enter",
        usage: 0x58,
        types: Types::Line,
    },
    pad("kp_1", 0x59, '1'),
    pad("kp_2", 0x5A, '2'),
    pad("kp_3", 0x5B, '3'),
    pad("kp_4", 0x5C, '4'),
    pad("kp_5", 0x5D, '5'),
    pad("kp_6", 0x5E, '6'),
    pad("kp_7", 0x5F, '7'),
    pad("kp_8", 0x60, '8'),
    pad("kp_9", 0x61, '9'),
    pad("kp_0", 0x62, '0'),
    pad("kp_decimal", 0x63, '.'),
    other("ctrl", 0xE0),
    other("shift", 0xE1),
    other("alt", 0xE2),
    other("meta_l", 0xE3),
    other("ctrl_r", 0xE4),
    other("shift_r", 0xE5),
    other("alt_r", 0xE6),
    other("meta_r", 0xE7),
];

/// How each command begins that goes out on the first line.
const SENDKEY: &str = "sendkey ";

/// How a press goes out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// By `sendkey`, which lets the keys go by itself after this time.
    Sendkey(Duration),
    /// The key goes down on the second line, and stays down.
    Down,
    /// It's let go there.
    Up,
}

/// One press: a key, or several held together, such as Control, Alt and Delete. Or half of one, on QEMU's
/// second line: one key that goes down and stays down, or one that is let go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Press {
    keys: Vec<Key>,
    way: Way,
}

impl Press {
    /// The keys of `names`, held together for [`HELD`], such as `ctrl-alt-delete`.
    pub fn of(names: &str) -> Result<Self> {
        let mut keys: Vec<Key> = Vec::new();
        for name in names.split('-') {
            let key = KEYS
                .iter()
                .find(|key| key.name == name)
                .ok_or_else(|| Error(format!("the tool knows no key {name:?}")))?;
            if keys.contains(key) {
                return error(format!("the key {name:?} twice in one press"));
            }
            keys.push(*key);
        }
        Ok(Self {
            keys,
            way: Way::Sendkey(HELD),
        })
    }

    /// The key `name` goes down on the second line. It stays down until [`Press::up`], or until the start is
    /// over: then [`Typist::let_go`] lets it go.
    pub fn down(name: &str) -> Result<Self> {
        Self::half(name, Way::Down)
    }

    /// The key `name` is let go on the second line.
    pub fn up(name: &str) -> Result<Self> {
        Self::half(name, Way::Up)
    }

    fn half(name: &str, way: Way) -> Result<Self> {
        let keys = Self::of(name)?.keys;
        if keys.len() != 1 {
            return error("QEMU's second line takes one key at a time");
        }
        Ok(Self { keys, way })
    }

    /// The press that types `sign` on the main part of a US keyboard while Caps Lock is off.
    pub fn sign(sign: char) -> Result<Self> {
        if sign == '\n' {
            return Self::of("ret");
        }
        for key in KEYS {
            match key.types {
                Types::Sign(plain, _) if plain == sign => return Self::of(key.name),
                Types::Sign(_, shifted) if shifted == sign => {
                    return Self::of(&format!("shift-{}", key.name));
                }
                _ => {}
            }
        }
        error(format!("no key of a US keyboard types {sign:?}"))
    }

    /// The presses that type `text`, one for each sign.
    pub fn text(text: &str) -> Result<Vec<Self>> {
        text.chars().map(Self::sign).collect()
    }

    /// The same press, held for `time`, in whole milliseconds.
    pub fn held(mut self, time: Duration) -> Result<Self> {
        if time.as_millis() == 0 {
            return error("a key held for no time");
        }
        let Way::Sendkey(held) = &mut self.way else {
            return error("a key on the second line is held until it is let go");
        };
        *held = time;
        Ok(self)
    }

    /// The command that QEMU's monitor takes. For the second line it's what the key log says, `down ctrl`.
    #[must_use]
    pub fn command(&self) -> String {
        let names: Vec<&str> = self.keys.iter().map(|key| key.name).collect();
        let names = names.join("-");
        match self.way {
            Way::Sendkey(held) => format!("{SENDKEY}{names} {}", held.as_millis()),
            Way::Down => format!("down {names}"),
            Way::Up => format!("up {names}"),
        }
    }

    /// Whether it goes out on QEMU's second line.
    #[must_use]
    pub fn is_on_the_second_line(&self) -> bool {
        matches!(self.way, Way::Down | Way::Up)
    }

    /// The keys' numbers, in the order in which they are pressed.
    #[must_use]
    pub fn usages(&self) -> Vec<u8> {
        self.keys.iter().map(|key| key.usage).collect()
    }
}

/// One press in a row of them that goes out without a look at the screen in between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stroke {
    /// What is pressed.
    pub press: Press,
    /// How long after QEMU's answer to the key before, if there was one.
    pub after: Duration,
}

impl Stroke {
    /// `presses` one after the other, as fast as QEMU answers.
    #[must_use]
    pub fn all(presses: Vec<Press>) -> Vec<Self> {
        let at_once = |press| Self {
            press,
            after: Duration::ZERO,
        };
        presses.into_iter().map(at_once).collect()
    }
}

/// What became of one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Taken {
    /// QEMU's control line took it, by the answer that says so. Whether it arrived, this doesn't say.
    Yes,
    /// QEMU refused it: its words.
    Refused(String),
    /// No answer that can be read came, so nobody knows whether it was pressed: why.
    Unknown(String),
    /// It was never sent, since a key before it wasn't taken: that key's number.
    NotSent(usize),
}

/// One line of the key log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// Right before it was sent, from the start's beginning. No other key was waiting in QEMU then.
    pub at: Duration,
    /// Right after QEMU's answer, or after the wait for one. For a key that was never sent it's `at`.
    pub answered: Duration,
    /// The command.
    pub command: String,
    /// What became of it.
    pub taken: Taken,
    /// The record's last line right before it was sent.
    pub before: String,
    /// The record's last line right after the answer.
    pub after: String,
}

/// Who types: the keys of one start, in order.
#[derive(Debug)]
pub struct Typist {
    began: Instant,
    within: Duration,
    second: Events,
    sent: Vec<Sent>,
    /// The keys that were let go on the way out.
    released: Vec<Sent>,
}

impl Typist {
    /// For a start that began at `began`. QEMU may take `within` for each answer. `second` is the socket of its
    /// second line, if this start has one.
    #[must_use]
    pub fn new(began: Instant, within: Duration, second: Option<PathBuf>) -> Self {
        Self {
            began,
            within,
            second: Events::new(second),
            sent: Vec::new(),
            released: Vec::new(),
        }
    }

    /// Sends one press, unless a key before it wasn't taken. After one by `sendkey` it comes back only once
    /// QEMU's queue is empty again. `last_line` gives the record's last line.
    pub fn press(
        &mut self,
        monitor: &mut Monitor,
        press: &Press,
        last_line: impl Fn() -> String,
    ) -> &Taken {
        let command = press.command();
        let before = last_line();
        let at = self.began.elapsed();
        let (taken, answered) = match self.first_lost() {
            Some(number) => (Taken::NotSent(number), at),
            None => {
                let taken = match press.way {
                    Way::Sendkey(held) => match monitor.ask(&command, self.within + held) {
                        Ok(said) => judged(&command, &said),
                        Err(why) => Taken::Unknown(why.0),
                    },
                    Way::Down | Way::Up => {
                        let down = press.way == Way::Down;
                        told(self.second.key(press.keys[0].name, down, self.within))
                    }
                };
                (taken, self.began.elapsed())
            }
        };
        let empty = match (press.way, &taken) {
            (Way::Sendkey(held), Taken::Yes) => answered + queue_empties_after(held),
            _ => answered,
        };
        self.sent.push(Sent {
            at,
            answered,
            command,
            taken,
            before,
            after: last_line(),
        });
        std::thread::sleep(empty.saturating_sub(self.began.elapsed()));
        &self.sent[self.sent.len() - 1].taken
    }

    /// Lets each key go that this tool still holds down. Every start in which it types ends with this, however
    /// far it came, before QEMU is asked to quit. If the watch of a start fails, the keys are let go with this
    /// value ([`Events`]). `Err` says how many QEMU didn't let go, without their names.
    pub fn let_go(&mut self, last_line: impl Fn() -> String) -> std::result::Result<(), String> {
        while let Some(name) = self.second.held() {
            let before = last_line();
            let at = self.began.elapsed();
            let taken = told(self.second.let_go(name, self.within));
            self.released.push(Sent {
                at,
                answered: self.began.elapsed(),
                command: format!("up {name}"),
                taken,
                before,
                after: last_line(),
            });
        }
        let all = self.released.len();
        let lost = |sent: &&Sent| sent.taken != Taken::Yes;
        match self.released.iter().filter(lost).count() {
            0 => Ok(()),
            lost => Err(format!(
                "{lost} of the {all} key(s) that this tool still held may be down: QEMU didn't say that it let \
                 them go"
            )),
        }
    }

    /// Sends `strokes` in order, each as long after the answer before it as it says.
    pub fn strokes(
        &mut self,
        monitor: &mut Monitor,
        strokes: &[Stroke],
        last_line: impl Fn() -> String,
    ) {
        for stroke in strokes {
            if let Some(before) = self.sent.last() {
                let due = self.began + before.answered + stroke.after;
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
            }
            self.press(monitor, &stroke.press, &last_line);
        }
    }

    /// The number of the first key that wasn't taken, counted from 1.
    fn first_lost(&self) -> Option<usize> {
        self.sent
            .iter()
            .position(|sent| sent.taken != Taken::Yes)
            .map(|at| at + 1)
    }

    /// Each key with what became of it.
    #[must_use]
    pub fn sent(&self) -> &[Sent] {
        &self.sent
    }

    /// The moment right before the first key was sent, or `None` where none was. What a file held then can't
    /// be what was typed (J10).
    #[must_use]
    pub fn first_key(&self) -> Option<Instant> {
        self.sent.first().map(|sent| self.began + sent.at)
    }

    /// Whether QEMU took every key, in words for a result: how many, or why the test is "not run". The
    /// words hold no key's name and nothing that QEMU said, which can have the name in it. That it took
    /// them isn't a pass by itself, since it doesn't show that they arrived.
    pub fn outcome(&self) -> std::result::Result<String, String> {
        let all = self.sent.len();
        let Some(number) = self.first_lost() else {
            let first = |sent: &&Sent| sent.command.starts_with(SENDKEY);
            let first = self.sent.iter().filter(first).count();
            return match (first, all - first) {
                (0, 0) => Err("no key was sent".to_owned()),
                (_, 0) => Ok(format!("{all} key(s) typed through QEMU's control line")),
                (_, second) => Ok(format!(
                    "{first} key(s) typed through QEMU's control line, and {second} times a key pressed or let go \
                     through its second one"
                )),
            };
        };
        let why = match &self.sent[number - 1].taken {
            Taken::Refused(_) => "QEMU refused it",
            _ => "QEMU gave no answer that can be read, so nobody knows whether it was pressed",
        };
        let rest = if number < all {
            "; the keys after it were not sent"
        } else {
            ""
        };
        Err(format!("key {number} of {all}: {why}{rest}"))
    }

    /// The key log, one line for each key, and one for each that was let go on the way out.
    #[must_use]
    pub fn log(&self) -> String {
        let mut log = String::new();
        let keys = (1..).zip(&self.sent).map(|(number, sent)| {
            let which = format!("key {number} of {}", self.sent.len());
            (which, sent)
        });
        let released = self
            .released
            .iter()
            .map(|sent| ("on the way out".to_owned(), sent));
        for (which, sent) in keys.chain(released) {
            let taken = match &sent.taken {
                Taken::Yes => "taken".to_owned(),
                Taken::Refused(words) => format!("refused: {words:?}"),
                Taken::Unknown(why) => format!("not known: {why}"),
                Taken::NotSent(number) => format!("not sent, since key {number} wasn't taken"),
            };
            let _ = writeln!(
                log,
                "{which}, {:.3} s: {}: {taken}, answered at {:.3} s; the record's last line before: {:?}, after: {:?}",
                sent.at.as_secs_f64(),
                sent.command,
                sent.answered.as_secs_f64(),
                sent.before,
                sent.after
            );
        }
        log
    }

    /// Writes the key log to `file`, which must not lie in `package`, the package's own folder.
    pub fn write_log(&self, file: &Path, package: &Path) -> Result<()> {
        let folder = file
            .parent()
            .ok_or_else(|| Error("the key log has no folder".into()))?
            .canonicalize()?;
        if folder.starts_with(package.canonicalize()?) {
            return error("the key log would lie in the package's folder, where J10 searches");
        }
        std::fs::write(file, self.log())?;
        Ok(())
    }
}

/// What the second line's answer means.
fn told(said: Result<Option<String>>) -> Taken {
    match said {
        Ok(None) => Taken::Yes,
        Ok(Some(words)) => Taken::Refused(words),
        Err(why) => Taken::Unknown(why.0),
    }
}

/// What QEMU's answer `said` means for `command`. The monitor's line editor first repeats the command as
/// it was typed into it. What follows is the answer, and it must be empty.
fn judged(command: &str, said: &str) -> Taken {
    let (first, rest) = said.split_once('\n').unwrap_or((said, ""));
    if shown(first).as_deref() != Some(command) {
        return Taken::Unknown("the answer does not begin with the command".to_owned());
    }
    match rest.trim() {
        "" => Taken::Yes,
        words => Taken::Refused(words.to_owned()),
    }
}

/// What `line` looks like on a terminal: the line editor writes the command anew at each letter, and goes
/// back with the terminal's own codes. `None` if it holds a code that is not known here.
fn shown(line: &str) -> Option<String> {
    let mut cells: Vec<char> = Vec::new();
    let mut at: usize = 0;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\r' => at = 0,
            '\u{1b}' => {
                if chars.next() != Some('[') {
                    return None;
                }
                let mut number = String::new();
                let code = loop {
                    match chars.next()? {
                        digit if digit.is_ascii_digit() => number.push(digit),
                        code => break code,
                    }
                };
                match (code, number.as_str()) {
                    ('D', "") => at = at.saturating_sub(1),
                    ('D', n) => at = at.saturating_sub(n.parse().ok()?),
                    ('K', "" | "0") => cells.truncate(at),
                    _ => return None,
                }
            }
            c if c.is_control() => return None,
            c => {
                if at < cells.len() {
                    cells[at] = c;
                } else {
                    cells.push(c);
                }
                at += 1;
            }
        }
    }
    Some(cells.into_iter().collect())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::events::tests::{Came, FIRST, Says, YES, made_up_line};
    use std::collections::BTreeSet;
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::thread::JoinHandle;

    /// What QEMU 11.2.0 really answered: each command, and its answer in the line below.
    const REAL: &str = include_str!("../tests/fixtures/sendkey-answers.txt");

    /// The command as QEMU's line editor repeats it: at each letter the whole line so far, a code that
    /// clears the rest, and as many steps back. After the last letter there are none.
    pub(crate) fn repeated(command: &str) -> String {
        let back = |n: usize| if n == command.len() { 0 } else { n };
        (1..=command.len())
            .map(|n| format!("{}\u{1b}[K{}", &command[..n], "\u{1b}[D".repeat(back(n))))
            .collect()
    }

    /// A made-up monitor. It answers each command with the next of `answers`, and not at all where that
    /// is `None`. The thread gives the commands that came.
    pub(crate) fn made_up(
        name: &str,
        answers: Vec<Option<&'static str>>,
    ) -> (PathBuf, Monitor, JoinHandle<Vec<String>>) {
        let folder = crate::system::temporary(name).unwrap();
        let socket = folder.join("m.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .write_all(b"QEMU 11.2.0 monitor - type 'help' for more information\r\n(qemu) ")
                .unwrap();
            let mut answers = answers.into_iter();
            let mut commands = Vec::new();
            let mut line = Vec::new();
            let mut byte = [0u8; 1];
            while stream.read(&mut byte).is_ok_and(|n| n == 1) {
                if byte[0] != b'\n' {
                    line.push(byte[0]);
                    continue;
                }
                let command = String::from_utf8(std::mem::take(&mut line)).unwrap();
                if let Some(answer) = answers.next().unwrap() {
                    let said = format!("{}\r\n{answer}(qemu) ", repeated(&command));
                    stream.write_all(said.as_bytes()).unwrap();
                }
                commands.push(command);
            }
            commands
        });
        let monitor = Monitor::connect(&socket).unwrap();
        (folder, monitor, thread)
    }

    fn quick() -> Typist {
        Typist::new(Instant::now(), Duration::from_millis(400), None)
    }

    #[test]
    fn every_printable_sign_is_typed_by_one_press() {
        // Counted here, and not taken from the table: the 95 signs from the space to the tilde.
        let signs: Vec<char> = (' '..='~').collect();
        assert_eq!(signs.len(), 95);
        let presses: BTreeSet<String> = signs
            .iter()
            .map(|sign| Press::sign(*sign).unwrap().command())
            .collect();
        assert_eq!(presses.len(), 95);
        for foreign in ['\u{e9}', '\t', '\u{20ac}'] {
            assert!(Press::sign(foreign).is_err());
        }
    }

    #[test]
    fn the_signs_lie_as_on_a_us_keyboard() {
        // Written a second time, row by row, as the signs stand on the keys: first alone, then with Shift.
        let rows = [
            ("`1234567890-=", "~!@#$%^&*()_+"),
            ("qwertyuiop[]\\", "QWERTYUIOP{}|"),
            ("asdfghjkl;'", "ASDFGHJKL:\""),
            ("zxcvbnm,./", "ZXCVBNM<>?"),
        ];
        let mut keys = 0;
        for (plain, shifted) in rows {
            assert_eq!(plain.chars().count(), shifted.chars().count());
            for (a, b) in plain.chars().zip(shifted.chars()) {
                let alone = Press::sign(a).unwrap().command();
                let name = alone.strip_prefix("sendkey ").unwrap();
                assert_eq!(
                    Press::sign(b).unwrap().command(),
                    format!("sendkey shift-{name}")
                );
                keys += 1;
            }
        }
        // With Space, which has no sign of its own with Shift, these are all.
        let with_signs = KEYS
            .iter()
            .filter(|key| matches!(key.types, Types::Sign(_, _)))
            .count();
        assert_eq!((keys, with_signs), (47, 48));
        assert_eq!(Press::sign(' ').unwrap().command(), "sendkey spc 20");
    }

    #[test]
    fn no_two_keys_have_one_name_or_one_number() {
        let names: BTreeSet<&str> = KEYS.iter().map(|key| key.name).collect();
        let numbers: BTreeSet<u8> = KEYS.iter().map(|key| key.usage).collect();
        assert_eq!((names.len(), numbers.len()), (KEYS.len(), KEYS.len()));
        // USB's numbers go by the alphabet, then 1 to 9 and 0, on the main part; on the pad, 1 to 9 and 0.
        let usage = |sign: char| Press::sign(sign).unwrap().usages()[0];
        for (at, letter) in ('a'..='z').enumerate() {
            assert_eq!(usize::from(usage(letter)), 0x04 + at);
        }
        for (at, digit) in "1234567890".chars().enumerate() {
            assert_eq!(usize::from(usage(digit)), 0x1E + at);
            let on_the_pad = Press::of(&format!("kp_{digit}")).unwrap().usages()[0];
            assert_eq!(usize::from(on_the_pad), 0x59 + at);
        }
        // The other signs have two rows of numbers of their own.
        for (first, signs) in [(0x2D, "-=[]\\"), (0x33, ";'`,./")] {
            for (at, sign) in signs.chars().enumerate() {
                assert_eq!(usize::from(usage(sign)), first + at, "{sign}");
            }
        }
    }

    #[test]
    fn a_press_is_written_as_qemu_takes_it() {
        let written = |press: Result<Press>| press.unwrap().command();
        // Each names its time, so that QEMU's own never counts.
        assert_eq!(written(Press::sign('a')), "sendkey a 20");
        assert_eq!(written(Press::sign('?')), "sendkey shift-slash 20");
        assert_eq!(written(Press::sign('\n')), "sendkey ret 20");
        assert_eq!(
            written(Press::of("ctrl-alt-delete")),
            "sendkey ctrl-alt-delete 20"
        );
        let held = Press::of("x").unwrap().held(Duration::from_secs(3));
        assert_eq!(written(held), "sendkey x 3000");
        assert!(Press::of("x").unwrap().held(Duration::ZERO).is_err());
        assert!(Press::of("shift-hash").is_err());
        assert!(Press::of("a-a").is_err());
        assert!(Press::of("").is_err());
        let hello: Vec<String> = Press::text("Hi 4\n")
            .unwrap()
            .iter()
            .map(Press::command)
            .collect();
        assert_eq!(
            hello,
            [
                "sendkey shift-h 20",
                "sendkey i 20",
                "sendkey spc 20",
                "sendkey 4 20",
                "sendkey ret 20"
            ]
        );
        // On the second line it's one key, held until it's let go.
        assert_eq!(written(Press::down("ctrl")), "down ctrl");
        assert_eq!(written(Press::up("ctrl")), "up ctrl");
        assert!(Press::down("ctrl-x").is_err());
        assert!(Press::down("hash").is_err());
        assert!(Press::down("x").unwrap().held(HELD).is_err());
    }

    #[test]
    fn keys_that_qemu_takes_are_counted() {
        let (folder, mut monitor, thread) = made_up("keys-taken", vec![Some(""), Some("")]);
        let mut typist = quick();
        for press in Press::text("aB").unwrap() {
            let taken = typist.press(&mut monitor, &press, || "begins: memory".to_owned());
            assert_eq!(taken, &Taken::Yes);
        }
        assert_eq!(
            typist.outcome().unwrap(),
            "2 key(s) typed through QEMU's control line"
        );
        let log = typist.log();
        let second = log.lines().nth(1).unwrap();
        assert!(second.contains(" s: sendkey shift-b 20: taken, answered at "));
        assert!(second.contains(" s; the record's last line before: \"begins: memory\""));
        drop(monitor);
        assert_eq!(
            thread.join().unwrap(),
            ["sendkey a 20", "sendkey shift-b 20"]
        );
        std::fs::remove_dir_all(folder).unwrap();
        // No key at all is no pass either.
        assert_eq!(quick().outcome().unwrap_err(), "no key was sent");
    }

    #[test]
    fn a_key_that_qemu_refuses_is_not_run_and_none_follows_it() {
        let (folder, mut monitor, thread) = made_up(
            "keys-refused",
            vec![Some(""), Some("Error: a made-up refusal of q\r\n")],
        );
        let mut typist = quick();
        for press in Press::text("aqz").unwrap() {
            typist.press(&mut monitor, &press, String::new);
        }
        let words = typist.outcome().unwrap_err();
        assert_eq!(
            words,
            "key 2 of 3: QEMU refused it; the keys after it were not sent"
        );
        assert_eq!(
            typist.sent()[1].taken,
            Taken::Refused("Error: a made-up refusal of q".to_owned())
        );
        assert_eq!(typist.sent()[2].taken, Taken::NotSent(2));
        drop(monitor);
        assert_eq!(thread.join().unwrap(), ["sendkey a 20", "sendkey q 20"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_monitor_that_does_not_answer_is_not_run_and_never_taken() {
        let (folder, mut monitor, thread) = made_up("keys-silent", vec![Some(""), None, Some("")]);
        let mut typist = quick();
        for press in Press::text("aqz").unwrap() {
            typist.press(&mut monitor, &press, String::new);
        }
        assert_eq!(
            typist.outcome().unwrap_err(),
            "key 2 of 3: QEMU gave no answer that can be read, so nobody knows whether it was pressed; \
             the keys after it were not sent"
        );
        assert!(matches!(&typist.sent()[1].taken, Taken::Unknown(why) if why.contains("in time")));
        assert_eq!(typist.sent()[2].taken, Taken::NotSent(2));
        drop(monitor);
        assert_eq!(thread.join().unwrap(), ["sendkey a 20", "sendkey q 20"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_first_keys_time_is_from_before_it_was_sent() {
        assert_eq!(quick().first_key(), None);
        // The first key gets no answer, so the tool waits for one as long as it may.
        let (folder, mut monitor, thread) = made_up("keys-first", vec![None, Some("")]);
        let begun = Instant::now();
        let mut typist = quick();
        let mut times = Vec::new();
        for press in Press::text("aq").unwrap() {
            typist.press(&mut monitor, &press, String::new);
            times.push(typist.first_key().unwrap());
        }
        assert!(times[0] >= begun);
        assert!(
            times[0].elapsed() >= typist.within,
            "its time is from after the answer"
        );
        assert_eq!(times[1], times[0], "another key's time");
        drop(monitor);
        assert_eq!(thread.join().unwrap(), ["sendkey a 20"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_held_key_gives_qemu_that_much_longer() {
        // QEMU 11.2.0 answers at once. Another version may do so only once the key is let go.
        let folder = crate::system::temporary("keys-held").unwrap();
        let socket = folder.join("m.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"(qemu) ").unwrap();
            let mut byte = [0u8; 1];
            while stream.read(&mut byte).unwrap() == 1 && byte[0] != b'\n' {}
            std::thread::sleep(Duration::from_millis(600));
            let said = format!("{}\r\n(qemu) ", repeated("sendkey x 500"));
            stream.write_all(said.as_bytes()).unwrap();
        });
        let mut monitor = Monitor::connect(&socket).unwrap();
        let press = Press::of("x")
            .unwrap()
            .held(Duration::from_millis(500))
            .unwrap();
        let mut typist = quick();
        assert_eq!(typist.press(&mut monitor, &press, String::new), &Taken::Yes);
        thread.join().unwrap();
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn no_key_goes_out_while_another_one_waits_in_the_queue() {
        // QEMU answers at once, and its queue is empty after twice the time and a little more.
        let held = Duration::from_millis(100);
        assert_eq!(queue_empties_after(held), Duration::from_millis(210));
        let (folder, mut monitor, thread) = made_up("keys-queue", vec![Some(""), Some("")]);
        let mut typist = quick();
        for name in ["x", "esc"] {
            let press = Press::of(name).unwrap().held(held).unwrap();
            typist.press(&mut monitor, &press, String::new);
            // After the last one too: what follows may go out on the second line.
            let sent = typist.sent.last().unwrap();
            assert!(typist.began.elapsed() >= sent.answered + queue_empties_after(held));
        }
        assert!(typist.sent[1].at >= typist.sent[0].answered + queue_empties_after(held));
        drop(monitor);
        thread.join().unwrap();
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// A typist with both lines to a made-up QEMU: its folders, and what came on the second line.
    fn with_both_lines(
        name: &str,
        first: Vec<Option<&'static str>>,
        second: Vec<Says>,
    ) -> (PathBuf, Monitor, Typist, Came) {
        let (folder, monitor, _) = made_up(name, first);
        let socket = folder.join("e.sock");
        let came = Came::default();
        made_up_line(&socket, FIRST, second, Came::clone(&came));
        let within = Duration::from_millis(400);
        let typist = Typist::new(Instant::now(), within, Some(socket));
        (folder, monitor, typist, came)
    }

    #[test]
    fn a_key_on_the_second_line_is_held_until_it_is_let_go() {
        let (folder, mut monitor, mut typist, came) =
            with_both_lines("keys-second", vec![Some("")], vec![YES]);
        let strokes = Stroke::all(vec![
            Press::of("a").unwrap(),
            Press::down("ctrl").unwrap(),
            Press::down("x").unwrap(),
            Press::up("x").unwrap(),
        ]);
        typist.strokes(&mut monitor, &strokes, String::new);
        assert_eq!(
            typist.outcome().unwrap(),
            "1 key(s) typed through QEMU's control line, and 3 times a key pressed or let go through its second \
             one"
        );
        assert_eq!(*came.lock().unwrap(), ["down ctrl", "down x", "up x"]);
        assert_eq!(typist.let_go(String::new), Ok(()));
        assert_eq!(came.lock().unwrap().last().unwrap(), "up ctrl");
        // It isn't one of the keys that were to be sent, and the log has it.
        assert_eq!(typist.sent().len(), 4);
        let log = typist.log();
        let lines: Vec<&str> = log.lines().collect();
        assert_eq!(lines.len(), 5);
        assert!(
            lines[1].starts_with("key 2 of 4, ") && lines[1].contains(" s: down ctrl: taken, ")
        );
        assert!(
            lines[4].starts_with("on the way out, ") && lines[4].contains(" s: up ctrl: taken, ")
        );
        // Nothing is left to let go, here or when it's dropped.
        assert_eq!(typist.let_go(String::new), Ok(()));
        drop(typist);
        assert_eq!(came.lock().unwrap().len(), 4);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_key_that_qemu_does_not_let_go_is_told_without_its_name() {
        let refusal = Says::This("{\"error\": {\"desc\": \"no key ctrl\"}}");
        let (folder, mut monitor, mut typist, came) =
            with_both_lines("keys-stuck", Vec::new(), vec![YES, refusal]);
        // The second key is refused, so the third is never sent. The first is still down.
        for name in ["ctrl", "alt", "x"] {
            typist.press(&mut monitor, &Press::down(name).unwrap(), String::new);
        }
        assert!(typist.outcome().unwrap_err().starts_with("key 2 of 3: "));
        assert_eq!(typist.sent()[2].taken, Taken::NotSent(2));
        let words = typist.let_go(String::new).unwrap_err();
        assert!(
            words.starts_with("1 of the 1 key(s) that this tool still held may be down"),
            "{words}"
        );
        assert!(!words.contains("ctrl"), "{words}");
        drop(typist);
        assert_eq!(*came.lock().unwrap(), ["down ctrl", "down alt", "up ctrl"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn qemus_real_answers_are_read_and_the_made_up_ones_have_their_form() {
        let lines: Vec<&str> = REAL.lines().filter(|line| !line.starts_with('#')).collect();
        assert_eq!(lines.len(), 6);
        for pair in lines.chunks(2) {
            let real = pair[1].replace("^[", "\u{1b}").replace("^M", "\r\n");
            assert_eq!(real, format!("{}\r\n", repeated(pair[0])));
            assert_eq!(judged(pair[0], &real), Taken::Yes);
            assert_ne!(judged("sendkey q 1", &real), Taken::Yes);
        }
    }

    #[test]
    fn an_answer_that_is_not_to_this_command_is_not_known() {
        let taken = |said: &str| judged("sendkey a", said);
        assert_eq!(taken(&format!("{}\r\n", repeated("sendkey a"))), Taken::Yes);
        for said in [
            String::new(),
            "\r\n".to_owned(),
            format!("{}\r\n", repeated("sendkey b")),
            format!("{}\r\n", repeated("sendkey a").replace("[K", "[J")),
        ] {
            assert!(matches!(taken(&said), Taken::Unknown(_)), "{said:?}");
        }
    }

    #[test]
    fn a_repeated_line_is_read_as_a_terminal_shows_it() {
        let read = |line: &str| shown(line).unwrap();
        assert_eq!(read("abc\u{1b}[2D\u{1b}[Kx"), "ax");
        assert_eq!(read("ab\rx"), "xb");
        // Nothing is guessed: another code, a sign that a terminal doesn't show, and half a code.
        for line in ["a\u{1b}c", "a\u{1b}[2J", "a\u{7}", "a\u{1b}[2"] {
            assert_eq!(shown(line), None, "{line:?}");
        }
    }

    // Two tests, so that each of the two codes for a step back is shown by itself.
    #[test]
    fn one_step_back_at_a_lines_beginning_stays_there() {
        assert_eq!(shown("\u{1b}[Dx").as_deref(), Some("x"));
        // The next letter goes into the first place, and what stands behind it stays.
        assert_eq!(shown("ab\r\u{1b}[Dx").as_deref(), Some("xb"));
    }

    #[test]
    fn more_steps_back_than_letters_end_at_the_lines_beginning() {
        assert_eq!(shown("a\u{1b}[5Dx").as_deref(), Some("x"));
        assert_eq!(shown("ab\u{1b}[5Dx").as_deref(), Some("xb"));
    }

    #[test]
    fn a_result_never_names_a_key() {
        let mut typist = quick();
        for (command, taken) in [
            ("sendkey q", Taken::Yes),
            ("sendkey w", Taken::Refused("no key w".to_owned())),
        ] {
            typist.sent.push(Sent {
                at: Duration::ZERO,
                answered: Duration::ZERO,
                command: command.to_owned(),
                taken,
                before: String::new(),
                after: String::new(),
            });
            let (Ok(words) | Err(words)) = typist.outcome();
            assert!(
                !words.contains("sendkey") && !words.contains("no key w"),
                "{words}"
            );
        }
        assert!(typist.log().contains("sendkey w: refused: \"no key w\""));
    }

    #[test]
    fn a_stroke_waits_from_the_answer_before_it() {
        let late = Duration::from_millis(60);
        let press = || Press::of("esc").unwrap();
        // The first answer never comes in the second case, so no key follows it.
        for (name, first) in [("keys-strokes", Some("")), ("keys-strokes-lost", None)] {
            let (folder, mut monitor, thread) = made_up(name, vec![first, Some("")]);
            let mut typist = quick();
            let strokes = [
                Stroke {
                    press: press(),
                    after: Duration::ZERO,
                },
                Stroke {
                    press: press(),
                    after: late,
                },
            ];
            typist.strokes(&mut monitor, &strokes, String::new);
            let [one, two] = typist.sent() else {
                panic!("{:?}", typist.sent());
            };
            assert!(one.answered >= one.at);
            assert!(two.at >= one.answered + late, "it did not wait");
            if first.is_some() {
                assert!(two.taken == Taken::Yes && two.answered > two.at);
            } else {
                // The wait for the answer is in its time, and a key that was never sent has none.
                assert!(one.answered >= one.at + typist.within);
                assert_eq!((&two.taken, two.answered), (&Taken::NotSent(1), two.at));
            }
            drop(monitor);
            thread.join().unwrap();
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn the_key_log_is_never_written_into_the_packages_folder() {
        let folder = crate::system::temporary("keys-log").unwrap();
        let package = folder.join("package");
        std::fs::create_dir_all(package.join("run")).unwrap();
        // By a link too, and by a way through another folder.
        std::os::unix::fs::symlink(package.join("run"), folder.join("link")).unwrap();
        for file in [
            package.join("keys.txt"),
            package.join("run/keys.txt"),
            folder.join("link/keys.txt"),
        ] {
            assert!(quick().write_log(&file, &package).is_err());
            assert!(!file.exists());
        }
        let own = folder.join("keys.txt");
        quick().write_log(&own, &package).unwrap();
        assert!(own.exists());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
