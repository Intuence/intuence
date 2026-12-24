//! The other steps of J5, J9 and J26 (d): keys that are pressed and let go, and Esc held with nothing typed (TASKS
//! items 258, 425 and 444). A key held until it repeats is in [`crate::typed_repeats`], and a second Esc right after
//! the first in [`crate::typed_start`] and [`crate::typed_twin`]. [`whole`] puts a row together from all its parts.
//!
//! A start is a list of steps. Each has some keys, and what the page has to do after them. **A page that has to come
//! back is compared with the one that stood before, to the last pixel.** So Backspace has to bring back the page
//! without the letter. And a sign is typed once before the status line comes, so that its page without the line is
//! known when the line has to go.
//!
//! **What a new page says, the tool doesn't read.** Where the status line has to come, the row is for a person at
//! best, and it names the pictures.
//!
//! **Some keys must change nothing,** and one that never arrived looks the same. So where a start is about such keys,
//! the test twin has to show each key too. J5 has one, Backspace in the empty field, and there the next Backspace
//! shows that the key arrives. How the twin's strip is read from a picture comes with the twin itself, and so does
//! comparing its pages without the strip.

use crate::Result;
use crate::keys::{Press, Sent, Stroke, Taken};
use crate::ppm::Image;
use crate::report::Outcome;
use crate::typed_held::both;
use crate::typed_search::Word;
use crate::typed_start::{Lines, Part, Stop, Typed};
use crate::typed_twin::{Event, Strip};

/// How many letters fill the page.
const FILLS: usize = 4_096;
/// The keys of the number pad beside its 7. The point does as the digits do.
const OTHER_DIGITS: [&str; 3] = ["kp_4", "kp_1", "kp_decimal"];

/// One start of the three rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// Backspace in the empty field, after letters and over a line's end (J5).
    Backspace,
    /// Esc with nothing typed (J9).
    Esc,
    /// The same, and Esc stays down (J9).
    EscHeld,
    /// Esc after a word, a letter that takes the question away, and Esc twice (J9).
    EscAfterAWord,
    /// The number pad while Num Lock is off (J26 (d)).
    PadOff,
    /// The same on a full page (J26 (d)).
    PadOffFull,
}

impl Row {
    /// What the status line has to say in the pictures that somebody has to read, by ADR-0024, T12.
    fn line(self) -> &'static str {
        match self {
            Self::Backspace | Self::Esc | Self::EscHeld => "",
            Self::EscAfterAWord => {
                "Press Esc again to end. Your words will be gone. To go on, keep typing."
            }
            Self::PadOff => "The number pad is off. Num Lock turns it on.",
            Self::PadOffFull => "This page is full. Backspace makes room.",
        }
    }

    /// Whether the test twin has to show the keys too, as QA's list says: most of them must change nothing on the
    /// page, or the program has to end by the press and not by the release.
    fn needs_the_twin(self) -> bool {
        matches!(self, Self::EscHeld | Self::PadOff | Self::PadOffFull)
    }

    /// Its steps, in order. `word` is typed in one start alone.
    fn steps(self, word: &Word) -> Result<Vec<Step>> {
        use Then::{Back, End, Line, New, Same};
        let word = Press::text(word.text())?;
        let step = |what, names: &[&str], then| -> Result<Step> {
            let keys = names.iter().map(|name| Press::of(name));
            Ok(Step::new(what, keys.collect::<Result<_>>()?, then))
        };
        Ok(match self {
            Self::Backspace => vec![
                step("Backspace in the empty field", &["backspace"], Same)?,
                step("a letter", &["a"], New)?,
                step("Backspace over the letter", &["backspace"], Back(0))?,
                step("two letters", &["a", "b"], New)?,
                step("Enter", &["ret"], New)?,
                step("Backspace over the line's end", &["backspace"], Back(4))?,
                step("Backspace over the second letter", &["backspace"], Back(2))?,
                step("Backspace over the first letter", &["backspace"], Back(0))?,
            ],
            Self::Esc => vec![step("Esc with nothing typed", &["esc"], End)?],
            Self::EscHeld => vec![Step::new(
                "Esc held with nothing typed",
                vec![Press::down("esc")?],
                End,
            )],
            Self::EscAfterAWord => vec![
                Step::new("a word", word, New),
                step("a letter more", &["x"], New)?,
                step("Backspace over the letter", &["backspace"], Back(1))?,
                step("Esc after the word", &["esc"], Line)?,
                step("a letter under the question", &["x"], Back(2))?,
                step("Esc after the letter", &["esc"], Line)?,
                step("Esc under the question", &["esc"], End)?,
            ],
            Self::PadOff => vec![
                step("a letter", &["a"], New)?,
                step("a plus sign", &["shift-equal"], New)?,
                step("a digit", &["7"], New)?,
                step("Backspace over all three", &["backspace"; 3], Back(0))?,
                step("Num Lock", &["num_lock"], Same)?,
                step("the pad's 7", &["kp_7"], Line)?,
                step("the pad's 4, 1 and point", &OTHER_DIGITS, Same)?,
                step("Shift alone", &["shift"], Same)?,
                step("Control alone", &["ctrl"], Same)?,
                step("Alt alone", &["alt"], Same)?,
                step("a letter under the line", &["a"], Back(1))?,
                step("the pad's 7 after the letter", &["kp_7"], Line)?,
                step("the pad's plus sign", &["kp_add"], Back(2))?,
                step("the pad's 7 after the plus sign", &["kp_7"], Line)?,
                step("Num Lock again", &["num_lock"], Back(2))?,
                step("the pad's 7 with Num Lock on", &["kp_7"], Back(3))?,
            ],
            Self::PadOffFull => vec![
                Step::new("4,096 letters", vec![Press::of("x")?; FILLS], Line),
                step("a letter more", &["x"], Same)?,
                step("Num Lock", &["num_lock"], Same)?,
                step("the pad's 7", &["kp_7"], Same)?,
                step("the pad's 4, 1 and point", &OTHER_DIGITS, Same)?,
                step("Shift alone", &["shift"], Same)?,
                step("Control alone", &["ctrl"], Same)?,
                step("Alt alone", &["alt"], Same)?,
                step("a letter after the pad's keys", &["x"], Same)?,
                step("the pad's 7 and its plus sign", &["kp_7", "kp_add"], Same)?,
                step("the pad's 7 and Num Lock", &["kp_7", "num_lock"], Same)?,
                step("the pad's 7 with Num Lock on", &["kp_7"], Same)?,
                step("Backspace", &["backspace"], New)?,
                step("a digit in the last place", &["7"], New)?,
                step("Backspace over the digit", &["backspace"], Back(13))?,
                step("the pad's 7 in the last place", &["kp_7"], Back(14))?,
            ],
        })
    }
}

/// What has to follow a step's keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Then {
    /// A page stands that hasn't stood before.
    New,
    /// The same, with [`Row::line`] on it, which only a person can read.
    Line,
    /// The page stays as it was, for 2 s.
    Same,
    /// The page is back that stood after the step of this number. 0 is the page before any key.
    Back(usize),
    /// The program ends by itself, and the system's own page comes back.
    End,
}

/// One step.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    /// Its keys in words, for the results. They don't have the word that is typed.
    what: &'static str,
    keys: Vec<Press>,
    then: Then,
}

impl Step {
    fn new(what: &'static str, keys: Vec<Press>, then: Then) -> Self {
        Self { what, keys, then }
    }

    /// Whether the twin's strip shows this step's keys and no other event, by the strip before them and the one
    /// after them, or why not.
    fn shown(&self, before: &Strip, after: &Strip) -> std::result::Result<(), String> {
        // Esc ends the program as it goes down. So the last strip has the press alone.
        let (events, last) = if self.then == Then::End {
            (1, Event::Pressed)
        } else {
            let keys = self.keys.iter().map(|press| press.usages().len());
            (2 * keys.sum::<usize>(), Event::Released)
        };
        let new = after.count.wrapping_sub(before.count);
        // Which of several keys pressed together is let go last, nobody has looked up.
        let its_key = self
            .keys
            .last()
            .is_some_and(|press| press.usages().contains(&after.key));
        if after.lost {
            return Err(format!("its strip says that keys were lost: {}", self.what));
        }
        if usize::from(new) != events || after.event != last || !its_key {
            return Err(format!(
                "its strip does not show the keys of {}: {new} new events",
                self.what
            ));
        }
        Ok(())
    }
}

/// What one start showed.
#[derive(Debug, Clone, Copy)]
pub struct Showed<'a> {
    /// The keys, with what became of each, without the ones let go on the way out.
    pub sent: &'a [Sent],
    /// Why it stopped before its last step, if it did.
    pub stop: Option<&'a Stop>,
    /// Each page that stood, in order. The twin's are given without their strips, since those change with each key.
    pub pages: &'a [Image],
}

/// One start of these rows with its steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Course {
    row: Row,
    steps: Vec<Step>,
}

impl Course {
    /// The steps of `row`. `word` is typed where the row asks for a word.
    pub fn of(row: Row, word: &Word) -> Result<Self> {
        Ok(Self {
            row,
            steps: row.steps(word)?,
        })
    }

    /// The start, for the package and for the twin alike. After the last step the window is closed, and a key that is
    /// still held is let go.
    #[must_use]
    pub fn start(&self, lines: Lines) -> Typed {
        let mut parts = Vec::new();
        for step in &self.steps {
            parts.push(Part::Keys(Stroke::all(step.keys.clone())));
            match step.then {
                Then::New | Then::Line | Then::Back(_) => parts.push(Part::NewPage),
                Then::Same => parts.push(Part::SamePage),
                Then::End => parts.extend([Part::Ended, Part::OwnPage]),
            }
        }
        Typed { lines, parts }
    }

    /// The row's part by the package's start, and by the twin's where it needs that. The twin's strips are the one
    /// before any key and the one on the page after each step. `Err` says why they could not be read.
    ///
    /// **It's for a person at best where the status line has to come,** and the words name the package's pictures, in
    /// the order in which they stood.
    #[must_use]
    pub fn judge(
        &self,
        package: &Showed<'_>,
        twin: std::result::Result<(&Showed<'_>, &[Strip]), &str>,
    ) -> (Outcome, String) {
        let mut keys = self.steps.iter().flat_map(|step| &step.keys);
        let line = if keys.any(Press::is_on_the_second_line) {
            "second control line"
        } else {
            "control line"
        };
        let package = self.by_its_pages(package);
        let (outcome, words) = if self.row.needs_the_twin() {
            let twin = match twin {
                Ok((showed, strips)) => self.on_the_twin(showed, strips),
                Err(why) => (
                    Outcome::NotRun,
                    format!("its strip could not be read: {why}"),
                ),
            };
            both(line, package, twin)
        } else {
            (package.0, format!("by QEMU's {line}: {}", package.1))
        };
        let pictures = self.to_read();
        if outcome != Outcome::Passed || pictures.is_empty() {
            return (outcome, words);
        }
        let words = format!(
            "{words}. Somebody has to read {:?} in the package's picture(s) {}",
            self.row.line(),
            pictures.join(", ")
        );
        (Outcome::ForAPerson, words)
    }

    /// The numbers of the pictures with the status line, counted from 1 as they are kept. The first one is the page
    /// before any key, and a page that stayed isn't kept again.
    fn to_read(&self) -> Vec<String> {
        let kept = self.steps.iter().filter(|step| step.then != Then::Same);
        (2_usize..)
            .zip(kept)
            .filter(|(_, step)| step.then == Then::Line)
            .map(|(number, _)| number.to_string())
            .collect()
    }

    /// How many steps had all their keys taken, in order and with no other key, or `None`.
    fn reached(&self, sent: &[Sent]) -> Option<usize> {
        let mut rest = sent;
        for (number, step) in self.steps.iter().enumerate() {
            if rest.is_empty() {
                return Some(number);
            }
            let (these, others) = rest.split_at_checked(step.keys.len())?;
            let as_asked = |(sent, press): (&Sent, &Press)| {
                sent.taken == Taken::Yes && sent.command == press.command()
            };
            if !these.iter().zip(&step.keys).all(as_asked) {
                return None;
            }
            rest = others;
        }
        rest.is_empty().then_some(self.steps.len())
    }

    /// What one start says by its keys, its pages and by why it stopped. The first step that went wrong counts.
    fn by_its_pages(&self, showed: &Showed<'_>) -> (Outcome, String) {
        let not_run = |words: &str| {
            let why = showed.stop.map(ToString::to_string);
            (Outcome::NotRun, why.unwrap_or_else(|| words.to_owned()))
        };
        let other_keys = || not_run("other keys were sent than this test needs");
        let no_pages = || not_run("its pages were not kept");

        let Some(reached) = self.reached(showed.sent) else {
            return other_keys();
        };
        let mut pages = showed.pages.iter();
        let Some(first) = pages.next() else {
            return no_pages();
        };
        // The page after each step, behind the one before any key.
        let mut stood = vec![first];
        for (number, step) in (1..=reached).zip(&self.steps) {
            if number == reached
                && let Some(stop) = showed.stop
            {
                let arrived = stood.iter().any(|page| *page != first);
                return stopped(step.what, stop, arrived);
            }
            let page = if step.then == Then::Same {
                stood[number - 1]
            } else if let Some(page) = pages.next() {
                page
            } else {
                return no_pages();
            };
            let wrong = match step.then {
                Then::New | Then::Line if stood.contains(&page) => {
                    "a page stood that was no new one"
                }
                Then::Back(to) if page != stood[to] => {
                    "another page stood than the one that had to come back"
                }
                _ => "",
            };
            if !wrong.is_empty() {
                return (Outcome::Failed, format!("after {}, {wrong}", step.what));
            }
            stood.push(page);
        }
        // Also a start that stopped before its first key.
        if reached < self.steps.len() {
            return other_keys();
        }
        let words = format!("each page came as it should, in {reached} step(s)");
        (Outcome::Passed, words)
    }

    /// What the twin's start says: the same steps, and each key on its strip.
    fn on_the_twin(&self, showed: &Showed<'_>, strips: &[Strip]) -> (Outcome, String) {
        let by_its_pages = self.by_its_pages(showed);
        if by_its_pages.0 != Outcome::Passed {
            return by_its_pages;
        }
        if strips.len() != self.steps.len() + 1 {
            return (Outcome::NotRun, "not every strip was read".to_owned());
        }
        for (step, two) in self.steps.iter().zip(strips.windows(2)) {
            if let Err(why) = step.shown(&two[0], &two[1]) {
                return (Outcome::NotRun, why);
            }
        }
        let words = "the same, and its strip shows each key".to_owned();
        (Outcome::Passed, words)
    }
}

/// What it means that a start stopped after the keys of the step `what`. `arrived`: a key had changed the page by
/// then. Before that nobody knows whether a key reaches the program at all.
fn stopped(what: &str, stop: &Stop, arrived: bool) -> (Outcome, String) {
    let (outcome, words) = match stop {
        Stop::Ended => (Outcome::Failed, "the program ended"),
        Stop::NoNewPage if arrived => (Outcome::Failed, "no other page stood"),
        Stop::NoNewPage => (
            Outcome::NotRun,
            "no other page stood, and no key had changed the page before",
        ),
        Stop::Changed => (Outcome::Failed, "the page changed"),
        Stop::NoEnd(_) => (Outcome::Failed, "the program did not end"),
        why => return (Outcome::NotRun, why.to_string()),
    };
    (outcome, format!("after {what}, {words}"))
}

/// The parts of J5, by their names in the results.
pub const J5: [&str; 2] = ["J5, Backspace pressed", "J5, Backspace held"];
/// The parts of J9.
pub const J9: [&str; 5] = [
    "J9, Esc with nothing typed",
    "J9, Esc held with nothing typed",
    "J9, Esc after a word",
    "J9, Esc held after a word",
    "J9, a second Esc right after the first",
];
/// The parts of J26 (d).
pub const J26_D: [&str; 3] = [
    "J26 (d), Num Lock off",
    "J26 (d), Num Lock off on a full page",
    "J26 (d), a digit held",
];

/// A row as a whole, by the names of its parts and what came of each. The worst one counts: a failure, then "not run",
/// then "for a person". A part of `names` that nothing came of is "not run".
#[must_use]
pub fn whole(names: &[&str], came: &[(&str, Outcome)]) -> (Outcome, String) {
    let missing = names
        .iter()
        .filter(|name| came.iter().all(|(there, _)| there != *name))
        .map(|name| (*name, Outcome::NotRun));
    let parts: Vec<(&str, Outcome)> = came.iter().copied().chain(missing).collect();
    for worst in [Outcome::Failed, Outcome::NotRun, Outcome::ForAPerson] {
        let these: Vec<&str> = parts
            .iter()
            .filter(|(_, outcome)| *outcome == worst)
            .map(|(name, _)| *name)
            .collect();
        if !these.is_empty() {
            return (worst, these.join("; "));
        }
    }
    (Outcome::Passed, names.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_search::WORDS;
    use crate::typed_start::LINES;
    use crate::typed_start::tests::{Shown, Whole, whole_start};
    use std::time::Duration;

    const ROWS: [Row; 6] = [
        Row::Backspace,
        Row::Esc,
        Row::EscHeld,
        Row::EscAfterAWord,
        Row::PadOff,
        Row::PadOffFull,
    ];
    /// The twin's start where a row doesn't need it.
    const NO_TWIN: std::result::Result<(&Showed<'_>, &[Strip]), &str> = Err("nobody made one");

    fn course(row: Row) -> Course {
        Course::of(row, &Word::new(WORDS[0]).unwrap()).unwrap()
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

    /// A page of one colour. The good ones have the numbers of their steps, which stay far below 200.
    fn page(colour: usize) -> Image {
        Image::filled(4, 3, [u8::try_from(colour).unwrap(); 3])
    }

    /// A start in which everything went as it should.
    #[derive(Clone)]
    struct Good {
        sent: Vec<Sent>,
        pages: Vec<Image>,
        strips: Vec<Strip>,
    }

    impl Good {
        /// Up to the step of this number, with the page after it.
        fn until(course: &Course, last: usize) -> Self {
            let mut good = Self {
                sent: Vec::new(),
                pages: vec![page(0)],
                // The count is about to start again.
                strips: vec![Strip {
                    count: 65_530,
                    key: 0x1B,
                    event: Event::Released,
                    down: 0,
                    lost: false,
                    at: 0,
                    asked: None,
                }],
            };
            let mut colours = vec![0];
            for (number, step) in (1..=last).zip(&course.steps) {
                let commands = step.keys.iter().map(Press::command);
                good.sent.extend(commands.map(sent));
                let colour = match step.then {
                    Then::New | Then::Line | Then::End => number,
                    Then::Same => colours[number - 1],
                    Then::Back(to) => colours[to],
                };
                colours.push(colour);
                if step.then != Then::Same {
                    good.pages.push(page(colour));
                }
                let before = good.strips[number - 1];
                let keys: usize = step.keys.iter().map(|key| key.usages().len()).sum();
                let (events, event) = match step.then {
                    Then::End => (1, Event::Pressed),
                    _ => (2 * keys, Event::Released),
                };
                good.strips.push(Strip {
                    count: before.count.wrapping_add(u16::try_from(events).unwrap()),
                    key: step.keys.last().unwrap().usages()[0],
                    event,
                    ..before
                });
            }
            good
        }

        fn of(course: &Course) -> Self {
            Self::until(course, course.steps.len())
        }

        fn showed(&self) -> Showed<'_> {
            Showed {
                sent: &self.sent,
                stop: None,
                pages: &self.pages,
            }
        }
    }

    /// The row with this package's start, and with a good twin.
    fn with_the_twin(course: &Course, package: &Showed<'_>) -> (Outcome, String) {
        let good = Good::of(course);
        course.judge(package, Ok((&good.showed(), &good.strips)))
    }

    /// The steps in one line: the keys, and what has to follow.
    fn written(course: &Course) -> String {
        let step = |step: &Step| {
            let mut keys: Vec<String> = step.keys.iter().map(Press::command).collect();
            let all = keys.len();
            if all > 20 {
                keys.dedup();
                keys.push(format!("times {all}"));
            }
            let keys = keys.join(",").replace("sendkey ", "").replace(" 20", "");
            format!("{keys} {:?}", step.then)
        };
        let steps: Vec<String> = course.steps.iter().map(step).collect();
        steps.join(" | ")
    }

    #[test]
    fn the_steps_are_those_of_the_list() {
        for (row, wanted) in [
            (
                Row::Backspace,
                "backspace Same | a New | backspace Back(0) | a,b New | ret New | backspace Back(4) | \
                 backspace Back(2) | backspace Back(0)",
            ),
            (Row::Esc, "esc End"),
            (Row::EscHeld, "down esc End"),
            (
                Row::EscAfterAWord,
                "v,u,q,i,j,o,b,a,h,e,k,y New | x New | backspace Back(1) | esc Line | x Back(2) | esc Line | \
                 esc End",
            ),
            (
                Row::PadOff,
                "a New | shift-equal New | 7 New | backspace,backspace,backspace Back(0) | num_lock Same | \
                 kp_7 Line | kp_4,kp_1,kp_decimal Same | shift Same | ctrl Same | alt Same | a Back(1) | \
                 kp_7 Line | kp_add Back(2) | kp_7 Line | num_lock Back(2) | kp_7 Back(3)",
            ),
            (
                Row::PadOffFull,
                "x,times 4096 Line | x Same | num_lock Same | kp_7 Same | kp_4,kp_1,kp_decimal Same | shift Same | \
                 ctrl Same | alt Same | x Same | kp_7,kp_add Same | kp_7,num_lock Same | kp_7 Same | \
                 backspace New | 7 New | backspace Back(13) | kp_7 Back(14)",
            ),
        ] {
            assert_eq!(written(&course(row)), wanted);
        }
    }

    #[test]
    fn each_step_has_its_keys_and_then_its_page() {
        for row in ROWS {
            let course = course(row);
            let typed = course.start(LINES);
            assert_eq!(typed.holds_a_key(), row == Row::EscHeld);
            let mut parts = typed.parts.iter();
            for step in &course.steps {
                let keys = Part::Keys(Stroke::all(step.keys.clone()));
                assert_eq!(parts.next(), Some(&keys));
                let then: &[Part] = match step.then {
                    Then::Same => &[Part::SamePage],
                    Then::End => &[Part::Ended, Part::OwnPage],
                    _ => &[Part::NewPage],
                };
                for part in then {
                    assert_eq!(parts.next(), Some(part), "{row:?}, {}", step.what);
                }
            }
            assert_eq!(parts.next(), None);
        }
    }

    #[test]
    fn a_good_start_passes_or_waits_for_somebody_who_reads_its_pictures() {
        for (row, pictures) in [
            (Row::Backspace, None),
            (Row::Esc, None),
            (Row::EscHeld, None),
            (
                Row::EscAfterAWord,
                Some(
                    "\"Press Esc again to end. Your words will be gone. To go on, keep typing.\" in the package's \
                     picture(s) 5, 7",
                ),
            ),
            (
                Row::PadOff,
                Some(
                    "\"The number pad is off. Num Lock turns it on.\" in the package's picture(s) 6, 8, 10",
                ),
            ),
            (
                Row::PadOffFull,
                Some("\"This page is full. Backspace makes room.\" in the package's picture(s) 2"),
            ),
        ] {
            let course = course(row);
            let good = Good::of(&course);
            let (outcome, words) = with_the_twin(&course, &good.showed());
            match pictures {
                None => assert_eq!(outcome, Outcome::Passed, "{row:?}: {words}"),
                Some(pictures) => {
                    assert_eq!(outcome, Outcome::ForAPerson, "{row:?}: {words}");
                    assert!(words.ends_with(pictures), "{row:?}: {words}");
                }
            }
            assert!(!words.contains(WORDS[0]), "{words}");
            let line = "by QEMU's second control line";
            assert_eq!(words.starts_with(line), row == Row::EscHeld, "{words}");
        }
    }

    #[test]
    fn a_page_that_goes_wrong_at_any_step_is_a_failure() {
        for row in ROWS {
            let course = course(row);
            let good = Good::of(&course);
            // The first page after a key says that keys arrive.
            let first = course.steps.iter().position(|step| step.then != Then::Same);
            for (number, step) in (1..).zip(&course.steps) {
                let until = Good::until(&course, number);
                let fails = |showed: &Showed<'_>, how: &str| {
                    let (outcome, words) = with_the_twin(&course, showed);
                    assert_eq!(outcome, Outcome::Failed, "{row:?}, step {number}: {words}");
                    let wanted = format!("after {}, {how}", step.what);
                    assert!(words.contains(&wanted), "{row:?}, step {number}: {words}");
                };
                let stops = |stop: &Stop, how: &str| {
                    let showed = Showed {
                        stop: Some(stop),
                        ..until.showed()
                    };
                    fails(&showed, how);
                };
                if step.then == Then::End {
                    stops(&Stop::NoEnd("ended"), "the program did not end");
                    continue;
                }
                stops(&Stop::Ended, "the program ended");
                if step.then == Then::Same {
                    stops(&Stop::Changed, "the page changed");
                    continue;
                }
                if Some(number - 1) != first {
                    stops(&Stop::NoNewPage, "no other page stood");
                }
                // The start goes on after a wrong page, since the watch compares it with the last one alone.
                let at = until.pages.len() - 1;
                let mut wrong = good.clone();
                let how = if let Then::Back(_) = step.then {
                    wrong.pages[at] = page(200);
                    "another page stood than the one that had to come back"
                } else {
                    wrong.pages[at] = page(0);
                    "a page stood that was no new one"
                };
                fails(&wrong.showed(), how);
            }
        }
    }

    #[test]
    fn what_was_not_shown_is_not_run() {
        let refused = Taken::Refused("no".to_owned());
        for row in ROWS {
            let course = course(row);
            let good = Good::of(&course);
            let not_run = |good: &Good, stop: Option<&Stop>, how: &str| {
                let showed = Showed {
                    stop,
                    ..good.showed()
                };
                let (outcome, words) = with_the_twin(&course, &showed);
                assert_eq!(outcome, Outcome::NotRun, "{row:?}, {how}: {words}");
                assert!(words.contains(how), "{row:?}, {how}: {words}");
            };
            let other = "other keys were sent than this test needs";
            // A key that QEMU refused, one too few, one too many, and another one.
            let mut changed = good.clone();
            changed.sent[0].taken = refused.clone();
            not_run(&changed, None, other);
            let key = Stop::Key("key 1 of 1".to_owned());
            not_run(&changed, Some(&key), "key 1 of 1");
            let mut changed = good.clone();
            changed.sent.pop();
            not_run(&changed, None, other);
            let mut changed = good.clone();
            changed.sent.push(sent("sendkey a 20".to_owned()));
            not_run(&changed, None, other);
            let mut changed = good.clone();
            changed.sent[0].command = "sendkey z 20".to_owned();
            not_run(&changed, None, other);
            // Pages that are missing, and a start that stopped for another reason, before any key too.
            let mut changed = good.clone();
            changed.pages.pop();
            not_run(&changed, None, "its pages were not kept");
            changed.pages.clear();
            not_run(&changed, None, "its pages were not kept");
            not_run(&good, Some(&Stop::Cut), "the start ended or reached");
            let mut none = Good::until(&course, 0);
            none.pages.clear();
            not_run(&none, Some(&Stop::NoPage), "no page of its own");
        }
        // No key has changed the page yet, so nobody knows whether one arrives.
        for (row, number) in [
            (Row::Backspace, 2),
            (Row::EscAfterAWord, 1),
            (Row::PadOff, 1),
            (Row::PadOffFull, 1),
        ] {
            let course = course(row);
            let until = Good::until(&course, number);
            let showed = Showed {
                stop: Some(&Stop::NoNewPage),
                ..until.showed()
            };
            let (outcome, words) = with_the_twin(&course, &showed);
            assert_eq!(outcome, Outcome::NotRun, "{row:?}: {words}");
            assert!(words.contains("no key had changed the page"), "{words}");
        }
    }

    /// A change to the strip after a step.
    type Change = fn(&mut Strip);

    #[test]
    fn a_key_that_must_change_nothing_has_to_be_on_the_twins_strip() {
        let changes: [Change; 5] = [
            |strip| strip.lost = true,
            |strip| strip.count = strip.count.wrapping_add(1),
            |strip| strip.count = strip.count.wrapping_sub(1),
            |strip| strip.key = 0x1D,
            |strip| strip.event = Event::Held,
        ];
        for row in ROWS {
            let course = course(row);
            let good = Good::of(&course);
            let package = good.showed();
            let without = course.judge(&package, NO_TWIN);
            if !matches!(row, Row::EscHeld | Row::PadOff | Row::PadOffFull) {
                assert_eq!(without, with_the_twin(&course, &package));
                continue;
            }
            assert_eq!(without.0, Outcome::NotRun, "{row:?}: {}", without.1);
            assert!(without.1.ends_with("nobody made one"), "{}", without.1);
            let judge = |strips: &[Strip]| course.judge(&package, Ok((&good.showed(), strips)));
            for (at, step) in (1..).zip(&course.steps) {
                for (number, change) in changes.into_iter().enumerate() {
                    let mut strips = good.strips.clone();
                    change(&mut strips[at]);
                    let (outcome, words) = judge(&strips);
                    let which = format!("{row:?}, step {at}, change {number}: {words}");
                    assert_eq!(outcome, Outcome::NotRun, "{which}");
                    assert!(words.contains(step.what), "{which}");
                }
            }
            let (outcome, words) = judge(&good.strips[1..]);
            assert_eq!(outcome, Outcome::NotRun, "{row:?}: {words}");
            // The twin's program did something wrong, and the package's didn't.
            let stopped = Showed {
                stop: Some(&Stop::Changed),
                ..good.showed()
            };
            let (outcome, words) = course.judge(&package, Ok((&stopped, &good.strips)));
            assert_eq!(outcome, Outcome::Failed, "{row:?}: {words}");
        }
        // The last key of two pressed together may be either.
        let course = course(Row::PadOff);
        let good = Good::of(&course);
        let mut strips = good.strips.clone();
        assert_eq!(strips[2].key, 0xE1);
        strips[2].key = 0x2E;
        let (outcome, words) = course.judge(&good.showed(), Ok((&good.showed(), &strips)));
        assert_eq!(outcome, Outcome::ForAPerson, "{words}");
    }

    #[test]
    fn a_row_is_as_good_as_its_worst_part() {
        use Outcome::{Failed, ForAPerson, NotRun, Passed};
        let names = ["one", "two", "three"];
        for (came, wanted, words) in [
            ([Passed, Passed, Passed], Passed, "one; two; three"),
            ([Passed, ForAPerson, ForAPerson], ForAPerson, "two; three"),
            ([NotRun, ForAPerson, Passed], NotRun, "one"),
            ([NotRun, ForAPerson, Failed], Failed, "three"),
        ] {
            let came: Vec<(&str, Outcome)> = names.into_iter().zip(came).collect();
            assert_eq!(whole(&names, &came), (wanted, words.to_owned()));
        }
        // A part that is missing, and one that the row doesn't have.
        let two = [("one", Passed), ("three", Passed)];
        assert_eq!(whole(&names, &two), (NotRun, "two".to_owned()));
        let more = [("one", Passed), ("another", Failed)];
        assert_eq!(whole(&names[..1], &more), (Failed, "another".to_owned()));
    }

    /// A whole start with a made-up QEMU: what the package's part says, and what came to QEMU.
    fn whole_course(
        name: &str,
        row: Row,
        shown: fn(&[String]) -> Shown,
    ) -> ((Outcome, String), Vec<String>) {
        let course = course(row);
        let limit = Duration::from_secs(60);
        let begins = Duration::from_millis(1_200);
        let Whole {
            top, seen, came, ..
        } = whole_start(name, course.start(LINES), limit, begins, shown);
        std::fs::remove_dir_all(top).unwrap();
        let gave = seen.typed.unwrap();
        let showed = Showed {
            sent: gave.typist.sent(),
            stop: gave.stop.as_ref(),
            pages: &gave.pages,
        };
        (course.by_its_pages(&showed), came)
    }

    #[test]
    fn backspace_goes_its_whole_way_through_the_watch() {
        let (row, came) = whole_course("rows-backspace", Row::Backspace, |keys| {
            Shown::Page(match keys.len() {
                1 | 3 | 9 => "0",
                2 | 8 => "1",
                5 | 7 => "2",
                6 => "3",
                // A look between two keys that belong together.
                _ => "7",
            })
        });
        assert_eq!(row.0, Outcome::Passed, "{}", row.1);
        assert_eq!(came.len(), 10);
        assert_eq!(came[9], "quit");
    }

    #[test]
    fn a_program_that_ends_as_esc_goes_down_has_passed_and_the_key_is_let_go() {
        let (row, came) = whole_course("rows-esc-held", Row::EscHeld, |_| Shown::End);
        assert_eq!(row.0, Outcome::Passed, "{}", row.1);
        assert_eq!(came, ["down esc", "up esc", "quit"]);
    }
}
