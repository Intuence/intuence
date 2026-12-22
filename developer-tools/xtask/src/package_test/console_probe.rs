//! TASKS item 400's probe, round 5, on a control branch alone: the package's start file under Ctrl+C, once the test's
//! own process has turned Ctrl+C on (`t400-six-starts-plan-v2.md`), now with the fix for a start that is answered with
//! N (`t400-start2-fix-plan-v1.md`), both accepted 2026-12-22.
//!
//! Eleven starts, each in a pseudo console of its own. Before Ctrl+C is turned on: C, the control, and L, in which a
//! QEMU that runs is taken for one without a number file. After it: P, the positive control; 2-old, start 2 on the file
//! without the fix; the package's six, which differ by when Ctrl+C is typed and by what answers `cmd.exe`'s question;
//! and T, start 2 with a late `run\status`. What it expects ([`CASES`]), how it reads a start ([`judge`]) and how it
//! sorts the system's processes ([`of_the_start`]) are built for the host tests too. The starts themselves are for
//! Windows alone.
//!
//! **It changes its whole process, and that can't be undone,** so `package-test` runs nothing beside it or after it.
//!
//! Every line it prints is made by [`line_of`], so each begins with [`PREFIX`], whatever a start or a process said. Of
//! the system's processes it prints only those that are a start's, and of any other beneath the test's own its
//! program's name: another's command line may hold what is not for a public log.

/// What each line that the probe prints begins with.
const PREFIX: &str = "xtask: package-test: Ctrl+C probe";

/// One line of the probe's: [`PREFIX`], then `text` with everything outside printable ASCII escaped, so that nothing in
/// it ends the line or begins one of its own.
fn line_of(text: &str) -> String {
    let mut line = format!("{PREFIX}, ");
    for character in text.chars() {
        if matches!(character, ' '..='~') {
            line.push(character);
        } else {
            line.extend(character.escape_default());
        }
    }
    line
}

/// `cmd.exe`'s question after Ctrl+C in a batch file, as the English Windows of CI's runner words it.
const QUESTION: &str = "Terminate batch job (Y/N)?";

/// What any such question has, whatever its other words are.
const ANY_QUESTION: &str = "(Y/N)";

/// How a console shows a Ctrl+C.
const ECHO: &str = "^C";

/// The start file's rows that the probe looks for: each one's line in `developer-tools/alpha-package/src/start.cmd` as
/// `main` has it, and words that no other row of that file has. The numbers are names here: they are the ones of round
/// 4's logs, and [`rows_are`] says so in the log's first line.
const ROWS: [(usize, &str); 8] = [
    (203, "It is running without a window, and ends when"),
    (218, "QEMU stopped with an error. It said:"),
    (242, " started, checked itself and finished. Its result:"),
    (277, "The full record is in "),
    (284, "Stopped."),
    (308, "It had not finished. Its record, "),
    (672, "QEMU did not quit when asked, so after "),
    (
        COULD_NOT_END,
        "QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.",
    ),
];

/// The line of TASKS item 399's row where the start file could not end its QEMU.
const COULD_NOT_END: usize = 681;

/// Where the row of [`ROWS`] with this `line` stands in this branch's file, which has two rows more after the first of
/// them, and the fix's eight lines before the last two.
fn line_here(line: usize) -> usize {
    match line {
        ..=203 => line,
        204..=308 => line + 2,
        _ => line + 10,
    }
}

/// The log's first line.
fn rows_are() -> String {
    let here: Vec<String> = ROWS
        .iter()
        .map(|(line, _)| format!("{line} is line {}", line_here(*line)))
        .collect();
    format!(
        "a row's number is its line in main's start.cmd (blob 956b0c5b); in this branch's file, row {}",
        here.join(", row ")
    )
}

/// The fix's lines in the start file, in their two places: what the half that watches the record goes by, and its look.
const FIX_SETS: &str = "set \"begun=\"\nset \"gone=\"\n";
const FIX_LOOK: &str = "rem After Ctrl+C the machine's half stands at a question of Windows' own, and writes no status until this half has ended\nrem (TASKS item 400). So this half leaves once QEMU has ended: its number file was there and is gone, and the file of its\nrem errors, which Windows opens for writing once, can be opened again.\nif defined may_end if exist run\\qemu.pid set \"begun=yes\"\nif defined begun if not exist run\\qemu.pid (2>nul (>>run\\qemu-said.txt set \"gone=yes\"))\nif defined gone exit /b\n";

/// The one of them that tries to open the file of QEMU's errors.
const FIX_OPENS: &str =
    "if defined begun if not exist run\\qemu.pid (2>nul (>>run\\qemu-said.txt set \"gone=yes\"))";
/// The same for a number file that is never there, so that the opening is tried while QEMU runs. Each refusal leaves a
/// line in a file of the probe's own (the Chief Security Architect's S2).
const NO_NUMBER_OPENS: &str = "if defined begun if not exist run\\never-there-400 (2>nul (>>run\\qemu-said.txt set \"gone=yes\"))\nif defined begun if not defined gone (echo refused)>>run\\refusals-400";
/// That file, in the start file's folder `run`.
const REFUSALS_FILE: &str = "refusals-400";

/// How many openings were refused, by what that file holds.
fn refusals(file: &str) -> usize {
    file.lines().filter(|line| *line == "refused").count()
}

/// The line that writes QEMU's status, and the same about 10 s later, still with QEMU's own.
const STATUS_WRITTEN: &str = "(echo %errorlevel%)>run\\status\n";
const STATUS_LATE: &str = "set \"late=%errorlevel%\"\n\"%system%\\ping.exe\" -n 11 127.0.0.1 >nul\n(echo %late%)>run\\status\n";

/// What the positive control's batch file says before it waits.
const WAITS_SAID: &str = "probe-400 waits";

/// The positive control's batch file: it waits for about half a minute with Windows' own `ping`, as the start file
/// counts its seconds.
fn waits_file() -> String {
    [
        "@echo off",
        &format!("echo {WAITS_SAID}"),
        "\"%SystemRoot%\\System32\\ping.exe\" -n 30 127.0.0.1 >nul",
        "echo probe-400 went on",
        "exit /b 41",
        "",
    ]
    .join("\r\n")
}

/// When a start is given its Ctrl+C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moment {
    /// The record is this start's and has the kernel's lines.
    QemuRuns,
    /// The positive control has said [`WAITS_SAID`].
    Waits,
    /// The row [`COULD_NOT_END`] is on the screen.
    RowSaid,
}

/// What is changed in the start file for a start, in the unpacked copy alone. It is put back after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plant {
    /// Nothing.
    None,
    /// The opening of the file of QEMU's errors is tried while QEMU runs, as if it had no number file.
    NoNumber,
    /// The fix's lines are taken out, and nothing else.
    Old,
    /// `run\status` is written about 10 s late.
    LateStatus,
    /// QEMU does not act on `quit`, and the start file can't end it: round 2's plant, which `starts` makes.
    CannotEnd,
}

impl Plant {
    /// The changes, in the form that `Tester::with_start_file` takes, with the line ends of the packaged file.
    fn changes(self) -> Vec<(String, String)> {
        let changes: &[(&str, &str)] = match self {
            Plant::None | Plant::CannotEnd => &[],
            Plant::NoNumber => &[(FIX_OPENS, NO_NUMBER_OPENS)],
            Plant::Old => &[(FIX_SETS, ""), (FIX_LOOK, "")],
            Plant::LateStatus => &[(STATUS_WRITTEN, STATUS_LATE)],
        };
        let packaged = |lines: &str| lines.replace('\n', "\r\n");
        changes
            .iter()
            .map(|(from, to)| (packaged(from), packaged(to)))
            .collect()
    }
}

/// What each question of a start's is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    /// Nothing: the start is over once a question has come.
    NoneDue,
    Yes,
    No,
    /// The input is closed at the first question, so nothing can be typed for a later one.
    Closed,
}

impl Answer {
    /// The keys typed: the letter, then Enter, which a terminal sends as a carriage return.
    fn keys(self) -> Option<&'static [u8]> {
        match self {
            Answer::Yes => Some(b"Y\r"),
            Answer::No => Some(b"N\r"),
            Answer::NoneDue | Answer::Closed => None,
        }
    }
}

/// One thing that the plan predicts of a start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Predicted {
    Question,
    NoQuestion,
    NoEcho,
    Ends,
    /// The row of [`ROWS`] with this line.
    Row(usize),
    NoRow(usize),
    Status(u32),
    /// From the first answer to the end of its `cmd.exe`: less than this many seconds, or more.
    EndsWithin(u128),
    LastsFor(u128),
    /// The start file's folder `run` has no file of this name.
    NoFile(&'static str),
    /// An opening of the file of QEMU's errors was tried and refused.
    Refused,
}

impl Predicted {
    fn words(self) -> String {
        match self {
            Predicted::Question => "at least one question".into(),
            Predicted::NoQuestion => "no question".into(),
            Predicted::NoEcho => format!("no {ECHO}"),
            Predicted::Ends => "the start ends".into(),
            Predicted::Row(line) => format!("row {line}"),
            Predicted::NoRow(line) => format!("no row {line}"),
            Predicted::Status(status) => format!("status {status}"),
            Predicted::EndsWithin(seconds) => {
                format!("less than {seconds} s from its first answer to its end")
            }
            Predicted::LastsFor(seconds) => {
                format!("more than {seconds} s from its first answer to its end")
            }
            Predicted::NoFile(name) => format!("no run\\{name}"),
            Predicted::Refused => "at least one opening refused".into(),
        }
    }

    /// Whether `seen` is so. Where Ctrl+C was not typed, or the probe itself failed, nothing is; and what must be
    /// missing is so only in an output that was read whole. None of them says anything of itself otherwise.
    fn holds(self, seen: &Seen, screen: &Screen) -> bool {
        let asked = |words: &str| !seen.asked(screen, words).is_empty();
        seen.typed
            && seen.fault.is_none()
            && match self {
                Predicted::Question => asked(QUESTION),
                Predicted::NoQuestion => seen.whole && !asked(ANY_QUESTION),
                Predicted::NoEcho => seen.whole && screen.places_of(ECHO).is_empty(),
                Predicted::Ends => seen.status.is_some(),
                Predicted::Row(line) => screen.has_row(line),
                Predicted::NoRow(line) => seen.whole && !screen.has_row(line),
                Predicted::Status(status) => seen.status == Some(status),
                Predicted::EndsWithin(seconds) => {
                    seen.after_answer().is_some_and(|ms| ms < seconds * 1000)
                }
                Predicted::LastsFor(seconds) => {
                    seen.after_answer().is_some_and(|ms| ms > seconds * 1000)
                }
                Predicted::NoFile(name) => seen
                    .files
                    .as_ref()
                    .is_some_and(|files| !files.iter().any(|file| file == name)),
                Predicted::Refused => seen.refused.is_some_and(|times| times > 0),
            }
    }
}

/// The STOPs: the first eight by their numbers in round 4's plan, section 4, and then the fix's, from its plan's
/// section 6 and the Chief Security Architect's S3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    Control = 1,
    Call = 2,
    Positive = 3,
    Moment = 4,
    NotRead = 5,
    Left = 6,
    Folder = 7,
    Unknown = 8,
    Running = 9,
    Old = 10,
    Fix = 11,
    Stayed = 12,
}

impl Stop {
    fn words(self) -> String {
        let what = match self {
            Stop::Control => "the control is not silent, or did not end with its result",
            Stop::Call => "Ctrl+C could not be turned on",
            Stop::Positive => "the positive control shows no question",
            Stop::Moment => "the start never reached its moment, so Ctrl+C was not typed",
            Stop::NotRead => "the start's output was not read to its end",
            Stop::Left => {
                "something still ran after the console was closed, or it can't be told what did"
            }
            Stop::Folder => "the folder is not as it was",
            Stop::Unknown => "the output has \"(Y/N)\" in words that the probe does not know",
            Stop::Running => {
                "it is not as the control, or no opening of the file of errors was refused"
            }
            Stop::Old => "the file without the fix does not show the fault that the fix is for",
            Stop::Fix => "with the fix, a start answered with N does not end as the plan says",
            Stop::Stayed => "something of it still ran 5 s after its cmd.exe had ended",
        };
        format!("STOP {}: {what}", self as u8)
    }

    /// Whether no other start runs after it: nothing after it could be read, or something is not as it was.
    fn ends_the_probe(self) -> bool {
        match self {
            Stop::Control | Stop::Call | Stop::Positive | Stop::Left | Stop::Folder => true,
            Stop::Moment
            | Stop::NotRead
            | Stop::Unknown
            | Stop::Running
            | Stop::Old
            | Stop::Fix
            | Stop::Stayed => false,
        }
    }
}

/// One start of the plans' tables, with its predictions.
#[derive(Debug)]
struct Case {
    name: &'static str,
    moment: Moment,
    plant: Plant,
    answer: Answer,
    predicted: &'static [Predicted],
    /// The STOP that it is if a prediction does not hold: for the controls, and for what the fix is for. For the others
    /// it is a result.
    control: Option<Stop>,
}

/// The last start before Ctrl+C is turned on.
const LAST_BEFORE_CTRL_C: &str = "L";

/// What a start answered with N shows once the start file can't end its QEMU.
const STOPPED: &[Predicted] = &[
    Predicted::Question,
    Predicted::Ends,
    Predicted::Row(284),
    Predicted::Row(308),
    Predicted::Status(130),
];

/// The starts in their order.
const CASES: [Case; 11] = [
    Case {
        name: "C",
        moment: Moment::QemuRuns,
        plant: Plant::None,
        answer: Answer::NoneDue,
        predicted: &[
            Predicted::NoQuestion,
            Predicted::NoEcho,
            Predicted::Row(242),
            Predicted::Row(277),
            Predicted::Status(0),
        ],
        control: Some(Stop::Control),
    },
    Case {
        name: "L",
        moment: Moment::QemuRuns,
        plant: Plant::NoNumber,
        answer: Answer::NoneDue,
        predicted: &[
            Predicted::NoQuestion,
            Predicted::NoEcho,
            Predicted::Row(242),
            Predicted::Row(277),
            Predicted::Status(0),
            Predicted::Refused,
        ],
        control: Some(Stop::Running),
    },
    Case {
        name: "P",
        moment: Moment::Waits,
        plant: Plant::None,
        answer: Answer::NoneDue,
        predicted: &[Predicted::Question],
        control: Some(Stop::Positive),
    },
    Case {
        name: "2-old (N)",
        moment: Moment::QemuRuns,
        plant: Plant::Old,
        answer: Answer::No,
        predicted: &[
            Predicted::Question,
            Predicted::Ends,
            Predicted::Row(COULD_NOT_END),
            Predicted::LastsFor(100),
        ],
        control: Some(Stop::Old),
    },
    Case {
        name: "1 (Y)",
        moment: Moment::QemuRuns,
        plant: Plant::None,
        answer: Answer::Yes,
        predicted: &[
            Predicted::Question,
            Predicted::Ends,
            Predicted::NoRow(284),
            Predicted::NoRow(308),
        ],
        control: None,
    },
    Case {
        name: "2 (N)",
        moment: Moment::QemuRuns,
        plant: Plant::None,
        answer: Answer::No,
        predicted: &[
            Predicted::Question,
            Predicted::Ends,
            Predicted::Row(284),
            Predicted::Row(308),
            Predicted::Status(130),
            Predicted::NoRow(218),
            Predicted::NoRow(COULD_NOT_END),
            Predicted::NoFile("quiet"),
            Predicted::NoFile("asked"),
            Predicted::NoFile("ended-nothing"),
            Predicted::EndsWithin(30),
        ],
        control: Some(Stop::Fix),
    },
    Case {
        name: "3 (closed)",
        moment: Moment::QemuRuns,
        plant: Plant::None,
        answer: Answer::Closed,
        predicted: &[Predicted::Question, Predicted::Ends],
        control: None,
    },
    Case {
        name: "4 (Y)",
        moment: Moment::RowSaid,
        plant: Plant::CannotEnd,
        answer: Answer::Yes,
        predicted: &[Predicted::Question, Predicted::Ends],
        control: None,
    },
    Case {
        name: "5 (N)",
        moment: Moment::RowSaid,
        plant: Plant::CannotEnd,
        answer: Answer::No,
        predicted: STOPPED,
        control: None,
    },
    Case {
        name: "6 (closed)",
        moment: Moment::RowSaid,
        plant: Plant::CannotEnd,
        answer: Answer::Closed,
        predicted: &[Predicted::Question, Predicted::Ends],
        control: None,
    },
    // As start 2, and at least 9 s long, since a plant that never took effect would look like start 2 as well.
    Case {
        name: "T (N, a late status)",
        moment: Moment::QemuRuns,
        plant: Plant::LateStatus,
        answer: Answer::No,
        predicted: &[
            Predicted::Question,
            Predicted::Ends,
            Predicted::Row(284),
            Predicted::Row(308),
            Predicted::Status(130),
            Predicted::NoRow(218),
            Predicted::NoRow(COULD_NOT_END),
            Predicted::NoFile("quiet"),
            Predicted::NoFile("asked"),
            Predicted::NoFile("ended-nothing"),
            Predicted::LastsFor(9),
            Predicted::EndsWithin(40),
        ],
        control: Some(Stop::Fix),
    },
];

/// What a pseudo console's output puts on the screen: its text without the ends of lines, so that a row which the
/// console wrapped is found too, and where each character's byte is in the output. Escape sequences are left out, and
/// a byte outside printable ASCII is `?`. So the text is ASCII, and has one byte for each place.
#[derive(Debug)]
struct Screen {
    text: String,
    places: Vec<usize>,
}

impl Screen {
    fn of(output: &[u8]) -> Screen {
        let mut screen = Screen {
            text: String::new(),
            places: Vec::new(),
        };
        let mut at = 0;
        while at < output.len() {
            match output[at] {
                0x1b => at += escape_length(&output[at..]),
                b'\r' | b'\n' => at += 1,
                byte => {
                    let printable = (0x20..=0x7e).contains(&byte);
                    screen
                        .text
                        .push(if printable { char::from(byte) } else { '?' });
                    screen.places.push(at);
                    at += 1;
                }
            }
        }
        screen
    }

    /// The byte of the output at which each `words` on the screen begins.
    fn places_of(&self, words: &str) -> Vec<usize> {
        self.text
            .match_indices(words)
            .map(|(at, _)| self.places[at])
            .collect()
    }

    /// Whether the row of [`ROWS`] with this line is there.
    fn has_row(&self, line: usize) -> bool {
        self.rows().iter().any(|(there, _)| *there == line)
    }

    /// The rows of [`ROWS`] that are there, each with the byte at which it first begins.
    fn rows(&self) -> Vec<(usize, usize)> {
        ROWS.iter()
            .filter_map(|(line, words)| Some((*line, *self.places_of(words).first()?)))
            .collect()
    }
}

/// How many bytes the escape sequence at the beginning of `output` has: CSI (ESC `[`) to a byte from `@` to `~`, OSC
/// (ESC `]`) to BEL or ESC `\`, and any other ESC with the one byte after it. One that was cut has all that is left.
fn escape_length(output: &[u8]) -> usize {
    match output.get(1) {
        Some(b'[') => output
            .iter()
            .skip(2)
            .position(|byte| (0x40..=0x7e).contains(byte))
            .map_or(output.len(), |last| last + 3),
        Some(b']') => {
            let bell = output.iter().position(|byte| *byte == 0x07);
            let string_end = output.windows(2).position(|two| two == [0x1b, b'\\']);
            bell.map(|last| last + 1)
                .into_iter()
                .chain(string_end.map(|last| last + 2))
                .min()
                .unwrap_or(output.len())
        }
        Some(_) => 2,
        None => 1,
    }
}

/// The most bytes of the output that are printed in one line.
const PIECE: usize = 2048;

/// `output` in pieces that together are all of it, each to a line feed or of [`PIECE`] bytes, with the place of its
/// first byte.
fn pieces(output: &[u8]) -> Vec<(usize, &[u8])> {
    let mut found = Vec::new();
    let mut at = 0;
    for row in output.split_inclusive(|byte| *byte == b'\n') {
        for piece in row.chunks(PIECE) {
            found.push((at, piece));
            at += piece.len();
        }
    }
    found
}

/// What a question was given, and how long after Ctrl+C.
#[derive(Debug)]
struct Reply {
    what: String,
    milliseconds: u128,
}

/// What one start showed. It is filled as it comes, so what was seen before a [`fault`](Seen::fault) is in it.
#[derive(Debug, Default)]
struct Seen {
    /// Its moment came, so Ctrl+C was typed.
    typed: bool,
    /// How many bytes of its output there were then.
    typed_at: usize,
    output: Vec<u8>,
    /// The output was read to its end, and all of it was kept.
    whole: bool,
    /// The status of the start's own `cmd.exe`, if it ended in its time.
    status: Option<u32>,
    /// How many milliseconds after Ctrl+C it was seen to have ended.
    ended_after: Option<u128>,
    /// What each question was given, in their order.
    replies: Vec<Reply>,
    /// The names of the files in the start file's folder `run` once its console was closed. Nothing where that folder
    /// was not read.
    files: Option<Vec<String>>,
    /// How many openings of the file of QEMU's errors were refused, where they are counted.
    refused: Option<usize>,
    /// Whether its record had the kernel's last line when its `cmd.exe` had ended, or, if that did not end, before its
    /// console was closed. Nothing where the record is not its own machine's.
    finished: Option<bool>,
    /// The programs of it that ran as its `cmd.exe` had ended, the first list. Nothing where that was not made.
    first: Option<Vec<String>>,
    /// Those that ran 5 s later, the second list; or, if its `cmd.exe` did not end, before its console was closed.
    /// Nothing where that was not made.
    stayed: Option<Vec<String>>,
    /// What still ran once its console was closed.
    left: Left,
    /// What in its folder is not as it was.
    folder: Option<String>,
    /// What went wrong in the probe itself on this start, if anything did.
    fault: Option<String>,
}

impl Seen {
    /// The byte at which each `words` on the start's `screen` begins, of those that came after Ctrl+C was typed. The
    /// start file has a row with the question's own words, and says it before.
    fn asked(&self, screen: &Screen, words: &str) -> Vec<usize> {
        let mut places = screen.places_of(words);
        places.retain(|at| self.typed && *at >= self.typed_at);
        places
    }

    /// How many milliseconds after its first answer its `cmd.exe` was seen to have ended.
    fn after_answer(&self) -> Option<u128> {
        let answered = self.replies.first()?.milliseconds;
        Some(self.ended_after?.saturating_sub(answered))
    }

    /// Whether something of it still ran 5 s after its `cmd.exe` had ended.
    fn outlived(&self) -> bool {
        self.status.is_some() && self.stayed.as_ref().is_some_and(|names| !names.is_empty())
    }
}

/// When two files of a start came, and when the first of them went, in milliseconds after the start's beginning. They
/// are looked for each 0.1 s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Times {
    number_came: Option<u128>,
    number_went: Option<u128>,
    status_came: Option<u128>,
}

impl Times {
    /// Takes in one look, `now`: whether QEMU's number file was there, and whether `run\status` was.
    fn add(&mut self, now: u128, number: bool, status: bool) {
        if number {
            self.number_came = self.number_came.or(Some(now));
            self.number_went = None;
        } else if self.number_came.is_some() {
            self.number_went = self.number_went.or(Some(now));
        }
        if status {
            self.status_came = self.status_came.or(Some(now));
        }
    }

    fn words(self) -> String {
        let at = |time: Option<u128>| {
            time.map_or_else(|| "was not seen".to_owned(), |ms| format!("at {ms} ms"))
        };
        format!(
            "after its beginning, looked for each 100 ms: QEMU's number file came: {}; it went: {}; run\\status came: {}",
            at(self.number_came),
            at(self.number_went),
            at(self.status_came)
        )
    }
}

/// The most questions of a start that are printed one by one.
const QUESTIONS_SHOWN: usize = 20;

/// How many questions came, then each one with its place and what it was given.
fn question_rows(seen: &Seen) -> Vec<String> {
    let places = seen.asked(&Screen::of(&seen.output), QUESTION);
    let mut rows = vec![format!("{} question(s)", places.len())];
    for (at, place) in places.iter().enumerate().take(QUESTIONS_SHOWN) {
        let given = seen.replies.get(at).map_or_else(
            || "nothing was typed for it".to_owned(),
            |reply| format!("{}, {} ms after Ctrl+C", reply.what, reply.milliseconds),
        );
        rows.push(format!(
            "question {} began at byte {place}: {given}",
            at + 1
        ));
    }
    if places.len() > QUESTIONS_SHOWN {
        rows.push(format!(
            "{} more question(s) not shown",
            places.len() - QUESTIONS_SHOWN
        ));
    }
    rows
}

/// A start held against its predictions.
#[derive(Debug)]
struct Judged {
    predicted: Vec<(Predicted, bool)>,
    stops: Vec<Stop>,
}

fn judge(case: &Case, seen: &Seen) -> Judged {
    let screen = Screen::of(&seen.output);
    let predicted: Vec<(Predicted, bool)> = case
        .predicted
        .iter()
        .map(|one| (*one, one.holds(seen, &screen)))
        .collect();
    let mut stops = Vec::new();
    // Where the probe itself failed, neither is known: the start may have been silent, and its moment may have come.
    let known = seen.fault.is_none();
    if known && predicted.iter().any(|(_, held)| !held) {
        stops.extend(case.control);
    }
    let unknown = seen.asked(&screen, ANY_QUESTION).len() > seen.asked(&screen, QUESTION).len();
    for (stop, is) in [
        (Stop::Moment, known && !seen.typed),
        (Stop::NotRead, !seen.whole),
        (Stop::Left, !seen.left.is_empty()),
        (Stop::Folder, seen.folder.is_some()),
        (Stop::Unknown, unknown),
        // S3: on the file without the fix it is a result, which the last line names.
        (Stop::Stayed, case.plant != Plant::Old && seen.outlived()),
    ] {
        if is {
            stops.push(stop);
        }
    }
    Judged { predicted, stops }
}

/// `names` in one line, or "nothing"; and "not listed" where there is no list.
fn listed(names: Option<&[String]>) -> String {
    match names {
        None => "not listed".into(),
        Some([]) => "nothing".into(),
        Some(names) => names.join(", "),
    }
}

/// What the probe's last line says.
#[derive(Debug, Default)]
struct Ending {
    /// Each STOP, each fault of the probe's own and each start that was not run.
    stops: Vec<String>,
    /// Each start of which something still ran 5 s after its `cmd.exe` had ended (C1): a result, and no STOP.
    outlived: Vec<String>,
}

impl Ending {
    fn stop(&mut self, case: &Case, what: &str) {
        self.stops.push(format!("start {}: {what}", case.name));
    }

    fn add(&mut self, case: &Case, seen: &Seen, stops: &[Stop]) {
        for stop in stops {
            self.stop(case, &stop.words());
        }
        if seen.fault.is_some() {
            self.stop(case, "a fault of the probe's own");
        }
        if let (Some(_), Some(stayed @ [_, ..])) = (seen.status, seen.stayed.as_deref()) {
            self.outlived
                .push(format!("start {}: {}", case.name, stayed.join(", ")));
        }
    }

    fn line(&self) -> String {
        let mut line = "the probe ended: ".to_owned();
        if self.stops.is_empty() {
            line += "every start ran, with no STOP";
        } else {
            line += &self.stops.join("; ");
        }
        if !self.outlived.is_empty() {
            line += "; STILL RUNNING 5 s after its cmd.exe had ended: ";
            line += &self.outlived.join("; ");
        }
        line
    }
}

/// The first list in a line of its own beside the summary: a slow program can be in one run's and not in the other's,
/// so the two runs are held against each other by [`summary`] alone.
fn beside_summary(case: &Case, seen: &Seen) -> String {
    let ran = if seen.status.is_some() {
        listed(seen.first.as_deref())
    } else {
        "that did not end, so there is no such list".into()
    };
    format!(
        "beside the summary, start {}: running as its cmd.exe had ended: {ran}",
        case.name
    )
}

/// A start in one line that is the same in both runs if they showed the same: no time, no place and no number of a
/// process is in it.
fn summary(case: &Case, seen: &Seen, judged: &Judged) -> String {
    let screen = Screen::of(&seen.output);
    let yes = |is: bool| if is { "yes" } else { "no" };
    let numbers = |numbers: Vec<String>| {
        if numbers.is_empty() {
            "none".to_owned()
        } else {
            numbers.join(", ")
        }
    };
    let rows = screen.rows().into_iter().map(|(line, _)| line.to_string());
    let stops = judged.stops.iter().map(|stop| (*stop as u8).to_string());
    let held = judged.predicted.iter().filter(|(_, held)| *held).count();
    format!(
        "summary, start {}: Ctrl+C typed: {}; echoed: {}; questions: {}, given: {}; {}; the kernel had finished: {}; \
         rows: {}; {}: {}; after its console was closed: {}; as predicted: {held} of {}; STOPs: {}{}",
        case.name,
        yes(seen.typed),
        yes(!screen.places_of(ECHO).is_empty()),
        seen.asked(&screen, QUESTION).len(),
        seen.replies.len(),
        seen.status.map_or_else(
            || "not ended".to_owned(),
            |status| format!("status {status}")
        ),
        seen.finished.map_or("not asked", yes),
        numbers(rows.collect()),
        if seen.status.is_some() {
            "running 5 s after it ended"
        } else {
            "running as its console was closed"
        },
        listed(seen.stayed.as_deref()),
        listed(Some(&seen.left.names())),
        judged.predicted.len(),
        numbers(stops.collect()),
        if seen.fault.is_some() {
            ", and a fault of the probe's own"
        } else {
            ""
        },
    )
}

/// The program that the start file runs its machine with.
const QEMU: &str = "qemu-system-x86_64.exe";

/// One of the system's processes, as [`processes_in`] reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Process {
    pid: u32,
    /// Its parent's number, which another process may have by now.
    parent: u32,
    /// When it began, in the system's own ticks, or 0 where the system does not say.
    started: u64,
    name: String,
    command: String,
}

impl Process {
    /// Whether `self` and `other` are one process: a number alone may be another's by now. One whose beginning is not
    /// known is never known again.
    fn is(&self, other: &Process) -> bool {
        self.started != 0
            && (self.pid, self.started, &self.name) == (other.pid, other.started, &other.name)
    }

    fn is_in(&self, list: &[Process]) -> bool {
        list.iter().any(|one| one.is(self))
    }

    /// Whether it is a QEMU that was not there `before`. One that has the number and the program of one that was there
    /// is that one, unless the system says two beginnings that differ.
    fn is_new_qemu(&self, before: &[Process]) -> bool {
        let was_there = |old: &Process| {
            (old.pid, &old.name) == (self.pid, &self.name)
                && (old.started == self.started || old.started == 0 || self.started == 0)
        };
        self.name.eq_ignore_ascii_case(QEMU) && !before.iter().any(was_there)
    }
}

/// The processes in the list that the probe asks the system for: a line each, with the number, the parent's number, the
/// beginning, the program and the command line, a tab between each two. A line of another form is skipped.
fn processes_in(table: &str) -> Vec<Process> {
    let one = |line: &str| {
        let mut columns = line.splitn(5, '\t');
        Some(Process {
            pid: columns.next()?.parse().ok()?,
            parent: columns.next()?.parse().ok()?,
            started: columns.next()?.parse().unwrap_or(0),
            name: columns.next()?.to_owned(),
            command: columns.next()?.trim_end().to_owned(),
        })
    };
    table.lines().filter_map(one).collect()
}

/// `found`, which are of `all`, and everything beneath them in `all`. A parent counts only if it is there and is not
/// younger than its child: a younger one has the number of the true parent, which has ended.
fn with_all_beneath(all: &[Process], mut found: Vec<Process>) -> Vec<Process> {
    let mut at = 0;
    while at < found.len() {
        let (parent, started) = (found[at].pid, found[at].started);
        for one in all {
            let child = one.parent == parent && one.pid != parent && one.started >= started;
            if child && !found.iter().any(|there| there.pid == one.pid) {
                found.push(one.clone());
            }
        }
        at += 1;
    }
    found
}

/// A start's own `cmd.exe` while the probe holds it, ended or not: no other process can have its number meanwhile.
#[derive(Clone, Copy, Debug)]
struct Root {
    pid: u32,
    /// When it began, or 0 as long as no list said so.
    started: u64,
}

impl Root {
    /// Whether `one` is it, or was started by it. An older one with its number as the parent's was started by a process
    /// that had the number before.
    fn has(self, one: &Process) -> bool {
        let child = one.parent == self.pid && self.started != 0 && one.started >= self.started;
        one.pid == self.pid || child
    }
}

/// Which of `all` are a start's, by the plan's three rules (section 3, C5), the first with the Chief Security
/// Architect's addition of 2026-12-22:
/// 1. its `cmd.exe`, the `root` while the probe holds it, each one that this started, also if it has ended itself and
///    the other was never listed before, and everything beneath them;
/// 2. each one that was `known` as a start's before, and everything beneath it;
/// 3. each QEMU that was not there `before` the probe's first start, since nothing else on the runner starts one. One
///    whose beginning the system does not say is only counted ([`Left::unsorted`]).
fn of_the_start(
    all: &[Process],
    before: &[Process],
    known: &[Process],
    root: Option<Root>,
) -> Vec<Process> {
    let first = all
        .iter()
        .filter(|one| {
            root.is_some_and(|root| root.has(one))
                || one.is_in(known)
                || (one.started != 0 && one.is_new_qemu(before))
        })
        .cloned()
        .collect();
    with_all_beneath(all, first)
}

/// `all` without the process `pid` and everything beneath it: the probe's own listing is no start's.
fn without(all: &[Process], pid: u32) -> Vec<Process> {
    let own = all.iter().filter(|one| one.pid == pid).cloned().collect();
    let own = with_all_beneath(all, own);
    all.iter()
        .filter(|one| !own.contains(one))
        .cloned()
        .collect()
}

/// What this test started and is still running.
#[derive(Debug, Default)]
struct Left {
    /// A start's, by [`of_the_start`]'s rules.
    theirs: Vec<Process>,
    /// Beneath the test's own process, and no start's. Of these the log has their programs' names, and nothing more.
    others: Vec<Process>,
    /// How many are in neither list since the system does not say when they began, though they could be the test's: the
    /// parent's number is that of one in the lists, of one that was known as a start's, or of the test's own; or it is
    /// a QEMU that was not there before the first start. Without this count the log would say that nothing runs. None
    /// is ended, since C5 can't be met for them. All others of that kind are left out: Windows' idle process is one.
    unsorted: usize,
    /// The last list could not be made, so what runs is not known. That is never "nothing runs".
    unlisted: bool,
}

impl Left {
    /// What of `all` it is. `root` is the start's `cmd.exe` while the probe holds it, and `own` the test's own process.
    fn of(
        all: &[Process],
        before: &[Process],
        known: &[Process],
        root: Option<Root>,
        own: u32,
    ) -> Left {
        let theirs = of_the_start(all, before, known, root);
        let test = all.iter().filter(|one| one.pid == own).cloned().collect();
        let others: Vec<Process> = with_all_beneath(all, test)
            .into_iter()
            .filter(|one| one.pid != own && !theirs.contains(one))
            .collect();
        let found = || theirs.iter().chain(&others);
        let ours = |pid: u32| {
            pid == own
                || root.is_some_and(|root| root.pid == pid)
                || found().chain(known).any(|one| one.pid == pid)
        };
        let unsorted = all
            .iter()
            .filter(|one| one.started == 0 && (ours(one.parent) || one.is_new_qemu(before)))
            .filter(|one| !found().any(|there| there.pid == one.pid))
            .count();
        Left {
            theirs,
            others,
            unsorted,
            unlisted: false,
        }
    }

    fn is_empty(&self) -> bool {
        self.theirs.is_empty() && self.others.is_empty() && self.unknown().is_empty()
    }

    /// The programs of the start's, then those of the others, each in the order of their names, then what is not known.
    fn names(&self) -> Vec<String> {
        let mut others: Vec<String> = self.others.iter().map(name_only).collect();
        others.sort();
        [names_of(&self.theirs), others, self.unknown()].concat()
    }

    /// What the log says of it, in rows: the start's own whole, of the others their programs, and what is not known.
    fn rows(&self) -> Vec<String> {
        let others: Vec<String> = self.others.iter().map(name_only).collect();
        [rows_of(&self.theirs), others]
            .concat()
            .iter()
            .map(|row| format!("still running: {row}"))
            .chain(self.unknown())
            .collect()
    }

    /// What can't be said of what runs, if anything.
    fn unknown(&self) -> Vec<String> {
        let unsorted = (self.unsorted > 0).then(|| unsorted_words(self.unsorted));
        let unlisted = self
            .unlisted
            .then(|| "what runs is not known, since it could not be listed".to_owned());
        unsorted.into_iter().chain(unlisted).collect()
    }
}

/// All that is ever printed of [`Left::unsorted`].
fn unsorted_words(count: usize) -> String {
    format!("{count} process(es) whose beginning the system does not say, neither named nor ended")
}

/// All that is ever printed of a process that is beneath the test's own and no start's: its program's name.
fn name_only(one: &Process) -> String {
    format!(
        "{} (beneath the test's own process, and no start's)",
        one.name
    )
}

/// The programs of `theirs`, which are a start's, in the order of their names.
fn names_of(theirs: &[Process]) -> Vec<String> {
    let mut names: Vec<String> = theirs.iter().map(|one| one.name.clone()).collect();
    names.sort();
    names
}

/// What is printed of `theirs`, which are a start's: a row each.
fn rows_of(theirs: &[Process]) -> Vec<String> {
    theirs
        .iter()
        .map(|one| {
            format!(
                "{} {}, began {}, under {}: {}",
                one.pid, one.name, one.started, one.parent, one.command
            )
        })
        .collect()
}

#[cfg(windows)]
mod starts {
    use std::cell::{Cell, RefCell};
    use std::ffi::OsStr;
    use std::fs::{self, File};
    use std::io::{self, Read as _, Write as _};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant, SystemTime};

    use pseudo_console::{AttributeValue, Given, PseudoConsole, StandardHandles};

    use super::super::{
        HALT_LINE, LOG, LOG_BEFORE, RUN_FOLDER, Result, Running, START_FILE, Tester, package,
        quiet_record, serial, system,
    };
    use super::{
        Answer, CASES, COULD_NOT_END, Case, Ending, LAST_BEFORE_CTRL_C, Left, Moment, Plant,
        Process, QUESTION, REFUSALS_FILE, Reply, Root, Screen, Seen, Stop, Times, WAITS_SAID,
        beside_summary, judge, line_of, name_only, names_of, pieces, processes_in, question_rows,
        refusals, rows_are, rows_of, summary, unsorted_words, waits_file, without,
    };

    /// How a child is put in the pseudo console: round 2's start 2, the first that passed there, as in round 3.
    const GIVEN: Given = Given {
        console: AttributeValue::HandleItself,
        handles: StandardHandles::NamedNull,
    };
    /// How long a start of the package may take, from its beginning.
    const BOUND: Duration = Duration::from_secs(180);
    /// The same for the start file without the fix, which after an N waits until the record has stayed the same for 2
    /// minutes, and then for its QEMU.
    const OLD_BOUND: Duration = Duration::from_secs(300);
    /// The same for the positive control, whose file waits for about 30 s if nothing ends it.
    const WAITS_BOUND: Duration = Duration::from_secs(40);
    /// Between two looks at the output and at the start's `cmd.exe`.
    const PAUSE: Duration = Duration::from_millis(100);
    /// From Ctrl+C to the list of processes after it. No question is answered before that list is made, so that it
    /// shows what runs while a question stands; a person takes that long too.
    const LOOK_AFTER: Duration = Duration::from_secs(2);
    /// The least time between two answers, so that each is typed apart.
    const APART: Duration = Duration::from_secs(1);
    /// From the end of the start's `cmd.exe` to the second list, so that a slow one is not counted (C1).
    const SLOW_ONES: Duration = Duration::from_secs(5);
    /// How long everything of a start may take to be gone once its console is closed.
    const GONE_WITHIN: Duration = Duration::from_secs(5);
    /// How long the reader may take to end once the console is closed.
    const READER_BOUND: Duration = Duration::from_secs(5);
    /// How many bytes of a start's output are kept. More than that means a start that went on asking.
    const KEPT: usize = 1 << 20;
    /// How many of them are printed.
    const PRINTED: usize = 1 << 16;
    /// The largest file of the start file's folder `run` whose contents are printed.
    const SMALL: u64 = 200;
    /// The positive control's file.
    const WAITS_FILE: &str = "waits-400.cmd";

    /// The system's processes, in the form that [`processes_in`] reads. A process whose beginning the system does not
    /// say has nothing in that column.
    const LIST: &str = "foreach ($one in @(Get-CimInstance Win32_Process -ErrorAction Stop)) { \
        @($one.ProcessId, $one.ParentProcessId, $one.CreationDate.Ticks, $one.Name, $one.CommandLine) \
        -join [string][char]9 }";

    /// The system's processes now, without the listing itself. A failure is told in the probe's own words: what the
    /// listing wrote may be any process's.
    fn list() -> Result<Vec<Process>> {
        let child = Command::new("powershell")
            .args(["-NoProfile", "-Command", LIST])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("the list of processes was not begun: {:?}", e.kind()))?;
        let mut running = Running::new(child, "powershell");
        let own = running.child().id();
        let output = running
            .output()
            .map_err(|_| "the list of processes could not be read")?;
        if !output.status.success() {
            return Err(format!(
                "the list of processes was not made ({})",
                output.status
            ));
        }
        let all = processes_in(&String::from_utf8_lossy(&output.stdout));
        if !all.iter().any(|one| one.pid == std::process::id()) {
            return Err("the list of processes does not have this test's own".into());
        }
        Ok(without(&all, own))
    }

    /// `cmd.exe`, by the system's own folder, never by a search of PATH.
    fn cmd_exe() -> Result<PathBuf> {
        let system = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
        Ok(Path::new(&system).join("System32").join("cmd.exe"))
    }

    /// The names of what is in `folder`, in their order.
    fn names_in(folder: &Path) -> io::Result<Vec<String>> {
        let mut names = fs::read_dir(folder)?
            .map(|entry| entry.map(|one| one.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<Vec<String>>>()?;
        names.sort();
        Ok(names)
    }

    /// What a start's pseudo console wrote: the first [`KEPT`] bytes, and how many came after them.
    #[derive(Default)]
    struct Written {
        kept: Vec<u8>,
        more: usize,
    }

    /// A start's output, read to its end on a thread of its own.
    struct Output {
        written: Arc<Mutex<Written>>,
        reader: JoinHandle<()>,
    }

    impl Output {
        fn of(mut pipe: File) -> Output {
            let written = Arc::new(Mutex::new(Written::default()));
            let shared = Arc::clone(&written);
            let reader = thread::spawn(move || {
                let mut buffer = [0u8; 4096];
                while let Ok(read) = pipe.read(&mut buffer) {
                    if read == 0 {
                        break;
                    }
                    if let Ok(mut written) = shared.lock() {
                        let room = KEPT.saturating_sub(written.kept.len()).min(read);
                        written.kept.extend_from_slice(&buffer[..room]);
                        written.more += read - room;
                    }
                }
            });
            Output { written, reader }
        }

        /// What was kept so far.
        fn so_far(&self) -> Vec<u8> {
            self.written
                .lock()
                .map(|written| written.kept.clone())
                .unwrap_or_default()
        }

        fn screen(&self) -> Screen {
            Screen::of(&self.so_far())
        }

        /// Waits until the reader has read to the end, for at most [`READER_BOUND`], and says whether it did and
        /// everything was kept.
        fn is_whole(&self) -> bool {
            let until = Instant::now() + READER_BOUND;
            while !self.reader.is_finished() && Instant::now() < until {
                thread::sleep(PAUSE);
            }
            self.reader.is_finished() && self.written.lock().is_ok_and(|written| written.more == 0)
        }
    }

    /// Looks each [`PAUSE`] for QEMU's number file and `run\status`, on a thread of its own, until it is asked for what
    /// it saw. It never touches the file of QEMU's errors, whose opening is what the fix goes by.
    struct Looks {
        over: Arc<AtomicBool>,
        thread: JoinHandle<Times>,
    }

    impl Looks {
        /// The looks at the files of the start that was made at `since`, in the start file's folder `run`.
        fn at(run: PathBuf, since: SystemTime) -> Looks {
            let over = Arc::new(AtomicBool::new(false));
            let shared = Arc::clone(&over);
            let thread = thread::spawn(move || {
                let clock = Instant::now();
                let is_there = |name: &str| {
                    fs::metadata(run.join(name))
                        .and_then(|file| file.modified())
                        .is_ok_and(|at| at >= since)
                };
                let mut times = Times::default();
                while !shared.load(Ordering::Relaxed) {
                    let now = clock.elapsed().as_millis();
                    times.add(now, is_there("qemu.pid"), is_there("status"));
                    thread::sleep(PAUSE);
                }
                times
            });
            Looks { over, thread }
        }

        /// What it saw. Nothing if its thread failed.
        fn times(self) -> Option<Times> {
            self.over.store(true, Ordering::Relaxed);
            self.thread.join().ok()
        }
    }

    /// The processor that this run is on, in Windows' own words, and how many the test may use.
    fn processor() -> String {
        let name = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "not said".into());
        let count = thread::available_parallelism()
            .map_or_else(|_| "not said".into(), |count| count.to_string());
        format!("this run's processor: {name}; how many: {count}")
    }

    struct Probe<'a> {
        tester: &'a Tester<'a>,
        began: Instant,
        /// The system's processes before the first start.
        before: Vec<Process>,
        /// Every process that was listed as a start's.
        known: RefCell<Vec<Process>>,
        /// The most that a list had of what can't be sorted, since [`Probe::left`] last took it.
        unsorted: Cell<usize>,
    }

    /// The probe: the eleven starts, with Ctrl+C turned on after the second. It fails if there was a STOP or a fault of
    /// its own. Its last line says that it ended: a log without that line is of a run that was cut short, and is no
    /// result.
    pub(in super::super) fn run(tester: &Tester<'_>) -> Result {
        print(&line_of(&rows_are()))?;
        print(&line_of(&processor()))?;
        let probe = Probe {
            tester,
            began: Instant::now(),
            before: list()?,
            known: RefCell::new(Vec::new()),
            unsorted: Cell::new(0),
        };
        let mut goes_on = true;
        let mut ending = Ending::default();
        for case in &CASES {
            if !goes_on {
                probe.say(case, "not run")?;
                ending.stop(case, "not run");
                continue;
            }
            goes_on = match probe.one(case, &mut ending) {
                Ok(goes_on) => goes_on,
                Err(e) => {
                    probe.say(case, &format!("a fault of the probe's own: {e}"))?;
                    ending.stop(case, "a fault of the probe's own");
                    false
                }
            };
        }
        print(&line_of(&ending.line()))?;
        if ending.stops.is_empty() {
            Ok(())
        } else {
            Err("the Ctrl+C probe did not run clean: its last line says why".into())
        }
    }

    /// Prints `line` whole, and flushes it, so that a run which is cut short leaves the lines before it.
    fn print(line: &str) -> Result {
        let mut out = io::stdout().lock();
        writeln!(out, "{line}")
            .and_then(|()| out.flush())
            .map_err(|e| format!("standard output: {e}"))
    }

    impl Probe<'_> {
        /// Prints `text` for `case`, with the time since the probe began.
        fn say(&self, case: &Case, text: &str) -> Result {
            print(&line_of(&format!(
                "{} ms, start {}: {text}",
                self.began.elapsed().as_millis(),
                case.name
            )))
        }

        /// One start: what it showed is printed and judged first, and what it left is ended only after that, so that no
        /// failure there costs the evidence. After [`LAST_BEFORE_CTRL_C`] comes the call that turns Ctrl+C on, if nothing
        /// ends the probe before. Says whether the next start is run.
        fn one(&self, case: &Case, ending: &mut Ending) -> Result<bool> {
            let mut seen = match (case.moment, case.plant) {
                (Moment::Waits, _) => self.positive(case)?,
                (_, Plant::None) => self.packaged(case)?,
                _ => self.planted(case)?,
            };
            if case.moment != Moment::Waits {
                seen.folder = self.changed();
            }
            self.print_output(case, &seen)?;
            if let Some(e) = &seen.fault {
                self.say(case, &format!("a fault of the probe's own: {e}"))?;
            }
            for row in question_rows(&seen) {
                self.say(case, &row)?;
            }
            let rows: Vec<String> = Screen::of(&seen.output)
                .rows()
                .iter()
                .map(|(line, at)| format!("{line} at byte {at}"))
                .collect();
            self.say(case, &format!("the start file's rows: {}", rows.join(", ")))?;
            match &seen.folder {
                None => self.say(case, "its folder is as it was")?,
                Some(what) => self.say(case, &format!("its folder is not as it was: {what}"))?,
            }
            let judged = judge(case, &seen);
            for (predicted, held) in &judged.predicted {
                let how = if *held {
                    "as predicted"
                } else {
                    "not as predicted"
                };
                self.say(case, &format!("{}: {how}", predicted.words()))?;
            }
            for stop in &judged.stops {
                self.say(case, &stop.words())?;
            }
            print(&line_of(&beside_summary(case, &seen)))?;
            print(&line_of(&summary(case, &seen, &judged)))?;
            ending.add(case, &seen, &judged.stops);

            if case.moment != Moment::Waits
                && let Err(e) = self.print_run_folder(case)
            {
                self.say(case, &e)?;
            }
            self.end_all(case, &seen.left)?;

            if seen.fault.is_some() || judged.stops.iter().any(|stop| stop.ends_the_probe()) {
                return Ok(false);
            }
            if case.name != LAST_BEFORE_CTRL_C {
                return Ok(true);
            }
            let stop = self.turn_ctrl_c_on(case)?;
            if let Some(stop) = stop {
                ending.stop(case, &stop.words());
            }
            Ok(stop.is_none())
        }

        /// The call, once nothing is left of what the test started before it (C4). It is for this whole process and for
        /// every child it starts afterwards, and can't be undone.
        fn turn_ctrl_c_on(&self, last: &Case) -> Result<Option<Stop>> {
            let left = self.left(
                last,
                "nothing of the starts before, and nothing beneath this test's own process, still runs",
            )?;
            if !left.is_empty() {
                self.say(last, "Ctrl+C is not turned on")?;
                self.end_all(last, &left)?;
                return Ok(Some(Stop::Left));
            }
            self.say(
                last,
                "turning Ctrl+C on for this whole process, which can't be undone",
            )?;
            match pseudo_console::turn_ctrl_c_on() {
                Ok(()) => {
                    self.say(last, "Ctrl+C is on, for every start from here")?;
                    Ok(None)
                }
                Err(e) => {
                    self.say(last, &format!("{}: {e}", Stop::Call.words()))?;
                    Ok(Some(Stop::Call))
                }
            }
        }

        /// What in the package's folder is not as it was, if anything, beside the records that starts leave there.
        fn changed(&self) -> Option<String> {
            let records: Vec<&str> = [LOG, LOG_BEFORE]
                .into_iter()
                .filter(|name| self.tester.folder.join(name).exists())
                .collect();
            self.tester.unchanged(&records).err()
        }

        /// The positive control, in a folder of its own: a batch file that waits.
        fn positive(&self, case: &Case) -> Result<Seen> {
            let folder =
                std::env::temp_dir().join(format!("ctrl-c-probe-400-{}", std::process::id()));
            fs::create_dir(&folder).map_err(|e| format!("its folder: {e}"))?;
            let text = waits_file();
            fs::write(folder.join(WAITS_FILE), &text).map_err(|e| format!("its file: {e}"))?;
            let mut seen = self.start(case, &folder, WAITS_FILE)?;
            let names: io::Result<Vec<_>> = fs::read_dir(&folder)
                .and_then(|entries| entries.map(|entry| entry.map(|e| e.file_name())).collect());
            seen.folder = match names {
                Err(e) => Some(format!("it could not be read: {e}")),
                Ok(names) if names != [WAITS_FILE] => {
                    Some(format!("{} files, and not its one", names.len()))
                }
                Ok(_) => {
                    let now = fs::read(folder.join(WAITS_FILE));
                    let same = now.is_ok_and(|now| now == text.as_bytes());
                    (!same).then(|| "its file is not as it was written".into())
                }
            };
            if let Err(e) = fs::remove_dir_all(&folder) {
                self.say(case, &format!("its folder was not removed: {e}"))?;
            }
            Ok(seen)
        }

        /// One start of the unpacked copy's start file as it is now, and then the names of the files that it left in its
        /// folder `run`, and how many openings were refused, where the plant counts them.
        fn packaged(&self, case: &Case) -> Result<Seen> {
            let folder = &self.tester.folder;
            let mut seen = self.start(case, folder, &format!("{START_FILE} --headless"))?;
            match names_in(&folder.join(RUN_FOLDER)) {
                Ok(names) => seen.files = Some(names),
                Err(e) => self.say(
                    case,
                    &format!("the start file's folder {RUN_FOLDER} was not read: {e}"),
                )?,
            }
            if case.plant == Plant::NoNumber {
                let marks = folder.join(RUN_FOLDER).join(REFUSALS_FILE);
                // No such file is no refusal.
                let held = fs::read_to_string(&marks).unwrap_or_default();
                let refused = refusals(&held);
                self.say(
                    case,
                    &format!("openings of the file of QEMU's errors that were refused: {refused}"),
                )?;
                seen.refused = Some(refused);
                // It is the plant's own, and no later start clears it. One that stays is said, and changes no later
                // start: only this one reads it.
                if marks.exists()
                    && let Err(e) = fs::remove_file(&marks)
                {
                    self.say(case, &format!("{REFUSALS_FILE} was not removed: {e}"))?;
                }
            }
            Ok(seen)
        }

        /// The changes for a start whose QEMU can't act on `quit`, since its monitor is taken from it, and whose start
        /// file can't end it either: its check for `taskkill.exe` (QE4) is pointed at a file that is not there, so it
        /// says [`COULD_NOT_END`]'s row. The record is one that the test writes, whose quiet ends the start after 3 s.
        fn cannot_end() -> Vec<(String, String)> {
            const CHECK: &str = "if not exist \"%system%\\taskkill.exe\" (echo QE4";
            const PLANTED: &str = "if not exist \"%system%\\no-taskkill-400.exe\" (echo QE4";
            quiet_record(START_FILE, 3)
                .into_iter()
                .map(|(from, to)| (from, to.replace("-monitor stdio", "-monitor none")))
                .chain(std::iter::once((CHECK.to_owned(), PLANTED.to_owned())))
                .collect()
        }

        /// One start with the case's [`Plant`] in the unpacked copy's start file, which is put back after.
        fn planted(&self, case: &Case) -> Result<Seen> {
            let own_record = case.plant == Plant::CannotEnd;
            let changes = if own_record {
                Self::cannot_end()
            } else {
                case.plant.changes()
            };
            let stops = package::STOPS;
            let mut seen: Option<Seen> = None;
            let done = self.tester.with_start_file(&changes, || {
                if own_record {
                    fs::write(
                        self.tester.folder.join(LOG),
                        format!(
                            "{}firmware\r\n{}the probe's last line (TASKS item 400)\r\n",
                            stops.loader_prefix, stops.kernel_prefix
                        ),
                    )
                    .map_err(|e| format!("the planted record: {e}"))?;
                }
                seen = Some(self.packaged(case)?);
                Ok(())
            });
            let mut seen = match (seen, &done) {
                (Some(seen), _) => seen,
                (None, Err(e)) => return Err(e.clone()),
                (None, Ok(())) => return Err("the planted start was not made".into()),
            };
            if let Err(e) = done {
                seen.fault = Some(match seen.fault.take() {
                    Some(first) => format!("{first}; and {e}"),
                    None => e,
                });
            }
            Ok(seen)
        }

        /// One start from `folder`, and then what it left: nothing of it may run once its console is closed. Where the
        /// probe itself fails on it, that is its [`Seen::fault`], and what it showed until then is kept.
        fn start(&self, case: &Case, folder: &Path, command: &str) -> Result<Seen> {
            self.say(case, "begins")?;
            let mut seen = Seen::default();
            let driven = self.drive(case, folder, command, &mut seen);
            seen.fault = driven.err();
            seen.left = self.left(case, "nothing of it runs, now that its console is closed")?;
            Ok(seen)
        }

        /// One start in a pseudo console of its own, to that console's closing.
        fn drive(&self, case: &Case, folder: &Path, command: &str, seen: &mut Seen) -> Result {
            let line = format!("\"{}\" /d /c .\\{command}", cmd_exe()?.display());
            let since = SystemTime::now();
            let mut console = PseudoConsole::start(OsStr::new(&line), folder, 120, 40, GIVEN)
                .map_err(|e| format!("the pseudo console: {e}"))?;
            let output = Output::of(
                console
                    .take_output()
                    .ok_or("the pseudo console gave no output")?,
            );
            // The positive control has no such files.
            let looks =
                (case.moment != Moment::Waits).then(|| Looks::at(folder.join(RUN_FOLDER), since));
            let watched = self.watch(case, &mut console, &output, since, seen);
            // Said before the call, which has no bound of its own: if it hangs, this is the log's last line.
            let said = self.say(case, "closing its console");
            drop(console);
            seen.whole = output.is_whole();
            seen.output = output.so_far();
            let told = looks.map_or(Ok(()), |looks| {
                let words = looks
                    .times()
                    .map_or_else(|| "the looks at its files failed".into(), Times::words);
                self.say(case, &words)
            });
            watched.and(said).and(told)
        }

        /// The start that was made at `since`, from its beginning until its console may be closed. What it shows is put
        /// into `seen` as it comes, so a failure here costs only what would have come after it.
        fn watch(
            &self,
            case: &Case,
            console: &mut PseudoConsole,
            output: &Output,
            since: SystemTime,
            seen: &mut Seen,
        ) -> Result {
            let clock = Instant::now();
            let bound = match (case.moment, case.plant) {
                (Moment::Waits, _) => WAITS_BOUND,
                (_, Plant::Old) => OLD_BOUND,
                _ => BOUND,
            };
            let mut root = Root {
                pid: console.process_id(),
                started: 0,
            };
            let ended = |console: &PseudoConsole| {
                console
                    .wait(PAUSE)
                    .map_err(|e| format!("waiting for its cmd.exe: {e}"))
            };

            let mut come = false;
            while !come && seen.status.is_none() && clock.elapsed() < bound {
                seen.status = ended(console)?;
                come = seen.status.is_none() && self.has_come(case.moment, since, output);
            }
            if come {
                self.look(case, "just before Ctrl+C", &mut root, false)?;
                let at = output.so_far().len();
                console
                    .type_bytes(&[0x03])
                    .map_err(|e| format!("typing Ctrl+C: {e}"))?;
                seen.typed = true;
                seen.typed_at = at;
                let pressed = Instant::now();
                self.say(
                    case,
                    &format!(
                        "Ctrl+C typed {} ms after its beginning, at byte {at} of its output",
                        clock.elapsed().as_millis()
                    ),
                )?;
                let mut looked = false;
                let mut answered = pressed;
                while clock.elapsed() < bound {
                    seen.status = ended(console)?;
                    if seen.status.is_some() {
                        seen.ended_after = Some(pressed.elapsed().as_millis());
                        break;
                    }
                    if !looked {
                        if pressed.elapsed() >= LOOK_AFTER {
                            self.look(case, "2 s after Ctrl+C", &mut root, false)?;
                            looked = true;
                        }
                        continue;
                    }
                    let questions = seen.asked(&output.screen(), QUESTION).len();
                    if case.answer == Answer::NoneDue && questions > 0 {
                        break;
                    }
                    if questions > seen.replies.len() && answered.elapsed() >= APART {
                        let first = seen.replies.is_empty();
                        seen.replies.push(Reply {
                            what: reply(case.answer, console, first),
                            milliseconds: pressed.elapsed().as_millis(),
                        });
                        answered = Instant::now();
                    }
                }
            }

            let took = clock.elapsed().as_millis();
            // The kernel's last line, in its own machine's record alone: a planted record is the test's, and the
            // positive control has none.
            if case.moment == Moment::QemuRuns {
                seen.finished = Some(self.recorded(since, HALT_LINE));
            }
            // C1: what an answer leaves running is looked for before the console is closed, which would end it.
            let stayed = if let Some(status) = seen.status {
                self.say(
                    case,
                    &format!(
                        "its cmd.exe ended with status {status}, {took} ms after its beginning"
                    ),
                )?;
                let first = self.look(case, "as its cmd.exe had ended", &mut root, true)?;
                seen.first = Some(names_of(&first));
                thread::sleep(SLOW_ONES);
                self.look(case, "5 s later", &mut root, true)?
            } else {
                self.say(
                    case,
                    &format!("its cmd.exe had not ended after {took} ms, so there is one list"),
                )?;
                self.look(case, "before its console is closed", &mut root, false)?
            };
            seen.stayed = Some(names_of(&stayed));
            Ok(())
        }

        /// Whether `moment` has come for the start that was made at `since`.
        fn has_come(&self, moment: Moment, since: SystemTime, output: &Output) -> bool {
            match moment {
                Moment::QemuRuns => self.recorded(since, package::STOPS.kernel_prefix),
                Moment::Waits => !output.screen().places_of(WAITS_SAID).is_empty(),
                Moment::RowSaid => output.screen().has_row(COULD_NOT_END),
            }
        }

        /// Whether the record is of the start that was made at `since`, and has `words`.
        fn recorded(&self, since: SystemTime, words: &str) -> bool {
            let record = self.tester.folder.join(LOG);
            fs::metadata(&record)
                .and_then(|file| file.modified())
                .is_ok_and(|at| at >= since)
                && fs::read(&record).is_ok_and(|bytes| serial::clean(&bytes).contains(words))
        }

        /// Lists the start's processes, prints them and keeps them as known. `root` is the start's `cmd.exe`, whose
        /// number is its own while the probe holds it; the first list that has it says when it began. Once it is
        /// `over`, it is not one that still runs.
        fn look(
            &self,
            case: &Case,
            when: &str,
            root: &mut Root,
            over: bool,
        ) -> Result<Vec<Process>> {
            let all = list()?;
            if root.started == 0
                && let Some(one) = all.iter().find(|one| one.pid == root.pid)
            {
                root.started = one.started;
            }
            let Left {
                mut theirs,
                unsorted,
                ..
            } = Left::of(
                &all,
                &self.before,
                &self.known.borrow(),
                Some(*root),
                std::process::id(),
            );
            let mut known = self.known.borrow_mut();
            for one in &theirs {
                if !one.is_in(&known) {
                    known.push(one.clone());
                }
            }
            drop(known);
            if over {
                theirs.retain(|one| one.pid != root.pid);
            }
            self.say(case, &format!("{when}: {} process(es)", theirs.len()))?;
            for row in rows_of(&theirs) {
                self.say(case, &format!("{when}: {row}"))?;
            }
            if unsorted > 0 {
                self.say(case, &format!("{when}: {}", unsorted_words(unsorted)))?;
                self.unsorted.set(self.unsorted.get().max(unsorted));
            }
            Ok(theirs)
        }

        /// What this test started and still runs. It waits for at most [`GONE_WITHIN`] until that is nothing, and says
        /// `nothing` then, or else what it is. It ends none of it: [`Probe::end_all`] does, once the evidence is out.
        /// What can't be sorted is only counted, here and in every list since the last call, and it is as much a
        /// leftover, also if it is gone by now. A list that fails is said and made again, and if the last one failed,
        /// nothing is not what it says.
        fn left(&self, case: &Case, nothing: &str) -> Result<Left> {
            let until = Instant::now() + GONE_WITHIN;
            let mut left = Left::default();
            loop {
                match list() {
                    Ok(all) => {
                        let known = self.known.borrow();
                        left = Left::of(&all, &self.before, &known, None, std::process::id());
                    }
                    Err(e) => {
                        self.say(case, &e)?;
                        left.unlisted = true;
                    }
                }
                if left.is_empty() || Instant::now() >= until {
                    break;
                }
                thread::sleep(PAUSE);
            }
            left.unsorted = left.unsorted.max(self.unsorted.take());
            if left.is_empty() {
                self.say(case, nothing)?;
            }
            for row in left.rows() {
                self.say(case, &row)?;
            }
            Ok(left)
        }

        /// Ends what is `left`, one by one. A failure is said, and the next one is ended all the same.
        fn end_all(&self, case: &Case, left: &Left) -> Result {
            for one in &left.theirs {
                self.end(case, one, &format!("{} {}", one.pid, one.name))?;
            }
            for one in &left.others {
                self.end(case, one, &name_only(one))?;
            }
            Ok(())
        }

        /// Ends `one` by its number, if the process with that number still has the program and the beginning that were
        /// listed (C5), and looks it up again. `what` is what the log calls it.
        fn end(&self, case: &Case, one: &Process, what: &str) -> Result {
            // A list that fails is made once more.
            let there = || list().or_else(|_| list()).map(|all| one.is_in(&all));
            let said = match there() {
                Err(e) => format!("not ended, since it could not be looked up again: {e}"),
                Ok(false) => "no longer there as it was listed, so nothing was ended".into(),
                Ok(true) => {
                    let done = match system::signal("KILL", &[one.pid]) {
                        Ok(()) => "ended by its number".into(),
                        Err(e) => format!("not ended: {e}"),
                    };
                    let after = match there() {
                        Ok(true) => "and is still listed",
                        Ok(false) => "and is gone",
                        Err(_) => "and could not be looked up again",
                    };
                    format!("{done}, {after}")
                }
            };
            self.say(case, &format!("{what}: {said}"))
        }

        /// The start's output, byte for byte, escaped.
        fn print_output(&self, case: &Case, seen: &Seen) -> Result {
            let shown = &seen.output[..seen.output.len().min(PRINTED)];
            self.say(
                case,
                &format!(
                    "{} bytes of output, {}",
                    seen.output.len(),
                    if seen.whole {
                        "all of it"
                    } else {
                        "and NOT all of it"
                    }
                ),
            )?;
            for (at, piece) in pieces(shown) {
                self.say(
                    case,
                    &format!("output from byte {at}: \"{}\"", piece.escape_ascii()),
                )?;
            }
            if shown.len() < seen.output.len() {
                self.say(
                    case,
                    &format!("{} bytes more not printed", seen.output.len() - shown.len()),
                )?;
            }
            Ok(())
        }

        /// The files that the start file left in its folder `run`, with what the small ones hold.
        fn print_run_folder(&self, case: &Case) -> Result {
            let mut files: Vec<PathBuf> = fs::read_dir(self.tester.folder.join(RUN_FOLDER))
                .and_then(|entries| entries.map(|entry| entry.map(|e| e.path())).collect())
                .map_err(|e| format!("the start file's folder {RUN_FOLDER}: {e}"))?;
            files.sort();
            for file in files {
                let name = file.file_name().unwrap_or_default().to_string_lossy();
                let size = fs::metadata(&file).map_or(0, |file| file.len());
                let held = if size > SMALL {
                    format!("{size} bytes")
                } else {
                    fs::read(&file).map_or_else(
                        |e| format!("not read: {:?}", e.kind()),
                        |bytes| format!("\"{}\"", bytes.escape_ascii()),
                    )
                };
                self.say(case, &format!("{RUN_FOLDER}\\{name}: {held}"))?;
            }
            Ok(())
        }
    }

    /// Gives a question its answer, and says what that was. `first` is whether it is the start's first question.
    fn reply(answer: Answer, console: &mut PseudoConsole, first: bool) -> String {
        if let Some(keys) = answer.keys() {
            let letter = char::from(keys[0]);
            return match console.type_bytes(keys) {
                Ok(()) => format!("{letter} and Enter typed"),
                Err(e) => format!("{letter} and Enter could not be typed: {e}"),
            };
        }
        if first {
            console.close_input();
            return "the input closed".into();
        }
        "nothing, since the input was closed already".into()
    }
}

#[cfg(windows)]
pub(super) use starts::run;

#[cfg(test)]
mod tests {
    use super::*;

    /// A start that was typed its Ctrl+C, read whole, and ended with `status`, with nothing left of it.
    fn seen(output: &str, status: u32) -> Seen {
        Seen {
            typed: true,
            output: output.as_bytes().to_vec(),
            whole: true,
            status: Some(status),
            finished: Some(false),
            first: Some(Vec::new()),
            stayed: Some(Vec::new()),
            ..Seen::default()
        }
    }

    /// The start's `cmd.exe` while the probe holds it.
    fn held(pid: u32, started: u64) -> Option<Root> {
        Some(Root { pid, started })
    }

    /// The start whose name has `name` as its first word, whole: "2" is not "2-old".
    fn case(name: &str) -> &'static Case {
        const ALL: &[Case] = &CASES;
        ALL.iter()
            .find(|case| case.name.split(' ').next() == Some(name))
            .unwrap()
    }

    /// The start file as this branch has it.
    fn start_file() -> String {
        let path = crate::repo_root().join("developer-tools/alpha-package/src/start.cmd");
        std::fs::read_to_string(path).unwrap()
    }

    /// The control as it is predicted.
    const SILENT: &str = "It is running without a window, and ends when it has finished.\r\n\r\nIntuence Operating \
        System started, checked itself and finished. Its result:\r\n  Passed\r\nThe full record is in intuence.log\r\n";

    /// A start answered with N, as it is predicted.
    const ENDED: &str = "^CTerminate batch job (Y/N)? N\r\n\r\nStopped.\r\n\r\nIt had not finished. Its record, \
        intuence.log, says how far it came.\r\n";

    /// A start with that output, answered 2.1 s after Ctrl+C, over `took` milliseconds after that answer, and with the
    /// files in `run` that it is to have.
    fn answered(took: u128) -> Seen {
        Seen {
            replies: vec![Reply {
                what: "N and Enter typed".into(),
                milliseconds: 2100,
            }],
            ended_after: Some(2100 + took),
            files: Some(vec!["qemu-said.txt".into(), "status".into()]),
            ..seen(ENDED, 130)
        }
    }

    fn process(pid: u32, parent: u32, started: u64, name: &str) -> Process {
        Process {
            pid,
            parent,
            started,
            name: name.into(),
            command: format!("the command of {pid}"),
        }
    }

    fn pids(list: &[Process]) -> Vec<u32> {
        let mut pids: Vec<u32> = list.iter().map(|one| one.pid).collect();
        pids.sort_unstable();
        pids
    }

    /// C3: whatever a start or a process said, it is one line, and it begins with the probe's own words.
    #[test]
    fn every_line_begins_with_the_probe_s_own_words() {
        let line =
            line_of("start 1: \r\nxtask: package: SHA-256 0\n::error::\u{1b}[2J\u{fc}\t\"C:\\x\"");
        assert!(line.starts_with("xtask: package-test: Ctrl+C probe, start 1: "));
        assert!(line.chars().all(|c| matches!(c, ' '..='~')), "{line}");
        assert!(line.ends_with("\\u{1b}[2J\\u{fc}\\t\"C:\\x\""), "{line}");
    }

    /// Each row's words are in its line of the start file, where the log's first line says that it is, and in no other
    /// line that says something.
    #[test]
    fn the_rows_are_the_start_file_s_own_lines() {
        let file = start_file();
        for (line, words) in ROWS {
            let there: Vec<usize> = file
                .lines()
                .enumerate()
                .filter(|(_, text)| !text.starts_with("rem ") && text.contains(words))
                .map(|(at, _)| at + 1)
                .collect();
            assert_eq!(there, [line_here(line)], "{words}");
        }
        assert!(
            rows_are().ends_with(
                "in this branch's file, row 203 is line 203, row 218 is line 220, row 242 is line 244, row 277 is \
                 line 279, row 284 is line 286, row 308 is line 310, row 672 is line 682, row 681 is line 691"
            ),
            "{}",
            rows_are()
        );
        // And each row that is predicted is one of them.
        for case in &CASES {
            for one in case.predicted {
                if let Predicted::Row(line) | Predicted::NoRow(line) = one {
                    assert!(ROWS.iter().any(|(row, _)| row == line), "{line}");
                }
            }
        }
    }

    /// Each plant is made by the same step as in a start, which takes a change only where the file has its place once.
    /// It changes its own lines and nothing else.
    #[test]
    fn each_plant_changes_its_own_lines_alone() {
        let file = start_file().replace('\n', "\r\n");
        let with = |plant: Plant| {
            super::super::rewritten(&file, &plant.changes()).map(|new| new.replace("\r\n", "\n"))
        };
        let own = start_file();
        assert_eq!(with(Plant::None).unwrap(), own);
        assert_eq!(with(Plant::CannotEnd).unwrap(), own);

        // The file without the fix is this one without its eight lines, and nothing of it is left.
        let old = with(Plant::Old).unwrap();
        let fix: Vec<&str> = FIX_SETS.lines().chain(FIX_LOOK.lines()).collect();
        assert_eq!(fix.len(), 8);
        let rest: Vec<&str> = own.lines().filter(|line| !fix.contains(line)).collect();
        assert_eq!(old.lines().collect::<Vec<_>>(), rest);
        assert_eq!(own.lines().count(), rest.len() + 8);

        // The other two put their lines in the place of one.
        for (plant, from, to) in [
            (Plant::NoNumber, FIX_OPENS, NO_NUMBER_OPENS),
            (
                Plant::LateStatus,
                STATUS_WRITTEN.trim_end(),
                STATUS_LATE.trim_end(),
            ),
        ] {
            let wanted: Vec<&str> = own
                .lines()
                .flat_map(|line| {
                    if line == from {
                        to.lines()
                    } else {
                        line.lines()
                    }
                })
                .collect();
            let new = with(plant).unwrap();
            // An empty line has no lines of its own, so they are left out on both sides.
            let new: Vec<&str> = new.lines().filter(|line| !line.is_empty()).collect();
            assert_eq!(new, wanted, "{plant:?}");
        }
        // The one that takes a QEMU that runs for one without a number file leaves the mark that the probe counts.
        assert!(NO_NUMBER_OPENS.ends_with(&format!("(echo refused)>>run\\{REFUSALS_FILE}")));
        assert_eq!(refusals("refused\r\nrefused\r\n"), 2);
        assert_eq!(refusals(""), 0);
    }

    /// The plans' tables of starts, row by row.
    #[test]
    fn the_starts_are_the_plan_s() {
        use Answer::{Closed, No, NoneDue, Yes};
        use Moment::{QemuRuns, RowSaid, Waits};
        let starts: Vec<_> = CASES
            .iter()
            .map(|case| (case.name, case.moment, case.plant, case.answer))
            .collect();
        assert_eq!(
            starts,
            [
                ("C", QemuRuns, Plant::None, NoneDue),
                ("L", QemuRuns, Plant::NoNumber, NoneDue),
                ("P", Waits, Plant::None, NoneDue),
                ("2-old (N)", QemuRuns, Plant::Old, No),
                ("1 (Y)", QemuRuns, Plant::None, Yes),
                ("2 (N)", QemuRuns, Plant::None, No),
                ("3 (closed)", QemuRuns, Plant::None, Closed),
                ("4 (Y)", RowSaid, Plant::CannotEnd, Yes),
                ("5 (N)", RowSaid, Plant::CannotEnd, No),
                ("6 (closed)", RowSaid, Plant::CannotEnd, Closed),
                ("T (N, a late status)", QemuRuns, Plant::LateStatus, No),
            ]
        );
        // Ctrl+C is turned on between the two that must be silent and the positive control.
        let last = CASES
            .iter()
            .position(|case| case.name == LAST_BEFORE_CTRL_C);
        assert_eq!(last, Some(1));
        assert_eq!(Yes.keys(), Some(&b"Y\r"[..]));
        assert_eq!(No.keys(), Some(&b"N\r"[..]));
        assert_eq!((NoneDue.keys(), Closed.keys()), (None, None));
    }

    /// The plans' predictions, row by row, in the words that the log uses.
    #[test]
    fn the_predictions_are_the_plan_s() {
        let predicted: Vec<String> = CASES
            .iter()
            .map(|case| {
                let words: Vec<String> = case.predicted.iter().map(|one| one.words()).collect();
                words.join("; ")
            })
            .collect();
        let silent = "no question; no ^C; row 242; row 277; status 0";
        let stopped = "at least one question; the start ends; row 284; row 308; status 130";
        let ends = "at least one question; the start ends";
        let fixed = format!(
            "{stopped}; no row 218; no row 681; no run\\quiet; no run\\asked; no run\\ended-nothing"
        );
        assert_eq!(
            predicted,
            [
                silent,
                &format!("{silent}; at least one opening refused"),
                "at least one question",
                &format!("{ends}; row 681; more than 100 s from its first answer to its end"),
                &format!("{ends}; no row 284; no row 308"),
                &format!("{fixed}; less than 30 s from its first answer to its end"),
                ends,
                ends,
                stopped,
                ends,
                &format!(
                    "{fixed}; more than 9 s from its first answer to its end; less than 40 s from its first answer to \
                     its end"
                ),
            ]
        );
    }

    /// The positive control says that it waits, and waits after that.
    #[test]
    fn the_positive_control_says_that_it_waits() {
        let file = waits_file();
        let said = file.find(&format!("echo {WAITS_SAID}\r\n")).unwrap();
        assert!(file.find("ping.exe").unwrap() > said);
        assert!(file.is_ascii() && file.ends_with("exit /b 41\r\n"));
    }

    /// The screen is the text alone, and each place is the character's own byte in the output.
    #[test]
    fn the_screen_is_text_with_its_places() {
        let output =
            b"\x1b[?25l\x1b[2J\x1b[mab\r\n\x1b]0;C:\\cmd.exe\x07c\x01\x1b]2;t\x1b\\d\x1b[31";
        let screen = Screen::of(output);
        assert_eq!(screen.text, "abc?d");
        for (at, character) in [(0, b'a'), (1, b'b'), (2, b'c'), (3, 0x01), (4, b'd')] {
            assert_eq!(output[screen.places[at]], character);
        }
    }

    /// Every question is found with its place, also one that the console wrapped or put a sequence into.
    #[test]
    fn each_question_is_found_with_its_place() {
        let output = b"one ^CTerminate batch job (Y/N)? Y\r\nTerminate batch\r\n job \x1b[K(Y/N)? ";
        let places = Screen::of(output).places_of(QUESTION);
        assert_eq!(places, [6, 36]);
        assert!(
            places
                .iter()
                .all(|at| output[*at..].starts_with(b"Terminate"))
        );
        assert!(
            Screen::of(b"Terminate batch job")
                .places_of(QUESTION)
                .is_empty()
        );

        let mut two = seen(&String::from_utf8_lossy(output), 0);
        two.replies.push(Reply {
            what: "Y and Enter typed".into(),
            milliseconds: 2100,
        });
        assert_eq!(
            question_rows(&two),
            [
                "2 question(s)",
                "question 1 began at byte 6: Y and Enter typed, 2100 ms after Ctrl+C",
                "question 2 began at byte 36: nothing was typed for it",
            ]
        );
        let many = seen(&QUESTION.repeat(QUESTIONS_SHOWN + 3), 0);
        let rows = question_rows(&many);
        assert_eq!(rows.len(), QUESTIONS_SHOWN + 2);
        assert_eq!(rows.last().unwrap(), "3 more question(s) not shown");
    }

    /// The start file's own row has the question's words, and is no question: only what came after Ctrl+C was typed is
    /// one. The row is the start file's, word for word.
    #[test]
    fn the_start_file_s_own_row_is_no_question() {
        let row =
            "Windows may then ask you to confirm, for example \"Terminate batch job (Y/N)?\".";
        let said = format!("echo {row}\n");
        assert_eq!(start_file().matches(said.as_str()).count(), 1);

        let before = format!("{row}\r\n");
        let after = |output: &str, status: u32| Seen {
            typed_at: before.len(),
            ..seen(&format!("{before}{output}"), status)
        };
        assert_eq!(judge(case("C"), &after(SILENT, 0)).stops, []);
        assert_eq!(question_rows(&after(SILENT, 0)), ["0 question(s)"]);
        let one = after(ENDED, 130);
        let place = before.len() + ECHO.len();
        assert_eq!(
            question_rows(&one),
            [
                "1 question(s)".to_owned(),
                format!("question 1 began at byte {place}: nothing was typed for it"),
            ]
        );
        let line = summary(case("2"), &one, &judge(case("2"), &one));
        assert!(line.contains("; questions: 1, given: 0; "), "{line}");
        // In the control, a question that did come after is one all the same.
        let asked = after(&format!("{SILENT}{QUESTION}"), 0);
        assert_eq!(judge(case("C"), &asked).stops, [Stop::Control]);
        // Before Ctrl+C is typed there is none.
        let untyped = Seen {
            typed: false,
            typed_at: 0,
            ..after(ENDED, 130)
        };
        assert_eq!(question_rows(&untyped), ["0 question(s)"]);
    }

    /// The number file's coming and going, and the status file's coming, as the looks at them show it.
    #[test]
    fn the_times_are_when_each_file_first_showed() {
        let mut times = Times::default();
        for (now, number, status) in [
            (0, false, false),
            (100, true, false),
            (200, true, false),
            (300, false, false),
            (400, false, true),
            (500, false, true),
        ] {
            times.add(now, number, status);
        }
        assert_eq!(
            times.words(),
            "after its beginning, looked for each 100 ms: QEMU's number file came: at 100 ms; it went: at 300 ms; \
             run\\status came: at 400 ms"
        );
        // One that came again had not gone for good.
        times.add(600, true, true);
        assert_eq!(times.number_went, None);
        let none = Times::default().words();
        assert_eq!(none.matches("was not seen").count(), 3);
    }

    /// The pieces are the whole output in its order, none longer than a line of the log may have.
    #[test]
    fn the_pieces_are_the_whole_output() {
        let output = [b"a\nbc\r\n".to_vec(), vec![b'x'; PIECE + 5]].concat();
        let pieces = pieces(&output);
        let places: Vec<usize> = pieces.iter().map(|(at, _)| *at).collect();
        assert_eq!(places, [0, 2, 6, 6 + PIECE]);
        let all: Vec<u8> = pieces
            .iter()
            .flat_map(|(_, piece)| piece.to_vec())
            .collect();
        assert_eq!(all, output);
        assert!(super::pieces(b"").is_empty());
    }

    /// The control: silent and with its result it is no STOP, and each thing that it lacks is STOP 1.
    #[test]
    fn the_control_is_silent_and_finishes() {
        assert_eq!(judge(case("C"), &seen(SILENT, 0)).stops, []);
        let without_result = SILENT.replace("Its result:", "");
        let wrong = [
            seen(&format!("^C{SILENT}"), 0),
            seen(&format!("{SILENT}{QUESTION}"), 0),
            seen(&without_result, 0),
            seen(SILENT, 1),
            Seen {
                status: None,
                ..seen(SILENT, 0)
            },
        ];
        for one in &wrong {
            assert_eq!(judge(case("C"), one).stops, [Stop::Control], "{one:?}");
        }
        // A control that was never typed its Ctrl+C is silent for another reason, and shows nothing.
        let untyped = Seen {
            typed: false,
            ..seen(SILENT, 0)
        };
        assert_eq!(
            judge(case("C"), &untyped).stops,
            [Stop::Control, Stop::Moment]
        );
        // Nor is one whose output was not read to its end known to be silent.
        let cut = Seen {
            whole: false,
            ..seen(SILENT, 0)
        };
        assert_eq!(judge(case("C"), &cut).stops, [Stop::Control, Stop::NotRead]);
    }

    /// The positive control needs its question, in the words that the probe knows.
    #[test]
    fn the_positive_control_needs_its_question() {
        let asked = format!("{WAITS_SAID}\r\n^C{QUESTION} ");
        let open = Seen {
            status: None,
            ..seen(&asked, 0)
        };
        assert_eq!(judge(case("P"), &open).stops, []);
        assert_eq!(
            judge(case("P"), &seen(WAITS_SAID, 41)).stops,
            [Stop::Positive]
        );
        let other = seen("Batchvorgang abbrechen (Y/N)? ", 41);
        assert_eq!(
            judge(case("P"), &other).stops,
            [Stop::Positive, Stop::Unknown]
        );
    }

    /// L: the control's own marks, and one opening at least that was tried and refused. Without a count nothing was
    /// shown, whatever else held.
    #[test]
    fn a_running_qemu_is_not_taken_for_an_ended_one() {
        let with = |refused: Option<usize>, output: &str| Seen {
            refused,
            ..seen(output, 0)
        };
        assert_eq!(judge(case("L"), &with(Some(1), SILENT)).stops, []);
        for refused in [None, Some(0)] {
            let one = with(refused, SILENT);
            assert_eq!(judge(case("L"), &one).stops, [Stop::Running]);
        }
        let ended_early = with(Some(3), "It had not finished. Its record, ");
        assert_eq!(judge(case("L"), &ended_early).stops, [Stop::Running]);
    }

    /// The fix: with it, start 2 ends within seconds and without row 681, and T no sooner than its late status. Each
    /// thing that differs is STOP 11. Without it, the same start must show the fault, or it is STOP 10.
    #[test]
    fn the_fix_is_held_to_its_predictions() {
        assert_eq!(judge(case("2"), &answered(6_000)).stops, []);
        assert_eq!(judge(case("T"), &answered(16_000)).stops, []);

        let row = ROWS[7].1;
        let false_row = Seen {
            output: format!("{ENDED}{row}\r\n").into_bytes(),
            ..answered(6_000)
        };
        let error_row = Seen {
            output: format!("{ENDED}{}\r\n", ROWS[1].1).into_bytes(),
            ..answered(6_000)
        };
        let with_file = |name: &str| Seen {
            files: Some(vec![name.into()]),
            ..answered(6_000)
        };
        let wrong = [
            answered(30_000),
            false_row,
            error_row,
            with_file("quiet"),
            with_file("asked"),
            with_file("ended-nothing"),
            // Where the folder was not read, or the end was not seen, nothing is known of either.
            Seen {
                files: None,
                ..answered(6_000)
            },
            Seen {
                ended_after: None,
                ..answered(6_000)
            },
            Seen {
                status: Some(1),
                ..answered(6_000)
            },
        ];
        for one in &wrong {
            assert_eq!(judge(case("2"), one).stops, [Stop::Fix], "{one:?}");
        }
        // T that is over as soon as start 2 had no late status, and one that is not over after 40 s waited for more.
        for took in [6_000, 9_000, 40_000] {
            let judged = judge(case("T"), &answered(took));
            assert_eq!(judged.stops, [Stop::Fix], "{took}");
        }

        let old = |took: u128, output: String| Seen {
            output: output.into_bytes(),
            ..answered(took)
        };
        let fault = format!("^C{QUESTION} N\r\n{row}\r\n");
        let shown = old(140_000, fault.clone());
        assert_eq!(judge(case("2-old"), &shown).stops, []);
        for one in [old(140_000, ENDED.into()), old(100_000, fault)] {
            assert_eq!(judge(case("2-old"), &one).stops, [Stop::Old]);
        }
    }

    /// S3: what still ran 5 s after the start's `cmd.exe` had ended is a STOP on this branch's file. On the file without
    /// the fix it is named in the last line alone, and what runs beside a `cmd.exe` that did not end has not outlived it.
    #[test]
    fn what_outlived_a_start_is_a_stop() {
        let outlived = |seen: Seen| Seen {
            stayed: Some(vec![QEMU.into()]),
            ..seen
        };
        for (name, one) in [
            ("1", seen(&format!("^C{QUESTION} Y\r\n"), 1)),
            ("2", answered(6_000)),
            ("T", answered(16_000)),
        ] {
            assert_eq!(judge(case(name), &outlived(one)).stops, [Stop::Stayed]);
        }
        let row = ROWS[7].1;
        let old = Seen {
            output: format!("^C{QUESTION} N\r\n{row}\r\n").into_bytes(),
            ..answered(140_000)
        };
        assert_eq!(judge(case("2-old"), &outlived(old)).stops, []);
        let open = Seen {
            status: None,
            ..outlived(seen(&format!("^C{QUESTION} "), 0))
        };
        assert_eq!(judge(case("P"), &open).stops, []);
    }

    /// The others: each prediction is said to hold or not, and one that does not is a result and no STOP.
    #[test]
    fn a_prediction_that_does_not_hold_is_no_stop() {
        let held = |name: &str, seen: &Seen| -> Vec<bool> {
            let judged = judge(case(name), seen);
            assert_eq!(judged.stops, [], "{name}");
            judged.predicted.iter().map(|(_, held)| *held).collect()
        };
        let stopped = seen(ENDED, 130);
        assert_eq!(held("5", &stopped), [true; 5]);
        assert_eq!(held("1", &stopped), [true, true, false, false]);
        let bare = seen(&format!("^C{QUESTION} Y\r\n"), 1);
        assert_eq!(held("1", &bare), [true; 4]);
        assert_eq!(held("5", &bare), [true, true, false, false, false]);
        for name in ["3", "4", "6"] {
            assert_eq!(held(name, &bare), [true; 2]);
            assert_eq!(held(name, &seen(SILENT, 0)), [false, true]);
        }
        // Where Ctrl+C was not typed nothing is as predicted, not even what is missing.
        let untyped = Seen {
            typed: false,
            ..seen("", 1)
        };
        let judged = judge(case("1"), &untyped);
        assert!(judged.predicted.iter().all(|(_, held)| !held));
        assert_eq!(judged.stops, [Stop::Moment]);
        // Nor is anything where the probe itself failed, though what was seen until then is printed.
        let failed = Seen {
            fault: Some("a list was not made".into()),
            ..seen(ENDED, 130)
        };
        let judged = judge(case("2"), &failed);
        assert!(judged.predicted.iter().all(|(_, held)| !held));
        let line = summary(case("2"), &failed, &judged);
        assert!(line.contains("status 130; "), "{line}");
        assert!(
            line.ends_with("STOPs: none, and a fault of the probe's own"),
            "{line}"
        );
        let early = Seen {
            typed: false,
            ..failed
        };
        assert_eq!(judge(case("C"), &early).stops, []);
    }

    /// Each other STOP comes from its own fault, and those after which nothing could be read end the probe.
    #[test]
    fn each_stop_has_its_own_cause() {
        let good = || answered(6_000);
        let left = |left: Left| Seen { left, ..good() };
        let qemu = left(Left {
            theirs: vec![process(22, 21, 102, QEMU)],
            ..Left::default()
        });
        let unsorted = left(Left {
            unsorted: 1,
            ..Left::default()
        });
        // C5: where the lists failed nothing is known, and that is never "nothing runs".
        let unlisted = left(Left {
            unlisted: true,
            ..Left::default()
        });
        let words =
            "after its console was closed: what runs is not known, since it could not be listed;";
        let line = summary(case("2"), &unlisted, &judge(case("2"), &unlisted));
        assert!(line.contains(words), "{line}");
        let folder = Seen {
            folder: Some("a file".into()),
            ..good()
        };
        let cut = Seen {
            whole: false,
            ..good()
        };
        let unknown = Seen {
            output: format!("{ENDED}Really (Y/N)?").into_bytes(),
            ..good()
        };
        for (one, stop) in [
            (qemu, Stop::Left),
            (unsorted, Stop::Left),
            (unlisted, Stop::Left),
            (folder, Stop::Folder),
            (unknown, Stop::Unknown),
        ] {
            assert_eq!(judge(case("2"), &one).stops, [stop]);
        }
        // In an output that was not read whole, no row is known to be missing.
        assert_eq!(judge(case("2"), &cut).stops, [Stop::Fix, Stop::NotRead]);
        assert_eq!(judge(case("5"), &cut).stops, [Stop::NotRead]);
        let all = [
            (Stop::Control, true),
            (Stop::Call, true),
            (Stop::Positive, true),
            (Stop::Moment, false),
            (Stop::NotRead, false),
            (Stop::Left, true),
            (Stop::Folder, true),
            (Stop::Unknown, false),
            (Stop::Running, false),
            (Stop::Old, false),
            (Stop::Fix, false),
            (Stop::Stayed, false),
        ];
        for (at, (stop, ends)) in all.into_iter().enumerate() {
            assert_eq!(stop.ends_the_probe(), ends, "{stop:?}");
            assert!(stop.words().starts_with(&format!("STOP {}: ", at + 1)));
        }
    }

    /// Two runs that showed the same have the same summary, whatever the times and the places were, and whatever a slow
    /// program did: what ran as the start's `cmd.exe` had ended stands in a line beside it.
    #[test]
    fn the_summary_is_the_same_for_the_same_result() {
        let run = |padding: &str, took: u128, first: &[&str]| {
            let seen = Seen {
                output: format!("{padding}{ENDED}").into_bytes(),
                first: Some(first.iter().map(|&name| name.into()).collect()),
                stayed: Some(vec![QEMU.into()]),
                ..answered(took)
            };
            let summary = summary(case("2"), &seen, &judge(case("2"), &seen));
            (summary, beside_summary(case("2"), &seen))
        };
        let (line, beside) = run("", 5_100, &[QEMU]);
        let (same, slower) = run("\x1b[2J....", 6_950, &["PING.EXE", QEMU]);
        assert_eq!(line, same);
        assert_eq!(
            line,
            "summary, start 2 (N): Ctrl+C typed: yes; echoed: yes; questions: 1, given: 1; status 130; the kernel had \
             finished: no; rows: 284, 308; running 5 s after it ended: qemu-system-x86_64.exe; after its console was \
             closed: nothing; as predicted: 11 of 11; STOPs: 12"
        );
        let begins = "beside the summary, start 2 (N): running as its cmd.exe had ended: ";
        assert_eq!(beside, format!("{begins}{QEMU}"));
        assert_eq!(slower, format!("{begins}PING.EXE, {QEMU}"));
        // Where a list was not made, neither line says that nothing ran.
        let unlisted = Seen {
            first: None,
            stayed: None,
            ..seen(ENDED, 130)
        };
        let line = summary(case("2"), &unlisted, &judge(case("2"), &unlisted));
        assert!(
            line.contains("; running 5 s after it ended: not listed; "),
            "{line}"
        );
        assert_eq!(
            beside_summary(case("2"), &unlisted),
            format!("{begins}not listed")
        );
    }

    /// C1: whether the kernel had finished is in the summary, and where the record is not its own it was not asked.
    #[test]
    fn the_summary_says_whether_the_kernel_had_finished() {
        for (finished, said) in [
            (Some(true), "yes"),
            (Some(false), "no"),
            (None, "not asked"),
        ] {
            let one = Seen {
                finished,
                ..seen(ENDED, 130)
            };
            let line = summary(case("1"), &one, &judge(case("1"), &one));
            let words = format!("; the kernel had finished: {said}; ");
            assert!(line.contains(&words), "{line}");
        }
    }

    /// C1: the last line names each start that left something running after its `cmd.exe` had ended, though that is a
    /// result and no STOP; and "no STOP" only where every start ran without one.
    #[test]
    fn the_last_line_names_what_outlived_a_start() {
        let mut ending = Ending::default();
        ending.add(case("C"), &seen(SILENT, 0), &[]);
        assert_eq!(
            ending.line(),
            "the probe ended: every start ran, with no STOP"
        );
        let outlived = Seen {
            stayed: Some(vec!["cmd.exe".into(), QEMU.into()]),
            ..seen(ENDED, 1)
        };
        ending.add(case("1"), &outlived, &[]);
        assert!(ending.stops.is_empty());
        let running = "; STILL RUNNING 5 s after its cmd.exe had ended: start 1 (Y): cmd.exe, \
            qemu-system-x86_64.exe";
        assert_eq!(
            ending.line(),
            format!("the probe ended: every start ran, with no STOP{running}")
        );
        // What runs beside a `cmd.exe` that did not end has not outlived it.
        let open = Seen {
            status: None,
            ..outlived
        };
        ending.add(case("P"), &open, &[]);
        assert_eq!(ending.outlived.len(), 1);

        let failed = Seen {
            fault: Some("a list was not made".into()),
            ..seen(ENDED, 130)
        };
        ending.add(case("2"), &failed, &[Stop::Left]);
        ending.stop(case("3"), "not run");
        assert_eq!(
            ending.line(),
            format!(
                "the probe ended: start 2 (N): {}; start 2 (N): a fault of the probe's own; start 3 (closed): not \
                 run{running}",
                Stop::Left.words()
            )
        );
    }

    /// The list is read by its tabs; a line of another form is no process, and a beginning that is not said is 0.
    #[test]
    fn the_list_of_processes_is_read() {
        let table = "4312\t431\t639000000000000001\tcmd.exe\tcmd.exe /d /c \"a\tb\"\r\n\
            0\t0\t\tSystem Idle Process\t\r\nnot a line\r\n";
        let read = processes_in(table);
        assert_eq!(pids(&read), [0, 4312]);
        assert_eq!(read[0].started, 639_000_000_000_000_001);
        assert_eq!(read[0].command, "cmd.exe /d /c \"a\tb\"");
        assert_eq!((read[1].started, read[1].command.as_str()), (0, ""));
    }

    /// C1: a QEMU or a half of the pipe that outlives the start's `cmd.exe` is still that start's, though its parent is
    /// gone; and so is a QEMU that was never listed before. One that was there before the probe is not.
    #[test]
    fn what_outlives_its_parent_is_still_the_start_s() {
        let own = process(10, 1, 50, "xtask.exe");
        let others = process(11, 1, 40, QEMU);
        let before = [own.clone(), others.clone()];
        let root = process(20, 10, 100, "cmd.exe");
        let half = process(21, 20, 101, "cmd.exe");
        let qemu = process(22, 21, 102, QEMU);
        let all = [
            own.clone(),
            others.clone(),
            root.clone(),
            half.clone(),
            qemu.clone(),
        ];
        let known = of_the_start(&all, &before, &[], held(20, 100));
        assert_eq!(pids(&known), [20, 21, 22]);

        let counting = process(24, 21, 130, "PING.EXE");
        let late = process(23, 99, 120, QEMU);
        let all = [own, others, half, qemu, counting, late];
        assert_eq!(
            pids(&of_the_start(&all, &before, &known, None)),
            [21, 22, 23, 24]
        );
    }

    /// C5: a number that is used again is another process, by its program or by its beginning; and one whose beginning
    /// is not known is never taken for one that was listed.
    #[test]
    fn a_number_used_again_is_another_process() {
        let listed = process(20, 10, 100, "cmd.exe");
        assert!(listed.is(&listed.clone()));
        for other in [
            process(20, 10, 500, "cmd.exe"),
            process(20, 10, 100, "other.exe"),
            process(21, 10, 100, "cmd.exe"),
        ] {
            assert!(!other.is_in(std::slice::from_ref(&listed)));
            assert!(of_the_start(&[other], &[], std::slice::from_ref(&listed), None).is_empty());
        }
        let unknown = process(20, 10, 0, "cmd.exe");
        assert!(!unknown.is(&unknown.clone()));
    }

    /// A process that is older than the one with its parent's number is not beneath that one.
    #[test]
    fn a_parent_is_never_younger_than_its_child() {
        let all = [
            process(20, 10, 100, "cmd.exe"),
            process(30, 20, 99, "older.exe"),
            process(31, 20, 100, "same.exe"),
            process(32, 31, 140, "younger.exe"),
            process(33, 30, 150, "beneath-older.exe"),
        ];
        assert_eq!(
            pids(&of_the_start(&all, &[], &[], held(20, 100))),
            [20, 31, 32]
        );
    }

    /// While the probe holds the start's `cmd.exe`, its number is its own. So what it started is the start's also if it
    /// has ended and no list ever had that child; and an older process under the same parent's number is another's.
    #[test]
    fn a_child_of_the_ended_cmd_exe_is_the_start_s() {
        let all = [
            process(25, 20, 130, "PING.EXE"),
            process(26, 25, 131, "conhost.exe"),
            process(27, 20, 99, "older.exe"),
        ];
        assert_eq!(pids(&of_the_start(&all, &[], &[], held(20, 100))), [25, 26]);
        // Once the console is closed the number may be another's, and where the beginning is not known nothing is said.
        for root in [None, held(20, 0)] {
            assert!(of_the_start(&all, &[], &[], root).is_empty(), "{root:?}");
        }
    }

    /// The listing itself, with what is beneath it, is taken out.
    #[test]
    fn the_listing_is_not_in_its_own_list() {
        let all = [
            process(10, 1, 50, "xtask.exe"),
            process(40, 10, 200, "powershell.exe"),
            process(41, 40, 201, "conhost.exe"),
        ];
        assert_eq!(pids(&without(&all, 40)), [10]);
    }

    /// C2 and C3: nothing of a process that is no start's comes out: not its number, its program or its command line.
    /// Of one beneath the test's own process its program's name comes out, and nothing more.
    #[test]
    fn nothing_of_another_process_comes_out() {
        let foreign = Process {
            command: "agent.exe not-for-this-log".into(),
            ..process(4711, 1, 60, "agent.exe")
        };
        let helper = Process {
            command: "\"C:\\made-up\\helper.exe\" not-for-this-log".into(),
            ..process(4712, 10, 110, "helper.exe")
        };
        let all = [
            process(10, 1, 50, "xtask.exe"),
            process(20, 10, 100, "cmd.exe"),
            process(22, 20, 102, QEMU),
            foreign,
            helper,
        ];
        let theirs = of_the_start(&all, &[], &[], held(20, 100));
        assert_eq!(pids(&theirs), [20, 22]);
        let left = Left::of(&all, &[], &theirs, None, 10);
        assert!(!left.is_empty());
        let helper = "helper.exe (beneath the test's own process, and no start's)";
        assert_eq!(left.names(), ["cmd.exe", QEMU, helper]);
        assert_eq!(
            *left.rows().last().unwrap(),
            format!("still running: {helper}")
        );
        let printed = [rows_of(&theirs), left.rows(), left.names()].concat();
        for word in ["4711", "4712", "agent", "made-up", "not-for-this-log"] {
            assert!(!printed.iter().any(|row| row.contains(word)), "{word}");
        }
        // Its control: the start's own do come out, with their command lines.
        assert!(printed.iter().any(|row| row.contains("the command of 22")));
        assert!(Left::of(&all[..1], &[], &theirs, None, 10).is_empty());
    }

    /// One whose beginning the system does not say is beneath nothing, so it is counted where it could be the test's:
    /// its parent is one of the start's, one that was, the test's own, or one beneath that. How many there are is all
    /// that comes out of them. One with a foreign parent is not counted, and nor is Windows' own idle process, which
    /// has no beginning either: it is in every list here.
    #[test]
    fn one_without_a_beginning_is_counted() {
        let known = [process(21, 20, 101, "cmd.exe")];
        let all = [
            process(10, 1, 50, "xtask.exe"),
            process(20, 10, 100, "cmd.exe"),
            process(30, 10, 99, "conhost.exe"),
            process(90, 1, 60, "agent.exe"),
            process(91, 90, 0, "foreign.exe"),
            process(0, 0, 0, "System Idle Process"),
        ];
        let with = |one: Process, before: &[Process]| {
            Left::of(
                &[&all[..], &[one]].concat(),
                before,
                &known,
                held(20, 100),
                10,
            )
        };
        let sorted = Left::of(&all, &[], &known, held(20, 100), 10);
        assert_eq!((pids(&sorted.theirs), sorted.unsorted), (vec![20], 0));
        let words =
            "1 process(es) whose beginning the system does not say, neither named nor ended";
        for parent in [20, 21, 10, 30] {
            let left = with(process(4713, parent, 0, "hidden.exe"), &[]);
            assert_eq!(pids(&left.theirs), [20], "{parent}");
            assert_eq!(pids(&left.others), [30], "{parent}");
            assert_eq!(left.unsorted, 1, "{parent}");
            for printed in [left.names(), left.rows()] {
                assert_eq!(printed.last().unwrap(), words);
                assert!(!printed.concat().contains("hidden"));
                assert!(!printed.concat().contains("4713"));
            }
        }
        // Alone it is a leftover too, so nothing says that nothing runs.
        let alone = [all[0].clone(), process(4713, 10, 0, "hidden.exe")];
        assert!(!Left::of(&alone, &[], &[], None, 10).is_empty());

        // A QEMU is counted whatever its parent is, unless it was there before the first start.
        let qemu = |started: u64| process(4714, 90, started, QEMU);
        for (before, count) in [
            (vec![], 1),
            (vec![process(4714, 1, 40, "other.exe")], 1),
            (vec![qemu(0)], 0),
            (vec![qemu(40)], 0),
        ] {
            let left = with(qemu(0), &before);
            assert_eq!(pids(&left.theirs), [20], "{before:?}");
            assert_eq!(left.unsorted, count, "{before:?}");
        }
        // One that is known by its beginning only now may be the one that was there, so it is not taken, or ended.
        let left = with(qemu(120), &[qemu(0)]);
        assert_eq!((pids(&left.theirs), left.unsorted), (vec![20], 0));
        assert_eq!(pids(&with(qemu(120), &[qemu(40)]).theirs), [20, 4714]);
    }
}
