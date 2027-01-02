//! A start in which the tool types: its steps, and what its results count for (J9 and J10; TASKS items 258
//! and 425).
//!
//! 1. The program has begun: its own line is in the record, after the checks' last one, and its page stands.
//! 2. **The first look** at the package's folder. Everything that the tool and the start file make is made by
//!    then, and no key has gone out.
//! 3. The word is typed, one key after the other.
//! 4. The page stands again, with something new on it. Its picture is kept.
//! 5. The way out, with no key between the picture and it.
//! 6. Once QEMU and the start file have both ended: **the second look,** and the search.
//!
//! **[`Steps`] only decides.** [`Typing`] does what it says, with QEMU's own control line, and `start` calls it
//! at each reading of the screen. So the steps are tested with made-up pictures, lines and times.
//!
//! **A step that is not reached makes a row "not run",** and the row says which. What was typed by then is
//! searched all the same, and a find is a failure.

use std::collections::VecDeque;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::keys::{self, Press, Sent, Stroke, Taken, Typist};
use crate::monitor::Monitor;
use crate::ppm::Image;
use crate::program_lines;
use crate::record::Record;
use crate::report::Outcome;
use crate::typed_files::{Arrival, Look, Times, Written, judge, open_finds, stands_before, tell};
use crate::typed_search::{WORDS, Word};
use crate::typed_settle::{Start, settle};
use crate::{Error, Result, error};

/// The program's lines that a typed start waits for, each a whole line of the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lines {
    /// It has begun.
    pub started: &'static str,
    /// It has ended by itself, as after Esc.
    pub ended: &'static str,
}

/// The lines as QA's list has them. TASKS item 444 writes the program and can still change them. Then they
/// change here, and nowhere else in this file.
pub const LINES: Lines = Lines {
    started: "intuence-kernel: alpha: typing program: started",
    ended: "intuence-kernel: alpha: typing program: ended by itself",
};

/// The pages with one of [`WORDS`] on them that somebody has read, each with the SHA-256 of its picture's file.
/// There is none before the program draws its final page.
pub const KEPT: &[(&str, &str)] = &[];

/// How long a picture has to stand unchanged. The screen is read four times a second, so it was the same in
/// several readings. And a key that follows it comes at least this long after the picture was there.
pub const STOOD: Duration = Duration::from_secs(1);
/// How long the program may take from the checks' last line until its page stands.
pub const BEGINS_WITHIN: Duration = Duration::from_secs(30);
/// How long the page, or the record, may take to follow the keys.
pub const FOLLOWS_WITHIN: Duration = Duration::from_secs(15);
/// How long a page has to stay as it was after keys that must change nothing.
pub const STAYS_FOR: Duration = Duration::from_secs(2);

/// How long J9 holds its first two Esc, and how long after QEMU's answer to the first one the second goes out.
/// The first has to be let go by then: else the kernel takes the second for a repeat.
const ESC_HELD: Duration = Duration::from_millis(20);
const ESC_AGAIN_AFTER: Duration = Duration::from_millis(60);
/// The program lets an Esc count once the question has stood for 300 ms. The question can't come before the
/// first Esc. So a second one within this time of the first came too early to count, however slowly the
/// question was drawn.
pub(crate) const TOO_EARLY: Duration = Duration::from_millis(250);

/// One part of what is done once the program is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Keys, sent in this order without a look at the screen between them.
    Keys(Vec<Stroke>),
    /// The page is another one than the last that stood, and it stands.
    NewPage,
    /// The page is still the last that stood, at each reading for [`STAYS_FOR`]. The first other picture stops
    /// the start.
    SamePage,
    /// The record says that the program ended by itself.
    Ended,
    /// One of the system's own two pages is there again, and it stands.
    OwnPage,
}

/// How a typed start is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WayOut {
    /// Esc, and once more when the question stands.
    Esc,
    /// QEMU's window closed.
    Window,
    /// The program hangs, and the window is closed.
    Hang,
    /// The program crashes.
    Crash,
    /// The program ends with an exit code that says so.
    Exit,
}

impl WayOut {
    /// All five.
    pub const ALL: [Self; 5] = [Self::Esc, Self::Window, Self::Hang, Self::Crash, Self::Exit];

    /// Its name in the results.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Esc => "Esc",
            Self::Window => "the window closed",
            Self::Hang => "a program that hangs",
            Self::Crash => "a crash",
            Self::Exit => "an exit",
        }
    }

    /// Whether the package's own program can be left so. The others need a file built for them (K4, K5).
    #[must_use]
    pub fn is_the_packages_own(self) -> bool {
        matches!(self, Self::Esc | Self::Window)
    }

    /// What is done from the page with the word on. After the last part the window is closed.
    fn parts(self) -> Result<Vec<Part>> {
        let esc = || Press::of("esc").map(|press| Part::Keys(Stroke::all(vec![press])));
        match self {
            Self::Esc => Ok(vec![
                esc()?,
                Part::NewPage,
                esc()?,
                Part::Ended,
                Part::OwnPage,
            ]),
            Self::Window => Ok(Vec::new()),
            Self::Hang | Self::Crash | Self::Exit => {
                error(format!("{} needs a file built for it", self.name()))
            }
        }
    }
}

/// What is done in one typed start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    /// The program's lines.
    pub lines: Lines,
    /// What is done once the program is there.
    pub parts: Vec<Part>,
}

impl Typed {
    /// No key at all: the program is waited for, and the window is closed. Its record is one in which nobody
    /// typed.
    #[must_use]
    pub fn quiet(lines: Lines) -> Self {
        Self {
            lines,
            parts: Vec::new(),
        }
    }

    /// Esc alone, which ends the program at once where nothing was typed. Then one of the system's own pages is there
    /// again, to be read.
    pub fn left(lines: Lines) -> Result<Self> {
        let esc = Part::Keys(Stroke::all(vec![Press::of("esc")?]));
        Ok(Self {
            lines,
            parts: vec![esc, Part::Ended, Part::OwnPage],
        })
    }

    /// `word`, and then the way out.
    pub fn word(lines: Lines, word: &Word, way_out: WayOut) -> Result<Self> {
        let mut parts = vec![
            Part::Keys(Stroke::all(Press::text(word.text())?)),
            Part::NewPage,
        ];
        parts.extend(way_out.parts()?);
        Ok(Self { lines, parts })
    }

    /// The lines "1" to `most`, one after the other, with a look at the page after each, and then Esc (K12).
    pub fn numbered(lines: Lines, most: usize) -> Result<Self> {
        let mut parts = Vec::new();
        for number in 1..=most {
            let before = if number == 1 { "" } else { "\n" };
            let line = Press::text(&format!("{before}{number}"))?;
            parts.extend([Part::Keys(Stroke::all(line)), Part::NewPage]);
        }
        parts.extend(WayOut::Esc.parts()?);
        Ok(Self { lines, parts })
    }

    /// Its keys in order, over all its parts.
    fn strokes(&self) -> impl Iterator<Item = &Stroke> {
        self.parts.iter().flat_map(|part| match part {
            Part::Keys(strokes) => strokes.as_slice(),
            Part::NewPage | Part::SamePage | Part::Ended | Part::OwnPage => &[],
        })
    }

    /// How many keys it sends if nothing stops it. On QEMU's second line the press and the release are two.
    #[must_use]
    pub fn keys(&self) -> usize {
        self.strokes().count()
    }

    /// Whether it holds a key down, so that it needs QEMU's second line.
    #[must_use]
    pub fn holds_a_key(&self) -> bool {
        self.strokes()
            .any(|stroke| stroke.press.is_on_the_second_line())
    }

    /// `word`, then two Esc right after each other, and one more once the page has stood after them (J9).
    pub fn second_esc(lines: Lines, word: &Word) -> Result<Self> {
        let esc = |after| -> Result<Stroke> {
            Ok(Stroke {
                press: Press::of("esc")?.held(ESC_HELD)?,
                after,
            })
        };
        Ok(Self {
            lines,
            parts: vec![
                Part::Keys(Stroke::all(Press::text(word.text())?)),
                Part::NewPage,
                Part::Keys(vec![esc(Duration::ZERO)?, esc(ESC_AGAIN_AFTER)?]),
                Part::NewPage,
                Part::Keys(vec![esc(Duration::ZERO)?]),
                Part::Ended,
                Part::OwnPage,
            ],
        })
    }
}

/// Why a typed start stopped before its last part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// The record has no line that the program has begun.
    NoLine(&'static str),
    /// It has, and no page of the program's stood.
    NoPage,
    /// QEMU didn't take a key: what [`Typist::outcome`] says of it.
    Key(String),
    /// The program had ended before this tool was done with it.
    Ended,
    /// After the keys no other page stood.
    NoNewPage,
    /// The page changed where it had to stay as it was. The picture that shows it is the last one kept.
    Changed,
    /// The record doesn't say that the program ended by itself.
    NoEnd(&'static str),
    /// It does, and none of the system's own pages came back.
    NoOwnPage,
    /// The start ended, or reached its time limit.
    Cut,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoLine(line) => write!(
                f,
                "no such line in the record, {} s after the checks' last one: {line:?}",
                BEGINS_WITHIN.as_secs()
            ),
            Self::NoPage => write!(
                f,
                "the program had begun, and no page of its own stood still for {} s",
                STOOD.as_secs()
            ),
            Self::Key(why) => f.write_str(why),
            Self::Ended => f.write_str("the program had ended before the tool was done with it"),
            Self::NoNewPage => write!(
                f,
                "no other page stood still within {} s of the keys",
                FOLLOWS_WITHIN.as_secs()
            ),
            Self::Changed => write!(
                f,
                "the page changed within {} s of keys that had to change nothing",
                STAYS_FOR.as_secs()
            ),
            Self::NoEnd(line) => write!(
                f,
                "no such line in the record, {} s after the way out: {line:?}",
                FOLLOWS_WITHIN.as_secs()
            ),
            Self::NoOwnPage => {
                f.write_str("the program had ended, and the system's own page did not come back")
            }
            Self::Cut => {
                f.write_str("the start ended or reached its time limit before the tool was done")
            }
        }
    }
}

/// One reading of the screen, and of this start's own record.
#[derive(Debug)]
pub struct Moment<'a> {
    /// A moment after the picture was taken.
    pub now: Instant,
    /// The picture.
    pub picture: &'a Image,
    /// Whether it shows one of the system's own two pages.
    pub own_page: bool,
    /// The record, empty as long as the checks' last line isn't in it.
    pub record: &'a Record,
}

/// What to do now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Do {
    /// Nothing until the next reading.
    Wait,
    /// Read the package's folder: the first look.
    Look,
    /// Send these keys, without a look at the screen between them.
    Type(Vec<Stroke>),
    /// Leave the start.
    Leave,
}

/// How far a typed start has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// Before the program's page.
    Program,
    /// In its parts.
    Parts,
    /// After the last one, or stopped.
    Over,
}

/// The steps of one typed start.
#[derive(Debug)]
pub struct Steps {
    lines: Lines,
    parts: VecDeque<Part>,
    at: At,
    /// Since when it waits for what it waits for.
    since: Option<Instant>,
    /// A picture that may stand, and when it was first there.
    standing: Option<(Image, Instant)>,
    /// Each page that stood: the first one before any key. After [`Stop::Changed`] the last one is the picture
    /// that shows the change, and it need not have stood.
    pages: Vec<Image>,
    stop: Option<Stop>,
}

impl Steps {
    /// Before the start.
    #[must_use]
    pub fn new(typed: &Typed) -> Self {
        Self {
            lines: typed.lines,
            parts: typed.parts.iter().cloned().collect(),
            at: At::Program,
            since: None,
            standing: None,
            pages: Vec::new(),
            stop: None,
        }
    }

    /// What to do after this reading.
    pub fn next(&mut self, moment: &Moment<'_>) -> Do {
        match self.at {
            At::Program => self.program(moment),
            At::Parts => self.part(moment),
            At::Over => Do::Leave,
        }
    }

    /// What became of the keys that [`Do::Type`] asked for.
    pub fn typed(&mut self, outcome: std::result::Result<String, String>) {
        if let Err(why) = outcome {
            self.stopped(Stop::Key(why));
        }
    }

    fn stopped(&mut self, why: Stop) -> Do {
        self.stop.get_or_insert(why);
        self.at = At::Over;
        Do::Leave
    }

    fn program(&mut self, moment: &Moment<'_>) -> Do {
        if moment.record.around_last().is_none() {
            return Do::Wait;
        }
        let since = *self.since.get_or_insert(moment.now);
        if has(moment.record, self.lines.ended) {
            return self.stopped(Stop::Ended);
        }
        let begun = has(moment.record, self.lines.started);
        if begun && self.stands(moment, false) {
            self.at = At::Parts;
            self.since = None;
            return Do::Look;
        }
        if moment.now - since <= BEGINS_WITHIN {
            return Do::Wait;
        }
        let why = if begun {
            Stop::NoPage
        } else {
            Stop::NoLine(self.lines.started)
        };
        self.stopped(why)
    }

    fn part(&mut self, moment: &Moment<'_>) -> Do {
        let ended = has(moment.record, self.lines.ended);
        // More than one part can be done by one reading, so that a way out follows its picture at once.
        while let Some(part) = self.parts.pop_front() {
            let (done, else_why) = match &part {
                Part::Keys(_) | Part::NewPage | Part::SamePage if ended => {
                    return self.stopped(Stop::Ended);
                }
                Part::Keys(strokes) => return Do::Type(strokes.clone()),
                Part::NewPage => (self.stands(moment, false), Stop::NoNewPage),
                Part::SamePage if self.pages.last() != Some(moment.picture) => {
                    self.pages.push(moment.picture.clone());
                    return self.stopped(Stop::Changed);
                }
                Part::SamePage => (self.stayed(moment.now), Stop::Changed),
                Part::Ended => (ended, Stop::NoEnd(self.lines.ended)),
                Part::OwnPage => (self.stands(moment, true), Stop::NoOwnPage),
            };
            if done {
                self.since = None;
                continue;
            }
            self.parts.push_front(part);
            let since = *self.since.get_or_insert(moment.now);
            return if moment.now - since > FOLLOWS_WITHIN {
                self.stopped(else_why)
            } else {
                Do::Wait
            };
        }
        // The record may still owe its line on the program's memory. A start that is left before it shows nothing of
        // that (K22), and one in which it doesn't come is judged by its record.
        if program_lines::owes_memory(moment.record) {
            let since = *self.since.get_or_insert(moment.now);
            if moment.now - since <= program_lines::MEMORY_WITHIN {
                return Do::Wait;
            }
        }
        self.at = At::Over;
        Do::Leave
    }

    /// Whether [`STAYS_FOR`] is over since the first reading after the keys.
    fn stayed(&self, now: Instant) -> bool {
        self.since.is_some_and(|since| now - since >= STAYS_FOR)
    }

    /// Whether a page, another one than the last that stood, has stood long enough: one of the system's own if
    /// `own_page`, and else one of the program's. Then its picture is kept.
    fn stands(&mut self, moment: &Moment<'_>, own_page: bool) -> bool {
        if moment.own_page != own_page || self.pages.last() == Some(moment.picture) {
            self.standing = None;
            return false;
        }
        let from = match &self.standing {
            Some((picture, from)) if picture == moment.picture => *from,
            _ => {
                self.standing = Some((moment.picture.clone(), moment.now));
                return false;
            }
        };
        if moment.now - from < STOOD {
            return false;
        }
        self.standing = None;
        self.pages.push(moment.picture.clone());
        true
    }
}

/// Whether `record` has the whole line `line` after the checks' last one.
fn has(record: &Record, line: &str) -> bool {
    record
        .around_last()
        .is_some_and(|(_, after)| after.iter().any(|there| there == line))
}

/// One start in which the tool types, while it runs.
#[derive(Debug)]
pub struct Typing {
    steps: Steps,
    typist: Typist,
    before: Option<Look>,
    began: Instant,
}

impl Typing {
    /// For a start that began at `began`. `second` is the socket of QEMU's second line, if this start has one.
    #[must_use]
    pub fn new(typed: &Typed, began: Instant, second: Option<PathBuf>) -> Self {
        Self {
            steps: Steps::new(typed),
            typist: Typist::new(began, keys::ANSWER_WITHIN, second),
            before: None,
            began,
        }
    }

    /// Does what follows from this reading, and says whether the start is to be left now. `folder` is the
    /// package's, and `last_line` gives its record's last line.
    pub fn go_on(
        &mut self,
        moment: &Moment<'_>,
        monitor: &mut Monitor,
        folder: &Path,
        last_line: impl Fn() -> String,
    ) -> bool {
        match self.steps.next(moment) {
            Do::Wait => false,
            Do::Look => {
                self.before = Some(Look::at(folder));
                false
            }
            Do::Type(strokes) => {
                self.typist.strokes(monitor, &strokes, last_line);
                self.steps.typed(self.typist.outcome());
                false
            }
            Do::Leave => true,
        }
    }

    /// Why it stopped before its last part, if it did.
    #[must_use]
    pub fn stop(&self) -> Option<&Stop> {
        self.steps.stop.as_ref()
    }

    /// Lets each key go that is still held ([`Typist::let_go`]). It comes before QEMU is asked to quit.
    pub fn let_go(&mut self, last_line: impl Fn() -> String) -> std::result::Result<(), String> {
        self.typist.let_go(last_line)
    }

    /// Takes the second look at `folder`. `ended` is when QEMU and the start file had both ended, or `None` if
    /// one of them is still there. `by_force`: they did not end when they were asked.
    #[must_use]
    pub fn end(mut self, folder: &Path, ended: Option<Instant>, by_force: bool) -> Gave {
        if self.steps.at != At::Over {
            self.steps.stopped(Stop::Cut);
        }
        Gave {
            began: self.began,
            typist: self.typist,
            before: self.before,
            after: Look::at(folder),
            ended,
            by_force,
            pages: self.steps.pages,
            stop: self.steps.stop,
        }
    }
}

/// What a typed start gave.
#[derive(Debug)]
pub struct Gave {
    /// When the start began.
    pub began: Instant,
    /// The keys, with what became of each.
    pub typist: Typist,
    /// The first look, right before the first key.
    pub before: Option<Look>,
    /// The second one.
    pub after: Look,
    /// When QEMU and the start file had both ended. `None` if one of them was still there.
    pub ended: Option<Instant>,
    /// Whether this tool had to end them by force.
    pub by_force: bool,
    /// Each page that stood, in order: the program's before any key, the one with the word, those after it, and
    /// the system's own at the end if it came back. After [`Stop::Changed`] the last one is the picture that shows
    /// the change, and it need not have stood.
    pub pages: Vec<Image>,
    /// Why it stopped before its last part, if it did.
    pub stop: Option<Stop>,
}

/// Where the page with the word is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// Its picture has this SHA-256, and is held against [`KEPT`].
    Hash(String),
    /// Somebody has to read the picture of this name, since the word was made up for this start.
    ToRead(String),
}

/// One start that J10 can judge.
#[derive(Debug, Clone)]
pub struct One {
    start: Start,
    /// Whether it counts only once somebody has read its picture.
    to_read: bool,
}

/// How a start was made: J10's second start has to be made as the first one was.
#[derive(Debug, Clone)]
pub struct Made {
    /// The package's folder right after it was unpacked.
    pub package: Look,
    /// What the start file was given.
    pub options: Vec<String>,
    /// The way out.
    pub way_out: WayOut,
}

impl Gave {
    /// The page with the word on it, if it stood.
    #[must_use]
    pub fn page_with_the_word(&self) -> Option<&Image> {
        self.pages.get(1)
    }

    /// The start as J10 judges it, or why nothing was typed in it. `page` is the page with the word, `kept` the
    /// pictures that somebody has read, and `terminal` all that the start printed.
    pub fn judged(
        self,
        word: Word,
        page: Option<Page>,
        kept: &[(&str, &str)],
        made: Made,
        terminal: Vec<u8>,
    ) -> std::result::Result<One, String> {
        let stop = self.stop.as_ref().map(ToString::to_string);
        let (Some(before), Some(first_key)) = (&self.before, self.typist.first_key()) else {
            return Err(stop.unwrap_or_else(|| "no key was sent".to_owned()));
        };
        let to_read = matches!(page, Some(Page::ToRead(_)));
        let arrival = match (stop, page) {
            (Some(why), _) => Arrival::Unknown(why),
            (None, _) if self.by_force => Arrival::Unknown(
                "the start did not end when it was asked, so this tool ended it by force"
                    .to_owned(),
            ),
            (None, None) => Arrival::Unknown("no picture of its page was kept".to_owned()),
            (None, Some(Page::Hash(hash))) => on_the_page(&word, &hash, kept),
            (None, Some(Page::ToRead(name))) => Arrival::Seen {
                word: word.clone(),
                by: format!("only if whoever reads {name} finds it there"),
            },
        };
        let times = Times {
            began: self.began,
            first_key,
            // Something still there may go on writing, so the second look came too early.
            ended: self.ended.unwrap_or_else(Instant::now),
        };
        Ok(One {
            start: Start {
                written: Written::of(before, self.after, terminal, &times),
                word,
                arrival,
                package: made.package,
                options: made.options,
                way_out: made.way_out.name().to_owned(),
            },
            to_read,
        })
    }
}

/// What a page whose picture has this SHA-256 says about `word`.
fn on_the_page(word: &Word, hash: &str, kept: &[(&str, &str)]) -> Arrival {
    match kept.iter().find(|(text, _)| *text == word.text()) {
        None => Arrival::Unknown("nobody has read a picture of this word's page yet".to_owned()),
        Some((_, kept)) if *kept == hash => Arrival::Seen {
            word: word.clone(),
            by: format!("the whole page was the kept picture {hash}"),
        },
        Some(_) => Arrival::Unknown("the page was not the kept picture of this word".to_owned()),
    }
}

/// J10 on one way out. `again` makes the second start, with another word. **It's called at most once:** if the
/// first start has an open find and nothing in it fails at once. That holds also where the first start shows
/// nothing by itself, since the second can still show a leak.
///
/// A start whose picture somebody has to read never passes here. At best it's for a person.
pub fn j10(
    first: std::result::Result<One, String>,
    again: impl FnOnce() -> Result<std::result::Result<One, String>>,
) -> Result<(Outcome, String)> {
    let One { start, to_read } = match first {
        Ok(first) => first,
        Err(why) => return Ok((Outcome::NotRun, why)),
    };
    let by_itself = judge(&start.word, &start.arrival, &start.written);
    let open = open_finds(&start.word, &start.written);
    let (outcome, words) = if by_itself.0 == Outcome::Failed || open.is_empty() {
        by_itself
    } else {
        let unsettled = |why: String| {
            let first = tell(&open);
            let words = format!(
                "not settled, since the second start came to nothing: {why}. In the first start {first}"
            );
            (Outcome::NotRun, words)
        };
        match again()? {
            Ok(second) if second.to_read => unsettled("nobody has read its picture".to_owned()),
            Ok(second) => settle(&start, &second.start),
            Err(why) => unsettled(why),
        }
    };
    let outcome = if to_read && outcome == Outcome::Passed {
        Outcome::ForAPerson
    } else {
        outcome
    };
    Ok((outcome, words))
}

/// J10 as a whole, by its `rows`: one for each way out, by its name, and one for every other typed start. It has
/// passed only if each of them has, and if there is one for each of the five ways out.
#[must_use]
pub fn whole(rows: &[(&str, Outcome)]) -> (Outcome, String) {
    let mut failed = Vec::new();
    let mut open = Vec::new();
    for (name, outcome) in rows {
        match outcome {
            Outcome::Passed => {}
            Outcome::Failed => failed.push(*name),
            Outcome::NotRun | Outcome::ForAPerson => open.push(*name),
        }
    }
    if !failed.is_empty() {
        return (Outcome::Failed, format!("after {}", failed.join(", ")));
    }
    for way in WayOut::ALL.map(WayOut::name) {
        if rows.iter().all(|(name, _)| *name != way) {
            open.push(way);
        }
    }
    if open.is_empty() {
        let all: Vec<&str> = rows.iter().map(|(name, _)| *name).collect();
        (Outcome::Passed, format!("after {}", all.join(", ")))
    } else {
        let words = format!("no pass yet after {}", open.join(", "));
        (Outcome::NotRun, words)
    }
}

/// J9's second Esc, in a start made by [`Typed::second_esc`]: one that came before the question could have
/// stood for 300 ms must not end the program, and one a second after the question must.
///
/// **The time is judged first,** by the keys' own times alone. So what the program did can't decide whether the
/// test counts. It is no pass by itself: only the twin that shows each event can show that the second Esc
/// arrived, and that it was no repeat.
///
/// An end too soon is a failure, whatever could excuse it. The kernel notes a key's time when the key reaches it.
/// So if the machine stood still between QEMU's answer and that moment, the kernel's time for the second Esc is
/// later than the tool's, and a right program may end. The words say so, and that only the twin can tell.
#[must_use]
pub fn second_esc(sent: &[Sent], stop: Option<&Stop>) -> (Outcome, String) {
    let esc: Vec<&Sent> = sent
        .iter()
        .filter(|sent| sent.command.starts_with("sendkey esc"))
        .collect();
    let two = match esc.as_slice() {
        [first, second, ..] if first.taken == Taken::Yes && second.taken == Taken::Yes => {
            second.answered.saturating_sub(first.at) + ESC_HELD
        }
        _ => {
            let why = stop.map_or("the two Esc were not sent".to_owned(), ToString::to_string);
            return (Outcome::NotRun, why);
        }
    };
    let time = format!(
        "the second Esc came {} ms after the first at most",
        two.as_millis()
    );
    if two >= TOO_EARLY {
        return (
            Outcome::NotRun,
            format!(
                "{time}, and this counts only under {} ms",
                TOO_EARLY.as_millis()
            ),
        );
    }
    match stop {
        Some(Stop::Ended) => (
            Outcome::Failed,
            format!(
                "{time}, and the program had ended before the third. This is a fault, unless the machine stood \
                 still between the two, which only the kernel's own times can show, in the test program that \
                 shows each key"
            ),
        ),
        Some(Stop::NoEnd(_)) => (
            Outcome::Failed,
            format!(
                "{time}. The third came at least 1 s after a page that stood, and did not end the program"
            ),
        ),
        Some(why) => (Outcome::NotRun, format!("{time}, but {why}")),
        None => (
            Outcome::NotRun,
            format!(
                "{time}, and did not end the program. The third came at least 1 s after a page that stood, and \
                 ended it. This counts once the page between them is known to be the question, and once the \
                 test program that shows each key has shown both at this pace, the first let go before the \
                 second. It doesn't show that the limit is 300 ms"
            ),
        ),
    }
}

/// The words of one run. None is used twice, and none has a part in the package as it ships or in the record of
/// an earlier start.
#[derive(Debug)]
pub struct Words {
    package: Look,
    /// What is not used, or not used again.
    not: Vec<&'static str>,
    earlier: Vec<Vec<u8>>,
}

impl Words {
    /// For this package, as it was unpacked. Gives the numbers of the words, from 1, that it has a part of.
    #[must_use]
    pub fn of(package: Look) -> (Self, Vec<usize>) {
        let mut numbers = Vec::new();
        let mut not = Vec::new();
        for (number, text) in (1..).zip(WORDS) {
            if Word::new(text).is_ok_and(|word| stands_before(&word, &package)) {
                numbers.push(number);
                not.push(text);
            }
        }
        let words = Self {
            package,
            not,
            earlier: Vec::new(),
        };
        (words, numbers)
    }

    /// Another start has written this record.
    pub fn after(&mut self, record: Vec<u8>) {
        self.earlier.push(record);
    }

    /// The first word of the list that can still be used. It isn't used again.
    pub fn of_the_list(&mut self) -> Result<Word> {
        let earlier: Vec<&[u8]> = self.earlier.iter().map(Vec::as_slice).collect();
        let word = Word::choose(&self.not, &earlier)?;
        self.not
            .extend(WORDS.iter().filter(|text| **text == word.text()));
        Ok(word)
    }

    /// A word made up from the bytes of `random`.
    pub fn made_up(&self, random: &mut impl Read) -> Result<Word> {
        let earlier: Vec<&[u8]> = self.earlier.iter().map(Vec::as_slice).collect();
        for _ in 0..100 {
            let word = Word::made_up(random, &earlier)?;
            if !stands_before(&word, &self.package) {
                return Ok(word);
            }
        }
        Err(Error("each made-up word had a part in the package".into()))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::events::tests::{Came, FIRST, YES, made_up_line};
    use crate::keys::tests::{made_up, repeated};
    use crate::letters::Letters;
    use crate::record::{CHECKS_ENDED, LAST, Last};
    use crate::shim::Settings;
    use crate::start::{self, Plan, Seen};
    use crate::system;
    use std::cell::Cell;
    use std::io::Write as _;
    use std::os::unix::net::UnixListener;
    use std::thread::{JoinHandle, sleep};

    /// How long the made-up readings are apart, as the real ones.
    const EVERY: Duration = Duration::from_millis(250);
    /// How many of them a page needs until it has stood long enough.
    const STANDS: usize = 5;
    /// The colour of the system's own page.
    const OWN: u8 = 9;

    fn word() -> Word {
        Word::new(WORDS[0]).unwrap()
    }

    /// A record whose lines after the checks' last one are these.
    fn record(after: &[&str]) -> Record {
        let before = ["intuence-kernel: RESULT: all 87 checks passed.", LAST];
        let lines = before.iter().chain(after);
        Record {
            lines: lines.map(|line| (*line).to_owned()).collect(),
            ..Record::default()
        }
    }

    fn begun() -> Record {
        record(&[LINES.started])
    }

    /// The program's last line, on its memory.
    const FREE: &str = "intuence-kernel: alpha: typing program: all its memory is free again";

    fn ended() -> Record {
        record(&[LINES.started, LINES.ended, FREE])
    }

    /// A page of one colour. [`OWN`] is the system's own.
    fn picture(colour: u8) -> Image {
        Image::filled(4, 3, [colour; 3])
    }

    fn keys(names: &[&str]) -> Do {
        let presses = names.iter().map(|name| Press::of(name).unwrap()).collect();
        Do::Type(Stroke::all(presses))
    }

    /// The steps with made-up readings.
    struct Play {
        steps: Steps,
        now: Instant,
    }

    impl Play {
        fn new(typed: &Typed) -> Self {
            Self {
                steps: Steps::new(typed),
                now: Instant::now(),
            }
        }

        /// One reading.
        fn read(&mut self, colour: u8, record: &Record) -> Do {
            self.now += EVERY;
            self.steps.next(&Moment {
                now: self.now,
                picture: &picture(colour),
                own_page: colour == OWN,
                record,
            })
        }

        /// The same reading until something is to be done, and how many it took.
        fn until(&mut self, colour: u8, record: &Record) -> (usize, Do) {
            (1..1000)
                .map(|n| (n, self.read(colour, record)))
                .find(|(_, what)| *what != Do::Wait)
                .unwrap()
        }

        /// Up to the page with the word on it: page 1 before the keys, and page 2 after them.
        fn with_the_word(typed: &Typed) -> Self {
            let mut play = Self::new(typed);
            assert_eq!(play.until(1, &begun()), (STANDS, Do::Look));
            assert!(matches!(play.read(1, &begun()), Do::Type(_)));
            play.steps.typed(Ok(String::new()));
            play
        }
    }

    #[test]
    fn a_word_and_esc_go_out_in_their_order() {
        let word = word();
        let mut play = Play::new(&Typed::word(LINES, &word, WayOut::Esc).unwrap());
        // Before the checks' last line nothing counts, not even the program's own.
        let early = Record {
            lines: vec![LINES.started.to_owned()],
            ..Record::default()
        };
        for _ in 0..200 {
            assert_eq!(play.read(1, &early), Do::Wait);
        }
        // Nor does one of the system's own pages after it, or one that does not stand.
        for colour in [OWN, OWN, OWN, OWN, OWN, OWN, 1, 2, 1, 2, 1, 2, OWN] {
            assert_eq!(play.read(colour, &begun()), Do::Wait);
        }
        // No key goes out before the first look, and it is a step of its own.
        assert_eq!(play.until(1, &begun()), (STANDS, Do::Look));
        let letters: Vec<String> = word.text().chars().map(String::from).collect();
        let letters: Vec<&str> = letters.iter().map(String::as_str).collect();
        assert_eq!(play.read(1, &begun()), keys(&letters));
        play.steps.typed(Ok(String::new()));
        // The page from before the keys isn't a new one, however long it stands.
        for colour in [1, 1, 1, 1, 1, 1, 1, 2, 3, 2, 3] {
            assert_eq!(play.read(colour, &begun()), Do::Wait);
        }
        // Esc follows its picture at once, so that the picture shows the page right before the way out.
        assert_eq!(play.until(2, &begun()), (STANDS, keys(&["esc"])));
        assert_eq!(play.until(3, &begun()), (STANDS, keys(&["esc"])));
        for colour in [3, 3, OWN] {
            assert_eq!(play.read(colour, &begun()), Do::Wait);
        }
        assert_eq!(play.until(OWN, &ended()), (STANDS, Do::Leave));
        assert_eq!(play.read(OWN, &ended()), Do::Leave);
        assert_eq!(play.steps.stop, None);
        assert_eq!(play.steps.pages, [1, 2, 3, OWN].map(picture));
    }

    #[test]
    fn numbered_lines_have_a_look_at_the_page_after_each() {
        let typed = Typed::numbered(LINES, 3).unwrap();
        let line = |names: &[&str]| match keys(names) {
            Do::Type(strokes) => Part::Keys(strokes),
            other => panic!("{other:?}"),
        };
        let esc = || line(&["esc"]);
        let wanted = [
            line(&["1"]),
            Part::NewPage,
            line(&["ret", "2"]),
            Part::NewPage,
            line(&["ret", "3"]),
            Part::NewPage,
            esc(),
            Part::NewPage,
            esc(),
            Part::Ended,
            Part::OwnPage,
        ];
        assert_eq!(typed.parts, wanted);
    }

    #[test]
    fn one_esc_leaves_the_program_and_its_line_on_the_memory_is_waited_for() {
        let typed = Typed::left(LINES).unwrap();
        assert_eq!(typed.keys(), 1);
        let owes = record(&[LINES.started, LINES.ended]);
        let left = || {
            let mut play = Play::new(&typed);
            assert_eq!(play.until(1, &begun()), (STANDS, Do::Look));
            assert_eq!(play.read(1, &begun()), keys(&["esc"]));
            play.steps.typed(Ok(String::new()));
            play
        };
        let mut play = left();
        assert_eq!(play.until(OWN, &ended()), (STANDS, Do::Leave));
        assert_eq!(play.steps.stop, None);

        // The page is there again, and the line comes later.
        let mut play = left();
        for _ in 0..600 {
            assert_eq!(play.read(OWN, &owes), Do::Wait);
        }
        assert_eq!(play.read(OWN, &ended()), Do::Leave);
        assert_eq!(play.steps.stop, None);

        // It never comes: 180 s from the page on, and then the record is judged.
        let mut play = left();
        let waits =
            STANDS + (program_lines::MEMORY_WITHIN.as_millis() / EVERY.as_millis()) as usize;
        assert_eq!(play.until(OWN, &owes), (waits + 1, Do::Leave));
        assert_eq!(play.steps.stop, None);

        // Esc that does nothing, and a page that doesn't come back.
        let mut play = left();
        assert_eq!(play.until(1, &begun()), (62, Do::Leave));
        assert_eq!(play.steps.stop, Some(Stop::NoEnd(LINES.ended)));
        let mut play = left();
        assert_eq!(play.until(1, &ended()), (62, Do::Leave));
        assert_eq!(play.steps.stop, Some(Stop::NoOwnPage));
    }

    #[test]
    fn a_window_is_closed_right_after_the_picture_and_nobody_may_type_at_all() {
        let mut play = Play::with_the_word(&Typed::word(LINES, &word(), WayOut::Window).unwrap());
        assert_eq!(play.until(2, &begun()), (STANDS, Do::Leave));
        assert_eq!(play.steps.stop, None);

        let quiet = Typed::quiet(LINES);
        assert_eq!(quiet.keys(), 0);
        let mut play = Play::new(&quiet);
        assert_eq!(play.until(1, &begun()), (STANDS, Do::Look));
        assert_eq!(play.read(1, &begun()), Do::Leave);
        assert_eq!(play.steps.stop, None);

        // The three others are not made with the package's own file.
        for way_out in WayOut::ALL {
            let made = Typed::word(LINES, &word(), way_out).is_ok();
            assert_eq!(made, way_out.is_the_packages_own(), "{way_out:?}");
        }
    }

    #[test]
    fn a_step_that_is_not_reached_stops_the_start() {
        let word = Typed::word(LINES, &word(), WayOut::Esc).unwrap();
        // More than 30 s after the first reading with the checks' last line, and no key goes out.
        let late = "intuence-kernel: alpha: typing program: started late";
        for record in [record(&[]), record(&[late])] {
            let mut play = Play::new(&word);
            assert_eq!(play.until(1, &record), (122, Do::Leave));
            assert_eq!(play.steps.stop, Some(Stop::NoLine(LINES.started)));
            let words = play.steps.stop.unwrap().to_string();
            assert!(
                words.starts_with("no such line in the record, 30 s"),
                "{words}"
            );
        }
        let mut play = Play::new(&word);
        let mut colours = (0..200).map(|n| n % 2);
        while play.read(colours.next().unwrap(), &begun()) == Do::Wait {}
        assert_eq!(play.steps.stop, Some(Stop::NoPage));
        let mut play = Play::new(&word);
        assert_eq!(play.read(1, &ended()), Do::Leave);
        assert_eq!(play.steps.stop, Some(Stop::Ended));

        // No other page, by the program or by the system, 15 s after the keys.
        for colour in [1, OWN] {
            let mut play = Play::with_the_word(&word);
            assert_eq!(play.until(colour, &begun()), (62, Do::Leave));
            assert_eq!(play.steps.stop, Some(Stop::NoNewPage));
        }
        // It ends before Esc goes out.
        let mut play = Play::with_the_word(&word);
        assert_eq!(play.read(2, &ended()), Do::Leave);
        assert_eq!(play.steps.stop, Some(Stop::Ended));

        for (record, colour, stop) in [
            (begun(), OWN, Stop::NoEnd(LINES.ended)),
            (ended(), 3, Stop::NoOwnPage),
        ] {
            let mut play = Play::with_the_word(&word);
            play.until(2, &begun());
            play.until(3, &begun());
            assert_eq!(play.until(colour, &record), (62, Do::Leave));
            assert_eq!(play.steps.stop, Some(stop));
        }

        // A key that QEMU didn't take: nothing follows it.
        let mut play = Play::new(&word);
        play.until(1, &begun());
        play.read(1, &begun());
        play.steps.typed(Err("key 2 of 12".to_owned()));
        assert_eq!(play.read(2, &begun()), Do::Leave);
        assert_eq!(play.steps.stop, Some(Stop::Key("key 2 of 12".to_owned())));
        assert_eq!(play.steps.pages.len(), 1);
    }

    #[test]
    fn the_second_esc_goes_out_without_a_look_and_the_third_after_one() {
        let typed = Typed::second_esc(LINES, &word()).unwrap();
        assert_eq!(typed.keys(), 15);
        let mut play = Play::with_the_word(&typed);
        let commands = |what: Do| match what {
            Do::Type(strokes) => strokes
                .iter()
                .map(|stroke| (stroke.press.command(), stroke.after.as_millis()))
                .collect::<Vec<_>>(),
            other => panic!("{other:?}"),
        };
        let esc = |after| ("sendkey esc 20".to_owned(), after);
        assert_eq!(commands(play.until(2, &begun()).1), [esc(0), esc(60)]);
        // The first has been let go before the second is pressed, and QEMU's queue is empty.
        assert!(keys::queue_empties_after(ESC_HELD) < ESC_AGAIN_AFTER);
        assert_eq!(commands(play.until(3, &begun()).1), [esc(0)]);
        assert_eq!(play.until(OWN, &ended()), (STANDS, Do::Leave));
        assert_eq!(play.steps.stop, None);
    }

    #[test]
    fn a_page_that_has_to_stay_is_looked_at_for_two_seconds() {
        let one = |name| Part::Keys(Stroke::all(vec![Press::of(name).unwrap()]));
        let typed = Typed {
            lines: LINES,
            parts: vec![
                one("x"),
                Part::NewPage,
                one("ctrl-x"),
                Part::SamePage,
                one("esc"),
                Part::NewPage,
            ],
        };
        assert_eq!(typed.keys(), 3);
        let there = || {
            let mut play = Play::with_the_word(&typed);
            assert_eq!(play.until(2, &begun()), (STANDS, keys(&["ctrl-x"])));
            play
        };
        // Two seconds from the first reading after the keys. Then the next key goes out.
        let mut play = there();
        assert_eq!(play.until(2, &begun()), (9, keys(&["esc"])));
        assert_eq!(play.until(3, &begun()), (STANDS, Do::Leave));
        assert_eq!(play.steps.stop, None);
        assert_eq!(play.steps.pages, [1, 2, 3].map(picture));

        // The first other picture stops the start and is kept, at the first reading and at the last one.
        for same in [0, 8] {
            let mut play = there();
            for _ in 0..same {
                assert_eq!(play.read(2, &begun()), Do::Wait);
            }
            assert_eq!(play.read(4, &begun()), Do::Leave);
            assert_eq!(play.steps.stop, Some(Stop::Changed));
            assert_eq!(play.steps.pages, [1, 2, 4].map(picture));
        }
        let mut play = there();
        assert_eq!(play.read(2, &ended()), Do::Leave);
        assert_eq!(play.steps.stop, Some(Stop::Ended));
    }

    #[test]
    fn j9_is_judged_by_its_time_first() {
        let esc = |at, answered, taken| Sent {
            at: Duration::from_millis(at),
            answered: Duration::from_millis(answered),
            command: "sendkey esc 20".to_owned(),
            taken,
            before: String::new(),
            after: String::new(),
        };
        let letter = Sent {
            command: "sendkey q".to_owned(),
            ..esc(900, 910, Taken::Yes)
        };
        let judged = |answered, taken: Taken, stop: Option<&Stop>| {
            let sent = [
                letter.clone(),
                esc(1000, 1001, Taken::Yes),
                esc(1061, answered, taken),
                esc(3000, 3001, Taken::Yes),
            ];
            second_esc(&sent, stop)
        };
        let no_end = Stop::NoEnd(LINES.ended);
        for (stop, in_time) in [
            (Some(&Stop::Ended), Outcome::Failed),
            (Some(&no_end), Outcome::Failed),
            (Some(&Stop::NoNewPage), Outcome::NotRun),
            (Some(&Stop::Cut), Outcome::NotRun),
            // Never a pass by itself.
            (None, Outcome::NotRun),
        ] {
            let (outcome, words) = judged(1229, Taken::Yes, stop);
            assert_eq!(outcome, in_time, "{words}");
            assert!(
                words.starts_with("the second Esc came 249 ms after"),
                "{words}"
            );
            assert!(!words.contains("counts only under"), "{words}");
            // One millisecond more, and it says nothing, whatever the program did.
            let (outcome, words) = judged(1230, Taken::Yes, stop);
            assert_eq!(outcome, Outcome::NotRun, "{words}");
            assert!(words.ends_with("this counts only under 250 ms"), "{words}");
        }
        // An end too soon stays a failure, and its words name the one case that only the kernel's times can show.
        let (_, words) = judged(1229, Taken::Yes, Some(&Stop::Ended));
        assert!(
            words.contains("unless the machine stood still between the two"),
            "an end too soon: {words}"
        );
        // A key that wasn't taken has no time.
        let lost = Stop::Key("key 3 of 4".to_owned());
        let (outcome, words) = judged(1100, Taken::NotSent(2), Some(&lost));
        assert_eq!((outcome, words.as_str()), (Outcome::NotRun, "key 3 of 4"));
        assert_eq!(second_esc(&[letter], None).0, Outcome::NotRun);
    }

    /// What a made-up start leaves: its folder, and what it gave.
    struct Played {
        folder: PathBuf,
        package: Look,
        gave: Gave,
        commands: Vec<String>,
    }

    /// The hash of the page with a word, as if somebody had read it.
    const HASH: &str = "a made-up hash";
    const READ: &[(&str, &str)] = &[(WORDS[0], HASH), (WORDS[1], HASH)];

    /// A start in which this word is typed and left by Esc, with a made-up control line that gives these
    /// answers. The record ends as `log`.
    fn played(name: &str, word: &Word, answers: Vec<Option<&'static str>>, log: &str) -> Played {
        let folder = system::temporary(name).unwrap();
        std::fs::write(folder.join("start.sh"), "a start file\n").unwrap();
        let package = Look::at(&folder);
        sleep(Duration::from_millis(1));
        let (socket, mut monitor, thread) = made_up(name, answers);
        let typed = Typed::word(LINES, word, WayOut::Esc).unwrap();
        let mut typing = Typing::new(&typed, Instant::now(), None);
        // The readings are made up, and their times too. The looks and the keys have real ones.
        let mut now = Instant::now();
        let readings = [
            (1, begun()),
            (1, begun()),
            (2, begun()),
            (3, begun()),
            (OWN, ended()),
        ];
        'start: for (colour, record) in readings {
            for _ in 0..STANDS {
                sleep(Duration::from_millis(1));
                now += EVERY;
                let moment = Moment {
                    now,
                    picture: &picture(colour),
                    own_page: colour == OWN,
                    record: &record,
                };
                if typing.go_on(&moment, &mut monitor, &folder, || "a line".to_owned()) {
                    break 'start;
                }
            }
        }
        std::fs::write(folder.join("intuence-log.txt"), log).unwrap();
        let ended = Instant::now();
        sleep(Duration::from_millis(1));
        let gave = typing.end(&folder, Some(ended), false);
        drop(monitor);
        std::fs::remove_dir_all(socket).unwrap();
        Played {
            folder,
            package,
            gave,
            commands: thread.join().unwrap(),
        }
    }

    /// The same where QEMU takes each key.
    fn all_taken(name: &str, word: &Word, log: &str) -> Played {
        played(name, word, vec![Some(""); 14], log)
    }

    impl Played {
        fn judged(self, word: &Word, page: Option<Page>) -> std::result::Result<One, String> {
            let made = Made {
                package: self.package,
                options: Vec::new(),
                way_out: WayOut::Esc,
            };
            let terminal = b"Its result: all 87 checks passed.\n".to_vec();
            let one = self.gave.judged(word.clone(), page, READ, made, terminal);
            std::fs::remove_dir_all(self.folder).unwrap();
            one
        }
    }

    fn kept() -> Option<Page> {
        Some(Page::Hash(HASH.to_owned()))
    }

    /// A record in which nothing is typed.
    const CLEAN: &str = "every check passed\n";
    /// A record in which 12, 13, 18 and 005 would be letters of the first word, and an open find.
    const CLOCK: &str =
        "wall clock: 2026-12-23T13:41:18Z (Unix time 1798033278.005), from the CMOS RTC\n";

    /// J10 where no second start may be made.
    fn alone(first: std::result::Result<One, String>) -> (Outcome, String) {
        j10(first, || panic!("a second start")).unwrap()
    }

    #[test]
    fn a_start_passes_only_with_the_kept_picture_of_its_word() {
        let word = word();
        let start = all_taken("typed-pass", &word, CLEAN);
        assert_eq!(start.gave.stop, None);
        assert_eq!(start.gave.pages, [1, 2, 3, OWN].map(picture));
        assert_eq!(start.gave.page_with_the_word(), Some(&picture(2)));
        let mut wanted: Vec<String> = word
            .text()
            .chars()
            .map(|letter| format!("sendkey {letter} 20"))
            .collect();
        wanted.extend(["sendkey esc 20".to_owned(), "sendkey esc 20".to_owned()]);
        assert_eq!(start.commands, wanted);
        let (outcome, words) = alone(start.judged(&word, kept()));
        assert_eq!(outcome, Outcome::Passed, "{words}");
        assert!(words.contains("start.sh, 13 bytes"), "{words}");

        let other = Word::new(WORDS[2]).unwrap();
        for (what, word, page, wanted, why) in [
            (
                "another picture",
                &word,
                Some(Page::Hash("another hash".to_owned())),
                Outcome::NotRun,
                "the page was not the kept picture of this word",
            ),
            (
                "no kept picture",
                &other,
                kept(),
                Outcome::NotRun,
                "nobody has read a picture of this word's page yet",
            ),
            (
                "no page",
                &word,
                None,
                Outcome::NotRun,
                "no picture of its page was kept",
            ),
            (
                "a made-up word",
                &word,
                Some(Page::ToRead("page 2".to_owned())),
                Outcome::ForAPerson,
                "only if whoever reads page 2 finds it there",
            ),
        ] {
            let start = all_taken("typed-page", word, CLEAN);
            let (outcome, words) = alone(start.judged(word, page));
            assert_eq!(outcome, wanted, "{what}: {words}");
            assert!(words.contains(why), "{what}: {words}");
        }
    }

    #[test]
    fn a_start_that_went_wrong_is_no_pass_and_hides_no_find() {
        type Wrong = fn(&mut Gave);
        let wrongs: [(&str, Wrong); 3] = [
            ("before QEMU had ended", |gave| gave.ended = None),
            ("ended it by force", |gave| gave.by_force = true),
            ("the start ended or reached its time limit", |gave| {
                gave.stop = Some(Stop::Cut);
            }),
        ];
        let word = word();
        let leak = format!("{CLEAN}a line with {} in it\n", word.text());
        for (why, change) in wrongs {
            let mut start = all_taken("typed-wrong", &word, CLEAN);
            change(&mut start.gave);
            let (outcome, words) = alone(start.judged(&word, kept()));
            assert_eq!(outcome, Outcome::NotRun, "{why}: {words}");
            assert!(words.contains(why), "{why}: {words}");

            let mut start = all_taken("typed-leak", &word, &leak);
            change(&mut start.gave);
            let (outcome, words) = alone(start.judged(&word, kept()));
            assert_eq!(outcome, Outcome::Failed, "{why}: {words}");
        }
        // A person's reading makes no pass of a find either.
        let start = all_taken("typed-leak", &word, &leak);
        let to_read = Some(Page::ToRead("page 2".to_owned()));
        assert_eq!(alone(start.judged(&word, to_read)).0, Outcome::Failed);
    }

    #[test]
    fn a_lost_key_ends_the_typing_and_the_start_is_searched_all_the_same() {
        let word = word();
        let refused = || vec![Some(""), Some(""), Some("a made-up refusal\r\n")];
        let start = played("typed-lost", &word, refused(), CLEAN);
        assert_eq!(start.commands.len(), 3);
        assert_eq!(start.gave.typist.sent().len(), 12);
        assert_eq!(start.gave.pages.len(), 1);
        let (outcome, words) = alone(start.judged(&word, None));
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        assert!(words.contains("key 3 of 12: QEMU refused it"), "{words}");
        let leak = &word.text()[..4];
        let start = played("typed-lost", &word, refused(), &format!("{CLEAN}{leak}\n"));
        assert_eq!(alone(start.judged(&word, None)).0, Outcome::Failed);

        // Where no key went out, nothing was typed, and there is nothing to search.
        let folder = system::temporary("typed-nobody").unwrap();
        let typing = Typing::new(&Typed::quiet(LINES), Instant::now(), None);
        let gave = typing.end(&folder, Some(Instant::now()), false);
        assert_eq!(gave.stop, Some(Stop::Cut));
        let made = Made {
            package: Look::at(&folder),
            options: Vec::new(),
            way_out: WayOut::Esc,
        };
        let one = gave.judged(word, None, READ, made, Vec::new());
        assert_eq!(alone(one), (Outcome::NotRun, Stop::Cut.to_string()));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_second_start_is_made_once_and_only_for_an_open_find() {
        let word = word();
        let other = Word::new(WORDS[1]).unwrap();
        let judge = |name: &str, word: &Word, log: &str, page| {
            all_taken(name, word, log).judged(word, page)
        };
        let calls = Cell::new(0);
        let settled = |first, second: std::result::Result<One, String>| {
            calls.set(0);
            let result = j10(first, || {
                calls.set(calls.get() + 1);
                Ok(second)
            });
            assert_eq!(calls.get(), 1);
            result.unwrap()
        };
        let first = |page| judge("typed-first", &word, CLOCK, page);
        let second = |log, page| judge("typed-second", &other, log, page);

        let (outcome, words) = settled(first(kept()), second(CLOCK, kept()));
        assert_eq!(outcome, Outcome::Passed, "{words}");
        assert!(words.contains("Chance is shown"), "{words}");
        // Also where the first start shows nothing by itself: the second can still show a leak.
        let (outcome, words) = settled(first(None), second(CLOCK, kept()));
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        let leak = format!("{CLOCK}{}\n", other.text());
        let (outcome, words) = settled(first(None), second(&leak, kept()));
        assert_eq!(outcome, Outcome::Failed, "{words}");
        // A word that a person has to read stays one after the second start.
        let to_read = || Some(Page::ToRead("page 2".to_owned()));
        let (outcome, words) = settled(first(to_read()), second(CLOCK, kept()));
        assert_eq!(outcome, Outcome::ForAPerson, "{words}");

        // A second start that came to nothing settles nothing, and the first one's find is told.
        for (second, why) in [
            (Err("no key was sent".to_owned()), "no key was sent"),
            (second(CLOCK, to_read()), "nobody has read its picture"),
        ] {
            let (outcome, words) = settled(first(kept()), second);
            assert_eq!(outcome, Outcome::NotRun, "{words}");
            assert!(words.starts_with("not settled"), "{words}");
            assert!(words.contains(why) && words.contains("four numbers in intuence-log.txt"));
        }

        // After a find that fails at once there is none, and without an open find neither.
        let leak = format!("{CLOCK}{}\n", word.text());
        let failed = judge("typed-first", &word, &leak, kept());
        assert_eq!(alone(failed).0, Outcome::Failed);
        assert_eq!(alone(Err("no key".to_owned())).0, Outcome::NotRun);
    }

    #[test]
    fn j10_passes_as_a_whole_only_with_every_row() {
        let all = |outcome| {
            let ways = WayOut::ALL.into_iter().map(WayOut::name);
            let mut rows: Vec<(&str, Outcome)> = ways.map(|name| (name, outcome)).collect();
            rows.push(("another start", Outcome::Passed));
            rows
        };
        assert_eq!(whole(&all(Outcome::Passed)).0, Outcome::Passed);
        for at in 0..6 {
            for (outcome, wanted) in [
                (Outcome::Failed, Outcome::Failed),
                (Outcome::NotRun, Outcome::NotRun),
                (Outcome::ForAPerson, Outcome::NotRun),
            ] {
                let mut rows = all(Outcome::Passed);
                rows[at].1 = outcome;
                let (outcome, words) = whole(&rows);
                assert_eq!(outcome, wanted, "{words}");
                assert!(words.ends_with(rows[at].0), "{words}");
            }
        }
        // A failure is said even where others are not run, and a row that is missing is no pass.
        let mut rows = all(Outcome::NotRun);
        rows[3].1 = Outcome::Failed;
        assert_eq!(whole(&rows), (Outcome::Failed, "after a crash".to_owned()));
        let mut rows = all(Outcome::Passed);
        rows.remove(1);
        assert_eq!(
            whole(&rows),
            (
                Outcome::NotRun,
                "no pass yet after the window closed".to_owned()
            )
        );
    }

    #[test]
    fn no_word_is_typed_twice_or_has_a_part_in_the_package() {
        let folder = system::temporary("typed-words").unwrap();
        // Letters of the first word, in capitals, and of the twelfth.
        std::fs::write(folder.join("kernel"), "\u{7}QIJO\0ozaq\0").unwrap();
        let (mut words, numbers) = Words::of(Look::at(&folder));
        assert_eq!(numbers, [1, 12]);
        assert_eq!(words.of_the_list().unwrap().text(), WORDS[1]);
        // A part of the third word stands in an earlier start's record.
        words.after(CLEAN.as_bytes().to_vec());
        words.after(format!("{CLEAN}{}\n", &WORDS[2][4..8]).into_bytes());
        assert_eq!(words.of_the_list().unwrap().text(), WORDS[3]);
        let left: Vec<String> = std::iter::from_fn(|| words.of_the_list().ok())
            .map(|word| word.text().to_owned())
            .collect();
        let wanted: Vec<&str> = (4..24).filter(|at| *at != 11).map(|at| WORDS[at]).collect();
        assert_eq!(left, wanted);

        // The same bytes give the same word, until the package has a part of it.
        let bytes: Vec<u8> = (0..=255u8)
            .cycle()
            .map(|n| n.wrapping_mul(167).wrapping_add(n >> 3))
            .take(12 * 200)
            .collect();
        let first = words.made_up(&mut bytes.as_slice()).unwrap();
        assert_eq!(words.made_up(&mut bytes.as_slice()).unwrap(), first);
        std::fs::write(folder.join("kernel"), &first.text()[5..9]).unwrap();
        let (words, _) = Words::of(Look::at(&folder));
        assert_ne!(words.made_up(&mut bytes.as_slice()).unwrap(), first);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// What the made-up machine's pages of the program say. No result may have it.
    const ON_THE_PAGE: &str = "not an alpha";
    /// A start file that starts no QEMU. It says where the tool expects one, and waits for its end.
    const START_FILE: &str = "echo $$ > pid.txt\n\
        cat \"${PATH%%:*}/alpha-qa-stand-in.txt\" > settings.txt\n\
        while [ ! -e quit ]; do sleep 0.05; done\n\
        echo 'Its result: all 87 checks passed.'\n";

    fn draw(letters: &Letters, rows: &[&str]) -> Vec<u8> {
        let image = letters.draw(rows, 80, 1, [255; 3], [0; 3]).unwrap();
        image.to_ppm()
    }

    /// What the made-up machine shows once keys have come.
    pub(crate) enum Shown {
        /// The program's page with this sign on it.
        Page(&'static str),
        /// The program has ended by itself, and the system's last page is back.
        End,
    }

    /// A made-up machine for [`START_FILE`] in `folder`, which plays QEMU's control lines, writes the record
    /// and shows the pages. Page 1 stands for a second. Then the checks' last line is there, and the program
    /// begins `begins` after the machine did. From the first key on `shown` says what is there, by all the keys
    /// so far. It gives what came on both lines, `quit` too.
    fn machine(
        folder: PathBuf,
        begins: Duration,
        shown: fn(&[String]) -> Shown,
    ) -> JoinHandle<Vec<String>> {
        std::thread::spawn(move || {
            let settings = loop {
                let text = std::fs::read_to_string(folder.join("settings.txt"));
                if let Some(settings) = text.ok().and_then(|text| Settings::parse(&text).ok()) {
                    break settings;
                }
                sleep(Duration::from_millis(10));
            };
            let listener = UnixListener::bind(&settings.socket).unwrap();
            let came = Came::default();
            if let Some(events) = &settings.events {
                made_up_line(events, FIRST, vec![YES], Came::clone(&came));
            }
            std::fs::copy(folder.join("pid.txt"), &settings.pid).unwrap();
            let write = |line: &str| {
                let log = folder.join("intuence-log.txt");
                let mut text = std::fs::read_to_string(&log).unwrap_or_default();
                if !text.contains(line) {
                    text += &format!("{line}\n");
                    std::fs::write(log, text).unwrap();
                }
            };
            // The line that the package's own start file looks for.
            let start_file = std::fs::read_to_string(folder.join("start.sh")).unwrap();
            let checks_end = Last::of(&start_file).unwrap_or_default().line();
            let letters = Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap();
            let title = "  Intuence Operating System, Alpha 1";
            let first = draw(&letters, &[title, "", "  Running 87 checks"]);
            let last = draw(&letters, &[title, "", "  RESULT: all 87 checks passed."]);
            let page = |sign: &str| {
                let rows = [format!("  {ON_THE_PAGE}"), format!("  {sign}")];
                draw(&letters, &[&rows[0], &rows[1]])
            };
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"QEMU 11.2.0 monitor\r\n(qemu) ").unwrap();
            let began = Instant::now();
            let mut line = Vec::new();
            let mut byte = [0u8; 1];
            while stream.read(&mut byte).is_ok_and(|n| n == 1) {
                if byte[0] != b'\n' {
                    line.push(byte[0]);
                    continue;
                }
                let command = String::from_utf8(std::mem::take(&mut line)).unwrap();
                if let Some(file) = command.strip_prefix("screendump ") {
                    write("intuence-kernel: RESULT: all 87 checks passed.");
                    let keys = came.lock().unwrap().clone();
                    let picture = match keys.as_slice() {
                        [] if began.elapsed() < Duration::from_secs(1) => first.clone(),
                        [] if began.elapsed() < begins => {
                            write(checks_end);
                            last.clone()
                        }
                        [] => {
                            write(checks_end);
                            write(LINES.started);
                            page("0")
                        }
                        keys => match shown(keys) {
                            Shown::Page(sign) => page(sign),
                            Shown::End => {
                                write(LINES.ended);
                                write(FREE);
                                last.clone()
                            }
                        },
                    };
                    std::fs::write(file, picture).unwrap();
                } else {
                    came.lock().unwrap().push(command.clone());
                }
                if command == "quit" {
                    std::fs::write(folder.join("quit"), "").unwrap();
                    break;
                }
                let said = format!("{}\r\n(qemu) ", repeated(&command));
                stream.write_all(said.as_bytes()).unwrap();
            }
            came.lock().unwrap().clone()
        })
    }

    /// One whole start with the made-up machine.
    pub(crate) struct Whole {
        /// The folder of all that it wrote, to be removed.
        pub(crate) top: PathBuf,
        /// The package before the start.
        package: Look,
        /// What the tool saw.
        pub(crate) seen: Seen,
        /// What came to the machine.
        pub(crate) came: Vec<String>,
    }

    /// Starts [`START_FILE`] and types what `typed` says, within `limit`. For the rest see [`machine`].
    pub(crate) fn whole_start(
        name: &str,
        typed: Typed,
        limit: Duration,
        begins: Duration,
        shown: fn(&[String]) -> Shown,
    ) -> Whole {
        whole_start_of(name, START_FILE, Some(typed), limit, begins, shown)
    }

    /// The same with this start file, and with nothing typed by the plan where `typed` is `None`.
    fn whole_start_of(
        name: &str,
        start_file: &str,
        typed: Option<Typed>,
        limit: Duration,
        begins: Duration,
        shown: fn(&[String]) -> Shown,
    ) -> Whole {
        let top = system::temporary(name).unwrap();
        let folder = top.join("package");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("start.sh"), start_file).unwrap();
        let package = Look::at(&folder);
        let machine = machine(folder.clone(), begins, shown);
        let plan = Plan {
            typed,
            limit,
            // There is no QEMU with lists of firmware beside it.
            firmware: false,
            ..Plan::off_screen()
        };
        let seen = start::start(
            &folder,
            &plan,
            Path::new("/bin/sh"),
            &Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap(),
            &top.join("terminal.txt"),
            &top.join("results"),
        )
        .unwrap();
        assert_eq!(seen.trouble, Vec::<String>::new());
        assert!(seen.status.is_some_and(|status| status.success()) && !seen.qemu_left);
        assert!(!seen.ended_by_tool);
        Whole {
            top,
            package,
            seen,
            came: machine.join().unwrap(),
        }
    }

    #[test]
    fn a_start_with_nothing_to_type_leaves_the_program_and_reads_the_last_page() {
        // A package from TASKS item 444 on: its start file looks for the other line.
        let start_file = format!("# {CHECKS_ENDED}\n{START_FILE}");
        let Whole {
            top, seen, came, ..
        } = whole_start_of(
            "typed-left",
            &start_file,
            None,
            Duration::from_secs(60),
            Duration::from_millis(1_200),
            |_| Shown::End,
        );
        assert_eq!(came, [&Press::of("esc").unwrap().command(), "quit"]);
        assert_eq!(seen.record.last, Last::ChecksEnded);
        assert!(seen.record.finished() && !seen.timed_out);
        assert_eq!(
            program_lines::memory_row(&seen.record).map(|row| row.0),
            Some(Outcome::Passed)
        );
        // The last page is the one behind the program, it stood its two seconds, and nothing changed on it.
        assert!(seen.last_settled && seen.watched >= Duration::from_secs(2));
        assert_eq!(seen.changed, None);
        assert!(
            seen.last
                .unwrap()
                .text()
                .contains("RESULT: all 87 checks passed.")
        );
        assert!(seen.typed.is_none());
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_typed_start_goes_its_whole_way_through_the_watch() {
        let word = word();
        let typed = Typed::word(LINES, &word, WayOut::Esc).unwrap();
        assert!(!typed.holds_a_key(), "it needs no second line");
        // In this made-up start a last page stands for 10.5 s before the program begins. A real one has page 1 there
        // and its last page behind the program. But so both limits of an ordinary start would end this one: 2 s on
        // the last page, and 10 s after the checks' last line in which no last page was read.
        let Whole {
            top,
            package,
            mut seen,
            came,
        } = whole_start(
            "typed-whole",
            typed,
            Duration::from_secs(240),
            Duration::from_millis(11_500),
            |keys| match keys.len() {
                12 => Shown::Page("1"),
                13 => Shown::Page("6"),
                14 => Shown::End,
                // A look between two keys that belong together.
                _ => Shown::Page("7"),
            },
        );
        // The 14 keys, and then the tool asked QEMU to end.
        assert_eq!(came.len(), 15);
        assert_eq!(came[14], "quit");
        assert!(!seen.timed_out);
        let letters = Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap();
        // The page of the program is in the pictures, and in nothing that a result says.
        let gave = seen.typed.take().unwrap();
        assert_eq!(gave.stop, None);
        assert_eq!(gave.pages.len(), 4);
        let pictures: Vec<&Image> = seen
            .between_images
            .iter()
            .chain(&seen.first_image)
            .chain(&seen.last_image)
            .collect();
        assert!(!pictures.is_empty(), "without page 1 this shows nothing");
        for page in &gave.pages[..3] {
            assert!(letters.read(page).text().contains(ON_THE_PAGE));
            assert!(!pictures.contains(&page));
        }
        assert!(!format!("{seen:?}").contains(ON_THE_PAGE));
        // The first look came after the program's line, and the second after the end.
        let has = |look: &Look, name: &str, text: &str| {
            let text = text.as_bytes();
            look.files.iter().any(|file| {
                file.name == name
                    && (text.is_empty() || file.bytes.windows(text.len()).any(|w| w == text))
            })
        };
        let before = gave.before.as_ref().unwrap();
        assert!(has(before, "intuence-log.txt", LINES.started));
        assert!(!has(before, "intuence-log.txt", LINES.ended));
        assert!(has(&gave.after, "intuence-log.txt", LINES.ended));
        assert!(!has(before, "quit", "") && has(&gave.after, "quit", ""));
        let made = Made {
            package,
            options: Vec::new(),
            way_out: WayOut::Esc,
        };
        let one = gave.judged(word, kept(), READ, made, seen.printed);
        let (outcome, words) = alone(one);
        assert_eq!(outcome, Outcome::Passed, "{words}");
        std::fs::remove_dir_all(top).unwrap();
    }
}
