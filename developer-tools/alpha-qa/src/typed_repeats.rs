//! A key held down so that it repeats: Backspace for J5, Esc for J9, and a digit of the number pad for J26 (d)
//! (TASKS items 258, 425 and 444).
//!
//! A keyboard sends the code of a held key again and again, and the kernel then tells the program that the key is
//! still down (ADR-0022, I5). QEMU repeats no key that this tool holds, by either of its control lines. So the tool
//! sends the further presses itself, on the second one ([`crate::events`]). QEMU 11.2.0 passed all of them on to
//! its keyboard, by its own trace.
//!
//! **The published program can't show that they were repeats.** It would look the same if the kernel had given it
//! 21 new presses. The test twin does the same steps, and its strip tells the two apart. It has only the last
//! event of each picture, so it's read while the key is down: after the last repeat, and before the release.
//!
//! **How the strip is read from a picture comes with the twin itself,** and so does comparing its pages without
//! the strip.

use std::time::Duration;

use crate::Result;
use crate::keys::{Press, Sent, Stroke, Taken};
use crate::ppm::Image;
use crate::report::Outcome;
use crate::typed_held::both;
use crate::typed_search::Word;
use crate::typed_start::{Lines, Part, Stop, Typed};
use crate::typed_twin::{COUNTS_FROM, ESC, Event, Strip, after_the_question};

/// How long the key is down before it repeats for the first time.
const REPEATS_AFTER: Duration = Duration::from_millis(500);
/// How long after one repeat the next one comes.
const APART: Duration = Duration::from_millis(33);
/// The first press and its twenty repeats.
const PRESSES: u16 = 21;
/// How many letters stand on the page before the ones that a held Backspace takes away.
const LEFT: usize = 9;
/// What the row says of the package's page if no repeat came on the twin.
const COUNT_THEM: &str = ". Somebody has to count the letters on that page: if just one of the 30 is gone, that \
                          fits a press without repeats. Any other number is a failure of the program";

/// The key `name` pressed on QEMU's second line and repeated, without a release.
pub fn repeating(name: &str) -> Result<Part> {
    let strokes = (0..PRESSES).map(|number| -> Result<Stroke> {
        Ok(Stroke {
            press: Press::down(name)?,
            after: match number {
                0 => Duration::ZERO,
                1 => REPEATS_AFTER,
                _ => APART,
            },
        })
    });
    Ok(Part::Keys(strokes.collect::<Result<_>>()?))
}

/// The key that is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeated {
    /// Backspace, with letters on the page (J5).
    Backspace,
    /// Esc, with a word on the page (J9).
    Esc,
    /// The 7 of the number pad, with Num Lock off (J26 (d)).
    PadDigit,
}

impl Repeated {
    /// QEMU's name for it.
    fn key(self) -> &'static str {
        match self {
            Self::Backspace => "backspace",
            Self::Esc => "esc",
            Self::PadDigit => "kp_7",
        }
    }

    /// Its number on the keyboard page of the USB HID Usage Tables.
    fn usage(self) -> u8 {
        match self {
            Self::Backspace => 0x2A,
            Self::Esc => ESC,
            Self::PadDigit => 0x5F,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Backspace => "Backspace",
            Self::Esc => "Esc",
            Self::PadDigit => "the number pad's 7",
        }
    }

    /// The start's steps, for the package and for the twin alike. Each has the key and its repeats, a page that
    /// comes and stands while the key is down, the release, and 2 s in which that page has to stay.
    ///
    /// - Backspace: nine letters, and a page with them. 21 more, and a page with all 30. Then the held key, which
    ///   has to bring back the page with the nine. At the end the window is closed.
    /// - Esc: `word`, and a page with it. Then the held key, and the question. At the end Esc once more, and the
    ///   program ends by itself.
    /// - The number pad: Num Lock, which has to change nothing. Then the held key, and the line on the number pad.
    ///   At the end the window is closed.
    pub fn start(self, lines: Lines, word: &Word) -> Result<Typed> {
        let release = Part::Keys(Stroke::all(vec![Press::up(self.key())?]));
        let held = [
            repeating(self.key())?,
            Part::NewPage,
            release,
            Part::SamePage,
        ];
        let mut parts = Vec::new();
        match self {
            Self::Backspace => {
                let letters = word.text().chars().chain(std::iter::repeat('x'));
                let letters: String = letters.take(LEFT + usize::from(PRESSES)).collect();
                let (left, gone) = letters.split_at(LEFT);
                for text in [left, gone] {
                    parts.push(Part::Keys(Stroke::all(Press::text(text)?)));
                    parts.push(Part::NewPage);
                }
                parts.extend(held);
            }
            Self::Esc => {
                parts.push(Part::Keys(Stroke::all(Press::text(word.text())?)));
                parts.push(Part::NewPage);
                parts.extend(held);
                parts.push(Part::Keys(Stroke::all(vec![Press::of("esc")?])));
                parts.extend([Part::Ended, Part::OwnPage]);
            }
            Self::PadDigit => {
                parts.push(Part::Keys(Stroke::all(vec![Press::of("num_lock")?])));
                parts.push(Part::SamePage);
                parts.extend(held);
            }
        }
        Ok(Typed { lines, parts })
    }

    /// What the package's own start says. A pass here isn't one yet.
    fn in_the_package(self, went: &Went) -> (Outcome, String) {
        let name = self.name();
        match went {
            Went::Through => {
                let words = match self {
                    Self::Backspace => format!(
                        "{PRESSES} letters went while {name} was held, and none after it was let go"
                    ),
                    Self::Esc => format!(
                        "a page stood while {name} was held and after it was let go, and the next Esc ended the \
                         program"
                    ),
                    Self::PadDigit => {
                        format!("a page stood while {name} was held, and after it was let go")
                    }
                };
                (Outcome::Passed, words)
            }
            Went::Ended => (Outcome::Failed, self.ended()),
            Went::OtherLetters => (Outcome::Failed, self.other_letters()),
            Went::Wrong(why) => (Outcome::Failed, why.clone()),
            Went::NotThere(why) => (Outcome::NotRun, why.clone()),
        }
    }

    fn ended(self) -> String {
        format!(
            "the program ended while {} was held, or as it was let go",
            self.name()
        )
    }

    fn other_letters(self) -> String {
        format!(
            "{} was held, and other letters were left than the first {LEFT}",
            self.name()
        )
    }

    /// Whether the twin's strip shows one press alone, so that no repeat came.
    fn no_repeat_came(self, twin: &Twin) -> bool {
        !twin.lost()
            && (twin.new_events(), twin.held.key, twin.held.event)
                == (1, self.usage(), Event::Pressed)
    }

    /// What the twin's start says. New presses in place of repeats are the kernel's fault, and an end under the
    /// held key is the program's, whatever else came. For everything else the strips come first: what the program
    /// did counts only if they show the repeats.
    fn on_the_twin(self, twin: &Twin) -> (Outcome, String) {
        let name = self.name();
        let failed = |words: String| (Outcome::Failed, words);
        let not_run = |words: String| (Outcome::NotRun, words);

        let (new, last) = (twin.new_events(), (twin.held.key, twin.held.event));
        if new > 1 && last == (self.usage(), Event::Pressed) && !twin.lost() {
            return failed(format!(
                "the kernel took a repeat of {name} for a new press: {new} new events, the last one a press"
            ));
        }
        match &twin.went {
            Went::NotThere(why) => return not_run(why.clone()),
            Went::Ended => return failed(self.ended()),
            Went::Through | Went::OtherLetters | Went::Wrong(_) => {}
        }
        if twin.lost() {
            return not_run("keys were lost".to_owned());
        }
        if self.no_repeat_came(twin) {
            return not_run(format!("{name} was held, and no repeat came"));
        }
        if (new, last) != (PRESSES, (self.usage(), Event::Held)) {
            return not_run(format!(
                "the strip does not show {name} held with its {} repeats: {new} new events",
                PRESSES - 1
            ));
        }
        if self == Self::Esc {
            let Some(asked) = twin.held.asked else {
                return failed("no question stood while Esc was held".to_owned());
            };
            let since = after_the_question(twin.held.at, asked);
            if since < COUNTS_FROM {
                return not_run(format!(
                    "the last repeat came {since} microseconds after the question was drawn, too early to end the \
                     program"
                ));
            }
        }
        match &twin.went {
            Went::OtherLetters => return failed(self.other_letters()),
            Went::Wrong(why) => return failed(why.clone()),
            _ => {}
        }
        let more = twin.released.count.wrapping_sub(twin.held.count);
        let last = (twin.released.key, twin.released.event);
        if twin.released.lost || (more, last) != (1, (self.usage(), Event::Released)) {
            return not_run(format!(
                "the strip does not show {name} let go once: {more} new events"
            ));
        }
        (
            Outcome::Passed,
            format!(
                "the same. The kernel gave one press, {} repeats and one release, and no key was lost",
                PRESSES - 1
            ),
        )
    }
}

/// How far one start came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Went {
    /// Through all its steps.
    Through,
    /// The program ended before the key had been let go for 2 s.
    Ended,
    /// Backspace took more letters or fewer than were sent for, or others.
    OtherLetters,
    /// It did something else that it must not: what.
    Wrong(String),
    /// Something else stopped it: what.
    NotThere(String),
}

impl Went {
    /// By the start's keys, by why it stopped, if it did, and by the `pages` that stood. The twin's pages are
    /// given without their strips, since those change with each key.
    #[must_use]
    pub fn of(key: Repeated, sent: &[Sent], stop: Option<&Stop>, pages: &[Image]) -> Self {
        let times = |way: &str| {
            let command = format!("{way} {}", key.key());
            sent.iter()
                .filter(|sent| sent.taken == Taken::Yes && sent.command == command)
                .count()
        };
        let wrong = |words: &str| Self::Wrong(words.to_owned());
        let other_keys = || "other keys were sent than this test needs".to_owned();
        if times("down") != usize::from(PRESSES) {
            return Self::NotThere(stop.map_or_else(other_keys, ToString::to_string));
        }
        match (stop, times("up")) {
            (Some(Stop::Ended), _) => Self::Ended,
            (Some(Stop::NoNewPage), 0) => wrong("no other page stood while the key was held"),
            (Some(Stop::Changed), 1) => wrong("the page changed after the key was let go"),
            (Some(Stop::NoEnd(_)), 1) => wrong("the next Esc did not end the program"),
            (Some(why), _) => Self::NotThere(why.to_string()),
            // Before any key, with the nine letters, with all 30, and with the key held.
            (None, 1) if key == Repeated::Backspace => match pages {
                [_, left, _, held] if left == held => Self::Through,
                [_, _, _, _] => Self::OtherLetters,
                _ => Self::NotThere("its pages were not kept".to_owned()),
            },
            (None, 1) => Self::Through,
            (None, _) => Self::NotThere(other_keys()),
        }
    }
}

/// What the test twin showed in its start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Twin {
    /// How far it came.
    pub went: Went,
    /// Its strip before the key was pressed.
    pub before: Strip,
    /// Its strip on the page that stood while the key was held, or its last one if none did.
    pub held: Strip,
    /// Its strip two seconds after the release, or its last one.
    pub released: Strip,
}

impl Twin {
    /// How many key events came while the key was down.
    fn new_events(&self) -> u16 {
        self.held.count.wrapping_sub(self.before.count)
    }

    /// Whether keys were lost before the key was let go.
    fn lost(&self) -> bool {
        self.before.lost || self.held.lost
    }
}

/// The held key's part of J5, J9 or J26 (d), by the package's start and the twin's. `Err` says why the twin's
/// strip could not be read.
///
/// **It has passed only if both show it.** New presses on the twin in place of repeats have failed. That is a fault
/// of the kernel, and the words say so.
///
/// **One press alone on the twin is "not run":** no repeat came. If other letters are left in the package then, the
/// repeats may not have come there either, and one letter is gone in place of 21. This tool doesn't count them, so
/// the words ask somebody to do it. In every other case other letters are a failure.
///
/// **The number pad's row is for a person at best.** Neither the strip nor the steps say what the page says.
#[must_use]
pub fn held_key(
    key: Repeated,
    package: &Went,
    twin: std::result::Result<&Twin, &str>,
) -> (Outcome, String) {
    let mut in_the_package = key.in_the_package(package);
    let on_the_twin = match twin {
        Ok(twin) => {
            if *package == Went::OtherLetters && key.no_repeat_came(twin) {
                in_the_package.0 = Outcome::NotRun;
                in_the_package.1.push_str(COUNT_THEM);
            }
            key.on_the_twin(twin)
        }
        Err(why) => (
            Outcome::NotRun,
            format!("its strip could not be read: {why}"),
        ),
    };
    match both("second control line", in_the_package, on_the_twin) {
        (Outcome::Passed, words) if key == Repeated::PadDigit => (
            Outcome::ForAPerson,
            format!(
                "{words}. Somebody has to read on the page that the number pad is off, and that no digit stands \
                 on it"
            ),
        ),
        row => row,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_search::WORDS;
    use crate::typed_start::LINES;
    use crate::typed_start::tests::{Shown, Whole, whole_start};

    const KEYS: [Repeated; 3] = [Repeated::Backspace, Repeated::Esc, Repeated::PadDigit];

    /// The key before was let go. The count and the time are both about to start again.
    const BEFORE: Strip = Strip {
        count: 65_530,
        key: 0x1B,
        event: Event::Released,
        down: 0,
        lost: false,
        at: u32::MAX - 1_000_000,
        asked: None,
    };

    /// A start of the twin in which `key` was pressed, repeated and let go as it should be. Esc's last repeat came
    /// at the first moment that counts.
    fn good(key: Repeated) -> Twin {
        let held = Strip {
            count: 15,
            key: key.usage(),
            event: Event::Held,
            at: 200_000,
            asked: (key == Repeated::Esc).then_some(u32::MAX - 99_999),
            ..BEFORE
        };
        Twin {
            went: Went::Through,
            before: BEFORE,
            held,
            released: Strip {
                count: 16,
                event: Event::Released,
                at: 1_300_000,
                ..held
            },
        }
    }

    /// A change to what the good twin showed.
    type Change = fn(&mut Twin);

    /// The row with a package that did all it should, and the good twin with something changed.
    fn row(key: Repeated, change: Change) -> (Outcome, String) {
        let mut twin = good(key);
        change(&mut twin);
        held_key(key, &Went::Through, Ok(&twin))
    }

    /// One press, and no repeat.
    fn one_press(twin: &mut Twin) {
        twin.held.count = 65_531;
        twin.held.event = Event::Pressed;
    }

    fn steps(key: Repeated) -> Typed {
        key.start(LINES, &Word::new(WORDS[0]).unwrap()).unwrap()
    }

    #[test]
    fn the_key_is_pressed_once_and_repeated_twenty_times() {
        let keys = |part: &Part| -> Vec<(String, u128)> {
            match part {
                Part::Keys(strokes) => strokes
                    .iter()
                    .map(|stroke| (stroke.press.command(), stroke.after.as_millis()))
                    .collect(),
                _ => Vec::new(),
            }
        };
        for key in KEYS {
            assert_eq!(Press::of(key.key()).unwrap().usages(), [key.usage()]);
            let typed = steps(key);
            assert!(typed.holds_a_key());
            let down = format!("down {}", key.key());
            let mut wanted = vec![(down.clone(), 0), (down.clone(), 500)];
            wanted.resize(21, (down, 33));
            let at = typed.parts.iter().position(|part| keys(part) == wanted);
            let at = at.expect("no part has the press and its repeats");
            assert_eq!(typed.parts[at + 1], Part::NewPage);
            let up = format!("up {}", key.key());
            assert_eq!(keys(&typed.parts[at + 2]), [(up, 0)]);
            assert_eq!(typed.parts[at + 3], Part::SamePage);

            let rest = &typed.parts[at + 4..];
            let first = keys(&typed.parts[0]);
            match key {
                Repeated::Backspace => {
                    let second = keys(&typed.parts[2]);
                    assert_eq!((at, first.len(), second.len()), (4, 9, 21));
                    assert_eq!(typed.parts[1], Part::NewPage);
                    assert_eq!(typed.parts[3], Part::NewPage);
                    assert!(rest.is_empty());
                }
                Repeated::Esc => {
                    assert_eq!((at, first.len()), (2, 12));
                    assert_eq!(typed.parts[1], Part::NewPage);
                    assert_eq!(keys(&rest[0]), [("sendkey esc 20".to_owned(), 0)]);
                    assert_eq!(rest[1..], [Part::Ended, Part::OwnPage]);
                }
                Repeated::PadDigit => {
                    assert_eq!(at, 2);
                    assert_eq!(first, [("sendkey num_lock 20".to_owned(), 0)]);
                    assert_eq!(typed.parts[1], Part::SamePage);
                    assert!(rest.is_empty());
                }
            }
        }
    }

    #[test]
    fn a_repeat_passes_only_if_both_show_it() {
        for key in KEYS {
            let (outcome, words) = row(key, |_| {});
            // Nobody has read the page with the line on the number pad.
            let wanted = match key {
                Repeated::PadDigit => Outcome::ForAPerson,
                _ => Outcome::Passed,
            };
            assert_eq!(outcome, wanted, "{words}");
            let line = "by QEMU's second control line, in the package: ";
            assert!(words.starts_with(line), "{words}");
            for (went, wanted) in [
                (Went::Ended, Outcome::Failed),
                (Went::OtherLetters, Outcome::Failed),
                (Went::Wrong("wrong".to_owned()), Outcome::Failed),
                (Went::NotThere("cut".to_owned()), Outcome::NotRun),
            ] {
                let (outcome, words) = held_key(key, &went, Ok(&good(key)));
                assert_eq!(outcome, wanted, "{words}");
            }
            let (outcome, words) = held_key(key, &Went::Through, Err("its check sum is wrong"));
            assert_eq!(outcome, Outcome::NotRun);
            assert!(words.ends_with("its check sum is wrong"), "{words}");
        }
        // The strips of one key say nothing about another.
        let other = held_key(
            Repeated::Backspace,
            &Went::Through,
            Ok(&good(Repeated::Esc)),
        );
        assert_eq!(other.0, Outcome::NotRun, "{}", other.1);
    }

    #[test]
    fn a_package_with_other_letters_has_failed_unless_no_repeat_came() {
        let changes: [(Change, Outcome); 5] = [
            (|_| {}, Outcome::Failed),
            (one_press, Outcome::NotRun),
            // Keys were lost, or the strip shows something else, so it doesn't say that no repeat came.
            (
                |twin| {
                    one_press(twin);
                    twin.held.lost = true;
                },
                Outcome::Failed,
            ),
            (|twin| twin.held.count = 14, Outcome::Failed),
            // The program ended on the twin.
            (
                |twin| {
                    one_press(twin);
                    twin.went = Went::Ended;
                },
                Outcome::Failed,
            ),
        ];
        let key = Repeated::Backspace;
        for (number, (change, wanted)) in changes.into_iter().enumerate() {
            let mut twin = good(key);
            change(&mut twin);
            let (outcome, words) = held_key(key, &Went::OtherLetters, Ok(&twin));
            assert_eq!(outcome, wanted, "change {number}: {words}");
            // Nobody explains the package's page on this tool's word alone, also if the twin's end fails the row.
            let to_do = "Somebody has to count the letters on that page: if just one of the 30 is gone, \
                         that fits a press without repeats. Any other number is a failure of the program";
            let asks = words.contains(to_do);
            assert_eq!(asks, matches!(number, 1 | 4), "change {number}: {words}");
        }
        let unread = held_key(key, &Went::OtherLetters, Err("no strip"));
        assert_eq!(unread.0, Outcome::Failed, "{}", unread.1);
        // Every other fault of the package stays one, with one press alone too.
        let mut twin = good(key);
        one_press(&mut twin);
        for went in [Went::Ended, Went::Wrong("wrong".to_owned())] {
            let (outcome, words) = held_key(key, &went, Ok(&twin));
            assert_eq!(outcome, Outcome::Failed, "{words}");
        }
    }

    #[test]
    fn strips_that_do_not_show_the_repeats_are_not_run() {
        let changes: [Change; 11] = [
            // 0 to 2: keys were lost before the key, while it was held, or as it was let go.
            |twin| twin.before.lost = true,
            |twin| twin.held.lost = true,
            |twin| twin.released.lost = true,
            // 3: one press alone.
            one_press,
            // 4 and 5: one repeat is missing, or one is too many.
            |twin| (twin.held.count, twin.released.count) = (14, 15),
            |twin| (twin.held.count, twin.released.count) = (16, 17),
            // 6: the key was up while it should have been held.
            |twin| twin.held.event = Event::Released,
            // 7 to 9: the release didn't come, or another key's did, or more than one event.
            |twin| twin.released = twin.held,
            |twin| twin.released.key = 0x1B,
            |twin| twin.released.count = 17,
            // 10: something else stopped the start.
            |twin| twin.went = Went::NotThere("cut".to_owned()),
        ];
        for key in KEYS {
            for (number, change) in changes.into_iter().enumerate() {
                let (outcome, words) = row(key, change);
                assert_eq!(outcome, Outcome::NotRun, "change {number}: {words}");
                let alone = words.contains("was held, and no repeat came");
                assert_eq!(alone, number == 3, "change {number}: {words}");
            }
        }
        // The question had stood for less than 300 ms at the last repeat.
        let early = row(Repeated::Esc, |twin| twin.held.at = 199_999);
        assert_eq!(early.0, Outcome::NotRun, "{}", early.1);
        // Lost keys can make a press out of a repeat, so they don't show the kernel's fault.
        let lost = row(Repeated::Esc, |twin| {
            twin.held.event = Event::Pressed;
            twin.held.lost = true;
        });
        assert_eq!(lost.0, Outcome::NotRun, "{}", lost.1);
    }

    #[test]
    fn a_fault_under_a_repeating_key_is_a_failure() {
        let changes: [Change; 6] = [
            // 0 to 2: the kernel gave new presses: 21 of them, two, or as many in a start that was cut.
            |twin| twin.held.event = Event::Pressed,
            |twin| {
                twin.held.event = Event::Pressed;
                twin.held.count = 65_532;
            },
            |twin| {
                twin.held.event = Event::Pressed;
                twin.went = Went::NotThere("cut".to_owned());
            },
            // 3 and 4: the repeats came, and the program did something wrong.
            |twin| twin.went = Went::OtherLetters,
            |twin| twin.went = Went::Wrong("wrong".to_owned()),
            // 5: it ended, and its last strip shows the first press.
            |twin| {
                one_press(twin);
                twin.went = Went::Ended;
            },
        ];
        for key in KEYS {
            for (number, change) in changes.into_iter().enumerate() {
                let (outcome, words) = row(key, change);
                assert_eq!(outcome, Outcome::Failed, "change {number}: {words}");
                let kernel = words.contains("the kernel took a repeat");
                assert_eq!(kernel, number < 3, "change {number}: {words}");
            }
        }
        // A held Esc has to bring the question. The other two bring none.
        let silent = row(Repeated::Esc, |twin| twin.held.asked = None);
        assert_eq!(silent.0, Outcome::Failed, "{}", silent.1);
    }

    fn sent(command: String) -> Sent {
        Sent {
            at: Duration::ZERO,
            answered: Duration::ZERO,
            command,
            taken: Taken::Yes,
            before: String::new(),
            after: String::new(),
        }
    }

    /// The key's press, its repeats and its release, all taken.
    fn all_sent(key: Repeated) -> Vec<Sent> {
        let mut keys = vec![sent(format!("down {}", key.key())); 21];
        keys.push(sent(format!("up {}", key.key())));
        keys
    }

    fn page(colour: u8) -> Image {
        Image::filled(4, 3, [colour; 3])
    }

    #[test]
    fn a_start_with_repeats_is_told_by_its_keys_and_by_why_it_stopped() {
        let pages = [page(0), page(1), page(2), page(1)];
        for key in KEYS {
            let mut keys = all_sent(key);
            let went =
                |number: usize, stop: Option<&Stop>| Went::of(key, &keys[..number], stop, &pages);
            assert_eq!(went(22, None), Went::Through);
            assert_eq!(went(21, Some(&Stop::Ended)), Went::Ended);
            assert_eq!(went(22, Some(&Stop::Ended)), Went::Ended);
            for (number, stop) in [
                (21, Stop::NoNewPage),
                (22, Stop::Changed),
                (22, Stop::NoEnd("ended")),
            ] {
                let went = went(number, Some(&stop));
                assert!(matches!(went, Went::Wrong(_)), "{stop:?}: {went:?}");
            }
            // A key is missing, or the start was cut, or it stopped before the key.
            for (number, stop) in [
                (21, None),
                (20, Some(Stop::NoNewPage)),
                (22, Some(Stop::Cut)),
                (0, Some(Stop::Ended)),
                (0, Some(Stop::Changed)),
            ] {
                let went = went(number, stop.as_ref());
                assert!(matches!(went, Went::NotThere(_)), "{stop:?}: {went:?}");
            }
            keys[7].taken = Taken::Refused("no".to_owned());
            let refused = Went::of(key, &keys, None, &pages);
            assert!(matches!(refused, Went::NotThere(_)), "{refused:?}");
        }
    }

    #[test]
    fn a_held_backspace_has_to_bring_back_the_page_with_the_nine_letters() {
        let key = Repeated::Backspace;
        let keys = all_sent(key);
        let went = |pages: &[Image]| Went::of(key, &keys, None, pages);
        let pages = [page(0), page(1), page(2), page(3)];
        assert_eq!(went(&pages), Went::OtherLetters);
        assert!(matches!(went(&pages[..3]), Went::NotThere(_)));
    }

    /// A whole start with a made-up QEMU: how far it came, the keys, and what came to QEMU.
    fn whole(
        name: &str,
        key: Repeated,
        shown: fn(&[String]) -> Shown,
    ) -> (Went, Vec<Sent>, Vec<String>) {
        let limit = Duration::from_secs(60);
        let begins = Duration::from_millis(1_200);
        let Whole {
            top, seen, came, ..
        } = whole_start(name, steps(key), limit, begins, shown);
        std::fs::remove_dir_all(top).unwrap();
        let gave = seen.typed.unwrap();
        let sent = gave.typist.sent().to_vec();
        let went = Went::of(key, &sent, gave.stop.as_ref(), &gave.pages);
        (went, sent, came)
    }

    #[test]
    fn a_held_backspace_goes_its_whole_way_through_the_watch() {
        let (went, sent, came) = whole("repeats-whole", Repeated::Backspace, |keys| {
            Shown::Page(match keys.len() {
                9 | 51 | 52 => "1",
                30 => "6",
                // A look between two keys that belong together.
                _ => "7",
            })
        });
        assert_eq!(went, Went::Through);
        assert_eq!(came[30..51], ["down backspace"; 21]);
        assert_eq!(came[51..], ["up backspace", "quit"]);
        // No press came sooner than it should. On a busy computer one can come later.
        let gaps: Vec<Duration> = sent[30..51]
            .windows(2)
            .map(|two| two[1].at.saturating_sub(two[0].answered))
            .collect();
        assert!(gaps[0] >= REPEATS_AFTER, "{gaps:?}");
        assert!(gaps[1..].iter().all(|gap| *gap >= APART), "{gaps:?}");
    }

    #[test]
    fn a_program_that_ends_under_a_held_esc_is_seen_and_the_key_is_let_go() {
        // It takes a repeat for the second Esc.
        let (went, _, came) = whole("repeats-ended", Repeated::Esc, |keys| match keys.len() {
            12 => Shown::Page("1"),
            13.. => Shown::End,
            _ => Shown::Page("7"),
        });
        assert_eq!(went, Went::Ended);
        assert_eq!(came[12..33], ["down esc"; 21]);
        assert_eq!(came[33..], ["up esc", "quit"]);
    }
}
