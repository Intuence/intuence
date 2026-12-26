//! One start of the package, as a tester makes it: its own start file, with the stand-in first
//! in `PATH`, and the machine's screen read every quarter of a second through the monitor.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::leftover::Note;
use crate::letters::{Letters, Screen};
use crate::monitor::Monitor;
use crate::ppm::Image;
use crate::printed;
use crate::record::Record;
use crate::screens::{self, Kind};
use crate::shim::{self, Change, Settings};
use crate::system::{self, Group, Started};
use crate::typed_start::{Gave, Moment, Typed, Typing};
use crate::{Error, Result, error};

/// How often the screen is read.
const EVERY: Duration = Duration::from_millis(250);
/// How often it is read while a last page has not yet stood still: a headless start ends QEMU
/// within a second of the record's last line, and one reading after that line is enough.
const QUICKLY: Duration = Duration::from_millis(50);
/// How often a screen larger than the start file's own 1280 by 800 is read (D9).
const LARGE: Duration = Duration::from_secs(1);
/// How long a start that stays is watched once its record has its last line, if no last page
/// comes: the last page is up within a moment of that line.
const AFTER_LAST: Duration = Duration::from_secs(10);
/// The last of the three lines that a start filling a Mac's screen shows before it waits for
/// Enter (`docs/design/ALPHA_SCREENS.md`, "A start that fills a Mac's screen").
pub const QUESTION: &str = "Press Enter, and it fills your screen. To stop now, press Control+C.";
/// The three lines that such a start shows before it waits for Enter, the question last.
pub const BEFORE_ENTER: [&str; 3] = [
    "In full screen, a Mac hides the window's buttons.",
    "To leave, press Command+Tab to come back to this window, and then Control+C.",
    QUESTION,
];
/// The record's line once the kernel has measured its timer's rate.
const RATE: &str = "APIC timer calibrated";
/// The timer's verdict in the record: its 50 interrupts came, or it refused the timer. The
/// holder lets QEMU go at either, as report 5's driver did.
const VERDICT: [&str; 2] = ["interrupts at 100 Hz", "timer is wrong"];
/// From the start's beginning, how long QEMU may be held back at most, as in report 5.
const HOLD_AT_MOST: Duration = Duration::from_secs(60);
/// The beginning of the name of the file that `now_by_files` writes in a start's folder for a
/// moment; the process's number and a count follow, so that two starts never share one.
const NOW_FILE: &str = ".alpha-qa-now-";
/// How often that file is written again while the start before's record is dated at or after it.
const RESTAMP: Duration = Duration::from_millis(10);
/// How long that may go on: a file system that dates files to 2 s (FAT) passes a tie within it.
const TIE_AT_MOST: Duration = Duration::from_secs(3);

/// QEMU held back again and again, as a computer with too much else to do holds it: the start's
/// process group, QEMU in it, sent STOP and left stopped for `stopped`, then sent CONT and let
/// run for `running` (the timer group). QEMU's clocks all go on while it is stopped, as on a
/// busy computer; the monitor's `stop` would halt its processor's clock and not its real-time
/// clock, which no computer does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hold {
    /// How long it is stopped each time.
    pub stopped: Duration,
    /// How long it runs between.
    pub running: Duration,
    /// From when.
    pub from: HoldFrom,
}

/// The moment from which QEMU is held back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoldFrom {
    /// QEMU's first moment: as soon as the stand-in has written its process number.
    Qemu,
    /// The kernel's first line in the record.
    FirstLine,
    /// The record's line that the kernel has measured its timer's rate.
    Rate,
}

impl HoldFrom {
    /// The moment, in words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Qemu => "QEMU's first moment",
            Self::FirstLine => "the kernel's first line",
            Self::Rate => "once the kernel had measured its timer's rate",
        }
    }
}

/// What a person types in the terminal once a start that fills the screen asks for Enter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Enter.
    Enter,
    /// A word and Enter, such as "no".
    Word(String),
    /// Nothing: the input ends.
    End,
    /// Control+C.
    Interrupt,
}

/// How a start is made.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The start file's options, such as `--headless`.
    pub options: Vec<String>,
    /// The stand-in's change.
    pub change: Change,
    /// The longest the start may take before its group is ended.
    pub limit: Duration,
    /// How long the last page is watched before a start that does not end by itself is ended.
    pub stay: Duration,
    /// Ends the start once page 1 has this many marks, or at once once it is up with `Some(0)`;
    /// for F2. Then the screen is no longer read.
    pub end_on_page_one: Option<(usize, Ending)>,
    /// Whether the stand-in is first in `PATH`. Without it the start file finds QEMU itself.
    pub stand_in: bool,
    /// The `PATH` the start file is given; by default this program's own.
    pub path: Option<String>,
    /// A macOS sandbox profile the start file runs under, which restricts only its own
    /// processes (B2, B7).
    pub sandbox: Option<String>,
    /// Whether the window's size is read once page 1 is up (D7).
    pub window: bool,
    /// Ends the start, as given, once page 1 has had no new mark for this long (E11).
    pub stall: Option<(Duration, Ending)>,
    /// Whether the stand-in has the real QEMU's firmware lists beside it (B2 without them).
    pub firmware: bool,
    /// Whether QEMU's window is kept off the screen (`-display none`), whatever the start
    /// file asked for.
    pub hidden: bool,
    /// QEMU held back again and again (the timer group).
    pub hold: Option<Hold>,
    /// Whether the start file runs in a terminal of its own (a pseudo-terminal, made by the
    /// system's `script`), and what is typed once it asks for Enter. Control+C is then typed
    /// there too, as a person does, and never sent as a signal.
    pub answer: Option<Answer>,
    /// How a start that stays on its last page is ended once it has been watched for `stay`.
    pub leave: Ending,
    /// How a start that is still running at its limit is ended first, as a person would end it,
    /// before its group is ended: by closing QEMU's window, unless a plan says otherwise, so that
    /// its status is the start file's own (TASKS item 428). `None` ends the group at once.
    pub at_limit: Option<Ending>,
    /// What this tool types, from the checks' last line on (J9 and J10). The screen may be the program's
    /// then, so [`crate::typed_start`] reads it and nothing else does: none of its text goes into the
    /// results, and neither `stay` nor [`AFTER_LAST`] ends the start.
    pub typed: Option<Typed>,
}

impl Plan {
    /// A start without a window, as `sh start.sh --headless` makes it.
    #[must_use]
    pub fn headless() -> Self {
        Self {
            options: vec!["--headless".to_owned()],
            change: Change::Nothing,
            limit: Duration::from_secs(240),
            stay: Duration::from_secs(2),
            end_on_page_one: None,
            stand_in: true,
            path: None,
            sandbox: None,
            window: false,
            stall: None,
            firmware: true,
            hidden: false,
            hold: None,
            answer: None,
            leave: Ending::Quit,
            at_limit: Some(Ending::Quit),
            typed: None,
        }
    }

    /// A start in QEMU's own window, as `sh start.sh` makes it.
    #[must_use]
    pub fn in_window() -> Self {
        Self {
            options: Vec::new(),
            window: true,
            ..Self::headless()
        }
    }

    /// A start in a window, as `sh start.sh` makes it, with QEMU's window kept off the
    /// screen. Unlike a headless start, which ends QEMU within a second of its last page, it
    /// stays on its last page until the tool ends it, so that page is read.
    #[must_use]
    pub fn off_screen() -> Self {
        Self {
            window: false,
            hidden: true,
            ..Self::in_window()
        }
    }
}

/// How long a start is given to end once its ending is reached, before the tool ends its group.
///
/// A QEMU that does not act on being asked to quit has 15 s before the start file makes it quit. For
/// 10 s more the start file looks whether it is gone, and then it says what it saw (TASKS item 443).
/// This is longer than all of that, so the start's last rows and its status are its own even then.
pub(crate) const GRACE: Duration = Duration::from_secs(40);

/// What the start file says where QEMU did not end on being asked to: it made QEMU quit, or QEMU
/// may still run (TASKS item 443).
const QEMU_STAYED: [&str; 2] = [
    "QEMU did not quit when asked",
    "QEMU may still be running: the start file could not make sure that it ended.",
];

/// The words for a start whose file had such a QEMU, by what it wrote to its terminal.
///
/// Until TASKS item 443 such a start did not end, and this tool ended it. The start file ends it now,
/// so this alone tells of it. It still counts as a start that did not end when asked: the rule on its
/// status fails it ([`crate::status::judge`]), and so does each test that says how it ended.
pub(crate) fn stayed(terminal: &str) -> Option<String> {
    let said = QEMU_STAYED.iter().find(|said| says(terminal, said))?;
    Some(format!("its start file said \"{said}\""))
}

/// The words for a start that had not ended [`GRACE`] after its ending was reached, so that the
/// tool ended its group. `asked` is what was asked of it. A start that reached its time limit with
/// nothing to ask, as E4's does, was asked nothing (TASKS item 375: report 8's words said it was).
fn not_ended(asked: Option<Ending>, limit: Duration) -> String {
    match asked {
        Some(_) => "the start did not end when asked: its group was ended".to_owned(),
        None => format!(
            "the start was still running at its time limit of {} s, and {} s after, and nothing had been asked of it: its group was ended",
            limit.as_secs(),
            GRACE.as_secs()
        ),
    }
}

/// How a start is ended from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// QEMU is asked to quit through its monitor, as closing its window does.
    Quit,
    /// The start's process group gets SIGINT, as Control+C in its terminal sends.
    Interrupt,
    /// start.sh's own process alone gets SIGINT, once `start_file` has found it in the terminal
    /// that `script` made and checked it (TASKS item 340). It stands in for a Control+C that QEMU
    /// does not act on. If start.sh cannot be found for sure, no signal goes.
    StartFileOnly,
}

/// What one start showed.
#[derive(Debug, Default)]
pub struct Seen {
    /// The package's folder.
    pub folder: PathBuf,
    /// How the start file ended; `None` if it was stopped at its limit.
    pub status: Option<ExitStatus>,
    /// Whether it was stopped at its limit.
    pub timed_out: bool,
    /// Every byte in the start's terminal, as it stands there (H4). Empty if it could not be read.
    pub printed: Vec<u8>,
    /// The same as text ([`printed::text`]), which every other test reads.
    pub terminal: String,
    /// The record.
    pub record: Record,
    /// QEMU's command line, as the stand-in recorded it.
    pub command_line: Vec<String>,
    /// QEMU's process number.
    pub qemu: Option<u32>,
    /// `start.sh`'s own process number, which this tool knows from starting it. `None` where
    /// another program stood between the two: a sandbox, or a terminal of its own.
    pub start_sh: Option<u32>,
    /// What stood on the screen before page 1, one line each.
    pub before: Vec<String>,
    /// From the start until page 1 was first read (C1).
    pub first_page: Option<Duration>,
    /// From the start until the last page was first read (C3).
    pub last_page: Option<Duration>,
    /// The longest stretch on page 1 without a new mark (C2).
    pub stretch: Option<Duration>,
    /// The longest that one picture stood unchanged between page 1 and the last page, from its
    /// first reading to the first that differed (C2). Before the test program's picture, the
    /// screen can stand in one colour for a time while that program holds the display.
    pub picture: Option<Duration>,
    /// What the screen showed from page 1's leaving to the last page, each change of picture
    /// once, with its time from page 1's leaving and the record's last line then (C2).
    pub between: Vec<String>,
    /// The first picture of each screen that `between` names before the last page (C2).
    pub between_images: Vec<Image>,
    /// Page 1 as last read before the picture or the last page (D1, D2).
    pub first: Option<Screen>,
    /// The last page as read once it stood still (D3): the same text in two readings in a row,
    /// or one reading taken after the record had its last line. QEMU's picture can be taken
    /// while the page is being drawn, with rows half there; until it stands still, this is
    /// the latest reading.
    pub last: Option<Screen>,
    /// Whether the last page stood still in a reading, as `last` says.
    pub last_settled: bool,
    /// The picture of page 1 that [`Seen::first`] was read from.
    pub first_image: Option<Image>,
    /// The picture of the last page that [`Seen::last`] was read from.
    pub last_image: Option<Image>,
    /// The screen as last read, whatever it held.
    pub final_screen: Option<Screen>,
    /// The width and height of the screen as last read, in pixels.
    pub screen_size: Option<(usize, usize)>,
    /// Whether the last page or the record changed while it was watched (D6).
    pub changed: Option<String>,
    /// How long the last page was watched.
    pub watched: Duration,
    /// Whether QEMU was still there once the start had ended (F1, F2).
    pub qemu_left: bool,
    /// QEMU's internet sockets while page 1 was up, from `lsof`, or why they were not listed (H1).
    pub sockets: Option<std::result::Result<Vec<String>, String>>,
    /// The files and folders that QEMU had open then, or why they were not listed (H2's look).
    pub open_files: Option<std::result::Result<Vec<PathBuf>, String>>,
    /// The window's size, or why it was not read (D7).
    pub window: Option<crate::window::Size>,
    /// What went wrong in the tool while it watched, if anything did.
    pub trouble: Vec<String>,
    /// The longest time between two readings of the screen: every time above is as fine as this.
    pub slowest: Duration,
    /// How QEMU was held back, in words, if it was to be.
    pub held: Option<String>,
    /// From the start until the answer was typed, if one was.
    pub answered: Option<Duration>,
    /// Whether the start was given Control+C: typed in its terminal, or its signal sent to its
    /// group (T15), or to start.sh's own process alone (TASKS item 340).
    pub interrupted: bool,
    /// For [`Ending::StartFileOnly`]: start.sh's own process number, to which SIGINT went alone,
    /// or why no signal went. `None` if that ending never came (TASKS item 340).
    pub start_file: Option<std::result::Result<u32, crate::start_file::Unsure>>,
    /// Whether the start did not end when asked, so the tool ended its group (TASKS item 340).
    pub ended_by_tool: bool,
    /// What a start gave in which this tool typed.
    pub typed: Option<Gave>,
}

/// The package, unpacked once for the starts that share a folder.
#[derive(Debug, Clone)]
pub struct Unpacked {
    /// The folder that holds the package's folder.
    pub top: PathBuf,
    /// The package's own folder: the one thing unpacked.
    pub folder: PathBuf,
}

/// Unpacks `zip` into `top`, which must be new, and finds the one folder in it.
pub fn unpack(zip: &Path, top: &Path) -> Result<Unpacked> {
    if top.exists() {
        return Err(Error(format!("{} is there already", top.display())));
    }
    let things = system::unpack(zip, top)?;
    match things.as_slice() {
        [folder] if folder.is_dir() => Ok(Unpacked {
            top: top.to_path_buf(),
            folder: folder.clone(),
        }),
        _ => Err(Error(format!(
            "the package unpacked into {} things, not one folder",
            things.len()
        ))),
    }
}

/// Starts the package in `folder` as `plan` says, with the stand-in pointing at `real`, and
/// watches it until it ends or is ended. What the start file writes to its terminal goes to
/// `terminal`. The start's process group is noted in `out`, the results' folder, while it runs,
/// with its temporary folder (`leftover`).
pub fn start(
    folder: &Path,
    plan: &Plan,
    real: &Path,
    letters: &Letters,
    terminal: &Path,
    results: &Path,
) -> Result<Seen> {
    let temp = system::temporary("start")?;
    let result = watched(folder, plan, real, letters, &temp, terminal, results);
    let _ = std::fs::remove_dir_all(&temp);
    result
}

/// The state of one watch, between two readings of the screen.
#[derive(Debug, Default)]
struct Watch {
    marks_at: Option<(usize, Instant)>,
    page_one_left: Option<Instant>,
    /// The screen since page 1 left, as last read: its picture, whether it is a picture
    /// with hardly a letter, and since when it has stood unchanged.
    standing: Option<(Image, bool, Instant)>,
    last_text: Option<String>,
    record_size: Option<u64>,
}

fn watched(
    folder: &Path,
    plan: &Plan,
    real: &Path,
    letters: &Letters,
    temp: &Path,
    terminal: &Path,
    results: &Path,
) -> Result<Seen> {
    let settings = Settings {
        real: real.to_path_buf(),
        socket: temp.join("m.sock"),
        events: plan
            .typed
            .as_ref()
            .filter(|typed| typed.holds_a_key())
            .map(|_| temp.join("e.sock")),
        command_line: temp.join("command-line.txt"),
        pid: temp.join("qemu.pid"),
        change: plan.change.clone(),
        hidden: plan.hidden,
    };
    let bin = shim::install(temp, &settings, plan.firmware)?;
    let base = plan
        .path
        .clone()
        .unwrap_or_else(|| std::env::var("PATH").unwrap_or_default());
    let path = if plan.stand_in {
        format!("{}:{base}", bin.display())
    } else {
        base
    };
    if plan.hold.is_some() && plan.answer.is_some() {
        // `script` puts QEMU in a session of its own, where no signal of this tool goes.
        return error("a start held back has no terminal of its own");
    }
    let mut command = match (&plan.sandbox, &plan.answer) {
        (Some(_), Some(_)) => return error("a start in a terminal of its own has no sandbox"),
        (Some(profile), None) => {
            let mut c = Command::new("/usr/bin/sandbox-exec");
            c.arg("-p").arg(profile).arg("/bin/sh");
            c
        }
        // macOS's `script`: a terminal of its own, whose typescript goes nowhere.
        (None, Some(_)) if cfg!(target_os = "macos") => {
            let mut c = Command::new("/usr/bin/script");
            c.args(["-q", "/dev/null", "/bin/sh"]);
            c
        }
        (None, Some(_)) => return error("a start in a terminal of its own runs on macOS only"),
        (None, None) => Command::new("/bin/sh"),
    };
    let out = File::create(terminal)?;
    let err = out.try_clone()?;
    command
        .arg("start.sh")
        .args(&plan.options)
        .current_dir(folder)
        .env("PATH", path)
        .stdin(if plan.answer.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(out)
        .stderr(err);
    let mut seen = Seen {
        folder: folder.to_path_buf(),
        ..Seen::default()
    };
    // The start before left its record in the same folder, and start.sh moves it aside only once
    // it runs: a record older than this moment is not this start's. The moment is read by the
    // clock that dates the record, so that the two are compared by one clock (TASKS item 352).
    let wall = now_by_files(folder)?;
    let mut started = Started::spawn(&mut command)?;
    let since = started.since;
    seen.start_sh = (plan.sandbox.is_none() && plan.answer.is_none()).then_some(started.group);
    // Noted at once, so that a run cut short from here on leaves a note for the next run, which
    // ends the start if it is still running and removes its temporary folder. A start that cannot
    // be noted does not run.
    let mut note = match Note::write(results, started.group, folder, Some(temp)) {
        Ok(note) => note,
        Err(e) => {
            let _ = started.end();
            return Err(Error(format!(
                "the start's process group could not be noted in {}: {e}",
                results.display()
            )));
        }
    };
    let done = Arc::new(AtomicBool::new(false));
    let mut holder = plan.hold.map(|hold| {
        let (group, folder, pid, done) = (
            started.handle(),
            folder.to_path_buf(),
            settings.pid.clone(),
            Arc::clone(&done),
        );
        let when = When { since, wall };
        thread::spawn(move || holder(group, &folder, &pid, hold, when, &done))
    });
    // Every `?` from here on comes out at one place, below, where the start is ended before the
    // error leaves this function (T12): such an error ends the whole run.
    let watching = (|| -> Result<()> {
        let mut pending = plan.answer.clone();
        let mut monitor: Option<Monitor> = None;
        let mut watch = Watch::default();
        let mut ending: Option<Ending> = None;
        let mut last_reading: Option<Instant> = None;
        let mut finished_at: Option<Instant> = None;
        // An error in this watch drops it, and a key that it holds down is let go then (`events`).
        let mut typing = plan
            .typed
            .as_ref()
            .map(|typed| Typing::new(typed, since, settings.events.clone()));
        loop {
            if started.ended()?.is_some() {
                break;
            }
            let now = Instant::now();
            if now - since > plan.limit {
                seen.timed_out = true;
                ending = plan.at_limit;
                break;
            }
            // The answer, once the start file has asked for Enter in its terminal.
            if let Some(answer) = pending.take() {
                if std::fs::read(terminal).is_ok_and(|t| says(&printed::text(&t), QUESTION)) {
                    match answer {
                        Answer::Enter => started.input(b"\n")?,
                        Answer::Word(word) => started.input(format!("{word}\n").as_bytes())?,
                        Answer::End => started.close_input(),
                        Answer::Interrupt => {
                            seen.interrupted = true;
                            started.input(&[3])?;
                        }
                    }
                    seen.answered = Some(now - since);
                } else {
                    pending = Some(answer);
                }
            }
            // Only once QEMU runs: until then the record in the folder may be the start before's,
            // which the start file moves aside just before it starts QEMU.
            if seen.last_page.is_none() && seen.qemu.is_some() && typing.is_none() {
                match finished_at {
                    None if record_has(folder, wall, crate::record::LAST) => {
                        finished_at = Some(now)
                    }
                    Some(at) if now - at > AFTER_LAST => {
                        seen.trouble.push(format!(
                            "the record had its last line, and no last page came within {} s: the start was ended",
                            AFTER_LAST.as_secs()
                        ));
                        ending = Some(Ending::Quit);
                        break;
                    }
                    _ => {}
                }
            }
            if seen.qemu.is_none() {
                seen.qemu = std::fs::read_to_string(&settings.pid)
                    .ok()
                    .and_then(|t| t.trim().parse().ok());
                if let Some(pid) = seen.qemu
                    && let Err(e) = note.qemu(pid)
                {
                    seen.trouble
                        .push(format!("QEMU could not be added to the start's note: {e}"));
                }
            }
            if monitor.is_none() && settings.socket.exists() {
                monitor = Monitor::connect(&settings.socket).ok();
            }
            let Some(m) = monitor.as_mut() else {
                std::thread::sleep(EVERY);
                continue;
            };
            // Before the picture: a record that ends first means a screen that is drawn.
            let after_record = !seen.last_settled
                && seen.qemu.is_some()
                && record_has(folder, wall, crate::record::LAST);
            let image = match m.screen(&temp.join("screen.ppm")) {
                Ok(image) => image,
                Err(e) => {
                    monitor = None;
                    // QEMU that has just ended takes its monitor with it: that is no trouble.
                    if seen.qemu.is_some_and(system::alive) {
                        seen.trouble
                            .push(format!("the screen could not be read: {e}"));
                    }
                    std::thread::sleep(EVERY);
                    continue;
                }
            };
            if let Some(before) = last_reading.replace(now) {
                seen.slowest = seen.slowest.max(now - before);
            }
            if let Some(typing) = typing.as_mut()
                && seen.qemu.is_some()
                && record_has(folder, wall, crate::record::LAST)
            {
                let moment = Moment {
                    now: Instant::now(),
                    own_page: screens::kind(&letters.read(&image).rows) != Kind::Other,
                    picture: &image,
                    record: &record_in(folder),
                };
                if typing.go_on(&moment, m, folder, || last_line(folder)) {
                    ending = Some(plan.leave);
                    break;
                }
                std::thread::sleep(EVERY.saturating_sub(now.elapsed()));
                continue;
            }
            let reading = Reading {
                image,
                now,
                at: now - since,
                after_record,
            };
            if let Some(how) = look(&mut seen, &mut watch, plan, folder, letters, reading) {
                ending = Some(how);
                break;
            }
            let every = reading_every(
                seen.screen_size,
                seen.last_page.is_some() && !seen.last_settled,
            );
            std::thread::sleep(every.saturating_sub(now.elapsed()));
        }
        // QEMU is no longer held back from here, however the start ends: the holder sends its last
        // CONT before the start is ended, so QEMU can answer its monitor.
        done.store(true, Ordering::Relaxed);
        if let Some(holder) = holder.take() {
            seen.held = Some(
                holder
                    .join()
                    .unwrap_or_else(|_| "the holder of QEMU ended in a panic".to_owned()),
            );
        }
        // No key stays down, whether the typing went through, stopped at a step or was cut at the limit. If QEMU
        // has ended, its keys are gone with it.
        if let Some(typing) = typing.as_mut()
            && let Err(why) = typing.let_go(|| last_line(folder))
            && seen.qemu.is_some_and(system::alive)
        {
            seen.trouble.push(why);
        }
        // Ending from outside, as asked, or else at the limit.
        if started.ended()?.is_none() {
            match ending {
                Some(Ending::Quit) => {
                    if let Some(m) = monitor.as_mut() {
                        let _ = m.ask("quit", Duration::from_secs(2));
                    }
                }
                // In a terminal of its own, Control+C is typed there, as a person does.
                Some(Ending::Interrupt) if plan.answer.is_some() => {
                    seen.interrupted = true;
                    let _ = started.input(&[3]);
                }
                Some(Ending::Interrupt) => {
                    seen.interrupted = true;
                    let _ = started.signal("INT");
                }
                // To start.sh alone, only once it is found for sure; otherwise nothing is sent. If
                // this tool cannot tell whether the signal went, the run ends with that error.
                Some(Ending::StartFileOnly) => {
                    let signalled = match crate::start_file::find(folder, started.group, seen.qemu)
                    {
                        Ok(found) => found.interrupt()?.map(|()| found.pid()),
                        Err(unsure) => Err(unsure),
                    };
                    seen.interrupted = signalled.is_ok();
                    seen.start_file = Some(signalled);
                }
                None => {}
            }
            seen.status = started.wait(GRACE)?;
            if seen.status.is_none() {
                seen.trouble.push(not_ended(ending, plan.limit));
                seen.ended_by_tool = true;
                seen.status = started.end()?;
            }
        } else {
            seen.status = started.ended()?;
        }
        started.close_input();
        // A moment for QEMU to be gone, then whether it is.
        std::thread::sleep(Duration::from_millis(500));
        seen.qemu_left = seen.qemu.is_some_and(system::alive);
        if seen.qemu_left {
            // Its group is this tool's: end what is left of it, so nothing runs on. A start in a
            // terminal of its own has QEMU in that terminal's group, which `script` made: QEMU is
            // then asked to quit through its own monitor, and no signal goes to that group.
            if let Ok(mut m) = Monitor::connect(&settings.socket) {
                let _ = m.ask("quit", Duration::from_secs(2));
            }
            let _ = started.end();
        }
        // Read before the note is done with: that removes the start's temporary folder, which
        // holds the command line.
        seen.printed = std::fs::read(terminal).unwrap_or_default();
        seen.terminal = printed::text(&seen.printed);
        seen.record = record_in(folder);
        seen.typed = typing.take().map(|typing| {
            let all_ended = !seen.qemu_left && seen.status.is_some();
            typing.end(
                folder,
                all_ended.then(Instant::now),
                seen.ended_by_tool || seen.qemu_left,
            )
        });
        seen.command_line = std::fs::read_to_string(&settings.command_line)
            .map(|t| t.lines().map(str::to_owned).collect())
            .unwrap_or_default();
        match note.done() {
            Ok(true) => {}
            Ok(false) => seen.trouble.push(format!(
                "its process group {} was still there once the start was done: it stays noted, and the next run with these results ends it",
                started.group
            )),
            Err(e) => seen.trouble.push(format!("its note could not be removed: {e}")),
        }
        Ok(())
    })();
    if watching.is_err() {
        // The holder lets QEMU go before the start is ended, as on the way out above.
        done.store(true, Ordering::Relaxed);
        if let Some(holder) = holder.take() {
            let _ = holder.join();
        }
    }
    after_error(&mut started, &note, seen.qemu, &settings.socket, watching)?;
    Ok(seen)
}

/// Gives `watching`, the watch's result, as it is if the watch went well: the watch has then ended
/// the start itself. If it failed, ends the start first, before the error leaves `watched` (TASKS
/// item 302, T12), and gives the error with what was done. Such an error ends the whole run, and
/// the start would otherwise run on until a next run with the same results' folder, which may
/// never come.
///
/// QEMU, if its number is known and it is still there, is first asked to quit through its own
/// monitor, as at the end of a start in a terminal of its own, whose QEMU runs outside the start's
/// group. Then the group is ended, and its note is removed once it is gone.
fn after_error<T>(
    started: &mut Started,
    note: &Note,
    qemu: Option<u32>,
    socket: &Path,
    watching: Result<T>,
) -> Result<T> {
    let e = match watching {
        Ok(value) => return Ok(value),
        Err(e) => e,
    };
    if qemu.is_some_and(system::alive)
        && let Ok(mut m) = Monitor::connect(socket)
    {
        let _ = m.ask("quit", Duration::from_secs(2));
    }
    let _ = started.end();
    let group = started.group;
    error(match note.done() {
        Ok(true) => format!("{e}. The start's process group {group} was ended"),
        Ok(false) => format!(
            "{e}. The start's process group {group} could not be ended: it stays noted, and the next run with these results ends it"
        ),
        Err(why) => format!(
            "{e}. The start's process group {group} was ended, and its note could not be removed: {why}"
        ),
    })
}

/// How long to wait between two readings of a screen of `size`: quickly while a last page settles,
/// and once a second on a screen larger than the start file's 1280 by 800, which shows no page,
/// only the kernel's lines. Each reading of such a screen is a picture of 6 MB, and four a second
/// kept the Mac busy enough for the kernel to leave a timing check not measured (report 6,
/// TASKS item 258).
fn reading_every(size: Option<(usize, usize)>, settling: bool) -> Duration {
    if settling {
        QUICKLY
    } else if size.is_some_and(|(width, height)| width > 1280 || height > 800) {
        LARGE
    } else {
        EVERY
    }
}

/// One picture of the screen, and when it was taken.
#[derive(Debug)]
struct Reading {
    image: Image,
    now: Instant,
    at: Duration,
    /// Whether the record had its last line before the picture was taken. The kernel writes
    /// that line only after it has drawn the last page, and draws nothing after it
    /// (`framekernel/src/kernel.rs`, after `alpha::finished`), so such a picture is the
    /// screen as it stays.
    after_record: bool,
}

/// Reads one picture of the screen into `seen`. Gives how to end the start, if `plan` says that
/// it must end now.
fn look(
    seen: &mut Seen,
    watch: &mut Watch,
    plan: &Plan,
    folder: &Path,
    letters: &Letters,
    reading: Reading,
) -> Option<Ending> {
    let Reading {
        image,
        now,
        at,
        after_record,
    } = reading;
    let screen = letters.read(&image);
    seen.screen_size = Some((image.width, image.height));
    seen.final_screen = Some(screen.clone());
    let longer = |seen: &mut Seen, stretch: Duration| {
        if seen.stretch.is_none_or(|s| stretch > s) {
            seen.stretch = Some(stretch);
        }
    };
    match screens::kind(&screen.rows) {
        Kind::First => {
            seen.first_page.get_or_insert(at);
            let marks = count_marks(&screen);
            let mut stalled = None;
            match watch.marks_at {
                Some((count, when)) if count == marks => {
                    longer(seen, now - when);
                    if let Some((after, how)) = plan.stall
                        && now - when >= after
                    {
                        stalled = Some(how);
                    }
                }
                _ => watch.marks_at = Some((marks, now)),
            }
            if seen.sockets.is_none()
                && let Some(pid) = seen.qemu
            {
                seen.sockets = Some(crate::host_checks::sockets(pid));
                seen.open_files = Some(crate::host_checks::open_files(pid));
            }
            if plan.window
                && seen.window.is_none()
                && let Some(pid) = seen.qemu
            {
                seen.window = Some(crate::window::size(pid));
            }
            seen.first = Some(screen);
            seen.first_image = Some(image);
            if stalled.is_some() {
                return stalled;
            }
            if let Some((at_marks, how)) = plan.end_on_page_one
                && marks >= at_marks
            {
                return Some(how);
            }
        }
        Kind::Last => {
            let first_time = seen.last_page.is_none();
            if first_time && let Some(left) = watch.page_one_left {
                seen.between.push(format!(
                    "the last page from {:.1} s",
                    (now - left).as_secs_f64()
                ));
            }
            seen.last_page.get_or_insert(at);
            stood(seen, watch, now);
            let text = screen.text();
            let size = std::fs::metadata(folder.join("intuence-log.txt"))
                .map(|m| m.len())
                .ok();
            let on_it = at - seen.last_page.unwrap_or(at);
            if !seen.last_settled {
                let same = !first_time && watch.last_text.as_ref() == Some(&text);
                if !same {
                    seen.last = Some(screen);
                    seen.last_image = Some(image);
                    watch.last_text = Some(text);
                }
                watch.record_size = size;
                // The same twice in a row, or read after the record ended: the page has been
                // drawn, and from here it is watched for a change.
                seen.last_settled = same || after_record;
            } else if seen.changed.is_none() {
                if watch.last_text.as_ref() != Some(&text) {
                    seen.changed = Some(format!(
                        "the last page changed after {:.1} s on it",
                        on_it.as_secs_f64()
                    ));
                } else if size != watch.record_size {
                    seen.changed = Some(format!(
                        "the record grew after {:.1} s on the last page",
                        on_it.as_secs_f64()
                    ));
                }
            }
            seen.watched = on_it;
            if seen.watched >= plan.stay {
                if !seen.last_settled && seen.changed.is_none() {
                    seen.changed = Some(format!(
                        "the last page never read the same twice in a row in {:.1} s",
                        on_it.as_secs_f64()
                    ));
                }
                return Some(plan.leave);
            }
        }
        Kind::Other => {
            if seen.first_page.is_none() {
                if seen.before.len() < 6 {
                    let what = describe(&screen);
                    if seen.before.last() != Some(&what) {
                        seen.before.push(what);
                    }
                }
            } else if seen.last_page.is_none() {
                if watch.page_one_left.is_none() {
                    watch.page_one_left = Some(now);
                    // The stretch on page 1 ends where page 1 leaves.
                    if let Some((_, when)) = watch.marks_at {
                        longer(seen, now - when);
                    }
                }
                // A picture stands from its first reading to the first that differs, so a
                // display check's frame just before it is not counted with it.
                if watch
                    .standing
                    .as_ref()
                    .is_none_or(|(shown, _, _)| *shown != image)
                {
                    stood(seen, watch, now);
                    if seen.between.len() < 8 {
                        let from = now - watch.page_one_left.unwrap_or(now);
                        seen.between.push(format!(
                            "{} from {:.1} s, the record's last line then {:?}",
                            describe(&screen),
                            from.as_secs_f64(),
                            last_line(folder)
                        ));
                        seen.between_images.push(image.clone());
                    }
                    watch.standing = Some((image, is_picture(&screen), now));
                }
            }
        }
    }
    None
}

/// Ends the stretch that the screen has stood unchanged since page 1 left. A picture's
/// stretch counts toward the longest that a picture stood (C2).
fn stood(seen: &mut Seen, watch: &mut Watch, now: Instant) {
    if let Some((_, true, from)) = watch.standing.take() {
        let stretch = now - from;
        if seen.picture.is_none_or(|p| stretch > p) {
            seen.picture = Some(stretch);
        }
    }
}

/// Whether `screen` is a picture: something on it, and hardly a letter that reads.
fn is_picture(screen: &Screen) -> bool {
    screen.rows.iter().any(|r| !r.trim().is_empty()) && screen.letters() < 8
}

/// The record in `folder`, empty if there is none.
fn record_in(folder: &Path) -> Record {
    Record::parse(&std::fs::read(folder.join("intuence-log.txt")).unwrap_or_default())
}

/// The record's last line so far, without the kernel's prefix, cut to 60 characters.
fn last_line(folder: &Path) -> String {
    let text = std::fs::read_to_string(folder.join("intuence-log.txt")).unwrap_or_default();
    let line = text
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let line = line.trim().trim_start_matches("intuence-kernel: ");
    line.chars().take(60).collect()
}

/// When a start began: by the clock that measures, and by the clock that dates the start's files
/// (`now_by_files`).
#[derive(Debug, Clone, Copy)]
struct When {
    since: Instant,
    wall: SystemTime,
}

/// Holds QEMU back as `hold` says, by STOP and CONT to the start's own process group, from its
/// moment until the record has the timer's verdict, 60 s have passed since the start began, the
/// start ends (`done`), or the group is gone: report 5's driver let QEMU go at the verdict or at
/// 60 s, and holding it to the last line was the eighth fault of the tool. Sends CONT at the end
/// whatever happened, and says in words how it held it, with the share of the time it was
/// stopped as measured.
///
/// Each wait is counted from the moment its own signal was sent, as report 5's driver did, so
/// the cycle runs a little longer than asked by the system's own delays and drifts against the
/// kernel's clock. A cycle kept exactly to the clock lined up with the kernel's 50 ms measuring
/// window, 2.5 cycles long: every window began while QEMU ran and ended while it stood, and the
/// kernel never had a clean one, which no busy computer does to it (the seventh fault of the tool).
fn holder(
    group: Group,
    folder: &Path,
    pid: &Path,
    hold: Hold,
    when: When,
    done: &AtomicBool,
) -> String {
    let wait = Duration::from_millis(5);
    loop {
        if done.load(Ordering::Relaxed) {
            return format!("never held back: {} did not come", hold.from.words());
        }
        let reached = match hold.from {
            HoldFrom::Qemu => pid.exists(),
            HoldFrom::FirstLine => record_has(folder, when.wall, crate::record::KERNEL),
            HoldFrom::Rate => record_has(folder, when.wall, RATE),
        };
        if reached {
            break;
        }
        thread::sleep(wait);
    }
    let began = when.since.elapsed();
    let first = Instant::now();
    let cycle = hold.stopped + hold.running;
    let until_then = |at: Instant| thread::sleep(at.saturating_duration_since(Instant::now()));
    let mut times = 0u32;
    let mut stopped = Duration::ZERO;
    let until = loop {
        if done.load(Ordering::Relaxed) {
            break "the start ended".to_owned();
        }
        if when.since.elapsed() >= HOLD_AT_MOST {
            break format!("{} s from the start", HOLD_AT_MOST.as_secs());
        }
        let stop_sent = Instant::now();
        if let Err(e) = group.signal("STOP") {
            break format!("its group could no longer be stopped ({e})");
        }
        until_then(stop_sent + hold.stopped);
        let cont_sent = Instant::now();
        let cont = group.signal("CONT");
        // Each signal takes about as long to arrive, so from sending to sending is the time stopped.
        stopped += cont_sent - stop_sent;
        times += 1;
        if let Err(e) = cont {
            break format!("its group could no longer be let go ({e})");
        }
        until_then(cont_sent + hold.running);
        if times.is_multiple_of(20)
            && let Some(verdict) = VERDICT
                .iter()
                .find(|words| record_has(folder, when.wall, words))
        {
            break format!("the timer's verdict (\"{verdict}\")");
        }
    };
    let _ = group.signal("CONT");
    let all = first.elapsed();
    format!(
        "held back {times} times, {} ms of every {}, from {:.1} s ({}), until {until}; stopped {:.0}% of those {:.1} s, in cycles of {:.1} ms on average, where {:.0}% was asked",
        hold.stopped.as_millis(),
        cycle.as_millis(),
        began.as_secs_f64(),
        hold.from.words(),
        100.0 * stopped.as_secs_f64() / all.as_secs_f64().max(f64::EPSILON),
        all.as_secs_f64(),
        1000.0 * all.as_secs_f64() / f64::from(times.max(1)),
        100.0 * hold.stopped.as_secs_f64() / cycle.as_secs_f64()
    )
}

/// Whether the record in `folder` holds `words`, counting only a record written since `wall`:
/// the start before's record stays in the folder until start.sh moves it aside (the sixth fault
/// of the tool was to hold back from that record's lines). `wall` comes from `now_by_files`, by
/// the clock that dates the record itself.
fn record_has(folder: &Path, wall: SystemTime, words: &str) -> bool {
    let record = folder.join("intuence-log.txt");
    let this_starts = std::fs::metadata(&record)
        .and_then(|m| m.modified())
        .is_ok_and(|modified| modified >= wall);
    this_starts
        && std::fs::read(&record)
            .is_ok_and(|bytes| bytes.windows(words.len()).any(|w| w == words.as_bytes()))
}

/// Now, by the clock that dates the files in `folder`, which dates its record too: the modified
/// time of a file of this tool's own, written there and removed at once (TASKS item 352).
/// `SystemTime::now()` is another clock, and no document promises that a file written after it
/// is not dated before it: Linux has dated changes by a coarse time, updated once a tick, and some
/// file systems date files to the second. Compared with that clock, this start's own record could
/// be taken for the start before's.
///
/// By one clock, a file written just before can carry the same time. So while the record already
/// in `folder`, the start before's, is dated at or after this file, the file is written again,
/// every 10 ms, until it is dated later. After 3 s the start does not run, and the error names
/// both times.
///
/// A limit: if the computer's clock steps back between this moment and the record's writing,
/// the record is still dated before this moment, and it does not count as this start's.
fn now_by_files(folder: &Path) -> Result<SystemTime> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let file = folder.join(format!(
        "{NOW_FILE}{}-{}",
        std::process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    ));
    let unread = |e: std::io::Error| {
        Error(format!(
            "the time by the clock that dates the files in {} could not be read: {e}",
            folder.display()
        ))
    };
    let before = std::fs::metadata(folder.join("intuence-log.txt"))
        .and_then(|m| m.modified())
        .ok();
    let since = Instant::now();
    loop {
        // A write of more than zero bytes dates the file anew (inode(7)).
        std::fs::write(&file, b"now\n").map_err(unread)?;
        let dated = std::fs::metadata(&file).and_then(|m| m.modified());
        std::fs::remove_file(&file).map_err(unread)?;
        let now = dated.map_err(unread)?;
        let Some(record) = before.filter(|record| *record >= now) else {
            return Ok(now);
        };
        if since.elapsed() >= TIE_AT_MOST {
            return error(format!(
                "the record in {}, intuence-log.txt, is dated {}, and the clock that dates the \
                 folder's files still gives {} after {} s: the start before's record cannot be \
                 told from this start's, so the start does not run",
                folder.display(),
                seconds(record),
                seconds(now),
                TIE_AT_MOST.as_secs()
            ));
        }
        thread::sleep(RESTAMP);
    }
}

/// A time as seconds since 1970, to the nanosecond.
fn seconds(time: SystemTime) -> String {
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(since) => format!("{}.{:09} s", since.as_secs(), since.subsec_nanos()),
        Err(_) => "before 1970".to_owned(),
    }
}

/// The marks on page 1's progress rows.
fn count_marks(screen: &Screen) -> usize {
    screen
        .rows
        .iter()
        .filter(|row| {
            row.starts_with("  ") && row.chars().nth(2).is_some_and(|c| ('1'..='6').contains(&c))
        })
        .map(|row| {
            // The longest name, "5 Disk and network", ends at column 20; the marks begin after
            // the spaces that follow it.
            row.chars()
                .skip(20)
                .skip_while(|c| *c == ' ')
                .take_while(|c| matches!(c, '.' | 'X' | '?'))
                .count()
        })
        .sum()
}

/// The spaces that a row may end or begin with: the start files indent the rows that go on.
const INDENT: [char; 2] = [' ', '\t'];

/// Whether a start's terminal says `phrase`, whole and inside one message. The start files break
/// a sentence over as many rows as it needs, so a phrase may go on in the next row
/// (TASKS item 391). A blank line ends a message, and no phrase is read across it.
///
/// A phrase is one line. One with a line break in it could never match, so it is refused.
pub fn says(terminal: &str, phrase: &str) -> bool {
    let one_line = !phrase.contains(['\n', '\r']);
    debug_assert!(one_line, "the phrase {phrase:?} holds a line break");
    one_line && messages(terminal).iter().any(|m| m.contains(phrase))
}

/// Whether a start's terminal says `phrase` after the first place that says `before`, each read as
/// [`says`] reads it. `false` where nothing says `before`.
pub fn says_after(terminal: &str, before: &str, phrase: &str) -> bool {
    let all = messages(terminal);
    let Some((at, (_, rest))) = all
        .iter()
        .enumerate()
        .find_map(|(at, message)| Some((at, message.split_once(before)?)))
    else {
        return false;
    };
    rest.contains(phrase) || all[at + 1..].iter().any(|message| message.contains(phrase))
}

/// The number right after `phrase` in the first message of a start's terminal that says it. The two
/// may stand in two rows, as a phrase's own words may. `None` where no message says the phrase, or
/// where something else than a space and a number comes after it.
pub fn number_after(terminal: &str, phrase: &str) -> Option<u32> {
    let all = messages(terminal);
    let (_, rest) = all.iter().find_map(|m| m.split_once(phrase))?;
    let rest = rest.strip_prefix(' ')?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// Whether a start's terminal has a row that says `words` and nothing else. The rows are read as
/// they were printed, and none is joined to the next.
pub fn has_row(terminal: &str, words: &str) -> bool {
    terminal.lines().any(|row| row.trim() == words)
}

/// The messages in a start's terminal, each as one line. Inside a message a line break, with the
/// spaces and tabs around it, is one space. A row with nothing but spaces and tabs ends the
/// message before it. Every other character stays as it was printed.
fn messages(terminal: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut message: Option<String> = None;
    // `lines` ends a row at "\n" or "\r\n", and at nothing else.
    for row in terminal.lines() {
        if row.trim_matches(INDENT).is_empty() {
            all.extend(message.take());
            continue;
        }
        message = Some(match message {
            None => row.to_owned(),
            Some(before) => format!(
                "{} {}",
                before.trim_end_matches(INDENT),
                row.trim_start_matches(INDENT)
            ),
        });
    }
    all.extend(message);
    all
}

/// What a screen that is no page shows, in a few words.
fn describe(screen: &Screen) -> String {
    let rows: Vec<&String> = screen
        .rows
        .iter()
        .filter(|r| !r.trim().is_empty())
        .collect();
    match rows.first() {
        None => "an empty screen".to_owned(),
        Some(_) if is_picture(screen) => "a picture with no text the letters read".to_owned(),
        Some(first) => {
            let words: String = first.trim().chars().take(48).collect();
            format!("{} rows of text, the first beginning {words:?}", rows.len())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::start_sh;

    #[test]
    fn a_start_ended_at_its_limit_without_being_asked_says_so() {
        // Report 8 (TASKS item 375): E4's start reached its limit of 90 s with nothing to ask,
        // and the words said "the start did not end when asked".
        let words = not_ended(None, Duration::from_secs(90));
        assert!(!words.contains("when asked"), "{words}");
        assert!(words.contains("time limit of 90 s"), "{words}");
        assert!(words.contains("nothing had been asked"), "{words}");
        for asked in [Ending::Quit, Ending::Interrupt, Ending::StartFileOnly] {
            assert!(not_ended(Some(asked), Duration::from_secs(90)).contains("when asked"));
        }
    }

    #[test]
    fn a_start_has_longer_to_end_than_its_start_file_takes() {
        // TASKS item 443: both figures are read from the package's own source, so whoever makes one
        // of them longer there is told of this limit.
        let figure = |file: &str, before: &str, after: &str| {
            let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../alpha-package/src");
            let source = std::fs::read_to_string(package.join(file)).unwrap();
            let (_, rest) = source.split_once(before).unwrap();
            let (figure, _) = rest.split_once(after).unwrap();
            figure.parse::<u64>().unwrap()
        };
        let asked = figure("launcher.rs", "\npub const END_WAIT_SECONDS: u32 = ", ";\n");
        let made = figure("start.sh", " [ $looks -lt $((@END_WAIT@ + ", ")) ]; do\n");
        // Its loop sleeps for these seconds, and each round's own programs take time too.
        let longest = Duration::from_secs(asked + made);
        assert!(GRACE >= longest * 3 / 2, "{GRACE:?} for {longest:?}");
    }

    #[test]
    fn a_qemu_that_did_not_end_when_asked_is_told_of() {
        for phrase in QEMU_STAYED {
            assert!(start_sh::has(phrase), "{phrase}");
        }
        let stopped = start_sh::rows(&["", "Stopped."], &[]);
        for (said, phrase) in start_sh::qemu_stayed().iter().zip(QEMU_STAYED) {
            let words = stayed(&format!("{said}{stopped}")).unwrap();
            assert_eq!(words, format!("its start file said \"{phrase}\""));
        }
        assert_eq!(stayed(&stopped), None);
    }

    #[test]
    fn a_screen_larger_than_the_pages_is_read_less_often() {
        // Report 6 (TASKS item 258): four readings a second of a 1920 by 1080 screen, 6 MB each,
        // kept the Mac busy enough for the kernel to leave a timing check not measured.
        assert_eq!(
            reading_every(Some((1920, 1080)), false),
            Duration::from_secs(1)
        );
        assert_eq!(reading_every(Some((1280, 800)), false), EVERY);
        assert_eq!(reading_every(None, false), EVERY);
        assert_eq!(reading_every(Some((1280, 800)), true), QUICKLY);
    }

    #[test]
    fn the_lines_before_enter_are_the_screens_pages() {
        // Read when the test runs: nothing compiles a document in (TASKS item 229).
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let document = std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap();
        for line in BEFORE_ENTER {
            assert!(document.contains(&format!("`{line}`")), "{line}");
        }
    }

    /// A sentence of the start files that is longer than a terminal's row.
    const LONG: &str =
        "Please leave one out: --full-screen fills the screen, and --headless has no window.";

    #[test]
    fn a_phrase_within_one_row_is_read() {
        let terminal = format!("Before.\n\n{LONG}\nAfter.\n");
        assert!(says(&terminal, LONG));
        assert!(says(&terminal, "fills the screen"));
        assert!(!says(&terminal, "fills your screen"));
        // Letters, case, punctuation and the spaces inside a row stay as they were printed.
        assert!(!says(&terminal, "Fills the screen"));
        assert!(!says(&terminal, "fills  the screen"));
        assert!(!says("", LONG));
    }

    #[test]
    fn a_phrase_that_goes_on_in_the_next_row_is_read() {
        for terminal in [
            "Please leave one out: --full-screen fills the screen, and --headless\n  has no window.\n",
            // Two breaks, a space left at a row's end, and a tab before the next row.
            "Please leave one out: --full-screen fills \n\tthe screen, and --headless\n  has no window.",
        ] {
            assert!(!terminal.contains(LONG), "one row would test nothing");
            assert!(says(terminal, LONG), "{terminal:?}");
        }
    }

    #[test]
    fn a_row_that_ends_as_windows_ends_it_goes_on_too() {
        // A start in a terminal of its own ends its rows with "\r\n" as well.
        let terminal = "Please leave one out: --full-screen fills the screen, and --headless\r\n  has no window.\r\n";
        assert!(says(terminal, LONG));
        assert!(!says("Did it end\r\n\r\nby itself", "Did it end by itself"));
    }

    #[test]
    fn the_question_is_read_when_its_row_is_broken() {
        let (first, rest) = QUESTION.split_once(". ").unwrap();
        let terminal = format!("{}\n{first}.\n  {rest}\n", BEFORE_ENTER[0]);
        assert!(!terminal.contains(QUESTION), "one row would test nothing");
        assert!(says(&terminal, QUESTION));
        assert!(says(&terminal, BEFORE_ENTER[0]));
        assert!(!says(&terminal, BEFORE_ENTER[1]));
    }

    #[test]
    fn other_words_between_a_phrases_words_are_no_match() {
        for terminal in [
            "Did it end\n  quickly by itself",
            "Did it end, quickly, by itself",
        ] {
            assert!(!says(terminal, "Did it end by itself"), "{terminal:?}");
        }
    }

    #[test]
    fn no_phrase_is_read_across_a_blank_line() {
        for terminal in [
            "Did it end\n\nby itself",
            "Did it end\n   \n  by itself",
            "Did it end\n\t\nby itself",
            "This came in its record. Did it end\n\nby itself, the next message begins.",
        ] {
            assert!(!says(terminal, "Did it end by itself"), "{terminal:?}");
        }
        assert_eq!(
            messages("\n One\n  two \n three\n\n \nFour\n\n"),
            [" One two three", "Four"]
        );
        assert!(messages(" \n\n").is_empty());
    }

    #[test]
    fn a_phrase_is_read_after_other_words_alone() {
        let terminal = "Start it again.\n\nIts result:\n  good. Keep\n  it.\n\nReport it.\n";
        let after = |phrase| says_after(terminal, "Its result:", phrase);
        assert!(after("good."));
        assert!(after("Keep it."), "over two rows");
        assert!(after("Report it."), "in a later message");
        assert!(!after("Start it again."), "it stands before");
        assert!(!after("Its result:"), "it stands there once");
        assert!(!after("it. Report"), "a blank line stands between");
        assert!(!says_after(terminal, "Its verdict:", "good."));
    }

    #[test]
    fn a_start_at_its_limit_is_ended_as_closing_its_window_does() {
        // TASKS item 428: a start that the tool ends has no status of its own.
        for plan in [Plan::headless(), Plan::in_window(), Plan::off_screen()] {
            assert_eq!(plan.at_limit, Some(Ending::Quit), "{plan:?}");
        }
    }

    #[test]
    fn a_row_of_its_own_is_read_as_it_was_printed() {
        for terminal in ["Before.\nStopped.\nAfter.", "\r\n  Stopped. \r\n"] {
            assert!(has_row(terminal, "Stopped."), "{terminal:?}");
        }
        // A start that never began says more in that row.
        let not_begun = "Stopped. Intuence Operating System was not started.\n";
        assert!(!has_row(not_begun, "Stopped."));
        // Words that are there only once two rows are joined are no row.
        assert!(!has_row("It has\n  stopped.\n", "It has stopped."));
        assert!(says("It has\n  stopped.\n", "It has stopped."));
    }

    #[test]
    fn a_number_is_read_right_after_its_phrase() {
        let phrase = "QEMU, as process";
        for terminal in [
            "It runs: QEMU, as process 4711.\nMore.",
            "It runs: QEMU, as process 4711",
            "It runs: QEMU, as\n  process\n  4711.\n",
        ] {
            assert_eq!(number_after(terminal, phrase), Some(4711), "{terminal:?}");
        }
        for terminal in [
            "",
            "It runs, as process 4711.",
            "It runs: QEMU, as process.\n  kill 4711",
            "It runs: QEMU, as process of 4711.",
            "It runs: QEMU, as process4711.",
            "It runs: QEMU, as process\n\n4711.",
            // More than a process number can be.
            "It runs: QEMU, as process 4294967296.",
        ] {
            assert_eq!(number_after(terminal, phrase), None, "{terminal:?}");
        }
    }

    /// A debug build stops at such a phrase and names it. A release build reads nothing in it.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "holds a line break"))]
    fn a_phrase_with_a_line_break_is_refused() {
        assert!(!says("Did it end\nby itself", "Did it end\nby itself"));
    }

    #[test]
    fn marks_are_counted_on_the_progress_rows_alone() {
        let rows = [
            "  Intuence Operating System, not an alpha                  0.1.0-alpha.1.dev",
            "  1 Memory             .....",
            "  3 Processors         ....X..?.......   One X is expected in this row.",
            "  5 Disk and network",
            "  To leave at any time, close this window.",
        ];
        let screen = Screen {
            scale: 1,
            rows: rows.iter().map(|r| (*r).to_owned()).collect(),
            unknown: Vec::new(),
        };
        assert_eq!(count_marks(&screen), 20);
    }

    /// A start as the tool makes one, with `sleep` in QEMU's place, noted as a start is: its group
    /// and its note. KILL goes to the group however the test ends, so nothing runs on.
    fn planted_start(out: &Path) -> (Started, Note) {
        let start = Started::spawn(Command::new("/bin/sh").args(["-c", "sleep 30; true"])).unwrap();
        let note =
            Note::write(out, start.group, Path::new("/t/start/intuence-alpha"), None).unwrap();
        (start, note)
    }

    fn kill_if_alive(group: u32) -> bool {
        let alive = system::group_alive(group);
        if alive {
            let _ = system::signal_group(group, "KILL");
        }
        alive
    }

    #[test]
    fn a_watch_that_fails_ends_its_start() {
        let out = system::temporary("after-error").unwrap();
        let (mut start, note) = planted_start(&out);
        let group = start.group;
        let note_file = out
            .join(crate::leftover::FOLDER)
            .join(format!("{group}.txt"));
        assert!(note_file.exists());
        // Its watch fails before QEMU's number is known, so no monitor is asked.
        let said = after_error::<()>(
            &mut start,
            &note,
            None,
            &out.join("m.sock"),
            error("the watch failed"),
        );
        let alive = kill_if_alive(group);
        assert!(
            !alive,
            "the start whose watch failed is still running: {said:?}"
        );
        assert_eq!(
            said,
            error(format!(
                "the watch failed. The start's process group {group} was ended"
            ))
        );
        assert!(!note_file.exists(), "its note is still there");
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_watch_that_went_well_is_given_as_it_is() {
        let out = system::temporary("after-well").unwrap();
        let (mut start, note) = planted_start(&out);
        let group = start.group;
        // The watch that went well has ended its start itself; nothing more is done here.
        let said = after_error(&mut start, &note, None, &out.join("m.sock"), Ok(7));
        let alive = kill_if_alive(group);
        assert_eq!(said, Ok(7));
        assert!(
            alive,
            "a start whose watch went well was ended by after_error"
        );
        assert!(
            out.join(crate::leftover::FOLDER)
                .join(format!("{group}.txt"))
                .exists()
        );
        let _ = start.end();
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn the_start_befores_record_is_never_this_starts() {
        let folder =
            std::env::temp_dir().join(format!("alpha-qa-start-{}-record", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let record = folder.join("intuence-log.txt");
        std::fs::write(&record, format!("{RATE} 62500 kHz\n")).unwrap();
        let wall = now_by_files(&folder).unwrap();
        // The start before's record: written before this start began.
        File::options()
            .write(true)
            .open(&record)
            .unwrap()
            .set_modified(wall - Duration::from_secs(60))
            .unwrap();
        assert!(!record_has(&folder, wall, RATE));
        // This start's: written since, at once. Dated by the same clock as `wall`, it is never
        // dated before it, even where the file system dates files to the second (TASKS item 352).
        std::fs::write(&record, format!("{RATE} 62500 kHz\n")).unwrap();
        assert!(record_has(&folder, wall, RATE));
        assert!(!record_has(&folder, wall, crate::record::LAST));
        assert_eq!(
            std::fs::read_dir(&folder).unwrap().count(),
            1,
            "a file was left"
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    fn date(file: &Path, time: SystemTime) -> SystemTime {
        File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(time)
            .unwrap();
        std::fs::metadata(file).unwrap().modified().unwrap()
    }

    #[test]
    fn a_start_befores_record_dated_at_or_after_now_is_never_this_starts() {
        let folder =
            std::env::temp_dir().join(format!("alpha-qa-start-{}-tie", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let record = folder.join("intuence-log.txt");
        std::fs::write(&record, format!("{RATE} 62500 kHz\n")).unwrap();
        // The start before's record, dated 300 ms ahead of `SystemTime::now()`: now, by the
        // folder's own clock, comes out later than it, and the record is not this start's.
        let ahead = date(&record, SystemTime::now() + Duration::from_millis(300));
        let wall = now_by_files(&folder).unwrap();
        assert!(
            wall > ahead,
            "now is {}, the record {}",
            seconds(wall),
            seconds(ahead)
        );
        assert!(!record_has(&folder, wall, RATE));
        std::fs::write(&record, format!("{RATE} 62500 kHz\n")).unwrap();
        assert!(record_has(&folder, wall, RATE));
        // One dated an hour ahead is never passed: after 3 s the start does not run, and the
        // tool's error names both times.
        let hour = date(&record, SystemTime::now() + Duration::from_secs(3600));
        let began = Instant::now();
        let said = now_by_files(&folder);
        assert!(began.elapsed() >= TIE_AT_MOST, "{said:?}");
        let Err(Error(words)) = said else {
            panic!("a record dated an hour ahead was passed: {said:?}");
        };
        let by_files = "and the clock that dates the folder's files still gives ";
        assert!(
            words.contains(&format!("is dated {}, {by_files}", seconds(hour))),
            "{words}"
        );
        assert!(words.contains(" s after 3 s: "), "{words}");
        assert!(words.contains("the start does not run"), "{words}");
        assert_eq!(
            std::fs::read_dir(&folder).unwrap().count(),
            1,
            "a file was left"
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
