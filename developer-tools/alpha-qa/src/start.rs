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
use crate::part;
use crate::ppm::Image;
use crate::printed;
use crate::program_lines;
use crate::record::{Last, Record};
use crate::screens::{self, Kind};
use crate::shim::{self, Change, Settings};
use crate::system::{self, Group, Started};
use crate::typed_start::{Gave, LINES, Moment, Typed, Typing};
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
/// How each of the record's lines on the test program's picture begins. The first says that it is on the screen. Page 1
/// has stood for its second with all its marks before that (TASKS item 426).
const PICTURE_UP: &str = "intuence-kernel: alpha: the picture";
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
    /// Whether QEMU's window is looked at once page 1 is up, and once more some seconds later (D7).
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
    /// Whether the kernel draws on a part of QEMU's screen, so that only that part is read ([`part`]).
    pub part: bool,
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
            part: false,
        }
    }

    /// Whether such a start goes on into the typing program with nothing of its own to type there. `last` is the
    /// package's. Without a window the start file ends QEMU as the checks end.
    fn goes_on_into_the_program(&self, last: Last) -> bool {
        last == Last::ChecksEnded && self.typed.is_none() && self.has_a_window()
    }

    /// Whether the start file is to give it a window, or the whole screen.
    #[must_use]
    pub fn has_a_window(&self) -> bool {
        !self.options.iter().any(|option| option == "--headless")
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
    /// The record's bytes, as this start left them. `None` where it left no record of its own: there was
    /// none in the folder, or it was an older start's (TASKS item 474).
    pub own_record: Option<Vec<u8>>,
    /// The record, read from those bytes. Empty where the start left none of its own.
    pub record: Record,
    /// How long the start took from its last line to its end, in words. A look: no row judges it (TASKS
    /// items 473 and 474).
    pub end: String,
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
    /// How long page 1 stood after its last new mark, until the first reading without it (D4). Where it goes for a
    /// moment in the middle of the checks and comes back, the last time that it goes counts.
    pub full: Option<Duration>,
    /// How often page 1 was seen to go until then, the last time among them.
    pub page_one_went: usize,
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
    /// From the start until that page 1 was read.
    pub first_read: Option<Duration>,
    /// From the start until the test program's picture was first read behind it, by the record's own line on it.
    pub picture_read: Option<Duration>,
    /// How many readings were taken once the record had that line.
    pub behind_the_picture: usize,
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
    /// The picture that [`Seen::final_screen`] was read from.
    pub final_image: Option<Image>,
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
    /// What macOS said of QEMU's window while page 1 was up, each time with the time from the start (D7).
    pub windows: Vec<(Duration, crate::window::Look)>,
    /// What went wrong in the tool while it watched, if anything did, and what it left out of account:
    /// an older start's record.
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
    /// Whether the start was still running when the tool was done with it, so that it was asked to end (K8).
    pub asked_to_end: bool,
    /// Whether the start did not end when asked, so the tool ended its group (TASKS item 340).
    pub ended_by_tool: bool,
    /// What a start gave in which this tool typed.
    pub typed: Option<Gave>,
}

impl Seen {
    /// The bytes of this start's own record, none where it left none. Whoever needs the bytes of a start's
    /// record takes these, and never reads the file again: it may be an older start's (TASKS item 474).
    #[must_use]
    pub fn record_bytes(&self) -> &[u8] {
        self.own_record.as_deref().unwrap_or_default()
    }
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

/// What another start file did beside the package's own one (row S19's control).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    pub terminal: String,
    /// The start's own status, or `None` where this tool ended it.
    pub status: Option<i32>,
    /// Whether the stand-in was asked for a machine.
    pub machine: bool,
}

/// How [`beside`] makes its start.
#[derive(Debug, Clone, Copy)]
pub struct Way {
    /// Ends the start as soon as the stand-in was asked for a machine, where nothing after that counts.
    pub until_the_machine: bool,
    pub limit: Duration,
}

/// Starts `file`, another start file that lies in `folder`, without a window and with the stand-in for QEMU first in its
/// `PATH`. Its screen isn't read and its status isn't held against the rule: it is no start of the package's own. Its
/// group is noted like every other start's, and ended here in every way out.
pub fn beside(
    folder: &Path,
    file: &str,
    real: &Path,
    terminal: &Path,
    results: &Path,
    way: Way,
) -> Result<Beside> {
    let temp = system::temporary("start")?;
    let result = beside_in(folder, file, real, terminal, results, way, &temp);
    let _ = std::fs::remove_dir_all(&temp);
    result
}

fn beside_in(
    folder: &Path,
    file: &str,
    real: &Path,
    terminal: &Path,
    results: &Path,
    way: Way,
    temp: &Path,
) -> Result<Beside> {
    let settings = Settings {
        real: real.to_path_buf(),
        socket: temp.join("m.sock"),
        events: None,
        command_line: temp.join("command-line.txt"),
        pid: temp.join("qemu.pid"),
        change: Change::Nothing,
        hidden: false,
    };
    let bin = shim::install(temp, &settings, true)?;
    let base = std::env::var("PATH").unwrap_or_default();
    let out = File::create(terminal)?;
    let err = out.try_clone()?;
    let mut started = Started::spawn(
        Command::new("/bin/sh")
            .args([file, "--headless"])
            .current_dir(folder)
            .env("PATH", format!("{}:{base}", bin.display()))
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err),
    )?;
    let note = Note::write(results, started.group, folder, Some(temp));
    let watching = note.and_then(|note| {
        let mut status = None;
        while started.since.elapsed() < way.limit {
            status = started.ended()?;
            let asked = settings.command_line.exists();
            if status.is_some() || (way.until_the_machine && asked) {
                break;
            }
            thread::sleep(QUICKLY);
        }
        Ok((status, note))
    });
    // Also where it has ended: what is left of its group is asked to end too.
    let _ = started.end();
    let (status, note) = watching?;
    // Before the note's end, which takes the temporary folder away with this file in it.
    let machine = settings.command_line.exists();
    let _ = note.done();
    Ok(Beside {
        terminal: printed::text(&std::fs::read(terminal)?),
        status: status.and_then(|status| status.code()),
        machine,
    })
}

/// The state of one watch, between two readings of the screen.
#[derive(Debug, Default)]
struct Watch {
    marks_at: Option<(usize, Instant)>,
    page_one_left: Option<Instant>,
    /// Whether another screen was read since page 1 was, until the picture.
    off_page_one: bool,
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
    // A start file with neither line, or with both, ended the run before its first start (`groups`).
    let last = std::fs::read_to_string(folder.join("start.sh"))
        .ok()
        .and_then(|text| Last::of(&text).ok())
        .unwrap_or_default();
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
        let mut missed = Missed::default();
        let mut finished_at: Option<Instant> = None;
        // An error in this watch drops it, and a key that it holds down is let go then (`events`).
        let mut typing = plan
            .typed
            .as_ref()
            .map(|typed| Typing::new(typed, since, settings.events.clone()));
        // From TASKS item 444 on a start in a window goes on into the typing program, which has the whole screen. The
        // last page comes only behind it. So where nothing else is typed, one Esc ends the program, so that it comes.
        let mut leaving = None;
        if plan.goes_on_into_the_program(last) {
            leaving = Some(Typing::new(&Typed::left(LINES)?, since, None));
        }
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
            let no_program = typing.is_none() && leaving.is_none();
            if seen.last_page.is_none() && seen.qemu.is_some() && no_program {
                match finished_at {
                    None if record_has(folder, wall, last.line()) => finished_at = Some(now),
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
            let after_record =
                !seen.last_settled && seen.qemu.is_some() && record_has(folder, wall, last.line());
            let after_picture = seen.qemu.is_some() && record_has(folder, wall, PICTURE_UP);
            let image = match m.screen(&temp.join("screen.ppm")) {
                Ok(image) => image,
                Err(e) => {
                    monitor = None;
                    // QEMU that has just ended takes its monitor with it: that is no trouble. It does so
                    // some milliseconds before it is gone, so what is told of this waits for what follows.
                    if seen.qemu.is_some_and(system::alive) {
                        missed.failed(e.to_string(), now);
                    }
                    std::thread::sleep(EVERY);
                    continue;
                }
            };
            seen.trouble.extend(missed.taken());
            if let Some(before) = last_reading.replace(now) {
                seen.slowest = seen.slowest.max(now - before);
            }
            // Where the kernel draws on a part of the screen, nothing is read until it has said how large that is.
            let image = if plan.part {
                let drawn = record_has(folder, wall, part::CONSOLE)
                    .then(|| part::of(&image, &record_in(folder, last)))
                    .flatten();
                let Some(drawn) = drawn else {
                    std::thread::sleep(EVERY.saturating_sub(now.elapsed()));
                    continue;
                };
                drawn
            } else {
                image
            };
            let of_the_plan = typing.is_some();
            if let Some(keys) = typing.as_mut().or(leaving.as_mut())
                && seen.qemu.is_some()
                && record_has(folder, wall, last.line())
            {
                // The test program's picture is over by now, and the time in the typing program is none of its.
                stood(&mut seen, &mut watch, now);
                let record = record_in(folder, last);
                let moment = Moment {
                    now: Instant::now(),
                    own_page: screens::kind(&letters.read(&image).rows) != Kind::Other,
                    picture: &image,
                    record: &record,
                };
                // A program that doesn't come has to be left by nobody, and the last page stays by itself.
                let stays_away = !of_the_plan && program_lines::stays_away(&record);
                let over = stays_away || keys.go_on(&moment, m, folder, || last_line(folder));
                if over && of_the_plan {
                    ending = Some(plan.leave);
                    break;
                }
                if over {
                    if let Some(stop) = leaving.take().and_then(|keys| keys.stop().cloned()) {
                        seen.trouble
                            .push(format!("the typing program was not left with Esc: {stop}"));
                    }
                    // What stood before the program is not the page that is read: this one is, from here on.
                    finished_at = Some(Instant::now());
                    (seen.last_page, seen.last_settled, seen.changed) = (None, false, None);
                    (watch.last_text, watch.record_size) = (None, None);
                }
                std::thread::sleep(EVERY.saturating_sub(now.elapsed()));
                continue;
            }
            let reading = Reading {
                image,
                now,
                at: now - since,
                after_record,
                after_picture,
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
            seen.asked_to_end = ending.is_some();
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
        // At once, before the wait below: the note gives the time from the start's last line to here.
        seen.trouble.extend(missed.at_the_end(Instant::now()));
        seen.end = EndDates::read(folder, terminal).words(seen.ended_by_tool);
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
        match own_record(folder, wall) {
            Ok(bytes) => seen.own_record = bytes,
            Err(older) => seen.trouble.push(older),
        }
        seen.record = Record::of(seen.record_bytes(), last);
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
    /// Whether the record had its last line before the picture was taken. In a package from before
    /// TASKS item 444 the kernel writes that line only after it has drawn the last page, and draws
    /// nothing after it (`framekernel/src/kernel.rs`, after `alpha::finished`), so such a picture is
    /// the screen as it stays. In a newer one that page comes behind the typing program, and this
    /// line long before it.
    after_record: bool,
    /// Whether the record said before the picture was taken that the test program's picture is, or was, on the
    /// screen ([`PICTURE_UP`]).
    after_picture: bool,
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
        after_picture,
    } = reading;
    let screen = letters.read(&image);
    seen.screen_size = Some((image.width, image.height));
    seen.final_screen = Some(screen.clone());
    seen.final_image = Some(image.clone());
    if after_picture {
        seen.behind_the_picture += 1;
        if is_picture(&screen) {
            seen.picture_read.get_or_insert(at);
        }
    }
    let longer = |seen: &mut Seen, stretch: Duration| {
        if seen.stretch.is_none_or(|s| stretch > s) {
            seen.stretch = Some(stretch);
        }
    };
    match screens::kind(&screen.rows) {
        // Page 1 is drawn once more behind the picture, until the typing program draws (TASKS item 444). A reading in
        // the middle of that has a part of it. What is asked of page 1 is asked of the one that stood until the
        // picture, so this one only ends the picture's time.
        Kind::First if after_picture => stood(seen, watch, now),
        Kind::First => {
            // What stood in its place for a moment is over.
            stood(seen, watch, now);
            watch.off_page_one = false;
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
            let look_now = match seen.windows.as_slice() {
                [] => true,
                [(first, _)] => at.saturating_sub(*first) >= crate::window::AGAIN,
                _ => false,
            };
            if plan.window
                && look_now
                && let Some(pid) = seen.qemu
            {
                seen.windows.push((at, crate::window::look(pid)));
            }
            seen.first = Some(screen);
            seen.first_image = Some(image);
            seen.first_read = Some(at);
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
            // By the file, whatever its date: a last page is up, so the machine runs, and the start file has
            // moved an older start's record aside before that (TASKS item 474).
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
                watch.page_one_left.get_or_insert(now);
                // The stretch on page 1 ends where page 1 leaves. It can go for a moment in the middle of the checks,
                // for the display's own, and comes back. So each leaving is taken, and the last one counts.
                if !watch.off_page_one {
                    watch.off_page_one = true;
                    seen.page_one_went += 1;
                    if let Some((_, when)) = watch.marks_at {
                        longer(seen, now - when);
                        seen.full = Some(now - when);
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

/// Pictures of the screen that QEMU's monitor did not give while QEMU was still there.
///
/// What such a one says is known only later: another picture could be taken, or none could (TASKS item 474).
/// So its words wait until then, and they name no cause.
#[derive(Debug, Default)]
struct Missed {
    /// Those since the last picture that could be taken: why each could not, and when.
    pending: Vec<(String, Instant)>,
    /// Whether any picture could be taken.
    any: bool,
}

impl Missed {
    /// A picture could not be taken, by the error `why`.
    fn failed(&mut self, why: String, now: Instant) {
        self.pending.push((why, now));
    }

    /// A picture could be taken: the words for each one before it that could not.
    fn taken(&mut self) -> Vec<String> {
        self.any = true;
        self.pending
            .drain(..)
            .map(|(why, _)| {
                format!(
                    "one picture of the screen could not be taken ({why}), and a later one could"
                )
            })
            .collect()
    }

    /// The start has ended at `ended`: the words for the pictures after which none could be taken.
    fn at_the_end(&mut self, ended: Instant) -> Option<String> {
        let (why, from) = self.pending.drain(..).next()?;
        let before = ended.saturating_duration_since(from).as_secs_f64();
        Some(if self.any {
            format!(
                "no picture of the screen could be taken any more ({why}), {before:.1} s before the start ended. The last one before it counts"
            )
        } else {
            format!(
                "no picture of the screen could be taken at all ({why}), the first try {before:.1} s before the start ended"
            )
        })
    }
}

/// What the files of a start that has just ended say of its end, by the clock that dates them.
///
/// The start file ends with its last line, its exit and the trap that takes `run/process` away. How long that
/// takes can be read from no file later: the tool's own copies and waits come after it, and a copy of the
/// results has other dates (TASKS item 473).
#[derive(Debug)]
struct EndDates {
    /// The moment at which the end was seen, or why it can't be told.
    seen: std::result::Result<SystemTime, String>,
    /// When the start wrote last to its terminal, or why that can't be told.
    last_line: std::result::Result<SystemTime, String>,
    /// When the folder `run` changed last, if there is one.
    run: Option<SystemTime>,
    /// Whether `run/process` is still there.
    process: bool,
}

impl EndDates {
    /// Reads them, the moment itself first.
    fn read(folder: &Path, terminal: &Path) -> Self {
        let seen = now_by_files(folder).map_err(|e| e.0);
        let last_line = match std::fs::metadata(terminal) {
            Ok(file) if file.len() == 0 => Err("it wrote no line".to_owned()),
            Ok(file) => file.modified().map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        let run = folder.join("run");
        Self {
            seen,
            last_line,
            run: std::fs::metadata(&run).and_then(|m| m.modified()).ok(),
            process: run.join("process").exists(),
        }
    }

    /// The words for the results: how long the start took from its last line until `run/process` was gone and
    /// until its end was seen, or why that can't be measured. `by_tool` says that this tool ended it.
    fn words(&self, by_tool: bool) -> String {
        let times = if by_tool {
            Err("this tool ended it")
        } else {
            match (&self.last_line, &self.seen) {
                (Err(why), _) | (_, Err(why)) => Err(why.as_str()),
                (Ok(line), Ok(seen)) => seen
                    .duration_since(*line)
                    .map(|after| (*line, after))
                    .map_err(|_| "its terminal's file is dated after its end"),
            }
        };
        let (line, after) = match times {
            Ok(times) => times,
            Err(why) => {
                return format!("the time from its last line to its end can't be measured: {why}");
            }
        };
        let seen = format!("its end was seen after {} ms", after.as_millis());
        if self.process {
            return format!("after its last line, {seen}, and run/process is still there");
        }
        match self.run.map(|run| run.duration_since(line)) {
            Some(Ok(gone)) if gone <= after => format!(
                "after its last line, run/process was gone after {} ms, and {seen}",
                gone.as_millis()
            ),
            Some(_) => format!(
                "after its last line, {seen}. When run/process went can't be told: the folder run changed last before that line, or after the end"
            ),
            None => format!("after its last line, {seen}. There is no folder run"),
        }
    }
}

/// The record in `folder`, empty if there is none. For a start that is still running and whose record has
/// begun ([`record_has`]). Once it has ended, its record is [`own_record`]'s.
fn record_in(folder: &Path, last: Last) -> Record {
    let bytes = std::fs::read(folder.join("intuence-log.txt")).unwrap_or_default();
    Record::of(&bytes, last)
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
        .is_ok_and(|modified| is_since(modified, wall));
    this_starts
        && std::fs::read(&record)
            .is_ok_and(|bytes| bytes.windows(words.len()).any(|w| w == words.as_bytes()))
}

/// Whether a record dated `dated` was written by the start that began at `wall`, a moment that
/// `now_by_files` gave.
///
/// "At or after" is right even where a file system's dates are coarse. `wall` is itself the date of a file in
/// the same folder, so both dates are rounded alike: this start's record can carry the same date as `wall`,
/// and never an earlier one, unless the computer's clock steps back. An older start's record is always dated
/// earlier, since `now_by_files` waits until that is so.
fn is_since(dated: SystemTime, wall: SystemTime) -> bool {
    dated >= wall
}

/// The record that the start which began at `wall` left in `folder`, byte for byte, or `None` if there is
/// none. Read once the start has ended (TASKS item 474).
///
/// A start that ends before the start file moves the older record aside finds that one in its folder. It
/// counts as none, and the error is the line that says so, with both times.
fn own_record(folder: &Path, wall: SystemTime) -> std::result::Result<Option<Vec<u8>>, String> {
    let record = folder.join("intuence-log.txt");
    let Ok(dated) = std::fs::metadata(&record).and_then(|m| m.modified()) else {
        return Ok(None);
    };
    if is_since(dated, wall) {
        return Ok(std::fs::read(&record).ok());
    }
    Err(format!(
        "the record in its folder is dated {} and this start began at {}, so it is an older start's and counts as none",
        seconds(dated),
        seconds(wall)
    ))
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
    marks(&screen.rows).count()
}

/// The marks of page 1 in `rows`, in their order. A dash is one too, since TASKS item 430: left out, it hid
/// the marks behind it in its row, and a stretch without a new mark looked longer than it was.
pub(crate) fn marks(rows: &[String]) -> impl DoubleEndedIterator<Item = char> {
    rows.iter()
        .filter(|row| {
            row.starts_with("  ") && row.chars().nth(2).is_some_and(|c| ('1'..='6').contains(&c))
        })
        .flat_map(|row| {
            // The longest name, "5 Disk and network", ends at column 20; the marks begin after
            // the spaces that follow it.
            row.chars()
                .skip(20)
                .skip_while(|c| *c == ' ')
                .take_while(|c| matches!(c, '.' | 'X' | '?' | '-'))
                .collect::<Vec<_>>()
        })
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

/// The same, where the sentence that says `phrase` has no "if". Such a sentence asks nobody whose case it isn't. The
/// terminal has to be given in small letters.
pub fn says_after_without_an_if(terminal: &str, before: &str, phrase: &str) -> bool {
    let all = messages(terminal).join(". ");
    let Some((_, rest)) = all.split_once(before) else {
        return false;
    };
    // A full stop without a space behind it is a file's name, as in "intuence-log.txt".
    rest.replace("? ", ". ")
        .split(". ")
        .any(|sentence| sentence.contains(phrase) && !sentence.split(' ').any(|word| word == "if"))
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

    /// Takes in these readings, one every 250 ms: the rows of a made-up screen, and whether the record already spoke of
    /// the picture. Gives what the start has then.
    fn read(readings: &[(&[&str], bool)]) -> Seen {
        let letters = Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap();
        let folder = system::temporary("readings").unwrap();
        let (mut seen, mut watch) = (Seen::default(), Watch::default());
        let since = Instant::now();
        for (n, (rows, after_picture)) in (0..).zip(readings) {
            let reading = Reading {
                image: letters.draw(rows, 80, 1, [255; 3], [0; 3]).unwrap(),
                now: since + EVERY * n,
                at: EVERY * n,
                after_record: false,
                after_picture: *after_picture,
            };
            let plan = Plan::headless();
            let ends = look(&mut seen, &mut watch, &plan, &folder, &letters, reading);
            assert!(ends.is_none(), "reading {n}");
        }
        std::fs::remove_dir_all(folder).unwrap();
        seen
    }

    /// Row S19's control, by made-up start files: whether one of them asked for a machine is known once its start is over,
    /// and the start's temporary folder with it.
    ///
    /// The stand-in is a link to this test's own program here, which is none. So the file does what the stand-in does when
    /// it's asked for a machine: it writes QEMU's command line where the stand-in's settings say.
    #[test]
    fn a_start_beside_the_packages_own_says_whether_it_asked_for_a_machine() {
        const ASKS: &str = "stand_in=$(command -v qemu-system-x86_64) || exit 9\n\
                            file=$(sed -n 's/^command-line=//p' \"${stand_in%/*}/alpha-qa-stand-in.txt\")\n\
                            printf '%s\\n' -serial file:log >\"$file\" || exit 9\n";
        let folder = system::temporary("beside").unwrap();
        let results = folder.join("results");
        std::fs::create_dir(&results).unwrap();
        let limit = Duration::from_secs(60);
        for (name, text, until_the_machine, machine, status) in [
            // Ended by the tool as soon as it asked.
            (
                "runs-on",
                format!("{ASKS}echo told\nexec sleep 600\n"),
                true,
                true,
                None,
            ),
            // It asked, went on and ended by itself.
            (
                "ends",
                format!("{ASKS}echo told\nexit 3\n"),
                false,
                true,
                Some(3),
            ),
            // It never asked.
            (
                "asks-nothing",
                "echo told\nexit 1\n".to_owned(),
                true,
                false,
                Some(1),
            ),
        ] {
            let file = format!("{name}.sh");
            std::fs::write(folder.join(&file), text).unwrap();
            let began = Instant::now();
            let way = Way {
                until_the_machine,
                limit,
            };
            let went = beside(
                &folder,
                &file,
                Path::new("/bin/sh"),
                &folder.join(format!("{name}.txt")),
                &results,
                way,
            );
            let went = went.unwrap();
            assert_eq!((went.machine, went.status), (machine, status), "{name}");
            assert!(began.elapsed() < limit, "{name}");
            if status.is_some() {
                assert_eq!(went.terminal, "told\n", "{name}");
            }
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Page 1 with these marks, from a row of them to all.
    const WHOLE: &[&str] = &[
        "  Intuence Operating System, Alpha 1",
        "",
        "  Running 87 checks",
        "  1 Memory             ......",
        "  2 Clocks             ....",
    ];
    const HALF: &[&str] = &[
        "  Intuence Operating System, Alpha 1",
        "",
        "  Running 87 checks",
        "  1 Memory             ...",
    ];
    /// What the test program's picture reads as: hardly a letter.
    const PICTURE: &[&str] = &["", "", "  x"];

    #[test]
    fn page_one_is_the_one_that_stood_until_the_picture() {
        // TASKS item 444: page 1 is drawn again behind the picture, and a reading falls in the middle of that.
        let seen = read(&[
            (WHOLE, false),
            (PICTURE, true),
            (PICTURE, true),
            (HALF, true),
        ]);
        let first = seen.first.unwrap().text();
        assert!(first.contains("2 Clocks"), "the second drawing: {first}");
        // And the picture's time ends there.
        assert_eq!(seen.picture, Some(EVERY * 2));
        // What is asked of a start without a window: when each of the two was read, and how often from then on.
        assert_eq!(seen.first_read, Some(Duration::ZERO));
        assert_eq!(seen.picture_read, Some(EVERY));
        assert_eq!(seen.behind_the_picture, 3);
        // Until the picture each newer reading counts, as the marks come.
        let seen = read(&[(HALF, false), (WHOLE, false), (PICTURE, true)]);
        assert!(seen.first.unwrap().text().contains("2 Clocks"));
        // The record says so in every package that QA has a record of.
        assert!(include_str!("../tests/fixtures/record.txt").contains(PICTURE_UP));
    }

    #[test]
    fn page_one_stood_from_its_last_mark_until_it_went_for_good() {
        // The display's check takes the screen for a moment in the middle, and page 1 comes back. Its last marks come
        // after that, and it stands with them for a second and a quarter.
        let mut readings = vec![(HALF, false), (PICTURE, false), (HALF, false)];
        readings.extend([(WHOLE, false); 5]);
        // The picture, the second drawing of page 1 behind it, and a program's page.
        readings.extend([(PICTURE, true), (HALF, true), (PICTURE, true)]);
        let seen = read(&readings);
        assert_eq!(seen.full, Some(EVERY * 5));
        // Each picture stood for one reading. The first was over when page 1 came back.
        assert_eq!(seen.picture, Some(EVERY));
        // It went twice, and the second drawing isn't one of them.
        assert_eq!(seen.page_one_went, 2);
    }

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
    fn a_request_with_an_if_is_told_from_one_without() {
        let asks = |rows: &str| {
            let terminal = format!("please report it.\nits result:\n  all.\n\n{rows}");
            says_after_without_an_if(&terminal, "its result:", "report it")
        };
        for rows in [
            "please keep intuence-log.txt and report it. start-here.txt says how.\n",
            "if nothing is wrong, close it. please\nreport it.\n",
            "was it you? please report it\n",
        ] {
            assert!(asks(rows), "{rows}");
        }
        for rows in [
            "",
            "if you did not close the window, please keep\nintuence-log.txt and report it. start-here.txt says how.\n",
            "please report it if it happens again.\n",
            "please report\n\nit.\n",
        ] {
            assert!(!asks(rows), "{rows}");
        }
        assert!(!says_after_without_an_if(
            "report it",
            "its result:",
            "report it"
        ));
    }

    #[test]
    fn a_start_goes_on_into_the_program_in_a_window_of_a_new_package_alone() {
        let goes = |plan: &Plan, last| plan.goes_on_into_the_program(last);
        for plan in [Plan::in_window(), Plan::off_screen()] {
            assert!(goes(&plan, Last::ChecksEnded));
            assert!(!goes(&plan, Last::Halting));
            let typed = Plan {
                typed: Some(Typed::quiet(LINES)),
                ..plan
            };
            assert!(!goes(&typed, Last::ChecksEnded));
        }
        assert!(!goes(&Plan::headless(), Last::ChecksEnded));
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
        // The marks behind a dash count too, and the last of all is the last row's.
        let dashes = [
            "  Memory                   an older form, with no number",
            "  5 Disk and network   ...-..",
            "  6 Other parts        .-...X",
        ];
        let dashes: Vec<String> = dashes.iter().map(|r| (*r).to_owned()).collect();
        assert_eq!(marks(&dashes).collect::<String>(), "...-...-...X");
        assert_eq!(marks(&dashes).next_back(), Some('X'));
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

    /// TASKS item 474. "At or after": where a file system's dates are coarse, this start's record can carry the
    /// very date that `wall` has, since both are dates of files in one folder and are rounded alike. An older
    /// start's never does, because `now_by_files` waits until it is dated earlier.
    #[test]
    fn a_record_dated_at_the_starts_own_moment_is_its_own() {
        let folder = system::temporary("start-own").unwrap();
        assert_eq!(own_record(&folder, SystemTime::now()), Ok(None));
        let record = folder.join("intuence-log.txt");
        let bytes = format!("{RATE} 62500 kHz\n").into_bytes();
        std::fs::write(&record, &bytes).unwrap();
        let wall = date(&record, SystemTime::now());
        assert_eq!(own_record(&folder, wall), Ok(Some(bytes.clone())));
        assert!(record_has(&folder, wall, RATE));
        let later = date(&record, wall + Duration::from_millis(1));
        assert!(later > wall);
        assert_eq!(own_record(&folder, wall), Ok(Some(bytes)));
        // A moment older, and it is another start's. The line has both times.
        let older = date(&record, wall - Duration::from_millis(1));
        assert!(older < wall);
        assert!(!record_has(&folder, wall, RATE));
        assert_eq!(
            own_record(&folder, wall),
            Err(format!(
                "the record in its folder is dated {} and this start began at {}, so it is an older start's and counts as none",
                seconds(older),
                seconds(wall)
            ))
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A start through this tool's own way in, with a start file made up for a test, which starts no machine.
    /// `older` is the record that an older start left in the folder. Gives the folder of all of it, to be
    /// removed, and what the tool saw.
    fn made_up(start_file: &str, older: Option<&str>, stand_in: bool) -> (PathBuf, Plan, Seen) {
        let top = system::temporary("start-made-up").unwrap();
        let folder = top.join("package");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("start.sh"), start_file).unwrap();
        if let Some(older) = older {
            std::fs::write(folder.join("intuence-log.txt"), older).unwrap();
        }
        let plan = Plan {
            stand_in,
            // There is no QEMU with lists of firmware beside it.
            firmware: false,
            ..Plan::headless()
        };
        let seen = start(
            &folder,
            &plan,
            Path::new("/bin/sh"),
            &Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap(),
            &top.join("terminal.txt"),
            &top.join("results"),
        )
        .unwrap();
        (top, plan, seen)
    }

    const ALL_PASSED: &str = "all 87 checks passed.";

    /// The record of a boot whose every check passed.
    fn good_record() -> String {
        let (kernel, verdict) = (crate::record::KERNEL, crate::record::VERDICT);
        format!(
            "{kernel}{verdict}87 of 87 proofs passed\r\n{kernel}{}{ALL_PASSED}\r\n{}\r\n",
            crate::record::RESULT,
            crate::record::LAST
        )
    }

    /// A start file that says `rows` and ends with `status`.
    fn says_and_ends(rows: &str, status: i32) -> String {
        format!("cat <<'END'\n{rows}END\nexit {status}\n")
    }

    /// What `start.sh` says where it finds no QEMU.
    fn no_qemu() -> String {
        start_sh::rows(
            &[
                "",
                "It needs QEMU, a free program that runs a computer inside yours, and cannot",
                "find it: there is no qemu-system-x86_64 in your PATH, nor in these folders:",
                "  @FOLDERS@",
                "START-HERE.txt says how to get it.",
                "",
                "@NAME@ was not started.",
            ],
            &[("@FOLDERS@", "/usr/local/bin")],
        )
    }

    fn judged(plan: &Plan, seen: &Seen) -> crate::status::Judged {
        let status = seen.status.and_then(|status| status.code());
        crate::status::judge(
            &crate::status::Shown::of(plan, seen),
            crate::status::End::Own(status),
        )
    }

    /// TASKS item 474, as the group `machine` showed it: a start that found no QEMU was held against the good
    /// record of the start before it, and FAILED.
    #[test]
    fn an_older_starts_record_counts_as_none_and_the_tool_says_so() {
        let older = good_record();
        let (top, plan, seen) = made_up(&says_and_ends(&no_qemu(), 1), Some(&older), false);
        assert_eq!((&seen.own_record, seen.record_bytes()), (&None, &[][..]));
        assert_eq!(seen.record, Record::default());
        let [line] = seen.trouble.as_slice() else {
            panic!("one line, not {:?}", seen.trouble);
        };
        assert!(
            line.starts_with("the record in its folder is dated ")
                && line.contains(" and this start began at ")
                && line.ends_with(", so it is an older start's and counts as none"),
            "{line}"
        );
        let judged = judged(&plan, &seen);
        assert_eq!(
            (judged.case, judged.outcome),
            (
                Some(crate::status::Case::NotStarted),
                crate::report::Outcome::Passed
            ),
            "{}",
            judged.words
        );
        // The file is where it was, for whoever looks.
        let file = top.join("package").join("intuence-log.txt");
        assert_eq!(std::fs::read_to_string(file).unwrap(), older);
        std::fs::remove_dir_all(&top).unwrap();
        // Without one, nothing is said.
        let (top, _, seen) = made_up(&says_and_ends(&no_qemu(), 1), None, false);
        assert_eq!((seen.own_record, seen.trouble), (None, Vec::new()));
        std::fs::remove_dir_all(&top).unwrap();
    }

    /// TASKS item 474, the other direction: a terminal that gives the older record's result must not pass by
    /// that record, whatever its status is.
    #[test]
    fn an_older_starts_result_is_never_this_starts() {
        let gives = start_sh::rows(
            &[
                "",
                "@NAME@ started, checked itself and finished. Its result:",
                "  $shown",
                "The full record is in @LOG@, in this folder.",
            ],
            &[("$shown", ALL_PASSED)],
        );
        for stand_in in [false, true] {
            for status in [0, 1] {
                let start_file = says_and_ends(&gives, status);
                let (top, plan, seen) = made_up(&start_file, Some(&good_record()), stand_in);
                let judged = judged(&plan, &seen);
                assert_eq!(
                    judged.outcome,
                    crate::report::Outcome::Failed,
                    "stand-in {stand_in}, status {status}: {}",
                    judged.words
                );
                assert_eq!(seen.own_record, None);
                std::fs::remove_dir_all(&top).unwrap();
            }
        }
        // A control: a start that leaves this very record itself passes with these words and status 0.
        let writes = format!(
            "cat >intuence-log.txt <<'END'\n{}END\n{}",
            good_record(),
            says_and_ends(&gives, 0)
        );
        let (top, plan, seen) = made_up(&writes, None, false);
        let judged = judged(&plan, &seen);
        assert_eq!(
            judged.outcome,
            crate::report::Outcome::Passed,
            "{}",
            judged.words
        );
        assert_eq!(seen.record_bytes(), good_record().as_bytes());
        std::fs::remove_dir_all(&top).unwrap();
    }

    /// TASKS items 473 and 474: made-up dates, each with its known words.
    #[test]
    fn a_starts_end_is_told_from_its_files_dates() {
        let line = SystemTime::UNIX_EPOCH + Duration::from_secs(1_798_000_000);
        let after = |ms| line + Duration::from_millis(ms);
        let of = |run, process, by_tool| {
            EndDates {
                seen: Ok(after(65)),
                last_line: Ok(line),
                run,
                process,
            }
            .words(by_tool)
        };
        assert_eq!(
            of(Some(after(9)), false, false),
            "after its last line, run/process was gone after 9 ms, and its end was seen after 65 ms"
        );
        let seen = "after its last line, its end was seen after 65 ms";
        assert_eq!(
            of(Some(after(9)), true, false),
            format!("{seen}, and run/process is still there")
        );
        assert_eq!(
            of(None, false, false),
            format!("{seen}. There is no folder run")
        );
        // A change before the last line, or after the end, is no time that `run/process` took to go.
        for run in [line - Duration::from_millis(1), after(66)] {
            let words = of(Some(run), false, false);
            assert!(
                words.starts_with(seen) && words.contains("can't be told"),
                "{words}"
            );
            assert!(!words.contains("was gone after"), "{words}");
        }
        // Whatever can't be measured says so, and gives no time.
        let not = "the time from its last line to its end can't be measured: ";
        assert_eq!(
            of(Some(after(9)), false, true),
            format!("{not}this tool ended it")
        );
        for (seen, last_line, why) in [
            (Err("no date"), Ok(line), "no date"),
            (Ok(after(65)), Err("it wrote no line"), "it wrote no line"),
            (
                Ok(line),
                Ok(after(1)),
                "its terminal's file is dated after its end",
            ),
        ] {
            let dates = EndDates {
                seen: seen.map_err(str::to_owned),
                last_line: last_line.map_err(str::to_owned),
                run: Some(after(9)),
                process: false,
            };
            assert_eq!(dates.words(false), format!("{not}{why}"));
        }
    }

    /// The same through the tool's own way in, where the dates are the file system's.
    #[test]
    fn each_start_has_the_time_that_its_end_took() {
        let begins = "mkdir run && echo $$ >run/process\n";
        let trap = "trap 'mv run/process gone' EXIT\n";
        let ends = "echo 'A last line.'\nexit 1\n";
        let gone = "after its last line, run/process was gone after ";
        let seen = "after its last line, its end was seen after ";
        let not = "the time from its last line to its end can't be measured: it wrote no line";
        for (start_file, first, last) in [
            (format!("{begins}{trap}{ends}"), gone, " ms"),
            (
                format!("{begins}{ends}"),
                seen,
                " ms, and run/process is still there",
            ),
            (ends.to_owned(), seen, " ms. There is no folder run"),
            ("exit 1\n".to_owned(), not, "it wrote no line"),
        ] {
            let (top, _, start) = made_up(&start_file, None, true);
            assert!(
                start.end.starts_with(first) && start.end.ends_with(last),
                "its end: {:?}",
                start.end
            );
            std::fs::remove_dir_all(&top).unwrap();
        }
    }

    /// TASKS item 474: what is said of a picture that could not be taken goes by what followed.
    #[test]
    fn a_picture_that_could_not_be_taken_is_told_of_by_what_followed() {
        let now = Instant::now();
        let after = |ms| now + Duration::from_millis(ms);
        let mut missed = Missed::default();
        assert_eq!(missed.taken(), Vec::<String>::new());
        assert_eq!(missed.at_the_end(after(1000)), None);
        missed.failed("a broken pipe".to_owned(), now);
        missed.failed("no answer".to_owned(), after(100));
        assert_eq!(
            missed.taken(),
            [
                "one picture of the screen could not be taken (a broken pipe), and a later one could",
                "one picture of the screen could not be taken (no answer), and a later one could",
            ]
        );
        // Each is told of once, and by the first error where none came any more.
        assert_eq!(missed.at_the_end(after(1000)), None);
        missed.failed("a broken pipe".to_owned(), after(200));
        missed.failed("no answer".to_owned(), after(300));
        assert_eq!(
            missed.at_the_end(after(1700)).unwrap(),
            "no picture of the screen could be taken any more (a broken pipe), 1.5 s before the start ended. The last one before it counts"
        );
        // Where there was none before it, none counts.
        let mut never = Missed::default();
        never.failed("a broken pipe".to_owned(), now);
        assert_eq!(
            never.at_the_end(after(500)).unwrap(),
            "no picture of the screen could be taken at all (a broken pipe), the first try 0.5 s before the start ended"
        );
    }

    /// The same through the watch itself, with a made-up machine that gives every second picture alone, and
    /// then ends.
    #[test]
    fn a_start_tells_of_each_picture_that_it_missed() {
        use std::io::{Read, Write};
        use std::os::unix::net::UnixListener;

        let top = system::temporary("start-missed").unwrap();
        let folder = top.join("package");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(
            folder.join("start.sh"),
            "echo $$ >pid.txt\n\
             cat \"${PATH%%:*}/alpha-qa-stand-in.txt\" >settings.txt\n\
             while [ ! -e quit ]; do sleep 0.05; done\n\
             echo 'A last line.'\n",
        )
        .unwrap();
        let own = folder.clone();
        let machine = thread::spawn(move || {
            let settings = loop {
                let text = std::fs::read_to_string(own.join("settings.txt"));
                if let Some(settings) = text.ok().and_then(|text| Settings::parse(&text).ok()) {
                    break settings;
                }
                thread::sleep(Duration::from_millis(10));
            };
            std::fs::copy(own.join("pid.txt"), &settings.pid).unwrap();
            let listener = UnixListener::bind(&settings.socket).unwrap();
            // The first picture comes, the second doesn't, the third does, and the fourth doesn't. The tool
            // makes a new connection after each that didn't.
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                stream.write_all(b"QEMU 11.2.0 monitor\r\n(qemu) ").unwrap();
                for comes in [true, false] {
                    let mut line = Vec::new();
                    let mut byte = [0u8; 1];
                    while stream.read(&mut byte).unwrap() == 1 && byte[0] != b'\n' {
                        line.push(byte[0]);
                    }
                    let command = String::from_utf8(line).unwrap();
                    let file = command.strip_prefix("screendump ").unwrap();
                    if comes {
                        let black = Image::filled(640, 400, [0; 3]).to_ppm();
                        std::fs::write(file, black).unwrap();
                    }
                    stream.write_all(b"done\r\n(qemu) ").unwrap();
                }
            }
            // The tool finds the start alive when the fourth fails, and then the start ends.
            thread::sleep(Duration::from_millis(400));
            std::fs::write(own.join("quit"), "").unwrap();
        });
        let plan = Plan {
            firmware: false,
            ..Plan::headless()
        };
        let seen = start(
            &folder,
            &plan,
            Path::new("/bin/sh"),
            &Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap(),
            &top.join("terminal.txt"),
            &top.join("results"),
        )
        .unwrap();
        machine.join().unwrap();
        let [one, none] = seen.trouble.as_slice() else {
            panic!("two lines, not {:?}", seen.trouble);
        };
        assert!(
            one.starts_with("one picture of the screen could not be taken (screendump wrote no")
                && one.ends_with("), and a later one could"),
            "{one}"
        );
        assert!(
            none.starts_with("no picture of the screen could be taken any more (screendump wrote")
                && none.ends_with(" s before the start ended. The last one before it counts"),
            "{none}"
        );
        std::fs::remove_dir_all(&top).unwrap();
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
