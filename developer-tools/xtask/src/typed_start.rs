//! The start in which somebody types into the package's program (TASKS item 444; ADR-0021 Amendment 2).
//!
//! The package's kernel starts that program once its checks have ended, and between its line "started" and the line about
//! its end the record gets no line. So no line can say when a key is due, and a fixed time would be wrong on a slow
//! computer. **The steps go by pictures instead** ([`type_into`]): the program's page has no timer and no blinking mark, so
//! each picture stays until the next key. The test draws the same page itself ([`Draws`]) and waits until the screen is
//! that page, pixel for pixel.
//!
//! **What this shows, and what it doesn't.** It shows the two loans, the way of the keys and the program's own drawing on
//! the screen. The expected page comes from the program's own library. So that a wrong letter in that library is found too,
//! each of these pages was read as a picture, and [`page`]'s tests hold them by their hashes (QA's row T1, TASKS item 425).
//!
//! Behind the checks' last line the record may have three lines, in one order ([`ENDS`]), and each step looks at them too.
//! So a program that ended too early, or a stop of the kernel, is a failure with its own words, and not a picture that
//! never came. What the whole record has to say of the program is [`check`]'s.
//!
//! The steps know nothing of who gave them the machine ([`Machine`]): a boot test's own QEMU, or one that the package's
//! start file started.

/// The pages that the steps wait for.
pub(crate) mod page;

use std::ops::ControlFlow;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use alpha_qa::typed_search;
use framekernel::report::CHECKS_ENDED_LINE;

use crate::screen::Image;
use crate::second_monitor::SecondMonitor;
use crate::{BOOT_VERDICT, Result, serial};

/// The kernel's line that the program was started: the steps begin at it.
pub(crate) const STARTED: &str = "intuence-kernel: alpha: typing program: started";

/// The record's lines behind the checks' last line, in a start whose program a person ends: these, whole, in this order,
/// and nothing else.
pub(crate) const ENDS: [&str; 3] = [
    STARTED,
    "intuence-kernel: alpha: typing program: ended by itself",
    "intuence-kernel: alpha: typing program: all its memory is free again",
];

/// The same in a start whose program a person leaves with the secure attention key. Nothing is said of its end or of its
/// memory: it lost its screen and may go on, so the kernel doesn't wait for it.
pub(crate) const TAKEN_BACK: [&str; 2] = [
    STARTED,
    "intuence-kernel: alpha: typing program: taken back",
];

/// The line that is typed first, as QA's row T1 has it: a capital letter, a comma, a space and two digits. Enter ends it.
const LINE: &str = "Hello, world 42";

/// The word that is typed behind it, one of the 24 of QA's row J10. The record may have it nowhere, and no text of ours has
/// it ([`check`]).
const WORD: &str = "luxopiqewyva";

/// The keys of [`LINE`], of Enter and of [`WORD`], by QEMU's names for them, each with the milliseconds to wait after it.
pub(crate) const KEYS: &[(&str, u64)] = &[
    ("sendkey shift-h", 300),
    ("sendkey e", 300),
    ("sendkey l", 300),
    ("sendkey l", 300),
    ("sendkey o", 300),
    ("sendkey comma", 300),
    ("sendkey spc", 300),
    ("sendkey w", 300),
    ("sendkey o", 300),
    ("sendkey r", 300),
    ("sendkey l", 300),
    ("sendkey d", 300),
    ("sendkey spc", 300),
    ("sendkey 4", 300),
    ("sendkey 2", 300),
    ("sendkey ret", 300),
    ("sendkey l", 300),
    ("sendkey u", 300),
    ("sendkey x", 300),
    ("sendkey o", 300),
    ("sendkey p", 300),
    ("sendkey i", 300),
    ("sendkey q", 300),
    ("sendkey e", 300),
    ("sendkey w", 300),
    ("sendkey y", 300),
    ("sendkey v", 300),
    ("sendkey a", 300),
];

/// The key that takes the word's last letter back.
const BACKSPACE: &[(&str, u64)] = &[("sendkey backspace", 0)];

/// The key that asks for the end, and then answers the program's question with yes.
const ESC: &[(&str, u64)] = &[("sendkey esc", 0)];

/// The secure attention key, which takes the screen and the keyboard back from any program.
const ATTENTION: &[(&str, u64)] = &[("sendkey ctrl-alt-delete", 0)];

/// How long the question has to have been on the screen before the second Esc. The program lets that key count after 300 ms.
const QUESTION_STANDS: Duration = Duration::from_millis(400);

/// The same for somebody who starts the package as a tester does (QA's row T1).
const A_TESTER_WAITS: Duration = Duration::from_secs(1);

/// How long a picture may take to come.
const PICTURE: Duration = Duration::from_secs(60);

/// How long the record's last line may take to come, behind the last key.
const END: Duration = Duration::from_secs(180);

/// The time between two looks.
const BETWEEN: Duration = Duration::from_millis(50);

/// When the screen has to be one of the program's pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Moment {
    /// Nothing is typed.
    Empty,
    /// [`LINE`], Enter and [`WORD`] are typed.
    Word,
    /// Backspace took the word's last letter back.
    Shorter,
    /// The program asks whether it should end.
    Question,
}

impl Moment {
    /// What the page is called in a message.
    const fn name(self) -> &'static str {
        match self {
            Self::Empty => "the program's empty page",
            Self::Word => "the program's page with what was typed",
            Self::Shorter => "the program's page without the letter that Backspace took back",
            Self::Question => "the program's question whether it should end",
        }
    }
}

/// What the program draws at a moment on a screen of so many pixels in a row and so many rows: a word for each pixel,
/// row by row, red, green and blue in its low three bytes. [`page::drawn`] is the one that every start has. The tests of
/// the steps have small made-up ones.
pub(crate) type Draws = fn(Moment, u32, u32) -> Result<Vec<u32>>;

/// How the person leaves the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leaving {
    /// With Esc, and with Esc once more at the program's question.
    Esc,
    /// With the secure attention key.
    Attention,
}

impl Leaving {
    /// The lines behind the checks' last line that such a start has: these, whole, in this order, and nothing else.
    pub(crate) const fn ends(self) -> &'static [&'static str] {
        match self {
            Self::Esc => &ENDS,
            Self::Attention => &TAKEN_BACK,
        }
    }

    /// What the last key is called in a message.
    const fn last_key(self) -> &'static str {
        match self {
            Self::Esc => "the second Esc",
            Self::Attention => "the secure attention key",
        }
    }
}

/// What the steps of a boot go by.
#[derive(Clone, Copy)]
pub(crate) struct By {
    /// What the program draws.
    pub(crate) draws: Draws,
    /// Which lines behind the checks' last line are this kernel's own, and none about the program ([`without`]).
    pub(crate) own: fn(&str) -> bool,
    /// How the person leaves the program.
    pub(crate) leaving: Leaving,
    /// How long the question has to have been on the screen before the second Esc.
    pub(crate) stands: Duration,
}

impl By {
    /// The package's kernel, which has no line of its own there, and a program that ends as it should.
    pub(crate) const PACKAGE: Self = Self {
        draws: page::drawn,
        own: |_| false,
        leaving: Leaving::Esc,
        stands: QUESTION_STANDS,
    };

    /// The same for the whole package, started by its start file: the second Esc comes when a tester's would.
    pub(crate) const TESTER: Self = Self {
        stands: A_TESTER_WAITS,
        ..Self::PACKAGE
    };
}

/// `record` without those lines behind the checks' last line that `own` accepts, each without its end. What stands before
/// that line stays, whatever it says, and so does a line that has only begun.
pub(crate) fn without(record: &str, own: fn(&str) -> bool) -> String {
    let mut behind = false;
    let stays = |line: &&str| {
        let Some(whole) = line.strip_suffix('\n') else {
            return true;
        };
        let whole = whole.trim_end_matches('\r');
        if behind {
            return !own(whole);
        }
        behind = whole == CHECKS_ENDED_LINE;
        true
    };
    record.split_inclusive('\n').filter(stays).collect()
}

/// The machine that the steps look at and type into.
pub(crate) trait Machine {
    /// The screen as it is now.
    fn look(&mut self) -> Result<Image>;
    /// Sends the keys, each followed by its pause in milliseconds.
    fn press(&mut self, keys: &[(&str, u64)]) -> Result;
    /// QEMU's pointing devices, as [`SecondMonitor::pointers`] has them.
    fn pointers(&mut self) -> Result<Vec<String>>;
    /// Tells QEMU to use the device with this number of that list.
    fn point_with(&mut self, number: u32) -> Result;
    /// The record as far as it has come.
    fn record(&mut self) -> Result<String>;
    /// Lets `time` pass.
    fn wait(&mut self, time: Duration);
    /// The time since any one moment.
    fn now(&self) -> Duration;
}

/// Types [`LINE`] and [`WORD`] into the program that has just been started, and leaves it. The steps:
///
/// 1. The empty page is on the screen. The line, Enter and the word are typed.
/// 2. The page has both, whole. Backspace is pressed once.
/// 3. The page has the word without its last letter, and nothing else has changed. Esc is pressed.
/// 4. The question is on the screen, still after [`By::stands`], and the record still ends with "started": so the
///    first Esc ended nothing. Esc is pressed again.
/// 5. The record gets the other two of [`ENDS`].
///
/// A person who leaves it with the secure attention key ([`Leaving::Attention`]) presses that in the place of the first
/// Esc, and then the record gets the other one of [`TAKEN_BACK`].
///
/// At the first page and at the question QEMU is also asked which pointing device it uses ([`pointer_stays_free`]), and at
/// the question that this look sees a mouse where there is one ([`a_mouse_is_seen`]).
///
/// What came, and after how long, is printed.
pub(crate) fn type_into(machine: &mut impl Machine, by: By) -> Result {
    shows(machine, by, Moment::Empty)?;
    pointer_stays_free(machine, Moment::Empty)?;
    machine.press(KEYS)?;
    shows(machine, by, Moment::Word)?;
    machine.press(BACKSPACE)?;
    shows(machine, by, Moment::Shorter)?;
    match by.leaving {
        Leaving::Esc => {
            machine.press(ESC)?;
            shows(machine, by, Moment::Question)?;
            pointer_stays_free(machine, Moment::Question)?;
            a_mouse_is_seen(machine)?;
            machine.wait(by.stands);
            // Once more, and right before the second Esc: a program that ends at the first one can still have shown the
            // question, and the kernel says that it ended only up to a second later.
            shows(machine, by, Moment::Question)?;
            machine.press(ESC)?;
        }
        Leaving::Attention => machine.press(ATTENTION)?,
    }
    ends(machine, by.leaving)
}

/// Fails unless the pointing device that QEMU uses at `moment` is one that says where on the screen it is. With any other
/// one, a click in QEMU's window takes the pointer of the person who sits in front of it, as the owner met it on
/// 2026-12-04 (TASKS items 253 and 444). The package's machine has a tablet for that. But its keyboard brings a mouse with
/// it, and which of the two QEMU uses isn't promised by its manual. So it's asked here, on each computer that runs this.
fn pointer_stays_free(machine: &mut impl Machine, moment: Moment) -> Result {
    let devices = machine.pointers()?;
    let current: Vec<&str> = devices
        .iter()
        .filter_map(|row| row.strip_prefix("* "))
        .collect();
    match current[..] {
        [one] if one.ends_with(" (absolute)") => {
            println!(
                "xtask: typed start: at {}, QEMU uses the pointing device {one:?}",
                moment.name()
            );
            Ok(())
        }
        _ => Err(format!(
            "at {}, QEMU doesn't use a pointing device that says where it is, so a click in its window would take the person's own pointer: {devices:?}",
            moment.name()
        )),
    }
}

/// Shows on each computer that [`pointer_stays_free`] can refuse: QEMU is told by hand to use the keyboard's mouse, and the
/// look has to name that mouse. Then the tablet gets its place back. By itself QEMU uses that mouse with some firmware only,
/// so a machine with the fault passes elsewhere. One without the mouse is refused too: nothing could take the tablet's place
/// there (the Founder session, 2026-12-31).
fn a_mouse_is_seen(machine: &mut impl Machine) -> Result {
    let devices = machine.pointers()?;
    let number = |is_it: fn(&str) -> bool| {
        let row = devices.iter().find(|row| is_it(row))?;
        let row = row.strip_prefix("* ").unwrap_or(row);
        let (number, _) = row.strip_prefix("Mouse #")?.split_once(": ")?;
        number.parse().ok()
    };
    let (Some(mouse), Some(tablet)) = (
        number(|row| row.ends_with(" PS/2 Mouse")),
        number(|row| row.starts_with("* ")),
    ) else {
        return Err(format!(
            "QEMU's list has no mouse of the keyboard's beside the device that it uses: {devices:?}"
        ));
    };
    machine.point_with(mouse)?;
    match pointer_stays_free(machine, Moment::Question) {
        Err(said) if said.contains(&format!("\"* Mouse #{mouse}: ")) => {}
        other => {
            return Err(format!(
                "QEMU was told to use its device {mouse}, the keyboard's mouse, and the look at its pointing device didn't name that: {other:?}"
            ));
        }
    }
    machine.point_with(tablet)?;
    pointer_stays_free(machine, Moment::Question)?;
    println!(
        "xtask: typed start: told by hand to use the keyboard's mouse, QEMU named it, and the look refused it; the tablet has its place again"
    );
    Ok(())
}

/// Waits until the screen is the program's page of `moment`, for [`PICTURE`] at most, while the program runs.
pub(crate) fn shows(machine: &mut impl Machine, by: By, moment: Moment) -> Result {
    let what = moment.name();
    wait_until(machine, PICTURE, |machine| {
        let image = machine.look()?;
        let same = same_page(&image, &(by.draws)(moment, image.width, image.height)?);
        // Behind the look, so that a page which is right is never taken from a program that was over by then.
        match behind_by(&machine.record()?, by.leaving.ends())? {
            1 => {}
            // The steps begin once that line is there, and its end can come after its words.
            0 => {
                return Ok(ControlFlow::Continue(format!(
                    "the record has no line {STARTED:?}"
                )));
            }
            _ => {
                return Err(format!(
                    "the program had ended when {what} was due on the screen"
                ));
            }
        }
        Ok(match same {
            Ok(()) => ControlFlow::Break(()),
            Err(why) => ControlFlow::Continue(why),
        })
    })?
    .map_or_else(
        |why| {
            Err(format!(
                "{what} was not on the screen within {} s: {why}",
                PICTURE.as_secs()
            ))
        },
        |took| {
            println!(
                "xtask: typed start: {what} was on the screen after {} ms",
                took.as_millis()
            );
            Ok(())
        },
    )
}

/// Waits until the record has all lines that a start left by `leaving` has there, for [`END`] at most.
fn ends(machine: &mut impl Machine, leaving: Leaving) -> Result {
    let ends = leaving.ends();
    wait_until(machine, END, |machine| {
        let lines = behind_by(&machine.record()?, ends)?;
        Ok(ends.get(lines).map_or(ControlFlow::Break(()), |missing| {
            ControlFlow::Continue((*missing).to_string())
        }))
    })?
    .map_or_else(
        |missing| {
            Err(format!(
                "within {} s after {} the record got no line {missing:?}",
                END.as_secs(),
                leaving.last_key()
            ))
        },
        |took| {
            let what = match leaving {
                Leaving::Esc => "the program had ended, and its memory was free again,",
                Leaving::Attention => "the screen was taken back from the program",
            };
            println!(
                "xtask: typed start: {what} {} ms after {}",
                took.as_millis(),
                leaving.last_key()
            );
            Ok(())
        },
    )
}

/// Asks `look` again and again until it is satisfied, for `most` at most: how long that took, or what `look` said last.
/// It is asked at least once.
fn wait_until<M: Machine>(
    machine: &mut M,
    most: Duration,
    mut look: impl FnMut(&mut M) -> Result<ControlFlow<(), String>>,
) -> Result<Result<Duration>> {
    let began = machine.now();
    loop {
        let why = match look(machine)? {
            ControlFlow::Break(()) => return Ok(Ok(machine.now().saturating_sub(began))),
            ControlFlow::Continue(why) => why,
        };
        if machine.now().saturating_sub(began) >= most {
            return Ok(Err(why));
        }
        machine.wait(BETWEEN);
    }
}

/// How many of [`ENDS`] the record has behind the checks' last line, as [`behind_by`] counts them.
fn behind(record: &str) -> Result<usize> {
    behind_by(record, &ENDS)
}

/// How many of `ends` the record has behind the checks' last line, in whole lines. Fails if it has any other line there,
/// one of them twice or in another order, or if that last line isn't there exactly once.
fn behind_by(record: &str, ends: &[&str]) -> Result<usize> {
    let whole = record.rfind('\n').map_or("", |end| &record[..end]);
    let mut lines = whole.lines();
    if !lines.any(|line| line == CHECKS_ENDED_LINE) {
        return Err(format!("the record has no line {CHECKS_ENDED_LINE:?}"));
    }
    let lines: Vec<&str> = lines.collect();
    for (at, line) in lines.iter().enumerate() {
        match ends.get(at) {
            Some(due) if due == line => {}
            Some(due) => {
                return Err(format!(
                    "behind the checks' last line stands {line:?}, where {due:?} is due"
                ));
            }
            None => {
                return Err(format!(
                    "behind the checks' last line stand {} lines, and not {}; the first too many is {line:?}",
                    lines.len(),
                    ends.len()
                ));
            }
        }
    }
    Ok(lines.len())
}

/// Whether `image` is `page`, pixel for pixel.
pub(crate) fn same_page(image: &Image, page: &[u32]) -> Result {
    let pixels = image.width as usize * image.height as usize;
    if pixels == 0 || page.len() != pixels {
        return Err(format!(
            "the screen has {pixels} pixels, and the page {}",
            page.len()
        ));
    }
    let shown = (0..image.height).flat_map(|y| (0..image.width).map(move |x| (x, y)));
    let mut wrong = shown
        .zip(page)
        .filter(|&((x, y), &drawn)| image.pixel(x, y) != drawn & 0x00FF_FFFF);
    let Some(((x, y), &drawn)) = wrong.next() else {
        return Ok(());
    };
    Err(format!(
        "{} of {pixels} pixels are not the page's; the first, at {x}, {y}, is {:#08x} and not {:#08x}",
        1 + wrong.count(),
        image.pixel(x, y),
        drawn & 0x00FF_FFFF
    ))
}

/// How the kernel's line begins that says what the ready program holds, up to its four counts. It comes before the
/// verdict.
const WAITS: &str = "intuence-kernel: program from its file: the program waits until the checks have ended, and holds ";

/// What stands behind each of the four counts in that line.
const HOLDS: [&str; 4] = [
    " bytes of the heap, ",
    " frames, ",
    " kernel stacks and ",
    " bytes that pay for processes",
];

/// How the kernel's line begins that says what the program has mapped, which is held to the build's plan elsewhere
/// (`first_program::check_listed`), up to the pages that it can write.
const MAPPED: &str = "intuence-kernel: program from its file: mappings and pages: read ";

/// Holds the whole record of a start in which [`type_into`] typed to what it has to say of the program:
///
/// - **Before the verdict:** what the ready program holds, once. No count is below zero, and it has at least a frame for
///   each page that it can write.
/// - **Behind the checks' last line:** the lines that a start left in that way has ([`Leaving::ends`]) and nothing else,
///   but for the kernel's own ([`By::own`]). The record ends with a whole line ([`ends_with_a_line`]).
/// - **Nowhere:** what was typed, by two searches that were written apart from each other: one of this file, for the whole
///   texts ([`names_no_key`]), and QA's, for any part of the word ([`has_no_part_of_the_word`]). That is asked of every
///   line, the kernel's own too.
pub(crate) fn check(record: &str, by: By) -> Result {
    holds(record)?;
    ends_with_a_line(record)?;
    let ends = by.leaving.ends();
    let lines = behind_by(&without(record, by.own), ends)?;
    if let Some(missing) = ends.get(lines) {
        return Err(format!("the record has no line {missing:?}"));
    }
    names_no_key(record)?;
    has_no_part_of_the_word(record)
}

/// Fails if four letters in a row of [`WORD`] stand in `record`, forwards or backwards, as letters or as the numbers of
/// their keys, by QA's search for its row J10 ([`typed_search::search`]; QA's row T1, TASKS item 425). Its words say where
/// and in which form, and not what. What its module calls an open find needs a second start with another word, which QA
/// makes, and isn't asked for here.
fn has_no_part_of_the_word(record: &str) -> Result {
    let word = typed_search::Word::new(WORD)
        .map_err(|why| format!("QA's search doesn't take the word that is typed: {why}"))?;
    match typed_search::search(&word, record.as_bytes()) {
        Some(found) => Err(format!(
            "the record has a part of what was typed, by QA's search: {found}"
        )),
        None => Ok(()),
    }
}

/// Holds the whole record of a start whose program the kernel did not start to what it has to say of it: the program lay
/// ready, and behind the checks' last line stands nothing.
pub(crate) fn check_never_started(record: &str) -> Result {
    holds(record)?;
    ends_with_a_line(record)?;
    match behind(record)? {
        0 => Ok(()),
        lines => Err(format!(
            "the program was not to be started, and behind the checks' last line stand {lines} lines about it"
        )),
    }
}

/// Holds the record of a start that ended at any moment behind the checks' last line, or was ended there, to what it may
/// have of the program: it lay ready, and behind that line stand the first of [`ENDS`], as many as had come, and nothing
/// else.
pub(crate) fn check_so_far(record: &str) -> Result {
    holds(record)?;
    behind(record).map(|_| ())
}

/// Fails if `record`, to which nothing more comes, ends in the middle of a line. [`behind_by`] leaves such a line out, since
/// it may still be coming, so a kernel that stopped while it wrote one would pass there.
fn ends_with_a_line(record: &str) -> Result {
    if record.ends_with('\n') {
        Ok(())
    } else {
        Err("the record ends in the middle of a line".into())
    }
}

/// [`check`]'s first part, and the four counts of what the ready program holds: bytes of the heap, frames, kernel stacks and
/// bytes that pay for processes.
pub(crate) fn holds(record: &str) -> Result<[i64; 4]> {
    let line = |begins: &str| -> Result<(usize, &str)> {
        let all: Vec<(usize, &str)> = record
            .lines()
            .enumerate()
            .filter_map(|(at, line)| Some((at, line.strip_prefix(begins)?)))
            .collect();
        match all.as_slice() {
            [one] => Ok(*one),
            _ => Err(format!(
                "the record has {} lines that begin with {begins:?}, and not one",
                all.len()
            )),
        }
    };
    let (at, held) = line(WAITS)?;
    let (verdict, _) = line(BOOT_VERDICT)?;
    if at > verdict {
        return Err("what the ready program holds stands behind the verdict".into());
    }
    let no_counts = || format!("what the ready program holds cannot be read: {held:?}");
    let mut rest = held;
    let mut counts = [0i64; 4];
    for (count, ends) in counts.iter_mut().zip(HOLDS) {
        let (number, more) = rest.split_once(ends).ok_or_else(no_counts)?;
        *count = number.parse().map_err(|_| no_counts())?;
        rest = more;
    }
    if !rest.is_empty() {
        return Err(no_counts());
    }
    if counts.iter().any(|&count| count < 0) {
        return Err(format!(
            "a count of what the ready program holds is below zero: {held:?}"
        ));
    }
    let (_, mapped) = line(MAPPED)?;
    let writes: i64 = mapped
        .split_once(", read and write ")
        .and_then(|(_, rest)| rest.split_once(" and "))
        .and_then(|(_, rest)| rest.split_once(','))
        .and_then(|(pages, _)| pages.parse().ok())
        .ok_or_else(|| {
            format!("the pages that the program can write cannot be read: {mapped:?}")
        })?;
    let [_, frames, ..] = counts;
    if frames < writes {
        return Err(format!(
            "the ready program holds {frames} frames, and it has {writes} pages that it can write"
        ));
    }
    Ok(counts)
}

/// Fails if what was typed stands in `record`: [`LINE`], [`WORD`], or the word without the letter that was taken back. It is
/// found in any mix of capitals, or as the numbers of its letters, as they were typed, small ones or capitals, in
/// either order: in hexadecimal, with or without `0x`, or in decimal, in a row or with a space, a comma, both, a colon or a
/// hyphen between them; or as the one decimal number that its bytes make together. A text in another form isn't found.
fn names_no_key(record: &str) -> Result {
    let record = record.to_ascii_lowercase();
    let shorter = WORD.get(..WORD.len() - 1).unwrap_or(WORD);
    let texts = [WORD, shorter, LINE];
    let mut forms: Vec<String> = texts.iter().map(|text| text.to_ascii_lowercase()).collect();
    let cases = texts.iter().flat_map(|text| {
        [
            (*text).to_string(),
            text.to_ascii_lowercase(),
            text.to_ascii_uppercase(),
        ]
    });
    for text in cases {
        let mut bytes = text.into_bytes();
        for _ in 0..2 {
            for between in ["", " ", ",", ", ", ":", "-"] {
                for before in ["", "0x"] {
                    let hex: Vec<String> =
                        bytes.iter().map(|b| format!("{before}{b:02x}")).collect();
                    forms.push(hex.join(between));
                }
                let decimal: Vec<String> = bytes.iter().map(u8::to_string).collect();
                forms.push(decimal.join(between));
            }
            // Sixteen bytes have room in it, and the longest of these texts has fifteen.
            let together = bytes
                .iter()
                .fold(0_u128, |all, &b| all << 8 | u128::from(b));
            forms.push(together.to_string());
            bytes.reverse();
        }
    }
    match forms.iter().find(|form| record.contains(form.as_str())) {
        // Which form it is says enough: the line itself is what may not be repeated.
        Some(form) => Err(format!("the record has what was typed, as {form:?}")),
        None => Ok(()),
    }
}

/// A boot test's own machine: its second monitor, and its output, which goes on into the boot's record.
pub(crate) struct Running<'a> {
    pub(crate) monitor: &'a SecondMonitor,
    /// Where a picture of the screen goes. The last one stays there.
    pub(crate) picture: &'a Path,
    pub(crate) output: &'a mpsc::Receiver<Vec<u8>>,
    /// The output so far.
    pub(crate) raw: &'a mut Vec<u8>,
    /// [`By::own`].
    pub(crate) own: fn(&str) -> bool,
    pub(crate) began: Instant,
}

impl Machine for Running<'_> {
    fn look(&mut self) -> Result<Image> {
        // Whatever it shows: the steps judge it.
        self.monitor.look(self.picture, |_| Ok(()))
    }

    fn press(&mut self, keys: &[(&str, u64)]) -> Result {
        self.monitor.send(keys)
    }

    fn pointers(&mut self) -> Result<Vec<String>> {
        self.monitor.pointers()
    }

    fn point_with(&mut self, number: u32) -> Result {
        self.monitor.send(&[(&format!("mouse_set {number}"), 0)])
    }

    fn record(&mut self) -> Result<String> {
        while let Ok(chunk) = self.output.try_recv() {
            self.raw.extend_from_slice(&chunk);
        }
        Ok(without(&serial::clean(self.raw), self.own))
    }

    fn wait(&mut self, time: Duration) {
        thread::sleep(time);
    }

    fn now(&self) -> Duration {
        self.began.elapsed()
    }
}

#[cfg(test)]
mod tests;
