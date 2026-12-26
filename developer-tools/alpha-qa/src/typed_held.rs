//! J22 (c): with words on the page, Esc and Esc again end the program though Control or the left Alt key is
//! stuck down (TASKS items 258, 425 and 444).
//!
//! The tool presses the key and doesn't let it go. Then it types a letter, which has to type nothing, and presses
//! Esc twice. **The published program can't pass this by itself.** A letter that is missing on its page looks the
//! same whether the key was held or the letter never came. The test twin does the same steps at the same pace, and
//! its strip tells the two apart.
//!
//! **From the stuck key on, each key goes out on QEMU's second control line,** since `sendkey` lets no key through
//! while it holds one ([`crate::events`]). The word before that is typed as in every other typed start. The stuck
//! key is let go once the start is over, however far it came, and never as one of the steps.
//!
//! **How the strip is read from a picture comes with the twin itself.** Its strip changes with each key, so the
//! twin's pages have to be compared without it.

use std::time::Duration;

use crate::Result;
use crate::keys::{Press, Sent, Stroke, Taken};
use crate::report::Outcome;
use crate::typed_search::Word;
use crate::typed_start::{Lines, Part, Stop, Typed};
use crate::typed_twin::{COUNTS_FROM, ESC, Event, Strip, after_the_question};

/// The letter that is typed while the key is down, `x`, by its number on the keyboard page of the USB HID Usage
/// Tables.
const LETTER: u8 = 0x1B;
/// The same key by QEMU's name.
const LETTER_KEY: &str = "x";
/// How long the stuck key is down before the letter comes, and how long the letter and each Esc are held.
const APART: Duration = Duration::from_millis(100);

/// The key that is stuck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stuck {
    /// Control, on the left.
    Control,
    /// The left Alt key. The right one types characters on some layouts.
    LeftAlt,
}

impl Stuck {
    /// QEMU's name for it.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Control => "ctrl",
            Self::LeftAlt => "alt",
        }
    }

    /// Its bit among the modifier keys that the strip shows.
    fn bit(self) -> u8 {
        match self {
            Self::Control => 1 << 0,
            Self::LeftAlt => 1 << 2,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Control => "Control",
            Self::LeftAlt => "the left Alt key",
        }
    }

    /// The start's steps, for the package and for the twin alike:
    ///
    /// 1. `word` and an `x`, and a page with both. So it's shown that `x` types a letter here.
    /// 2. The key goes down and stays down, and `x` comes again. The page has to stay as it was for 2 s.
    /// 3. Esc, and the question. Once that has stood for a second, Esc again, and the program ends by itself.
    pub fn start(self, lines: Lines, word: &Word) -> Result<Typed> {
        let at_once = |press| Stroke {
            press,
            after: Duration::ZERO,
        };
        let then = |press| Stroke {
            press,
            after: APART,
        };
        let mut text = Press::text(word.text())?;
        text.push(Press::of(LETTER_KEY)?);
        let esc = || -> Result<Part> {
            Ok(Part::Keys(vec![
                at_once(Press::down("esc")?),
                then(Press::up("esc")?),
            ]))
        };
        Ok(Typed {
            lines,
            parts: vec![
                Part::Keys(Stroke::all(text)),
                Part::NewPage,
                Part::Keys(vec![
                    at_once(Press::down(self.key())?),
                    then(Press::down(LETTER_KEY)?),
                    then(Press::up(LETTER_KEY)?),
                ]),
                Part::SamePage,
                esc()?,
                Part::NewPage,
                esc()?,
                Part::Ended,
                Part::OwnPage,
            ],
        })
    }
}

/// How far one start came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Went {
    /// The program ended by itself after the second Esc. The time is from right before the stuck key was
    /// pressed until QEMU had answered to that Esc.
    Ended(Duration),
    /// The question stood, and the program did not end after the second Esc.
    WentOn,
    /// No question stood after the first Esc.
    NoQuestion,
    /// The page changed after the letter that had to type nothing.
    Changed,
    /// Something else stopped it: what.
    NotThere(String),
}

impl Went {
    /// By the start's keys and by why it stopped, if it did. Only a press on QEMU's second line counts, since
    /// `sendkey` would have let the stuck key go before the next one came.
    #[must_use]
    pub fn of(stuck: Stuck, sent: &[Sent], stop: Option<&Stop>) -> Self {
        let pressed = |name: &str| -> Vec<&Sent> {
            let press = format!("down {name}");
            sent.iter()
                .filter(|sent| sent.taken == Taken::Yes && sent.command == press)
                .collect()
        };
        let (stuck, esc) = (pressed(stuck.key()), pressed("esc"));
        match (stop, stuck.as_slice(), esc.as_slice()) {
            (None, [down], [_, second]) => Self::Ended(second.answered.saturating_sub(down.at)),
            (Some(Stop::NoEnd(_)), [_], [_, _]) => Self::WentOn,
            (Some(Stop::NoNewPage | Stop::Ended), [_], [_]) => Self::NoQuestion,
            (Some(Stop::Changed), [_], []) => Self::Changed,
            (Some(why), _, _) => Self::NotThere(why.to_string()),
            (None, _, _) => Self::NotThere("other keys were sent than this test needs".to_owned()),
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
    /// Its strip two seconds after the letter, or with the picture that changed.
    pub letter: Strip,
    /// Its last strip.
    pub last: Strip,
}

/// J22 (c) for one key, by the package's start and the twin's. `Err` says why the twin's strip could not be read.
///
/// **It has passed only if both show it.** It has failed if either shows a fault. So a package that doesn't ask,
/// or doesn't end, has failed whatever the twin shows. In all other cases it's "not run".
///
/// **That both went at the same pace isn't judged here.** The words give the time of each, and [`Stuck::start`]
/// makes the steps of both.
#[must_use]
pub fn stuck_key(
    stuck: Stuck,
    package: &Went,
    twin: std::result::Result<&Twin, &str>,
) -> (Outcome, String) {
    let package = in_the_package(stuck, package);
    let twin = match twin {
        Ok(twin) => on_the_twin(stuck, twin),
        Err(why) => (
            Outcome::NotRun,
            format!("its strip could not be read: {why}"),
        ),
    };
    both("second control line", package, twin)
}

/// A row that the package's start and the twin's make together, with the keys sent through this `line` of QEMU's. It
/// has passed only if both have, and failed if one of them has.
pub(crate) fn both(
    line: &str,
    package: (Outcome, String),
    twin: (Outcome, String),
) -> (Outcome, String) {
    let outcome = match (package.0, twin.0) {
        (Outcome::Failed, _) | (_, Outcome::Failed) => Outcome::Failed,
        (Outcome::Passed, Outcome::Passed) => Outcome::Passed,
        _ => Outcome::NotRun,
    };
    let (package, twin) = (package.1, twin.1);
    (
        outcome,
        format!("by QEMU's {line}, in the package: {package}. On the test twin: {twin}"),
    )
}

/// What the package's own start says. A pass here isn't one yet.
fn in_the_package(stuck: Stuck, went: &Went) -> (Outcome, String) {
    let name = stuck.name();
    match went {
        Went::Ended(took) => (
            Outcome::Passed,
            format!(
                "Esc and Esc again ended the program, {:.1} s after {name} was pressed",
                took.as_secs_f64()
            ),
        ),
        Went::WentOn => (
            Outcome::Failed,
            format!("with {name} held the second Esc did not end the program"),
        ),
        Went::NoQuestion => (
            Outcome::Failed,
            format!("with {name} held no question stood after Esc"),
        ),
        Went::Changed => (
            Outcome::NotRun,
            format!("the page changed after the letter, so nothing shows that {name} was held"),
        ),
        Went::NotThere(why) => (Outcome::NotRun, why.clone()),
    }
}

/// What the twin's start says, by its strips. They come first: what the program did counts only if they show that
/// the keys arrived as they were sent.
fn on_the_twin(stuck: Stuck, twin: &Twin) -> (Outcome, String) {
    let name = stuck.name();
    let held = |strip: &Strip| strip.down & stuck.bit() != 0;
    let failed = |words: String| (Outcome::Failed, words);
    let not_run = |words: String| (Outcome::NotRun, words);

    if let Went::NotThere(why) = &twin.went {
        return not_run(why.clone());
    }
    let ended = match twin.went {
        Went::Ended(took) => Some(took.as_secs_f64()),
        _ => None,
    };
    if ended.is_some() && twin.last.lost {
        return failed(
            "the second Esc ended the program though keys were lost before it".to_owned(),
        );
    }
    if twin.before.lost || twin.letter.lost || twin.last.lost {
        return not_run("keys were lost".to_owned());
    }
    // The stuck key and the letter, each pressed. The letter let go is one more, and repeats can be too.
    let new = twin.letter.count.wrapping_sub(twin.before.count);
    if new < 2 || twin.letter.key != LETTER || !held(&twin.letter) {
        return not_run(format!(
            "the letter did not arrive with {name} held: {new} new events"
        ));
    }
    if twin.went == Went::Changed {
        return failed(format!(
            "the letter arrived with {name} held, and the page changed"
        ));
    }

    let (last, more) = (&twin.last, twin.last.count.wrapping_sub(twin.letter.count));
    if more == 0 || last.key != ESC || !held(last) {
        return not_run(format!("the last strip does not show Esc with {name} held"));
    }
    if twin.went == Went::NoQuestion {
        return failed(format!(
            "Esc arrived with {name} held, and no question stood"
        ));
    }
    // Esc pressed and let go, and pressed again. If the program ended, that is its last strip. Else the second Esc
    // has been let go as well. That is enough to say that it was pressed in time: the tool presses it only once
    // the question has stood for a second, and holds it for a tenth of one.
    let (wanted, event) = match ended {
        Some(_) => (3, Event::Pressed),
        None => (4, Event::Released),
    };
    if more < wanted || last.event != event {
        return not_run(format!(
            "the last strip does not show the second Esc: {more} new events"
        ));
    }
    let since = last.asked.map(|asked| after_the_question(last.at, asked));
    match (ended, since) {
        (_, None) => failed("no question stood at the second Esc".to_owned()),
        (Some(_), Some(since)) if since < COUNTS_FROM => failed(format!(
            "the second Esc ended the program {since} microseconds after the question was drawn"
        )),
        (Some(took), Some(since)) => (
            Outcome::Passed,
            format!(
                "the same, {took:.1} s after {name} was pressed. The letter arrived with it held and typed \
                 nothing, no key was lost, and the second Esc came {since} microseconds after the question, with \
                 {name} still held"
            ),
        ),
        (None, Some(since)) if since < COUNTS_FROM => not_run(format!(
            "the second Esc was let go {since} microseconds after the question was drawn, so it was right to go on"
        )),
        (None, Some(since)) => failed(format!(
            "the second Esc was let go {since} microseconds after the question was drawn, and the program went on"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_search::WORDS;
    use crate::typed_start::LINES;
    use crate::typed_start::tests::{Shown, whole_start};

    const CONTROL: u8 = 1;
    const ENDED: Went = Went::Ended(Duration::from_secs(5));

    /// The word and the letter are typed. The count is about to start again.
    const BEFORE: Strip = Strip {
        count: 65_533,
        key: LETTER,
        event: Event::Released,
        down: 0,
        lost: false,
        at: u32::MAX - 3_000_000,
        asked: None,
    };
    /// Control pressed, and the letter pressed and let go.
    const LETTER_CAME: Strip = Strip {
        count: 0,
        down: CONTROL,
        at: u32::MAX - 2_500_000,
        ..BEFORE
    };
    /// Esc pressed and let go, and pressed again at the first moment that counts.
    const SECOND_ESC: Strip = Strip {
        count: 3,
        key: ESC,
        event: Event::Pressed,
        down: CONTROL,
        lost: false,
        at: 200_000,
        asked: Some(u32::MAX - 99_999),
    };
    const GOOD: Twin = Twin {
        went: ENDED,
        before: BEFORE,
        letter: LETTER_CAME,
        last: SECOND_ESC,
    };

    /// The good start with something changed.
    fn with(change: fn(&mut Twin)) -> Twin {
        let mut twin = GOOD;
        change(&mut twin);
        twin
    }

    /// The second Esc is let go too, and the program goes on.
    fn goes_on(twin: &mut Twin) {
        twin.went = Went::WentOn;
        twin.last.count = 4;
        twin.last.event = Event::Released;
    }

    /// The row for Control, with a package that did all it should.
    fn row(twin: &Twin) -> Outcome {
        stuck_key(Stuck::Control, &ENDED, Ok(twin)).0
    }

    #[test]
    fn it_passes_only_if_both_show_it() {
        assert_eq!(row(&GOOD), Outcome::Passed);
        let slower = Went::Ended(Duration::from_millis(7_500));
        let words = stuck_key(Stuck::Control, &slower, Ok(&GOOD)).1;
        let line = "by QEMU's second control line, in the package: ";
        assert!(words.starts_with(line), "{words}");
        for seconds in ["7.5", "5.0"] {
            let time = format!(" {seconds} s after Control was pressed. ");
            assert!(words.contains(&time), "{words}");
        }
        let unread = stuck_key(Stuck::Control, &ENDED, Err("its check sum is wrong"));
        assert_eq!(unread.0, Outcome::NotRun);
        assert!(unread.1.ends_with("its check sum is wrong"), "{}", unread.1);

        // The same strips say nothing about the other key.
        let other = stuck_key(Stuck::LeftAlt, &ENDED, Ok(&GOOD)).0;
        assert_eq!(other, Outcome::NotRun);
        let alt = with(|twin| {
            twin.letter.down = 1 << 2;
            twin.last.down = 1 << 2;
        });
        let alt = stuck_key(Stuck::LeftAlt, &ENDED, Ok(&alt)).0;
        assert_eq!(alt, Outcome::Passed);
        for (stuck, usage) in [(Stuck::Control, 0xE0), (Stuck::LeftAlt, 0xE2)] {
            assert_eq!(Press::of(stuck.key()).unwrap().usages(), [usage]);
            assert_eq!(stuck.bit(), 1 << (usage - 0xE0));
        }
        assert_eq!(Press::of("x").unwrap().usages(), [LETTER]);
    }

    #[test]
    fn a_package_that_does_not_ask_or_does_not_end_has_failed_whatever_the_twin_shows() {
        for (went, outcome) in [
            (ENDED, Outcome::Passed),
            (Went::WentOn, Outcome::Failed),
            (Went::NoQuestion, Outcome::Failed),
            (Went::Changed, Outcome::NotRun),
            (Went::NotThere("cut".to_owned()), Outcome::NotRun),
        ] {
            let (seen, words) = stuck_key(Stuck::Control, &went, Ok(&GOOD));
            assert_eq!(seen, outcome, "{words}");
            let (seen, words) = stuck_key(Stuck::Control, &went, Err("no strip"));
            let failed = outcome == Outcome::Failed;
            assert_eq!(seen == Outcome::Failed, failed, "{words}");
            assert_ne!(seen, Outcome::Passed, "{words}");
        }
    }

    #[test]
    fn strips_that_do_not_show_the_keys_as_they_were_sent_are_not_run() {
        let changes: [fn(&mut Twin); 17] = [
            // 0 and 1: Control was let go before the last Esc, or before the letter.
            |twin| twin.last.down = 0,
            |twin| twin.letter.down = 0,
            // 2 to 4: Control alone came, nothing came, or the letter alone.
            |twin| twin.letter.key = 0xE0,
            |twin| twin.letter = BEFORE,
            |twin| twin.letter.count = 65_534,
            // 5 to 7: another key was the last one, one Esc came, or that one let go.
            |twin| twin.last.key = 0xE0,
            |twin| twin.last.count = 1,
            |twin| {
                twin.last.count = 2;
                twin.last.event = Event::Released;
            },
            // 8 to 10: keys were lost at the end, before Control, or before the letter.
            |twin| {
                goes_on(twin);
                twin.last.lost = true;
            },
            |twin| twin.before.lost = true,
            |twin| twin.letter.lost = true,
            // 11 and 12: it was right to go on, since the second Esc came too early or not at all.
            |twin| {
                goes_on(twin);
                twin.last.at = 199_999;
            },
            |twin| {
                goes_on(twin);
                twin.last.count = 2;
            },
            // 13: no question, and no key came after the letter.
            |twin| {
                twin.went = Went::NoQuestion;
                twin.last = twin.letter;
                twin.last.key = ESC;
            },
            // 14: the page changed, and Control wasn't held.
            |twin| {
                twin.went = Went::Changed;
                twin.letter.down = 0;
            },
            // 15: something else stopped the start, whatever the strips show.
            |twin| {
                goes_on(twin);
                twin.went = Went::NotThere("cut".to_owned());
            },
            // 16: it ended, and by the strip only after the second Esc had been let go.
            |twin| {
                twin.last.count = 4;
                twin.last.event = Event::Released;
            },
        ];
        for (number, change) in changes.into_iter().enumerate() {
            assert_eq!(row(&with(change)), Outcome::NotRun, "change {number}");
        }
    }

    #[test]
    fn a_fault_that_the_twin_shows_is_a_failure() {
        let changes: [fn(&mut Twin); 6] = [
            // 0 to 2: it ended after lost keys, too early, or without a question.
            |twin| twin.last.lost = true,
            |twin| twin.last.at = 199_999,
            |twin| twin.last.asked = None,
            // 3: it went on.
            goes_on,
            // 4: it asked nothing after the first Esc.
            |twin| {
                twin.went = Went::NoQuestion;
                twin.last.count = 2;
                twin.last.event = Event::Released;
                twin.last.asked = None;
            },
            // 5: the letter typed something.
            |twin| twin.went = Went::Changed,
        ];
        for (number, change) in changes.into_iter().enumerate() {
            assert_eq!(row(&with(change)), Outcome::Failed, "change {number}");
        }
    }

    #[test]
    fn a_start_is_told_by_its_keys_and_by_why_it_stopped() {
        let sent = |at, command: &str, taken| Sent {
            at: Duration::from_secs(at),
            answered: Duration::from_millis(at * 1000 + 5),
            command: command.to_owned(),
            taken,
            before: String::new(),
            after: String::new(),
        };
        let keys = [
            sent(10, "sendkey x 20", Taken::Yes),
            sent(12, "down ctrl", Taken::Yes),
            sent(13, "down x", Taken::Yes),
            sent(14, "up x", Taken::Yes),
            sent(16, "down esc", Taken::Yes),
            sent(17, "up esc", Taken::Yes),
            sent(18, "down esc", Taken::Yes),
            sent(19, "up esc", Taken::Yes),
        ];
        let went =
            |number: usize, stop: Option<&Stop>| Went::of(Stuck::Control, &keys[..number], stop);
        assert_eq!(went(8, None), Went::Ended(Duration::from_millis(6_005)));
        assert_eq!(went(8, Some(&Stop::NoEnd("ended"))), Went::WentOn);
        assert_eq!(went(6, Some(&Stop::NoNewPage)), Went::NoQuestion);
        // It ended at the first Esc, so nobody was asked.
        assert_eq!(went(6, Some(&Stop::Ended)), Went::NoQuestion);
        assert_eq!(went(4, Some(&Stop::Changed)), Went::Changed);
        // Before the stuck key, and after the end, the same stops say something else.
        for (number, stop) in [
            (1, Some(&Stop::NoNewPage)),
            (4, Some(&Stop::Ended)),
            (8, Some(&Stop::NoOwnPage)),
            (6, None),
        ] {
            let went = went(number, stop);
            assert!(matches!(went, Went::NotThere(_)), "{number}: {went:?}");
        }
        // The other key was held.
        let other = Went::of(Stuck::LeftAlt, &keys, None);
        assert!(matches!(other, Went::NotThere(_)), "{other:?}");
        // It was refused, or it went out on the line that doesn't hold it.
        let mut lost = keys.clone();
        lost[1].taken = Taken::Refused("no".to_owned());
        let mut queued = keys;
        queued[1].command = "sendkey ctrl 30000".to_owned();
        for keys in [lost, queued] {
            let went = Went::of(Stuck::Control, &keys, None);
            assert!(matches!(went, Went::NotThere(_)), "{went:?}");
        }
    }

    /// The steps for a word of twelve letters. So the 13 keys before the stuck one are the word and the `x`.
    fn steps(stuck: Stuck) -> Typed {
        stuck.start(LINES, &Word::new(WORDS[0]).unwrap()).unwrap()
    }

    #[test]
    fn the_key_goes_down_after_the_word_and_no_step_lets_it_go() {
        for stuck in [Stuck::Control, Stuck::LeftAlt] {
            let typed = steps(stuck);
            assert!(typed.holds_a_key());
            assert_eq!(typed.keys(), 20);
            let keys = |part: &Part| match part {
                Part::Keys(strokes) => strokes
                    .iter()
                    .map(|stroke| (stroke.press.command(), stroke.after.as_millis()))
                    .collect(),
                _ => Vec::new(),
            };
            let word = keys(&typed.parts[0]);
            assert_eq!(word.len(), 13);
            assert_eq!(word[12], ("sendkey x 20".to_owned(), 0));
            let down = format!("down {}", stuck.key());
            let after = |after, command: &str| (command.to_owned(), after);
            assert_eq!(
                keys(&typed.parts[2]),
                [after(0, &down), after(100, "down x"), after(100, "up x")]
            );
            for esc in [4, 6] {
                assert_eq!(
                    keys(&typed.parts[esc]),
                    [after(0, "down esc"), after(100, "up esc")]
                );
            }
            let looks: Vec<&Part> = typed.parts.iter().skip(1).step_by(2).collect();
            assert_eq!(
                looks,
                [
                    &Part::NewPage,
                    &Part::SamePage,
                    &Part::NewPage,
                    &Part::Ended
                ]
            );
            assert_eq!(typed.parts[8..], [Part::OwnPage]);
        }
    }

    /// A whole start with a made-up QEMU. Gives how far it came, whether it reached its limit, and what came to
    /// QEMU from the stuck key on.
    fn whole(
        name: &str,
        stuck: Stuck,
        limit: u64,
        shown: fn(&[String]) -> Shown,
    ) -> (Went, bool, Vec<String>) {
        let limit = Duration::from_secs(limit);
        let begins = Duration::from_millis(1_200);
        let start = whole_start(name, steps(stuck), limit, begins, shown);
        std::fs::remove_dir_all(start.top).unwrap();
        let gave = start.seen.typed.unwrap();
        let went = Went::of(stuck, gave.typist.sent(), gave.stop.as_ref());
        let down = format!("down {}", stuck.key());
        let from = start.came.iter().position(|key| *key == down);
        let from = from.expect("the key never went down, so this shows nothing");
        (went, start.seen.timed_out, start.came[from..].to_vec())
    }

    #[test]
    fn the_stuck_key_is_let_go_once_the_program_has_ended() {
        let (went, _, came) = whole("held-whole", Stuck::LeftAlt, 60, |keys| match keys.len() {
            13..=16 => Shown::Page("1"),
            17 | 18 => Shown::Page("6"),
            19.. => Shown::End,
            _ => Shown::Page("7"),
        });
        assert!(matches!(went, Went::Ended(_)), "{went:?}");
        let steps = ["down x", "up x", "down esc", "up esc", "down esc", "up esc"];
        assert_eq!(came[1..7], steps);
        assert_eq!(came[7..], ["up alt", "quit"]);
    }

    #[test]
    fn the_stuck_key_is_let_go_when_a_step_fails() {
        let (went, _, came) = whole("held-changed", Stuck::Control, 60, |keys| {
            match keys.len() {
                13..=15 => Shown::Page("1"),
                // The letter typed something.
                _ => Shown::Page("8"),
            }
        });
        assert_eq!(went, Went::Changed);
        assert_eq!(came[1..], ["down x", "up x", "up ctrl", "quit"]);
    }

    #[test]
    fn the_stuck_key_is_let_go_when_the_time_is_over() {
        // The question never comes. The tool would wait 15 s for it, and the first Esc goes out after about 6 s. So
        // the limit comes first, with 10 s to spare for a busy computer.
        let (went, timed_out, came) =
            whole("held-limit", Stuck::Control, 16, |keys| match keys.len() {
                13.. => Shown::Page("1"),
                _ => Shown::Page("7"),
            });
        assert!(timed_out);
        assert_eq!(went, Went::NotThere(Stop::Cut.to_string()));
        assert_eq!(came[came.len() - 2..], ["up ctrl", "quit"]);
        assert_eq!(came.iter().filter(|key| *key == "up ctrl").count(), 1);
    }
}
