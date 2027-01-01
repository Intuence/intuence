//! The status that a start must end with (TASKS item 428), held against what its record and its
//! terminal show.
//!
//! The rule is the Founder session's, of 2026-12-23: **0** only where there is a whole result, and
//! it asks for no report and no new start; **130** exactly where the start file says "Stopped." and
//! there is no result, so after Control and C, Control and \, any answer but Enter at a full
//! screen's question, and the signals HUP and TERM; **1** for everything else.
//!
//! What a start came to ([`Case`]) is worked out from its record and its terminal, and only then is
//! its status looked at. So a start file that gives a wrong status is never believed, and nor is
//! one whose status is right beside a terminal that says something else: 130 without "Stopped." is
//! as wrong as "Stopped." with another status.
//!
//! A result is whole if the record has the checks' last line, and the result before it. What the
//! kernel writes after that line is no part of it. From TASKS item 444 on the typing program can begin
//! there, and how it ended can turn a good result's 0 into 1.
//!
//! No status is right for a start whose QEMU did not end when it was asked to, and that the start
//! file made quit or gave up on (TASKS item 443). This is looked at in every start, whatever its
//! test is for.

use crate::empty;
use crate::program_lines::{self, Ending, Memory, NOTICES, Program};
use crate::record::{self, EmptyRow, FailedRow, KERNEL, Last, Record, Verdict};
use crate::report::Outcome;
use crate::start::{self, Answer, Plan, Seen};
use crate::system::Reach;

/// What the start files say before the result.
const ITS_RESULT: &str = "Its result:";
/// What the start files say first where somebody told them to stop before a result.
const STOPPED: &str = "Stopped.";
/// What the start file says where QEMU ended with an error, in place of a result: before QEMU's own
/// words, or where it has none (TASKS item 443).
const QEMU_ERRORS: [&str; 2] = [
    "QEMU stopped with an error.",
    "QEMU stopped with an error, and did not say why.",
];
/// What the start file says where the kernel stopped on an error in its own code.
const ON_AN_ERROR: &str = "it stopped on an error";
/// How the kernel's own lines on such a stop begin, after [`KERNEL`]: a panic, a fault that the processor
/// raised, and a kernel that didn't start on its boot flow. The start file looks for the same three.
const STOPS: [&str; 3] = [
    record::PANIC,
    "rsp ",
    "the kernel did not start on the boot flow",
];
/// How the kernel's own line begins where it refuses to go on, after [`KERNEL`]. That is no error in its own
/// code: a computer that was too slow for its timer gets it too.
const REFUSES: &str = "boot refused: ";
/// What the start file says of a window that was closed before a result.
const CLOSED: &str = "the window closed before it came";
/// What a start file says that asks for a report or a new start, in small letters.
const REQUESTS: [&str; 3] = ["report it", "start it again", "try again"];

/// The start file's rows on the typing program, in a start with a window alone: it did not start; a fault ended it; it
/// was still running; it had not started yet; its memory, twice; and lines that the record lost at its end
/// (`docs/design/ALPHA_SCREENS.md`, "How the typing program ended").
const ROWS: [&str; 7] = [
    "The typing program FAILED: it did not start.",
    "The typing program FAILED: an error ended it.",
    "The typing program was still running when the window closed.",
    "The typing program had not started yet.",
    "The system could not show that the typing program's memory was free again.",
    "The typing program's memory could not be counted in time.",
    "The end of the record is missing some lines.",
];

/// What a start came to, each a case of the rule with the one status that it must end with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// A whole result: every check passed, or each that failed or had nothing to test is expected
    /// on this machine.
    Good,
    /// The same, and then Control and C, or Control and \.
    GoodThenLeft,
    /// Any other result: one that asks for a report, one that is cut short, or one that this tool
    /// doesn't know.
    Other,
    /// The same, and then Control and C, or Control and \.
    OtherThenLeft,
    /// The boot's last line, and no result before it.
    NoResult,
    /// The record goes on after the checks' last line with one that can't stand there, so a fault stopped the
    /// kernel. What can is the typing program's own, from TASKS item 444 on ([`program_lines::behind`]). The line is
    /// never said: a person may have typed just before it.
    WentOn,
    /// A result that asks for nothing, and then a typing program that did not start or that a fault ended.
    ProgramFailed,
    /// The same, and a typing program whose memory isn't shown to be free again.
    MemoryNotFree,
    /// The same, and the record says behind the checks' last line that lines of it were lost.
    LinesLost,
    /// The same, and the window was gone before the typing program began.
    ProgramNotYet,
    /// A result in the record, and an error of QEMU's in its place on the terminal.
    QemuError,
    /// It was told to stop before a whole result, whether or not a machine ran, and says so.
    Left,
    /// The kernel stopped on an error in its own code before any result, by its own line in the record, and
    /// the terminal tells of it. Until TASKS item 472's nine starts this was filed under the two below.
    KernelStopped,
    /// The same, after a result and before the boot's last line.
    KernelStoppedLate,
    /// The kernel refused to go on, by its own line in the record, and the terminal doesn't take that for a
    /// closed window. What the start file says instead goes by what was refused.
    KernelRefused,
    /// In a window or a full screen, the machine ended before a whole result.
    WindowGone,
    /// Without a window, the machine ended before a whole result.
    EndedEarly,
    /// The start file started no machine.
    NotStarted,
}

impl Case {
    /// Every case, in the order of the results' rows.
    pub const ALL: [Self; 18] = [
        Self::Good,
        Self::GoodThenLeft,
        Self::Other,
        Self::OtherThenLeft,
        Self::NoResult,
        Self::WentOn,
        Self::ProgramFailed,
        Self::MemoryNotFree,
        Self::LinesLost,
        Self::ProgramNotYet,
        Self::QemuError,
        Self::Left,
        Self::KernelStopped,
        Self::KernelStoppedLate,
        Self::KernelRefused,
        Self::WindowGone,
        Self::EndedEarly,
        Self::NotStarted,
    ];

    /// The one status that the rule allows here.
    #[must_use]
    pub fn status(self) -> i32 {
        match self {
            Self::Good | Self::GoodThenLeft => 0,
            Self::Left => 130,
            Self::Other
            | Self::OtherThenLeft
            | Self::NoResult
            | Self::WentOn
            | Self::ProgramFailed
            | Self::MemoryNotFree
            | Self::LinesLost
            | Self::ProgramNotYet
            | Self::QemuError
            | Self::KernelStopped
            | Self::KernelStoppedLate
            | Self::KernelRefused
            | Self::WindowGone
            | Self::EndedEarly
            | Self::NotStarted => 1,
        }
    }

    /// The case, in words.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Good => "a result that asks for nothing",
            Self::GoodThenLeft => "a result that asks for nothing, then Control and C",
            Self::Other => "any other result",
            Self::OtherThenLeft => "any other result, then Control and C",
            Self::NoResult => "finished checks without a result",
            Self::WentOn => "a record that goes on after the checks' last line",
            Self::ProgramFailed => "a typing program that did not start, or that a fault ended",
            Self::MemoryNotFree => "a typing program whose memory isn't shown to be free again",
            Self::LinesLost => "lines lost from the record behind the checks' last one",
            Self::ProgramNotYet => "a window that was gone before the typing program began",
            Self::QemuError => "an error of QEMU's in place of the result",
            Self::Left => "a start that was told to stop before a result",
            Self::KernelStopped => "a stop of the kernel's before a result",
            Self::KernelStoppedLate => {
                "a stop of the kernel's between a result and the checks' last line"
            }
            Self::KernelRefused => "a start that the kernel refused",
            Self::WindowGone => "a window that was gone before a result",
            Self::EndedEarly => "a start without a window that ended before a result",
            Self::NotStarted => "nothing was started",
        }
    }
}

/// What one start showed, as far as its status goes. The status is not among it.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    /// Whether a machine ran.
    pub machine: bool,
    /// Whether it was to have a window, or the whole screen.
    pub window: bool,
    /// Whether the start was told to stop: by Control and C, or Control and \, or by any answer but
    /// Enter at a full screen's question.
    pub left: bool,
    /// Its own record, empty where it wrote none.
    pub record: &'a Record,
    /// What it wrote to its terminal.
    pub terminal: &'a str,
}

impl<'a> Shown<'a> {
    /// What the start that `plan` made showed.
    #[must_use]
    pub fn of(plan: &Plan, seen: &'a Seen) -> Self {
        // Another word than Enter, or the end of the input, once the start file had asked.
        let refused =
            seen.answered.is_some() && matches!(plan.answer, Some(Answer::Word(_) | Answer::End));
        Self {
            // The stand-in writes QEMU's command line down. A start without it has only its record.
            machine: seen.qemu.is_some()
                || !seen.command_line.is_empty()
                || (!plan.stand_in && !seen.record.lines.is_empty()),
            window: !plan.options.iter().any(|option| option == "--headless"),
            left: seen.interrupted || refused,
            record: &seen.record,
            terminal: &seen.terminal,
        }
    }
}

/// How a start ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// By itself, with this status, or by a signal.
    Own(Option<i32>),
    /// By this tool, which ended its group: the status is not the start file's then.
    ByTool,
    /// It was given Control and C in a run where that reaches no start (T15).
    Unreached,
}

impl End {
    /// How the start ended that showed `seen`, in a run where Control and C has this `reach`.
    #[must_use]
    pub fn of(seen: &Seen, reach: &Reach) -> Self {
        if seen.ended_by_tool {
            Self::ByTool
        } else if seen.interrupted && *reach == Reach::Ignored {
            Self::Unreached
        } else {
            Self::Own(seen.status.and_then(|status| status.code()))
        }
    }
}

/// One start's status, held against the rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    /// What the start came to. `None` where that can't be said, or the status isn't its own.
    pub case: Option<Case>,
    /// Whether the status is the one that the rule asks for.
    pub outcome: Outcome,
    /// The status beside the rule, in words.
    pub words: String,
}

/// Holds the status of a start that ended as `end` says against the rule.
#[must_use]
pub fn judge(shown: &Shown<'_>, end: End) -> Judged {
    // Before how it ended: this is a failure even where this tool had to end the start as well.
    if let Some(said) = start::stayed(shown.terminal) {
        return Judged {
            case: None,
            outcome: Outcome::Failed,
            words: format!("QEMU did not end when it was asked to: {said}"),
        };
    }
    let not_run = |words: &str| Judged {
        case: None,
        outcome: Outcome::NotRun,
        words: words.to_owned(),
    };
    let status = match end {
        End::Own(status) => status,
        End::ByTool => return not_run("this tool ended the start, so its status says nothing"),
        End::Unreached => return not_run("Control and C reaches no start in this run"),
    };
    let ended = status.map_or("no status, since a signal ended it".to_owned(), |status| {
        format!("status {status}")
    });
    let case = match came_to(shown) {
        Ok(case) => case,
        Err(why) => {
            return Judged {
                case: None,
                outcome: Outcome::Failed,
                words: format!("{ended}, and no status is right: {why}"),
            };
        }
    };
    let result = match (case, whole_result(shown.record)) {
        (Case::Good | Case::GoodThenLeft | Case::Other | Case::OtherThenLeft, Some(result)) => {
            format!(": \"{result}\"")
        }
        _ => String::new(),
    };
    let (outcome, words) = if status == Some(case.status()) {
        (Outcome::Passed, format!("{ended}, as the rule asks for "))
    } else {
        (
            Outcome::Failed,
            format!("{ended}, where the rule asks for {} for ", case.status()),
        )
    };
    Judged {
        case: Some(case),
        outcome,
        words: format!("{words}{}{result}", case.words()),
    }
}

/// The whole result: the kernel's first line of one before the boot's last line.
pub(crate) fn whole_result(record: &Record) -> Option<&str> {
    let (before, _) = record.around_last()?;
    first(before, record::RESULT)
}

/// Whether `record` has a whole result, and one that asks for nothing.
pub(crate) fn is_good(record: &Record) -> bool {
    whole_result(record).is_some_and(|result| asks_for_nothing(result).is_some())
}

/// What the start came to, or why its record and its terminal can't both be right.
fn came_to(shown: &Shown<'_>) -> Result<Case, String> {
    let gave = start::says(shown.terminal, ITS_RESULT);
    let stopped = start::says(shown.terminal, STOPPED);
    let without = |case: Case| {
        if gave {
            Err(format!("its terminal gives a result for {}", case.words()))
        } else {
            Ok(case)
        }
    };
    // Without a machine, the record in the folder is another start's: B6's second start is refused
    // while the first one writes it.
    if let Some(why) = shown.record.wrong_end().filter(|_| shown.machine) {
        return Err(why);
    }
    let finished = shown.record.around_last().filter(|_| shown.machine);
    let Some((before, after)) = finished else {
        // The word and being told to stop belong together, whatever the status is. Alpha 1's
        // `start.sh` ends with 130 and no word where Control and C ends a start in a window.
        if stopped && !shown.left {
            return Err(format!(
                "its terminal says \"{STOPPED}\", and nobody told it to stop"
            ));
        }
        if shown.left && !stopped {
            return Err(format!(
                "it was told to stop, and its terminal doesn't say \"{STOPPED}\""
            ));
        }
        // Without a machine, the record in the folder is another start's, and so is a stop in it.
        let stop = kernel_stop(shown.record).filter(|_| shown.machine);
        let told = start::says(shown.terminal, ON_AN_ERROR);
        if told != stop.is_some() {
            return Err(if told {
                format!(
                    "its terminal says \"{ON_AN_ERROR}\", and its record has no such stop of the kernel's"
                )
            } else {
                "its record has a stop of the kernel's, and its terminal doesn't tell of it"
                    .to_owned()
            });
        }
        let refused =
            shown.machine && kernel(&shown.record.lines).any(|line| line.starts_with(REFUSES));
        if refused && start::says(shown.terminal, CLOSED) {
            return Err(
                "the kernel refused to go on, and its terminal takes that for a closed window"
                    .to_owned(),
            );
        }
        return without(if stopped {
            Case::Left
        } else if !shown.machine {
            Case::NotStarted
        } else if let Some(after_a_result) = stop {
            if after_a_result {
                Case::KernelStoppedLate
            } else {
                Case::KernelStopped
            }
        } else if refused {
            Case::KernelRefused
        } else if shown.window {
            Case::WindowGone
        } else {
            Case::EndedEarly
        });
    };
    if stopped {
        return Err(format!(
            "its terminal says \"{STOPPED}\", and its record has the checks' last line"
        ));
    }
    // Before TASKS item 444 nothing could follow the checks' last line but a stop.
    let empty = after.iter().all(|line| line.trim().is_empty());
    let program = match (shown.record.last, program_lines::behind(after)) {
        (Last::ChecksEnded, Ok(program)) => program,
        (Last::Halting, _) if empty => Program::Nothing,
        _ => return without(Case::WentOn),
    };
    let Some(result) = whole_result(shown.record) else {
        // The start file then gives the verdict's count in its place.
        return Ok(Case::NoResult);
    };
    if !start::says(shown.terminal, result) {
        let mut errors = QEMU_ERRORS.iter();
        return if errors.any(|error| start::says(shown.terminal, error)) {
            without(Case::QemuError)
        } else {
            Err("its record has a result that its terminal doesn't give".to_owned())
        };
    }
    if let Some(why) = wrong_row(&program, shown, before, after) {
        return Err(why);
    }
    let Some(good) = asks_for_nothing(result) else {
        return Ok(if shown.left {
            Case::OtherThenLeft
        } else {
            Case::Other
        });
    };
    if let Some(why) = against(before, good) {
        return Err(format!(
            "its result asks for nothing, and its record has {why}"
        ));
    }
    let said = shown.terminal.to_ascii_lowercase();
    let from = ITS_RESULT.to_ascii_lowercase();
    if let Some(case) = of_the_program(&program, shown, before, after) {
        // Each of them asks for a report or for a new start. Without that the status 1 would stand alone.
        let asks = REQUESTS
            .iter()
            .any(|request| start::says_after(&said, &from, request));
        return if asks {
            Ok(case)
        } else {
            Err(format!(
                "its record has {}, and its terminal asks for nothing",
                case.words()
            ))
        };
    }
    // A program that was still running as the machine ended: the start file can't know who closed the window. So it may
    // ask there, in a sentence with an "if" alone.
    let running = matches!(program, Program::Started { ending: None, .. });
    let asks = |request: &str| {
        if running {
            start::says_after_without_an_if(&said, &from, request)
        } else {
            start::says_after(&said, &from, request)
        }
    };
    if let Some(request) = REQUESTS.iter().find(|request| asks(request)) {
        return Err(format!(
            "its result asks for nothing, and its terminal then says \"{request}\""
        ));
    }
    Ok(if shown.left {
        Case::GoodThenLeft
    } else {
        Case::Good
    })
}

/// The first of [`ROWS`] that the terminal has and mustn't, or must have and hasn't. `before` and `after` are the lines
/// around the checks' last one. This holds under every result that the terminal gives.
fn wrong_row(
    program: &Program,
    shown: &Shown<'_>,
    before: &[String],
    after: &[String],
) -> Option<String> {
    let lost = after.iter().any(|line| NOTICES.contains(&line.as_str()));
    let (ending, memory, running) = match program {
        Program::Started { ending, memory } => (ending.as_ref(), *memory, ending.is_none()),
        _ => (None, None, false),
    };
    let fault = matches!(ending, Some(Ending::ByAFault(_) | Ending::ByAnUnknownFault));
    let nothing = *program == Program::Nothing && program_lines::why_not(before).is_none();
    let has_to_stand = [
        *program == Program::DidNotStart,
        fault,
        running && !shown.left,
        nothing && !lost,
        memory == Some(Memory::NotAccountedFor),
        memory == Some(Memory::NotCounted),
        lost,
    ];
    // Without a window the start file ends the machine at the checks' last line, and has none of them. Before TASKS
    // item 444 no start file had any.
    let any = shown.window && shown.record.last == Last::ChecksEnded;
    ROWS.iter().zip(has_to_stand).find_map(|(row, stands)| {
        let (stands, there) = (any && stands, start::has_row(shown.terminal, row));
        // Where lines were lost, the end of a program that ran may be one of them.
        if stands == there || (running && lost && *row == ROWS[2]) {
            return None;
        }
        Some(format!(
            "its terminal {} the row \"{row}\", and its record asks for {}",
            if there { "has" } else { "doesn't have" },
            if stands { "it" } else { "none" }
        ))
    })
}

/// The case that what stands behind the checks' last line makes of a good result, if it makes one. `before` and `after`
/// are the lines around that one.
fn of_the_program(
    program: &Program,
    shown: &Shown<'_>,
    before: &[String],
    after: &[String],
) -> Option<Case> {
    if shown.record.last == Last::Halting {
        return None;
    }
    let lost = after.iter().any(|line| NOTICES.contains(&line.as_str()));
    match program {
        Program::DidNotStart
        | Program::Started {
            ending: Some(Ending::ByAFault(_) | Ending::ByAnUnknownFault),
            ..
        } => Some(Case::ProgramFailed),
        Program::Started {
            memory: Some(Memory::NotAccountedFor | Memory::NotCounted),
            ..
        } => Some(Case::MemoryNotFree),
        _ if lost => Some(Case::LinesLost),
        // Without a window the start file itself ends the machine there. Somebody who left asked for nothing more, and
        // a program that isn't started for a reason is none that is missing.
        Program::Nothing if shown.window && !shown.left => program_lines::why_not(before)
            .is_none()
            .then_some(Case::ProgramNotYet),
        _ => None,
    }
}

/// Whether the kernel stopped on an error in its own code, by its own line ([`STOPS`]), and if it did, whether a
/// result came before that line. A program's line that looks so is not the kernel's.
fn kernel_stop(record: &Record) -> Option<bool> {
    let stop = kernel(&record.lines)
        .position(|line| STOPS.iter().any(|begins| line.starts_with(begins)))?;
    Some(
        kernel(&record.lines)
            .take(stop)
            .any(|line| line.starts_with(record::RESULT)),
    )
}

/// The kernel's lines among `lines`, each without [`KERNEL`].
fn kernel(lines: &[String]) -> impl Iterator<Item = &str> {
    lines.iter().filter_map(|line| line.strip_prefix(KERNEL))
}

/// The words after `prefix` on the first of the kernel's own lines that begins with it. What a
/// program wrote is not the kernel's word ([`record::WRITTEN`]).
fn first<'a>(lines: &'a [String], prefix: &str) -> Option<&'a str> {
    kernel(lines).find_map(|line| line.strip_prefix(prefix))
}

/// The numbers of a result that asks for nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Good {
    passed: u32,
    all: u32,
    failed: usize,
    /// Checks that had nothing to test (TASKS item 430).
    empty: usize,
}

/// The numbers of `result` if it is one of the sentences that ask for nothing, whole: "all 87
/// checks passed.", or one that counts what did not pass, all of it expected: "86 of 87 checks
/// passed. 1 FAILED, as expected here.", "… 1 had nothing to test, as expected here." and "… 1
/// FAILED and 1 had nothing to test, as expected here.". A sentence that this tool doesn't know
/// asks for something.
///
/// **Three places say which results are good, and they change in one step:** this function, the
/// start files (`'@PASSED@' | *'@EXPECTED@'`), and the kernel's `alpha_page::is_good`. The two
/// others go by how a result ends, so at once they take any new sentence that ends with "as
/// expected here." for a good one. This function wants the whole sentence, so it asks for the
/// status 1 there until it knows it. The test
/// `the_kernel_the_start_files_and_this_tool_know_the_same_good_results` fails if one of the three
/// changes alone.
fn asks_for_nothing(result: &str) -> Option<Good> {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let number = |text: &str| text.parse::<u32>().ok().filter(|_| digits(text));
    if let Some(all) = result
        .strip_prefix("all ")
        .and_then(|rest| rest.strip_suffix(" checks passed."))
    {
        let all = number(all)?;
        return Some(Good {
            passed: all,
            all,
            failed: 0,
            empty: 0,
        });
    }
    let (counts, others) = result.split_once(" checks passed. ")?;
    let (passed, all) = counts.split_once(" of ")?;
    let others = others.strip_suffix(record::AS_EXPECTED)?;
    let failed = |text: &str| number(text.strip_suffix(" FAILED")?);
    let empty = |text: &str| number(text.strip_suffix(record::HAD_NOTHING)?);
    let (failed, empty) = match others.split_once(" and ") {
        Some((one, other)) => (failed(one)?, empty(other)?),
        None => match failed(others) {
            Some(failed) => (failed, 0),
            None => (0, empty(others)?),
        },
    };
    Some(Good {
        passed: number(passed)?,
        all: number(all)?,
        failed: failed as usize,
        empty: empty as usize,
    })
}

/// What the record has before the boot's last line that no result may pass over in silence, or
/// `None`. It is read from the verdict and the rows. Last of all the numbers of the result's own
/// sentence, `good`, must be the verdict's.
fn against(before: &[String], good: Good) -> Option<String> {
    let Some(verdict) = first(before, record::VERDICT).and_then(Verdict::parse) else {
        return Some("no verdict that reads".to_owned());
    };
    if verdict.did_not_run != 0 {
        return Some(format!("{} checks that did not run", verdict.did_not_run));
    }
    if !verdict.not_measured.is_empty() {
        return Some("a check that could not be measured".to_owned());
    }
    if !verdict.not_checked.is_empty() {
        return Some("a check that could not check what it is for".to_owned());
    }
    if !verdict.adds_up() {
        return Some(
            "a verdict that doesn't name each check that failed or had nothing to test".to_owned(),
        );
    }
    if let Some(parts) = first(before, record::PARTS) {
        return Some(format!(
            "a part that did not work, or was not tested: {parts}"
        ));
    }
    let expected: Vec<&str> = kernel(before)
        .filter_map(|line| line.strip_prefix(record::FAILED_ROW))
        .map(FailedRow::parse)
        .filter(|row| row.expected)
        .map(|row| row.name)
        .collect();
    if let Some(name) = verdict
        .failed_names()
        .into_iter()
        .find(|name| !expected.contains(name))
    {
        return Some(format!(
            "a failed check without the mark that it is expected: {name}"
        ));
    }
    // Each check that had nothing to test must be on this tool's own list, with the list's reason
    // in its line (TASKS item 430). Which package it is isn't asked here: `groups` holds each
    // record against the list for its package ([`empty::problems`]).
    for name in &verdict.empty {
        let entry = match empty::allowed(name, empty::Package::BEFORE_444) {
            Ok(entry) => entry,
            Err(why) => return Some(format!("a check that no list expects: {why}")),
        };
        let reasons: Vec<Option<&str>> = kernel(before)
            .filter_map(|line| line.strip_prefix(record::EMPTY_ROW))
            .map(EmptyRow::parse)
            .filter(|row| row.name == name)
            .map(|row| row.why)
            .collect();
        if reasons != [Some(entry.words)] {
            return Some(format!(
                "a check that had nothing to test without its one reason: {name}"
            ));
        }
    }
    let its = Good {
        passed: verdict.passed,
        all: verdict.total(),
        failed: verdict.failed.len(),
        empty: verdict.empty.len(),
    };
    (good != its).then(|| "a verdict with other numbers than its result".to_owned())
}

/// Every start of a run with its status, for the rows at the run's end.
#[derive(Debug, Default)]
pub struct Statuses {
    starts: Vec<(String, Judged)>,
}

impl Statuses {
    /// Keeps what became of the start `label`.
    pub fn add(&mut self, label: &str, judged: Judged) {
        self.starts.push((label.to_owned(), judged));
    }

    /// One row for each case of the rule that a start came to: its name, how it came out, and what
    /// was seen. It is FAILED if one start's status was wrong, and names that start. After them
    /// stand the starts that fit no case, and those whose status says nothing.
    #[must_use]
    pub fn rows(&self) -> Vec<(String, Outcome, String)> {
        let of_cases = Case::ALL.into_iter().map(|case| {
            let name = format!("S, status {}, {}", case.status(), case.words());
            (name, self.which(|judged| judged.case == Some(case)))
        });
        let without = |outcome: Outcome| {
            self.which(|judged| judged.case.is_none() && judged.outcome == outcome)
        };
        let others = [
            (
                "S, a start that fits no case".to_owned(),
                without(Outcome::Failed),
            ),
            (
                "S, a start whose status says nothing".to_owned(),
                without(Outcome::NotRun),
            ),
        ];
        of_cases
            .chain(others)
            .filter(|(_, starts)| !starts.is_empty())
            .map(|(name, starts)| {
                let (outcome, words) = row(&starts);
                (name, outcome, words)
            })
            .collect()
    }

    /// The cases that no start of the run came to, in words. `None` if there is none, and in a run
    /// that made no start.
    #[must_use]
    pub fn unseen(&self) -> Option<String> {
        if self.starts.is_empty() {
            return None;
        }
        let unseen: Vec<&str> = Case::ALL
            .into_iter()
            .filter(|case| self.which(|judged| judged.case == Some(*case)).is_empty())
            .map(Case::words)
            .collect();
        (!unseen.is_empty()).then(|| {
            format!(
                "S: no start of this run came to {} of the rule's {} cases, so nothing is shown for them: {}",
                unseen.len(),
                Case::ALL.len(),
                unseen.join("; ")
            )
        })
    }

    fn which(&self, wanted: impl Fn(&Judged) -> bool) -> Vec<&(String, Judged)> {
        self.starts
            .iter()
            .filter(|(_, judged)| wanted(judged))
            .collect()
    }
}

/// The row of `starts`, which have one case or none: passed only if every one of them did.
fn row(starts: &[&(String, Judged)]) -> (Outcome, String) {
    let wrong: Vec<String> = starts
        .iter()
        .filter(|(_, judged)| judged.outcome != Outcome::Passed)
        .map(|(label, judged)| format!("{label}: {}", judged.words))
        .collect();
    if wrong.is_empty() {
        let words = match starts {
            [(label, _)] => format!("one start, {label}"),
            _ => format!("each of {} starts", starts.len()),
        };
        return (Outcome::Passed, words);
    }
    let failed = starts
        .iter()
        .any(|(_, judged)| judged.outcome == Outcome::Failed);
    let outcome = if failed {
        Outcome::Failed
    } else {
        Outcome::NotRun
    };
    let words = format!("{} of {}: {}", wrong.len(), starts.len(), wrong.join(" | "));
    (outcome, words)
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    use super::*;
    use crate::start_sh;

    const ALL_PASSED: &str = "all 87 checks passed.";
    const EXPECTED: &str = "86 of 87 checks passed. 1 FAILED, as expected here.";
    const REPORT: &str = "86 of 87 checks passed. 1 FAILED. Please report it.";
    /// After keys that kept coming while the keyboard was checked (TASKS item 429).
    const AGAIN: &str = "86 of 87 checks passed. 1 not checked. Please start it again.";

    const ALL_87: &str = "boot verdict: 87 of 87 proofs passed";
    const ONE_FAILED: &str =
        "boot verdict: degraded: 86 of 87 proofs passed; failed: speculation controls";
    const MARKED: &str = "alpha: FAILED: speculation controls (expected here). A text.";
    // TASKS item 430: a check that had nothing to test, alone and beside a failure.
    const EMPTY_EXPECTED: &str = "86 of 87 checks passed. 1 had nothing to test, as expected here.";
    const BOTH_EXPECTED: &str =
        "85 of 87 checks passed. 1 FAILED and 1 had nothing to test, as expected here.";
    const ONE_EMPTY: &str =
        "boot verdict: 86 of 87 proofs passed; nothing to test: IBPB at each change of process";
    const FAILED_AND_EMPTY: &str = "boot verdict: degraded: 85 of 87 proofs passed; nothing to test: IBPB at each change of process; failed: speculation controls";
    const GUARD: &str =
        "alpha: nothing to test: IBPB at each change of process (no such guard here)";
    const PANICKED: &str = "panic: panicked at framekernel/src/x.rs:10:5:";
    /// As the slow start of 2026-12-31 has it, in the group `timer`.
    const TIMER_REFUSED: &str =
        "boot refused: APIC timer failed; the kernel stops rather than run without it (ADR-0013)";

    /// A record of the kernel's `lines`, with the boot's last line where a line is "end".
    fn record(lines: &[&str]) -> Record {
        let lines: Vec<String> = lines
            .iter()
            .map(|line| match *line {
                "end" => record::LAST.to_owned(),
                line => format!("{KERNEL}{line}"),
            })
            .collect();
        Record::parse(lines.join("\r\n").as_bytes())
    }

    fn result(sentence: &str) -> String {
        format!("{}{sentence}", record::RESULT)
    }

    /// The record of a boot that finished with this verdict, result and other lines.
    fn finished(verdict: &str, sentence: &str, others: &[&str]) -> Record {
        let result = result(sentence);
        let mut lines = vec![verdict, result.as_str()];
        lines.extend_from_slice(others);
        lines.push("end");
        record(&lines)
    }

    /// What the start file says where it gives `words` as the result. Here and in each test below,
    /// a row that it prints as its own is taken from its source ([`start_sh::rows`]).
    fn gives(words: &str) -> String {
        gives_with(words, &[])
    }

    /// The same, with `more` rows under the result.
    fn gives_with(words: &str, more: &[&str]) -> String {
        let first = [
            "",
            "@NAME@ started, checked itself and finished. Its result:",
            "  $shown",
        ];
        let last = "The full record is in @LOG@, in this folder.";
        start_sh::rows(&[&first[..], more, &[last]].concat(), &[("$shown", words)])
    }

    /// What it says where a full screen, or a window, was left before the result.
    fn left_a_window() -> String {
        start_sh::rows(
            &[
                "",
                "Stopped.",
                "There is no result, because you left before it came.",
                "If you only wanted to leave, nothing is wrong.",
                "Had no new dot come for @QUIET_WORDS@, or had its page given way to small",
                "technical lines? Then please keep @LOG@, which says how far it",
                "came, and try again: each start is a new one.",
                "If that happens again, please report it. START-HERE.txt says how.",
            ],
            &[],
        )
    }

    /// What it says where the system stopped by itself after its checks.
    fn stopped_after() -> String {
        start_sh::rows(
            &[
                "",
                "@NAME@ finished its checks, and then it stopped by itself.",
                "That is a fault, even if every check passed.",
                "What it said last is at the end of its record, @LOG@.",
                "Please keep that file and report it. START-HERE.txt says how.",
            ],
            &[],
        )
    }

    /// What it says where the kernel refused to go on, for any check but the timer's, whose rows differ.
    fn refused() -> String {
        start_sh::rows(
            &[
                "$ended Its record,",
                "@LOG@, says what failed that it cannot go on without:",
                "$1.",
                "So it stopped. Please keep @LOG@ and report it.",
                "START-HERE.txt says how.",
            ],
            &[
                ("$ended", "It ended before @NAME@ had finished."),
                ("$1", "APIC timer"),
            ],
        )
    }

    /// What it says where the kernel stopped on an error in its own code.
    fn on_an_error() -> String {
        start_sh::rows(
            &[
                "",
                "${ended%.}: it stopped on an error",
                "in its own code. Its record, @LOG@, says:",
            ],
            &[("${ended%.}", "It ended before @NAME@ had finished")],
        ) + "  panic: panicked at framekernel/src/x.rs:10:5\n"
            + &start_sh::rows(
                &["Please keep @LOG@ and report it. START-HERE.txt says how."],
                &[],
            )
    }

    /// One row of the rule: what a start showed, the status it must end with, and the one that the
    /// start file of Alpha 1 (`5067f416`) gives there.
    struct Row {
        what: &'static str,
        machine: bool,
        window: bool,
        left: bool,
        record: Record,
        terminal: String,
        case: Case,
        wanted: i32,
        alpha_1: i32,
    }

    impl Row {
        fn shown(&self) -> Shown<'_> {
            Shown {
                machine: self.machine,
                window: self.window,
                left: self.left,
                record: &self.record,
                terminal: &self.terminal,
            }
        }
    }

    const HEADLESS: (bool, bool) = (false, false);
    const WINDOW: (bool, bool) = (true, false);
    const HEADLESS_LEFT: (bool, bool) = (false, true);
    const WINDOW_LEFT: (bool, bool) = (true, true);

    /// A start whose machine ran, in a window or not and left or not, and what each start file
    /// gives.
    fn ran(
        what: &'static str,
        (window, left): (bool, bool),
        record: Record,
        terminal: String,
        case: Case,
        (wanted, alpha_1): (i32, i32),
    ) -> Row {
        Row {
            what,
            machine: true,
            window,
            left,
            record,
            terminal,
            case,
            wanted,
            alpha_1,
        }
    }

    /// A whole result, which the terminal gives.
    fn whole(
        what: &'static str,
        how: (bool, bool),
        (verdict, sentence, others): (&str, &str, &[&str]),
        case: Case,
        statuses: (i32, i32),
    ) -> Row {
        let record = finished(verdict, sentence, others);
        ran(what, how, record, gives(sentence), case, statuses)
    }

    /// A start file that started no machine.
    fn nothing(
        what: &'static str,
        left: bool,
        says: &str,
        case: Case,
        statuses: (i32, i32),
    ) -> Row {
        let none = record(&[]);
        let mut row = ran(what, (true, left), none, says.to_owned(), case, statuses);
        row.machine = false;
        row
    }

    /// The rows of whole results: S1 to S7, S12 and S13 of QA's list for Alpha 2.
    fn whole_results() -> Vec<Row> {
        let expected: (&str, &str, &[&str]) = (ONE_FAILED, EXPECTED, &[MARKED]);
        let unexpected: (&str, &str, &[&str]) = (
            "boot verdict: degraded: 86 of 87 proofs passed; failed: display",
            REPORT,
            &["alpha: FAILED: display"],
        );
        vec![
            whole(
                "every check passed",
                HEADLESS,
                (ALL_87, ALL_PASSED, &[]),
                Case::Good,
                (0, 0),
            ),
            whole(
                "one failure, expected here, in a window",
                WINDOW,
                expected,
                Case::Good,
                (0, 0),
            ),
            ran(
                "a late timer beside a good result",
                HEADLESS,
                finished(ONE_FAILED, EXPECTED, &[MARKED, "50 came late (1 s)"]),
                gives_with(
                    EXPECTED,
                    &[
                        "  Your computer was probably busy or slow, so some checks took longer.",
                        "  That is no fault.",
                    ],
                ),
                Case::Good,
                (0, 0),
            ),
            whole(
                "one failure that nobody expected",
                HEADLESS,
                unexpected,
                Case::Other,
                (1, 0),
            ),
            whole(
                "an expected failure beside one that nobody expected",
                WINDOW,
                (
                    "boot verdict: degraded: 85 of 87 proofs passed; failed: speculation controls, display",
                    "85 of 87 checks passed. 2 FAILED (1 of them expected here). Please report it.",
                    &["alpha: FAILED: display", MARKED],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "a check that had nothing to test, as expected here",
                HEADLESS,
                (ONE_EMPTY, EMPTY_EXPECTED, &[GUARD]),
                Case::Good,
                (0, 0),
            ),
            whole(
                "the same beside a failure that is expected too",
                WINDOW,
                (FAILED_AND_EMPTY, BOTH_EXPECTED, &[MARKED, GUARD]),
                Case::Good,
                (0, 0),
            ),
            whole(
                "a check that should have had something to test",
                HEADLESS,
                (
                    "boot verdict: degraded: 86 of 87 proofs passed; nothing to test: NVMe",
                    "86 of 87 checks passed. 1 had nothing to test. Please report it.",
                    &["alpha: nothing to test: NVMe (something it needs is missing)"],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "a check not measured",
                HEADLESS,
                (
                    "boot verdict: degraded: 86 of 87 proofs passed; not measured: wait timing",
                    "86 of 87 checks passed. 1 not measured. Please report it.",
                    &["alpha: not measured: wait timing"],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "a check that could not check what it is for",
                HEADLESS,
                (
                    "boot verdict: degraded: 86 of 87 proofs passed; not checked: network card",
                    "86 of 87 checks passed. 1 not checked. Please report it.",
                    &[],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "keys that kept coming, in a window",
                WINDOW,
                (
                    "boot verdict: degraded: 86 of 87 proofs passed; not checked: keyboard",
                    AGAIN,
                    &["alpha: not checked: keyboard (keys kept coming)"],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "a part not tested, and every check passed",
                HEADLESS,
                (
                    ALL_87,
                    "all 87 checks passed, but a part was not tested. Please report it.",
                    &["alpha: did not work, or was not tested: disk"],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "checks that did not run",
                HEADLESS,
                (
                    "boot verdict: degraded: 84 of 84 proofs passed; 3 did not run",
                    "84 of 87 checks passed. 3 did not run. Please report it.",
                    &[],
                ),
                Case::Other,
                (1, 0),
            ),
            whole(
                "a sentence that is cut short",
                HEADLESS,
                (ONE_FAILED, "86 of 87 checks passed.", &[MARKED]),
                Case::Other,
                (1, 0),
            ),
            whole(
                "a sentence that nobody knows here",
                HEADLESS,
                (ALL_87, "all is well.", &[]),
                Case::Other,
                (1, 0),
            ),
            whole(
                "Control and C after a good result",
                WINDOW_LEFT,
                expected,
                Case::GoodThenLeft,
                (0, 0),
            ),
            whole(
                "Control and C after a result that asks for a report",
                HEADLESS_LEFT,
                unexpected,
                Case::OtherThenLeft,
                (1, 0),
            ),
        ]
    }

    /// The rows of starts without a whole result: S7, S9 and S11 to S13 of the same list.
    fn no_results() -> Vec<Row> {
        let good = result(EXPECTED);
        let stopped = [ONE_FAILED, &good, MARKED, "end", PANICKED];
        let begun = || record(&["begins: display"]);
        // The window closed. What comes after the first rows goes by whether it wrote a record.
        let gone = |then: &[&str]| {
            let first = [
                "",
                "There is no result, because the window closed before it came.",
                "If you closed it to leave, nothing is wrong.",
            ];
            let again = "If that happens again, please report it. START-HERE.txt says how.";
            start_sh::rows(&[&first[..], then, &[again]].concat(), &[])
        };
        let gone_begun = gone(&[
            "Did it close by itself, had no new dot come for @QUIET_WORDS@, or had its page",
            "given way to small technical lines? Then please keep @LOG@, which",
            "says how far it came, and try again: each start is a new one.",
        ]);
        let gone_begun_again = gone_begun.clone();
        vec![
            ran(
                "the last line without a result",
                HEADLESS,
                record(&[ONE_FAILED, "end"]),
                gives("86 of 87 checks passed; failed: speculation controls"),
                Case::NoResult,
                (1, 0),
            ),
            ran(
                "a panic after the checks, in a window",
                WINDOW,
                record(&stopped),
                stopped_after(),
                Case::WentOn,
                (1, 0),
            ),
            ran(
                "a panic after the checks, and Control and C",
                HEADLESS_LEFT,
                record(&stopped),
                stopped_after(),
                Case::WentOn,
                (1, 0),
            ),
            ran(
                "an error of QEMU's after a good result",
                HEADLESS,
                finished(ONE_FAILED, EXPECTED, &[MARKED]),
                start_sh::rows(&["", "QEMU stopped with an error. It said:"], &[])
                    + "an error of QEMU's own\n"
                    + &start_sh::rows(
                        &[
                            "",
                            "@NAME@ was tested with QEMU @TESTED@. Yours is $version.",
                        ],
                        &[("@TESTED@", "11.2.0"), ("$version", "9.0.4")],
                    ),
                Case::QemuError,
                (1, 1),
            ),
            ran(
                "a QEMU that ended without a word, on the last page",
                WINDOW,
                finished(ONE_FAILED, EXPECTED, &[MARKED]),
                start_sh::rows(
                    &[
                        "",
                        "QEMU stopped with an error, and did not say why.",
                        "",
                        "@NAME@ was tested with QEMU @TESTED@. Yours is $version.",
                    ],
                    &[("@TESTED@", "11.2.0"), ("$version", "11.2.0")],
                ),
                Case::QemuError,
                (1, 1),
            ),
            ran(
                "a window closed before the result",
                WINDOW,
                begun(),
                gone_begun.clone(),
                Case::WindowGone,
                (1, 0),
            ),
            ran(
                "a window closed before anything was recorded",
                WINDOW,
                record(&[]),
                gone(&[
                    "It had written no record yet. If it closed by itself, or had shown nothing",
                    "for @QUIET_WORDS@, please start it again: each start is a new one.",
                ]),
                Case::WindowGone,
                (1, 0),
            ),
            ran(
                "a window closed between the result and the boot's last line",
                WINDOW,
                record(&[ONE_FAILED, &good, MARKED]),
                gone_begun,
                Case::WindowGone,
                (1, 0),
            ),
            ran(
                "no window, and a panic before the result",
                HEADLESS,
                record(&["begins: display", PANICKED]),
                on_an_error(),
                Case::KernelStopped,
                (1, 1),
            ),
            ran(
                "a window, and a panic before the result",
                WINDOW,
                record(&["begins: display", PANICKED]),
                on_an_error(),
                Case::KernelStopped,
                (1, 0),
            ),
            ran(
                "a window, and a fault of the processor's before the result",
                WINDOW,
                record(&["begins: display", "rsp 0xffff800000001000, a fault"]),
                on_an_error(),
                Case::KernelStopped,
                (1, 0),
            ),
            ran(
                "a window, and a panic between the result and the boot's last line",
                WINDOW,
                record(&[ONE_FAILED, &good, MARKED, PANICKED]),
                on_an_error(),
                Case::KernelStoppedLate,
                (1, 0),
            ),
            ran(
                "a panic before the result, and Control and C",
                WINDOW_LEFT,
                record(&["begins: display", PANICKED]),
                start_sh::rows(&["", "Stopped."], &[]) + &on_an_error(),
                Case::Left,
                (130, 130),
            ),
            ran(
                "a window closed after a program wrote a line like a panic's",
                WINDOW,
                record(&[
                    "begins: display",
                    &format!("{}{PANICKED}", record::WRITTEN),
                    &format!("{}{TIMER_REFUSED}", record::WRITTEN),
                ]),
                gone_begun_again,
                Case::WindowGone,
                (1, 0),
            ),
            ran(
                "a window, and a refusal of the kernel's",
                WINDOW,
                record(&["begins: APIC timer", TIMER_REFUSED]),
                refused(),
                Case::KernelRefused,
                (1, 0),
            ),
            ran(
                "no window, and a refusal of the kernel's",
                HEADLESS,
                record(&["begins: APIC timer", TIMER_REFUSED]),
                refused(),
                Case::KernelRefused,
                (1, 1),
            ),
            ran(
                "no window, and an end without a reason",
                HEADLESS,
                begun(),
                start_sh::rows(
                    &[
                        "",
                        "It ended before @NAME@ had finished.",
                        "Did it end by itself, had no new dot come for @QUIET_WORDS@, or had its page given",
                        "way to small technical lines? Then please keep @LOG@, which says how",
                        "far it came, and try again: each start is a new one.",
                    ],
                    &[],
                ),
                Case::EndedEarly,
                (1, 1),
            ),
            ran(
                "Control and C before the result, on a full screen",
                WINDOW_LEFT,
                begun(),
                left_a_window(),
                Case::Left,
                (130, 130),
            ),
            ran(
                "Control and C before anything was recorded, on a full screen",
                WINDOW_LEFT,
                record(&[]),
                start_sh::rows(
                    &[
                        "",
                        "Stopped.",
                        "There is no result, because you left before it came.",
                        "If you only wanted to leave, nothing is wrong.",
                        "It had written no record yet. If it had shown nothing for @QUIET_WORDS@,",
                        "please start it again: each start is a new one.",
                        "If that happens again, please report it. START-HERE.txt says how.",
                    ],
                    &[],
                ),
                Case::Left,
                (130, 130),
            ),
            ran(
                "Control and C before the result, without a window",
                HEADLESS_LEFT,
                begun(),
                start_sh::rows(
                    &[
                        "",
                        "Stopped.",
                        "It had not finished. Its record, @LOG@, says how far it came.",
                    ],
                    &[],
                ),
                Case::Left,
                (130, 130),
            ),
            nothing(
                "Control and C, or a \"no\", at a full screen's question",
                true,
                &start_sh::rows(&["", "Stopped. @NAME@ was not started."], &[]),
                Case::Left,
                (130, 130),
            ),
            nothing(
                "refused before any machine",
                false,
                &start_sh::rows(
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
                ),
                Case::NotStarted,
                (1, 1),
            ),
            Row {
                record: finished(ONE_FAILED, EXPECTED, &[MARKED]),
                ..nothing(
                    "refused beside another start's record",
                    false,
                    &start_sh::rows(
                        &[
                            "",
                            "It is already running from this folder, as process $other.",
                            "Close its window first.",
                            "If it is not running, delete the folder run and start this again.",
                            "",
                            "@NAME@ was not started.",
                        ],
                        &[("$other", "4711")],
                    ),
                    Case::NotStarted,
                    (1, 1),
                )
            },
        ]
    }

    fn rows() -> Vec<Row> {
        whole_results().into_iter().chain(no_results()).collect()
    }

    /// The record of a package from TASKS item 444 on, with a good result. `before` are more of the kernel's lines, and
    /// `after` those behind the checks' last one: a word or more of the typing program's, or a whole line.
    fn goes_on(before: &[&str], after: &[&str]) -> Record {
        let result = result(EXPECTED);
        let whole = |line: &&str| format!("{KERNEL}{line}");
        let program = |line: &&str| match line.starts_with(KERNEL) {
            true => (*line).to_owned(),
            false => format!("{}{line}", program_lines::PROGRAM),
        };
        let lines: Vec<String> = [ONE_FAILED, &result, MARKED]
            .iter()
            .chain(before)
            .map(whole)
            .chain([record::CHECKS_ENDED.to_owned()])
            .chain(after.iter().map(program))
            .collect();
        Record::of(lines.join("\r\n").as_bytes(), Last::ChecksEnded)
    }

    /// What its start file says under the good result: the row of this number in [`ROWS`], an empty row, and then
    /// `more`. The words of `more` are those of the screens' page, "How the typing program ended".
    fn says_then(row: Option<usize>, more: &str) -> String {
        let row = row.map_or(String::new(), |at| format!("  {}\n\n", ROWS[at]));
        format!("{}\n{row}{more}", gives(EXPECTED))
    }

    const PLEASE: &str =
        "Please keep intuence-log.txt, in this folder, and report it.\nSTART-HERE.txt says how.\n";
    /// For a program that was still running.
    const IF_BY_ITSELF: &str = "If you closed the window to leave, nothing is wrong. If it closed by itself,\n\
        or the program had stopped answering, please report it.\nSTART-HERE.txt says how.\n";
    /// For one that had not started yet.
    const AGAIN_THEN: &str = "If you left at that moment, nothing is wrong.\n\
        Please start it again: each start is a new one.\n\
        If this happens twice, please keep intuence-log.txt and report it.\nSTART-HERE.txt says how.\n";
    /// For memory that could not be counted in time.
    const BUSY: &str = "That is the simulated computer's memory, and not yours.\n\
        Your computer may only have been busy. Please close other programs and start\n\
        it again: each start is a new one.\n\
        If this happens twice, please keep intuence-log.txt and report it.\nSTART-HERE.txt says how.\n";
    const FREE: &str = "all its memory is free again";

    /// The rows from TASKS item 444 on: S8, S10, S12, S14, S15, S20 and S21 of QA's list for Alpha 2. Alpha 1's start
    /// file has none of them, and each says what the rule asks for in its place.
    fn program_rows() -> Vec<Row> {
        type Lines<'a> = (&'a [&'a str], &'a [&'a str]);
        type Says = (Option<usize>, &'static str);
        let row = |what, how, (before, after): Lines<'_>, (row, more): Says, case: Case| {
            // From the list, and not from the code that is tested: 0 for a good result alone.
            let wanted = i32::from(!matches!(case, Case::Good | Case::GoodThenLeft));
            let (record, says) = (goes_on(before, after), says_then(row, more));
            ran(what, how, record, says, case, (wanted, wanted))
        };
        let none: Says = (None, "");
        let size = "alpha: typing program: not on this screen: 1920x1080";
        let ends: &[&str] = &["started", "ended by itself", FREE];
        let [fell_behind, stopped_taking] = NOTICES;
        let failed = Case::ProgramFailed;
        vec![
            row(
                "no window, so no program",
                HEADLESS,
                (&[], &[]),
                none,
                Case::Good,
            ),
            row("left with Esc", WINDOW, (&[], ends), none, Case::Good),
            row(
                "closed while it ran",
                WINDOW,
                (&[], &["started"]),
                (Some(2), IF_BY_ITSELF),
                Case::Good,
            ),
            row(
                "it gave the screen back",
                WINDOW,
                (&[], &["started", "gave the screen back"]),
                none,
                Case::Good,
            ),
            row(
                "the keys took it",
                WINDOW,
                (&[], &["started", "taken back"]),
                none,
                Case::Good,
            ),
            row(
                "the keys took it before it began",
                WINDOW,
                (&[], &["taken back"]),
                none,
                Case::Good,
            ),
            row(
                "a screen that it isn't made for",
                WINDOW,
                (&[size], &[]),
                none,
                Case::Good,
            ),
            row(
                "Control and C while it ran",
                WINDOW_LEFT,
                (&[], &["started"]),
                none,
                Case::GoodThenLeft,
            ),
            row(
                "Control and C before it began",
                WINDOW_LEFT,
                (&[], &[]),
                (Some(3), ""),
                Case::GoodThenLeft,
            ),
            row(
                "closed before it began",
                WINDOW,
                (&[], &[]),
                (Some(3), AGAIN_THEN),
                Case::ProgramNotYet,
            ),
            row(
                "it did not start",
                WINDOW,
                (&[], &["did not start"]),
                (Some(0), PLEASE),
                failed,
            ),
            row(
                "a fault",
                WINDOW,
                (&[], &["started", "ended by a fault: #PF page fault", FREE]),
                (Some(1), PLEASE),
                failed,
            ),
            row(
                "a fault of another kind",
                WINDOW,
                (&[], &["started", "ended by a fault: made up"]),
                (Some(1), PLEASE),
                failed,
            ),
            row(
                "a fault, then Control and C",
                WINDOW_LEFT,
                (&[], &["started", "ended by a fault: #PF page fault"]),
                (Some(1), PLEASE),
                failed,
            ),
            row(
                "memory not accounted for",
                WINDOW,
                (
                    &[],
                    &[
                        "started",
                        "ended by itself",
                        "its memory could not be fully accounted for",
                    ],
                ),
                (Some(4), PLEASE),
                Case::MemoryNotFree,
            ),
            row(
                "memory not counted",
                WINDOW,
                (
                    &[],
                    &[
                        "started",
                        "ended by itself",
                        "its memory could not be counted in time",
                    ],
                ),
                (Some(5), BUSY),
                Case::MemoryNotFree,
            ),
            row(
                "lines lost before the last one",
                WINDOW,
                (&[&fell_behind[KERNEL.len()..]], ends),
                none,
                Case::Good,
            ),
            row(
                "lines lost behind it",
                WINDOW,
                (&[], &["started", "ended by itself", FREE, fell_behind]),
                (Some(6), PLEASE),
                Case::LinesLost,
            ),
            row(
                "the same, while the program ran",
                WINDOW,
                (&[], &["started", stopped_taking]),
                (Some(6), PLEASE),
                Case::LinesLost,
            ),
            row(
                "the same, and no line on the program",
                WINDOW,
                (&[], &[stopped_taking]),
                (Some(6), PLEASE),
                Case::LinesLost,
            ),
            ran(
                "a stop behind the last line",
                WINDOW,
                goes_on(
                    &[],
                    &[
                        "started",
                        "intuence-kernel: panic: panicked at made-up.rs:1:1:",
                    ],
                ),
                stopped_after(),
                Case::WentOn,
                (1, 1),
            ),
        ]
    }

    #[test]
    fn what_stands_behind_the_checks_fits_its_terminal_and_its_start_file() {
        let shown = |record: &Record, terminal: &str| {
            let shown = Shown {
                machine: true,
                window: true,
                left: false,
                record,
                terminal,
            };
            judge(&shown, End::Own(Some(0))).words
        };
        // A request with no "if" beside a good ending, and no request beside a bad one.
        let ends = ["started", "ended by itself", FREE];
        for (after, row) in [(&["started"][..], Some(2)), (&ends[..], None)] {
            let words = shown(&goes_on(&[], after), &says_then(row, PLEASE));
            assert!(
                words.contains("its terminal then says \"report it\""),
                "{words}"
            );
        }
        let words = shown(&goes_on(&[], &["did not start"]), &says_then(Some(0), ""));
        assert!(words.contains("its terminal asks for nothing"), "{words}");
        // A row that is missing, and each that is there and belongs to another ending.
        let words = shown(&goes_on(&[], &["did not start"]), &says_then(None, PLEASE));
        assert!(
            words.contains(&format!("doesn't have the row \"{}\"", ROWS[0])),
            "{words}"
        );
        for (at, row) in ROWS.iter().enumerate() {
            let words = shown(&goes_on(&[], &ends), &says_then(Some(at), ""));
            assert!(
                words.contains(&format!("has the row \"{row}\""))
                    && words.contains("asks for none"),
                "{words}"
            );
        }
        // A kernel and a start file that don't fit each other.
        let good = finished(ONE_FAILED, EXPECTED, &[MARKED]);
        let wrong = Record {
            last: Last::ChecksEnded,
            ..good
        };
        let words = shown(&wrong, &gives(EXPECTED));
        assert!(
            words.contains("its record ends its checks with \"intuence-kernel: M1"),
            "{words}"
        );
        // In a package from before that item each line behind the last one is a stop.
        let before = Record {
            lines: [
                &finished(ONE_FAILED, EXPECTED, &[MARKED]).lines[..],
                &[format!("{}started", program_lines::PROGRAM)],
            ]
            .concat(),
            last: Last::Halting,
        };
        let words = shown(&before, &stopped_after());
        assert!(words.contains(Case::WentOn.words()), "{words}");
    }

    #[test]
    fn each_case_of_the_rule_has_its_one_status() {
        let all = || rows().into_iter().chain(program_rows());
        for row in all() {
            let what = row.what;
            for status in [Some(0), Some(1), Some(2), Some(130), Some(131), None] {
                let judged = judge(&row.shown(), End::Own(status));
                assert_eq!(judged.case, Some(row.case), "{what}: {}", judged.words);
                let right = status == Some(row.wanted);
                let outcome = if right {
                    Outcome::Passed
                } else {
                    Outcome::Failed
                };
                assert_eq!(judged.outcome, outcome, "{what}: {}", judged.words);
            }
        }
        // No case of the rule is without a row.
        for case in Case::ALL {
            assert!(all().any(|row| row.case == case), "{case:?}");
        }
    }

    #[test]
    fn the_start_file_has_each_phrase_that_the_rule_looks_for() {
        // Each search that takes its words by a name, in the order of the code.
        let by_name: [(&str, &[&str]); 13] = [
            ("ITS_RESULT", &[ITS_RESULT]),
            ("STOPPED", &[STOPPED]),
            ("ON_AN_ERROR", &[ON_AN_ERROR]),
            ("CLOSED", &[CLOSED]),
            // The result in the record.
            ("result", &[]),
            // One of the two is enough on a terminal, and the start file must have both.
            ("error", &QEMU_ERRORS),
            // `ITS_RESULT` again, in small letters, in each of the three searches for a request.
            ("from", &[ITS_RESULT]),
            ("request", &REQUESTS),
            ("from", &[ITS_RESULT]),
            ("request", &REQUESTS),
            ("from", &[ITS_RESULT]),
            ("request", &REQUESTS),
            // The rows on the typing program.
            ("row", &ROWS),
        ];
        for phrase in start_sh::looked_for(include_str!("status.rs"), &by_name).unwrap() {
            assert!(start_sh::has(phrase), "{phrase}");
        }
    }

    #[test]
    fn alpha_1_s_start_file_breaks_the_rule_where_it_is_known_to() {
        // It gives 0 for every result, and for every window that is gone. Where it gives 130
        // without a word, no status is right: `a_start_that_was_told_to_stop_says_so`.
        let broken: Vec<&str> = rows()
            .iter()
            .filter(|row| {
                judge(&row.shown(), End::Own(Some(row.alpha_1))).outcome == Outcome::Failed
            })
            .map(|row| row.what)
            .collect();
        assert_eq!(
            broken,
            [
                "one failure that nobody expected",
                "an expected failure beside one that nobody expected",
                "a check that should have had something to test",
                "a check not measured",
                "a check that could not check what it is for",
                "keys that kept coming, in a window",
                "a part not tested, and every check passed",
                "checks that did not run",
                "a sentence that is cut short",
                "a sentence that nobody knows here",
                "Control and C after a result that asks for a report",
                "the last line without a result",
                "a panic after the checks, in a window",
                "a panic after the checks, and Control and C",
                "a window closed before the result",
                "a window closed before anything was recorded",
                "a window closed between the result and the boot's last line",
                "a window, and a panic before the result",
                "a window, and a fault of the processor's before the result",
                "a window, and a panic between the result and the boot's last line",
                "a window closed after a program wrote a line like a panic's",
                "a window, and a refusal of the kernel's",
            ]
        );
    }

    /// Fails unless no status is right for a start in a window that nobody told to stop, for a
    /// reason that has `why`.
    fn fits_nothing(record: &Record, terminal: &str, why: &str) {
        no_status_fits(
            &Shown {
                machine: true,
                window: true,
                left: false,
                record,
                terminal,
            },
            why,
        );
    }

    /// Fails unless no status is right for this start, for a reason that has `why`.
    fn no_status_fits(shown: &Shown<'_>, why: &str) {
        for status in [Some(0), Some(1), Some(130), None] {
            let judged = judge(shown, End::Own(status));
            assert_eq!(
                (judged.case, judged.outcome),
                (None, Outcome::Failed),
                "{why}: {}",
                judged.words
            );
            assert!(judged.words.contains(why), "{why}: {}", judged.words);
        }
    }

    #[test]
    fn a_start_that_was_told_to_stop_says_so() {
        // `start.sh` of Alpha 1 says nothing, and gives 130, where Control and C ends a start in a
        // window, and where it is stopped between its first check and its machine. The first was
        // seen on a real start (TASKS item 428).
        let begun = record(&["begins: display"]);
        let empty = record(&[]);
        for (machine, window, record, terminal) in [
            (
                true,
                true,
                &begun,
                &[
                    "It is running in its own window. To leave, close that window.",
                    "If you do not see it, it may be behind other windows or on another desktop.",
                ][..],
            ),
            (
                true,
                false,
                &begun,
                &["It is running without a window, and ends when it has finished or has stopped."]
                    [..],
            ),
            (false, true, &empty, &["@NAME@, @VERSION@@SNAPSHOT@"][..]),
        ] {
            let rows = [terminal, &[""]].concat();
            let terminal = &start_sh::rows(&rows, &[("@VERSION@@SNAPSHOT@", "version 1")]);
            let mut shown = Shown {
                machine,
                window,
                left: true,
                record,
                terminal,
            };
            // By the status alone, 1 would look right here.
            let quiet = judge(&shown, End::Own(Some(1)));
            assert_eq!(
                quiet.outcome,
                Outcome::Failed,
                "with 1 and no word: {}",
                quiet.words
            );
            no_status_fits(&shown, "it was told to stop, and its terminal doesn't say");
            // With the word, it is a start like any other that was told to stop.
            let said = terminal.clone() + &start_sh::rows(&["Stopped."], &[]);
            shown.terminal = &said;
            let judged = judge(&shown, End::Own(Some(130)));
            assert_eq!(judged.case, Some(Case::Left), "{}", judged.words);
            assert_eq!(judged.outcome, Outcome::Passed, "{}", judged.words);
        }
    }

    #[test]
    fn no_status_is_right_beside_a_terminal_that_says_something_else() {
        let good = finished(ONE_FAILED, EXPECTED, &[MARKED]);
        let ended = start_sh::rows(&["", "It ended before @NAME@ had finished."], &[]);
        fits_nothing(&good, &ended, "its terminal doesn't give");
        // "Stopped." where nobody told it to stop, and beside checks that had finished: with their
        // result, and with a panic after them.
        let begun = record(&["begins: display"]);
        fits_nothing(&begun, &left_a_window(), "nobody told it to stop");
        let panicked = record(&[ONE_FAILED, &result(EXPECTED), MARKED, "end", PANICKED]);
        let stopped = start_sh::rows(&["", "Stopped."], &[]);
        for (record, terminal) in [
            (&good, stopped + &gives(EXPECTED)),
            (&panicked, left_a_window()),
        ] {
            fits_nothing(record, &terminal, "has the checks' last line");
        }
        // A result where there is none: before the checks had finished, and after a panic.
        fits_nothing(&begun, &gives(EXPECTED), "gives a result for a window");
        fits_nothing(
            &panicked,
            &gives(EXPECTED),
            "gives a result for a record that goes on",
        );
        // A stop of the kernel's belongs in both: a terminal that takes it for a closed window hides it, and
        // one that tells of a stop has none in the record.
        let early = record(&["begins: display", PANICKED]);
        let closed = start_sh::rows(
            &[
                "",
                "There is no result, because the window closed before it came.",
                "If you closed it to leave, nothing is wrong.",
            ],
            &[],
        );
        fits_nothing(&early, &closed, "its terminal doesn't tell of it");
        fits_nothing(&begun, &on_an_error(), "no such stop of the kernel's");
        // The same for a refusal of the kernel's, which is no error in its own code.
        let refusal = record(&["begins: APIC timer", TIMER_REFUSED]);
        fits_nothing(&refusal, &closed, "takes that for a closed window");
        fits_nothing(&refusal, &on_an_error(), "no such stop of the kernel's");
        // A request under a result that asks for nothing, in one row and over two.
        let report = start_sh::rows(
            &["Please keep that file and report it. START-HERE.txt says how."],
            &[],
        );
        let start_again = start_sh::rows(
            &[
                "It was started with $given MiB. The start file gives it @GIVEN_MIB@ MiB: start it again",
                "from the start file, unchanged.",
            ],
            &[("$given", "64"), ("@GIVEN_MIB@", "512")],
        );
        let try_again = start_sh::rows(
            &["Close other programs and try again: each start is a new one."],
            &[],
        );
        for request in [
            report.replace("report it", "report\n  it"),
            report,
            start_again,
            try_again,
        ] {
            let terminal = gives(EXPECTED) + &request;
            fits_nothing(&good, &terminal, "its terminal then says");
        }
        // Before the result these words are only how to start: a Mac's window has them.
        let how = [
            "To see it fill your screen, close that window and start it again,",
            "with --full-screen after start.sh.",
        ];
        let before = start_sh::rows(&how, &[]) + &gives(EXPECTED);
        let shown = Shown {
            machine: true,
            window: true,
            left: false,
            record: &good,
            terminal: &before,
        };
        assert_eq!(judge(&shown, End::Own(Some(0))).case, Some(Case::Good));
    }

    #[test]
    fn a_result_that_asks_for_nothing_is_held_against_the_record() {
        let parts = "alpha: did not work, or was not tested: disk";
        for (verdict, others, why) in [
            ("nothing", &[MARKED][..], "no verdict that reads"),
            (
                "boot verdict: degraded: 83 of 84 proofs passed; 3 did not run; failed: speculation controls",
                &[MARKED],
                "3 checks that did not run",
            ),
            (
                "boot verdict: degraded: 85 of 87 proofs passed; not measured: wait timing; failed: speculation controls",
                &[MARKED],
                "could not be measured",
            ),
            (
                "boot verdict: degraded: 85 of 87 proofs passed; not checked: network card; failed: speculation controls",
                &[MARKED],
                "could not check what it is for",
            ),
            (ONE_FAILED, &[MARKED, parts], "was not tested: disk"),
            (ONE_FAILED, &[], "expected: speculation controls"),
            (
                ONE_FAILED,
                &["alpha: FAILED: speculation controls. A text."],
                "expected: speculation controls",
            ),
            (
                "boot verdict: degraded: 85 of 87 proofs passed; failed: speculation controls, display",
                &[MARKED],
                "expected: display",
            ),
            (
                "boot verdict: degraded: 85 of 87 proofs passed; failed: speculation controls",
                &[MARKED],
                "doesn't name each check that failed",
            ),
            (
                "boot verdict: 86 of 87 proofs passed",
                &[],
                "doesn't name each check that failed",
            ),
        ] {
            fits_nothing(&finished(verdict, EXPECTED, others), &gives(EXPECTED), why);
        }
    }

    /// TASKS item 430: the same for a result that calls a check with nothing to test expected. This
    /// tool's own list must have the check and its reason, and the numbers must be the verdict's.
    #[test]
    fn a_check_with_nothing_to_test_is_held_against_the_list_and_the_verdict() {
        let numbers = "other numbers than its result";
        let other = GUARD.replace("IBPB at each change of process", "NUMA affinities");
        let reason = GUARD.replace("no such guard here", "something it needs did not work");
        for (verdict, sentence, others, why) in [
            // Not on the list, whatever its line says.
            (
                "boot verdict: 86 of 87 proofs passed; nothing to test: NUMA affinities",
                EMPTY_EXPECTED,
                &[other.as_str()][..],
                "\"NUMA affinities\" had nothing to test, and it isn't on QA's list",
            ),
            // On it, without its line, with two, and with another reason.
            (
                ONE_EMPTY,
                EMPTY_EXPECTED,
                &[],
                "without its one reason: IBPB",
            ),
            (
                ONE_EMPTY,
                EMPTY_EXPECTED,
                &[GUARD, GUARD],
                "without its one reason: IBPB",
            ),
            (
                ONE_EMPTY,
                EMPTY_EXPECTED,
                &[&reason],
                "without its one reason: IBPB",
            ),
            // Counted as passed too: by the verdict, by the result, and by both.
            (
                "boot verdict: 87 of 87 proofs passed; nothing to test: IBPB at each change of process",
                EMPTY_EXPECTED,
                &[GUARD],
                "failed or had nothing to test",
            ),
            (ONE_EMPTY, ALL_PASSED, &[GUARD], numbers),
            (
                ONE_EMPTY,
                "87 of 87 checks passed. 1 had nothing to test, as expected here.",
                &[GUARD],
                numbers,
            ),
            (ALL_87, EMPTY_EXPECTED, &[], numbers),
            // Named by the verdict, and called a failure or left out by the result.
            (ONE_EMPTY, EXPECTED, &[GUARD], numbers),
            (FAILED_AND_EMPTY, EXPECTED, &[MARKED, GUARD], numbers),
        ] {
            fits_nothing(&finished(verdict, sentence, others), &gives(sentence), why);
        }
    }

    #[test]
    fn the_result_is_the_kernels_first_before_the_boots_last_line() {
        let (asks, good) = (result(REPORT), result(EXPECTED));
        let written = format!("{}{good}", record::WRITTEN);
        let of = |lines: &[&str], terminal: &str| {
            let record = record(lines);
            let shown = Shown {
                machine: true,
                window: false,
                left: false,
                record: &record,
                terminal,
            };
            judge(&shown, End::Own(Some(1))).case
        };
        // A later one, and one that a program wrote.
        let told = gives(REPORT);
        for lines in [
            [ONE_FAILED, &asks, &good, "end"],
            [ONE_FAILED, &written, &asks, "end"],
        ] {
            assert_eq!(of(&lines, &told), Some(Case::Other), "{lines:?}");
        }
        assert_eq!(
            of(&[ONE_FAILED, &written, "end"], &told),
            Some(Case::NoResult)
        );
        // One that comes after the last line is no result, and no line may come there.
        assert_eq!(
            of(&[ONE_FAILED, "end", &good], &stopped_after()),
            Some(Case::WentOn)
        );
    }

    #[test]
    fn only_whole_sentences_of_four_forms_ask_for_nothing() {
        for (good, passed, all, failed, empty) in [
            (ALL_PASSED, 87, 87, 0, 0),
            (EXPECTED, 86, 87, 1, 0),
            ("all 1 checks passed.", 1, 1, 0, 0),
            (EMPTY_EXPECTED, 86, 87, 0, 1),
            (BOTH_EXPECTED, 85, 87, 1, 1),
            (
                "76 of 88 checks passed. 2 FAILED and 10 had nothing to test, as expected here.",
                76,
                88,
                2,
                10,
            ),
        ] {
            let numbers = Good {
                passed,
                all,
                failed,
                empty,
            };
            assert_eq!(asks_for_nothing(good), Some(numbers), "{good}");
        }
        for other in [
            "86 of 87 checks passed. 1 had nothing to test. Please report it.",
            "86 of 87 checks passed. 1 had nothing to test (expected here), but the picture FAILED. Please report it.",
            "86 of 87 checks passed. 1 had nothing to test, as expected here. Please report it.",
            "86 of 87 checks passed. One had nothing to test, as expected here.",
            "86 of 87 checks passed.  had nothing to test, as expected here.",
            "86 of 87 checks passed. 1 had nothing to test, 1 not measured, as expected here.",
            "86 of 87 checks passed, 1 had nothing to test, as expected here.",
            "85 of 87 checks passed. 1 FAILED, 1 had nothing to test, as expected here.",
            "85 of 87 checks passed. 1 had nothing to test and 1 FAILED, as expected here.",
            "85 of 87 checks passed. 1 FAILED and 1 FAILED, as expected here.",
            "85 of 87 checks passed. 1 FAILED (expected here), 1 had nothing to test (expected here). Please report it.",
            "all 87 checks passed. 1 had nothing to test, as expected here.",
            "",
            REPORT,
            AGAIN,
            "all checks passed.",
            "all  checks passed.",
            "all 87 checks passed",
            "all 87 of 87 checks passed.",
            "all 87 checks passed, but the picture FAILED. Please report it.",
            "86 of 87 checks passed.",
            "86 of all checks passed. 1 FAILED, as expected here.",
            "Most of 87 checks passed. 1 FAILED, as expected here.",
            "86 of 87 checks passed. One FAILED, as expected here.",
            "86 of 87 checks passed. FAILED, as expected here.",
            "86 of 87 checks passed. 1 FAILED, 1 not measured, as expected here.",
            "86 of 87 checks passed. 1 FAILED, as expected here. Please report it.",
            "as expected here.",
        ] {
            assert_eq!(asks_for_nothing(other), None, "{other}");
        }
    }

    /// TASKS item 430: the results that the screens' page has for it. Exactly those that say "as
    /// expected here." at their end ask for nothing.
    #[test]
    fn the_screens_pages_own_results_are_told_apart() {
        let page = file("docs/design/ALPHA_SCREENS.md");
        let (_, from) = page
            .split_once("\n### A check that had nothing to test (TASKS item 430)\n")
            .expect("the page has the section");
        let (section, _) = from.split_once("\n### ").expect("another section after it");
        let results: Vec<&str> = section
            .lines()
            .filter(|row| row.starts_with("| "))
            .filter_map(|row| row.split('`').nth(1))
            .filter(|words| words.contains(" checks passed"))
            .collect();
        assert_eq!(results.len(), 13, "{results:#?}");
        let good: Vec<&str> = results
            .iter()
            .copied()
            .filter(|result| asks_for_nothing(result).is_some())
            .collect();
        assert_eq!(good.len(), 4, "{good:#?}");
        for result in results {
            let ends = result.ends_with(record::AS_EXPECTED);
            assert_eq!(good.contains(&result), ends, "{result}");
        }
    }

    /// A file of the repository.
    fn file(path: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::read_to_string(root.join(path)).unwrap()
    }

    /// The rows of the function of `source` that begins with `begins`, without its comments.
    fn code<'a>(source: &'a str, begins: &str) -> Vec<&'a str> {
        let (_, from) = source.split_once(begins).unwrap();
        let (body, _) = from.split_once("\n}\n").unwrap();
        body.lines()
            .map(str::trim)
            .filter(|row| !row.is_empty() && !row.starts_with("//"))
            .collect()
    }

    /// The kernel writes the results, and it, the start files and this tool each say which of them
    /// are good. Where one of the three changes alone, this fails: then all three change in one
    /// step, and this test with them (TASKS items 428 and 430).
    #[test]
    fn the_kernel_the_start_files_and_this_tool_know_the_same_good_results() {
        let kernel = file("framekernel/src/alpha_page.rs");
        // Every piece of a result that the kernel can write. A new one may be a new good result.
        let writes = code(&kernel, "\nfn result(");
        let pieces: Vec<&str> = writes
            .iter()
            .flat_map(|row| row.split('"').skip(1).step_by(2))
            .collect();
        assert_eq!(
            pieces,
            [
                ", but the picture FAILED. ",
                ", but a part was not tested. ",
                "all {total} checks passed",
                ".",
                "{passed} of {total} checks passed. ",
                "",
                "{failed} FAILED",
                " (expected here)",
                " ({expected} of them expected here)",
                ", ",
                // The checks that had nothing to test (TASKS item 430).
                " and ",
                "{joined}{empty} had {NOTHING_TO_TEST}",
                " (expected here)",
                " ({} of them expected here)",
                ", ",
                "{comma}{unmeasured} {NOT_MEASURED}",
                ", ",
                "{comma}{unchecked} {NOT_CHECKED}",
                ", ",
                "{comma}{} did not run",
                ", as expected here.",
                // Before a request for a new start, and before one for a report.
                ". ",
                ". ",
            ],
            "what the kernel can write as a result"
        );
        // The two ends that ask for something come from macros, so the pieces don't say which is
        // which. Their words are held here, and this tool takes neither for good.
        for (name, words) in [
            ("report", "Please report it."),
            ("again", "Please start it again."),
        ] {
            let says = format!(
                "\nmacro_rules! {name} {{\n    () => {{\n        \"{words}\"\n    }};\n}}\n"
            );
            assert_eq!(kernel.matches(&says).count(), 1, "the words of {name}!");
            for result in [
                format!("86 of 87 checks passed. 1 not checked. {words}"),
                format!("86 of 87 checks passed. 1 FAILED, as expected here. {words}"),
                format!("all 87 checks passed. {words}"),
                format!("86 of 87 checks passed. 1 had nothing to test. {words}"),
                format!("86 of 87 checks passed. 1 had nothing to test, as expected here. {words}"),
            ] {
                assert_eq!(asks_for_nothing(&result), None, "{result}");
            }
        }
        // What stands in the place of {NOTHING_TO_TEST}, which this tool has in one piece.
        let named = "\npub const NOTHING_TO_TEST: &str = \"nothing to test\";\n";
        assert!(file("framekernel/src/bootproof.rs").contains(named));
        assert_eq!(record::HAD_NOTHING, " had nothing to test");
        // What the kernel takes for good.
        assert!(kernel.contains("\npub const EXPECTED: &str = \"as expected here.\";\n"));
        assert_eq!(
            code(&kernel, "\npub fn is_good(result: &str) -> bool {"),
            [
                "let all = result.strip_prefix(\"all \");",
                "result.ends_with(EXPECTED) || all.is_some_and(|rest| rest.ends_with(\" checks passed.\"))",
            ],
            "what the kernel takes for good"
        );
        // What the start files take for good. `xtask` gives them both sentences from the kernel.
        let decides = |path: &str| -> Vec<String> {
            file(path)
                .lines()
                .map(str::trim)
                .filter(|row| row.contains("@PASSED@") || row.contains("@EXPECTED@"))
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(
            decides("developer-tools/alpha-package/src/start.sh"),
            ["'@PASSED@' | *'@EXPECTED@')"]
        );
        assert_eq!(
            decides("developer-tools/alpha-package/src/start.cmd"),
            [
                "if \"!result:*@EXPECTED@=!\"==\"\" goto late",
                "if not \"!result:~@RESULT_LENGTH@!\"==\"@PASSED@\" goto told",
            ]
        );
        // What this tool takes for good: the kernel's own, and not its two others that begin like
        // the one where every check passed.
        let every = |end: &str| format!("{}{end}", pieces[2].replace("{total}", "87"));
        assert!(asks_for_nothing(&every(pieces[3])).is_some());
        for end in [pieces[0], pieces[1]] {
            let result = every(end) + "Please report it.";
            assert_eq!(asks_for_nothing(&result), None, "{result}");
        }
        // The same made of the pieces for what did not pass: all of it expected, or one of the
        // brackets behind a number, which stand only where the result asks for something.
        let some = pieces[4].replace("{passed}", "80").replace("{total}", "87");
        let failed = pieces[6].replace("{failed}", "2");
        let empty = pieces[11]
            .replace("{empty}", "5")
            .replace("{NOTHING_TO_TEST}", "nothing to test");
        let alone = empty.replace("{joined}", "");
        let both = failed.clone() + &empty.replace("{joined}", pieces[10]);
        let end = pieces[20];
        assert_eq!(end, record::AS_EXPECTED);
        for did_not in [&failed, &alone, &both] {
            let result = format!("{some}{did_not}{end}");
            assert!(asks_for_nothing(&result).is_some(), "{result}");
            for bracket in [pieces[12].to_owned(), pieces[13].replace("{}", "1")] {
                let result = format!("{some}{did_not}{bracket}{end}");
                assert_eq!(asks_for_nothing(&result), None, "{result}");
            }
        }
        // The last pages that the kernel's own tests hold it to. A result longer than its row goes
        // on in the next one, under its first letter.
        for (page, good) in [("last", true), ("last-kvm", true), ("last-report", false)] {
            let page = file(&format!("framekernel/src/alpha_page/{page}.txt"));
            let (_, from) = page
                .split_once("  RESULT: ")
                .expect("a last page has its result");
            let (result, _) = from.split_once("\n\n").expect("an empty row after it");
            let result = result.replace("\n          ", " ");
            assert_eq!(asks_for_nothing(&result).is_some(), good, "{result}");
        }
    }

    /// The row under "Its result:" is `$shown`, so its text doesn't say where its words come from
    /// (TASKS item 429). This holds that they are the record's result, or else the verdict's count.
    #[test]
    fn start_sh_shows_the_records_result_or_else_the_verdict() {
        let source = file("developer-tools/alpha-package/src/start.sh");
        let taken = |line: &str| {
            let is_it = |row: &&str| row.trim() == line;
            source.lines().filter(is_it).count()
        };
        assert_eq!(taken("shown=${result:-$verdict}"), 1);
        assert_eq!(taken("result=$(said_before '@RESULT@')"), 1);
        assert_eq!(
            taken("verdict=$(said_before '@VERDICT@' | sed 's/ proofs / checks /')"),
            1
        );
    }

    #[test]
    fn a_start_whose_qemu_did_not_end_when_asked_has_failed() {
        // TASKS item 443: this tool had to end such a start before, and its test failed. The start
        // file ends it now, with a result and a status that would be right.
        let mut statuses = Statuses::default();
        for (stayed, sentence) in start_sh::qemu_stayed()
            .iter()
            .zip(["QEMU did not quit when asked", "QEMU may still be running"])
        {
            for row in rows() {
                let what = row.what;
                let right = End::Own(Some(row.wanted));
                assert_eq!(
                    judge(&row.shown(), right).outcome,
                    Outcome::Passed,
                    "{what}"
                );
                let terminal = format!("{stayed}{}", row.terminal);
                let shown = Shown {
                    terminal: &terminal,
                    ..row.shown()
                };
                for end in [right, End::ByTool, End::Unreached] {
                    let judged = judge(&shown, end);
                    assert_eq!(
                        (judged.case, judged.outcome),
                        (None, Outcome::Failed),
                        "{sentence}: {what}: {}",
                        judged.words
                    );
                    let why = "QEMU did not end when it was asked to: its start file said";
                    let begins = format!("{why} \"{sentence}");
                    assert!(judged.words.starts_with(&begins), "{}", judged.words);
                }
            }
            // A good start with it, handed over as the run hands over each start.
            let seen = Seen {
                status: Some(ExitStatus::from_raw(0)),
                qemu: Some(4711),
                record: finished(ALL_87, ALL_PASSED, &[]),
                terminal: format!("{stayed}{}", gives(ALL_PASSED)),
                ..Seen::default()
            };
            let end = End::of(&seen, &Reach::Reaches);
            statuses.add("g3", judge(&Shown::of(&Plan::headless(), &seen), end));
        }
        let rows = statuses.rows();
        let [(name, outcome, words)] = rows.as_slice() else {
            panic!("{rows:?}");
        };
        assert_eq!(
            (name.as_str(), *outcome),
            ("S, a start that fits no case", Outcome::Failed)
        );
        assert!(words.starts_with("2 of 2: g3: QEMU did not end"), "{words}");
    }

    #[test]
    fn a_status_that_is_not_the_start_files_own_is_not_judged() {
        for row in rows() {
            for end in [End::ByTool, End::Unreached] {
                let judged = judge(&row.shown(), end);
                assert_eq!(
                    (judged.case, judged.outcome),
                    (None, Outcome::NotRun),
                    "{}",
                    row.what
                );
            }
        }
    }

    #[test]
    fn a_start_is_read_as_the_tool_made_and_saw_it() {
        let seen = |interrupted, ended_by_tool, raw| Seen {
            status: Some(ExitStatus::from_raw(raw)),
            interrupted,
            ended_by_tool,
            ..Seen::default()
        };
        // A raw status has the exit code in its second byte, and a signal in its first.
        let own = |code: i32| code << 8;
        let of = |seen: &Seen, reach: &Reach| End::of(seen, reach);
        assert_eq!(
            of(&seen(false, false, own(1)), &Reach::Reaches),
            End::Own(Some(1))
        );
        assert_eq!(of(&seen(false, false, 2), &Reach::Reaches), End::Own(None));
        assert_eq!(of(&seen(true, true, own(0)), &Reach::Reaches), End::ByTool);
        assert_eq!(
            of(&seen(true, false, own(130)), &Reach::Reaches),
            End::Own(Some(130))
        );
        assert_eq!(
            of(&seen(true, false, own(0)), &Reach::Ignored),
            End::Unreached
        );
        assert_eq!(
            of(&seen(false, false, own(0)), &Reach::Ignored),
            End::Own(Some(0))
        );

        let none = Seen::default();
        let shown = Shown::of(&Plan::headless(), &none);
        assert!(!shown.machine && !shown.window && !shown.left);
        let with_qemu = Seen {
            qemu: Some(4711),
            interrupted: true,
            ..Seen::default()
        };
        let shown = Shown::of(&Plan::off_screen(), &with_qemu);
        assert!(shown.machine && shown.window && shown.left);
        // Each answer at a full screen's question but Enter tells it to stop, once it was given.
        for (answer, told) in [
            (Answer::Enter, false),
            (Answer::Word("no".to_owned()), true),
            (Answer::End, true),
        ] {
            let mut plan = Plan::off_screen();
            plan.answer = Some(answer);
            let asked = Seen {
                answered: Some(std::time::Duration::from_secs(1)),
                ..Seen::default()
            };
            assert_eq!(Shown::of(&plan, &asked).left, told, "{:?}", plan.answer);
            assert!(!Shown::of(&plan, &none).left, "it was never asked");
        }
        // QEMU was gone before its number was read.
        let quick = Seen {
            command_line: vec!["-machine".to_owned()],
            ..Seen::default()
        };
        assert!(Shown::of(&Plan::headless(), &quick).machine);
        // A record alone shows a machine only where the stand-in, which writes both down, is not
        // there: else it is another start's.
        let recorded = Seen {
            record: record(&["begins: display"]),
            ..Seen::default()
        };
        let mut plan = Plan::headless();
        assert!(!Shown::of(&plan, &recorded).machine);
        plan.stand_in = false;
        assert!(Shown::of(&plan, &recorded).machine);
    }

    #[test]
    fn the_runs_rows_name_each_start_that_is_wrong() {
        let mut statuses = Statuses::default();
        // A run that made no start has nothing to say of any.
        assert!(statuses.rows().is_empty() && statuses.unseen().is_none());
        let all = rows();
        let row = |what: &str| all.iter().find(|row| row.what == what).unwrap();
        let mut keep = |label: &str, what: &str, end| {
            statuses.add(label, judge(&row(what).shown(), end));
        };
        keep("a5", "every check passed", End::Own(Some(0)));
        keep("start-1", "every check passed", End::Own(Some(0)));
        let untested = "a part not tested, and every check passed";
        keep("e1", untested, End::Own(Some(1)));
        keep("e2", untested, End::Own(Some(0)));
        keep("b2", "refused before any machine", End::Own(Some(1)));
        keep("e7", "a window closed before the result", End::ByTool);
        let good = finished(ONE_FAILED, EXPECTED, &[MARKED]);
        let odd = Shown {
            machine: true,
            window: true,
            left: false,
            record: &good,
            terminal: "",
        };
        statuses.add("odd", judge(&odd, End::Own(Some(0))));
        let seen: Vec<(String, Outcome, String)> = statuses.rows();
        let names: Vec<(&str, Outcome)> = seen
            .iter()
            .map(|(name, outcome, _)| (name.as_str(), *outcome))
            .collect();
        assert_eq!(
            names,
            [
                (
                    "S, status 0, a result that asks for nothing",
                    Outcome::Passed
                ),
                ("S, status 1, any other result", Outcome::Failed),
                ("S, status 1, nothing was started", Outcome::Passed),
                ("S, a start that fits no case", Outcome::Failed),
                ("S, a start whose status says nothing", Outcome::NotRun),
            ]
        );
        assert_eq!(
            [&seen[0].2, &seen[1].2, &seen[2].2],
            [
                "each of 2 starts",
                "1 of 2: e2: status 0, where the rule asks for 1 for any other result: \"all 87 checks passed, but a part was not tested. Please report it.\"",
                "one start, b2",
            ]
        );
        let begins = |at: usize, words: &str| assert!(seen[at].2.starts_with(words), "{seen:?}");
        begins(3, "1 of 1: odd: status 0, and no status is right:");
        begins(4, "1 of 1: e7: this tool ended the start");
        let unseen = statuses.unseen().unwrap();
        assert!(unseen.contains("no start of this run came to 15 of the rule's 18 cases"));
        assert!(unseen.contains("told to stop before a result"));
        assert!(!unseen.contains("nothing was started"));
    }
}
