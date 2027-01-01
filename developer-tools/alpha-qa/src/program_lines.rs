//! What a record says of the typing program, and of lines that it lost (TASKS items 425 and 444).
//!
//! **Behind the checks' last line only the program's own lines can stand:** that it started or did not, how it ended,
//! and what became of its memory. Each is whole, comes once at most, and has its place. Any other line there is a stop
//! of the kernel's. **The words are this tool's own list.** They come from the answers that QA got, and not from the
//! kernel or the start files, so that a changed word is told.
//!
//! **Two notices of the console's say that lines were lost.** Either can stand between any two lines, and even inside
//! a long one. A notice is no stop, and no line of the program's. But nothing can be shown from a record with a hole:
//! a line that isn't there may be one of those that were lost.
//!
//! What stands behind the last line is never quoted, since a person may have typed just before it. Its place is named.

use std::time::Duration;

use crate::record::Record;
use crate::report::Outcome;

/// How each line on the program begins.
pub const PROGRAM: &str = "intuence-kernel: alpha: typing program: ";
/// The whole line that says that it started.
pub const STARTED_LINE: &str = "intuence-kernel: alpha: typing program: started";

const STARTED: &str = "started";
const DID_NOT_START: &str = "did not start";
const BY_ITSELF: &str = "ended by itself";
const BY_A_FAULT: &str = "ended by a fault: ";
const GAVE_BACK: &str = "gave the screen back";
const TAKEN_BACK: &str = "taken back";

/// Before the checks' last line: why the program isn't started. The third such line is [`NOT_ON_THIS_SCREEN`].
const NOT_STARTED: [&str; 2] = [
    "not started, because its check did not pass",
    "not started, because a check that it rests on did not pass",
];
/// The same, with the screen's size behind it, such as "1920x1080".
pub const NOT_ON_THIS_SCREEN: &str = "not on this screen: ";

/// How long a start of this tool's own waits for the line on the program's memory. The kernel's own waits can take
/// about 150 s together, by its constants, and less than two seconds in a kernel that is right.
pub const MEMORY_WITHIN: Duration = Duration::from_secs(180);

/// Every kind of fault that can stand behind [`BY_A_FAULT`], whole. No address and no number follows it.
pub const KINDS: [&str; 18] = [
    "#DE divide error",
    "#DB debug",
    "#BP breakpoint",
    "#UD invalid opcode",
    "#NM device not available",
    "#NP segment not present",
    "#SS stack-segment fault",
    "#GP general protection",
    "#PF page fault",
    "#MF x87 floating-point error",
    "#AC alignment check",
    "#XM SIMD floating-point exception",
    "#CP control protection",
    "another exception",
    "a refused system call",
    "a page of its file that does not match its hash",
    "an error of its own",
    LOST_SIGHT,
];
/// The one kind after which nobody can say anything of the program's memory.
const LOST_SIGHT: &str = "the kernel lost sight of it";

/// The console's two notices, each a whole line, with none of the program's words before it.
pub const NOTICES: [&str; 2] = [
    "intuence-kernel: console: some lines were lost here: the UART fell behind",
    "intuence-kernel: console: the loader's UART stopped taking bytes; serial output there off",
];

/// How the program ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ending {
    /// By itself, as after Esc.
    ByItself,
    /// By a fault of this kind, one of [`KINDS`].
    ByAFault(&'static str),
    /// By a fault whose kind this tool doesn't know.
    ByAnUnknownFault,
    /// It gave the screen back before it had ended.
    GaveBack,
    /// The keys took the screen away from it.
    TakenBack,
}

impl Ending {
    /// Whether the record has to say behind it what became of the program's memory.
    fn tells_of_memory(&self) -> bool {
        match self {
            Self::ByItself | Self::ByAnUnknownFault => true,
            Self::ByAFault(kind) => *kind != LOST_SIGHT,
            Self::GaveBack | Self::TakenBack => false,
        }
    }
}

/// What became of its memory after it had ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Memory {
    /// All of it is free again. That doesn't say that it was emptied.
    Free,
    /// Not all of it could be accounted for.
    NotAccountedFor,
    /// It could not be counted in time.
    NotCounted,
}

impl Memory {
    const ALL: [(&'static str, Self); 3] = [
        ("all its memory is free again", Self::Free),
        (
            "its memory could not be fully accounted for",
            Self::NotAccountedFor,
        ),
        ("its memory could not be counted in time", Self::NotCounted),
    ];
}

/// What stands behind the checks' last line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Program {
    /// Nothing on the program.
    Nothing,
    /// It did not start.
    DidNotStart,
    /// The screen was taken back before its first instruction.
    TakenBackBeforeItBegan,
    /// It started.
    Started {
        /// How it ended, or `None` where it was still running.
        ending: Option<Ending>,
        /// What the record says of its memory behind that.
        memory: Option<Memory>,
    },
}

/// Reads the lines behind the checks' last one. Empty lines and the two [`NOTICES`] are left out first. `Err` names
/// the first line that can't stand there, by its place, so the kernel stopped.
pub fn behind(after: &[String]) -> Result<Program, String> {
    let mut lines = (1..)
        .zip(after)
        .filter(|(_, line)| !line.trim().is_empty() && !NOTICES.contains(&line.as_str()))
        .map(|(place, line)| (place, line.strip_prefix(PROGRAM)))
        .peekable();
    let read = match lines.next() {
        None => Program::Nothing,
        Some((_, Some(DID_NOT_START))) => Program::DidNotStart,
        Some((_, Some(TAKEN_BACK))) => Program::TakenBackBeforeItBegan,
        Some((_, Some(STARTED))) => {
            let ending = lines.next_if(|(_, line)| ending(*line).is_some());
            let ending = ending.and_then(|(_, line)| self::ending(line));
            let may_tell = ending.as_ref().is_some_and(Ending::tells_of_memory);
            let memory = lines
                .next_if(|(_, line)| may_tell && memory(*line).is_some())
                .and_then(|(_, line)| self::memory(line));
            Program::Started { ending, memory }
        }
        Some((place, _)) => return Err(cannot_stand(place)),
    };
    match lines.next() {
        None => Ok(read),
        Some((place, _)) => Err(cannot_stand(place)),
    }
}

fn cannot_stand(place: usize) -> String {
    format!("line {place} behind the checks' last one is none that can stand there")
}

/// The ending that `line` tells, given without [`PROGRAM`].
fn ending(line: Option<&str>) -> Option<Ending> {
    match line? {
        BY_ITSELF => Some(Ending::ByItself),
        GAVE_BACK => Some(Ending::GaveBack),
        TAKEN_BACK => Some(Ending::TakenBack),
        other => {
            let kind = other.strip_prefix(BY_A_FAULT)?;
            Some(
                KINDS
                    .iter()
                    .find(|known| **known == kind)
                    .map_or(Ending::ByAnUnknownFault, |known| Ending::ByAFault(known)),
            )
        }
    }
}

/// What `line`, given without [`PROGRAM`], says of the program's memory.
fn memory(line: Option<&str>) -> Option<Memory> {
    let line = line?;
    Memory::ALL
        .iter()
        .find(|(words, _)| *words == line)
        .map(|(_, memory)| *memory)
}

/// The line before the checks' last one that says why the program isn't started, without [`PROGRAM`]. `before` are the
/// record's lines up to there.
#[must_use]
pub fn why_not(before: &[String]) -> Option<&str> {
    let is_size = |text: &str| {
        let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        text.split_once('x')
            .is_some_and(|(width, height)| digits(width) && digits(height))
    };
    before
        .iter()
        .filter_map(|line| line.strip_prefix(PROGRAM))
        .find(|words| {
            NOT_STARTED.contains(words)
                || words.strip_prefix(NOT_ON_THIS_SCREEN).is_some_and(is_size)
        })
}

/// Whether the program doesn't come in the start with this record, or didn't get as far as a page of its own.
#[must_use]
pub fn stays_away(record: &Record) -> bool {
    let Some((before, after)) = record.around_last() else {
        return false;
    };
    let never_began = matches!(
        behind(after),
        Ok(Program::DidNotStart | Program::TakenBackBeforeItBegan)
    );
    never_began || why_not(before).is_some()
}

/// Whether the record still owes the line on the program's memory: the program has ended, and the line isn't there.
#[must_use]
pub fn owes_memory(record: &Record) -> bool {
    let read = record.around_last().map(|(_, after)| behind(after));
    matches!(
        read,
        Some(Ok(Program::Started { ending: Some(ending), memory: None })) if ending.tells_of_memory()
    )
}

/// What a start of this tool's own says of the program's memory (K22), stricter than the start file is with a tester:
/// where the program ended, the line that all of it is free again has to come. `None` where nothing has to.
#[must_use]
pub fn memory_row(record: &Record) -> Option<(Outcome, String)> {
    let (_, after) = record.around_last()?;
    let Ok(Program::Started {
        ending: Some(ending),
        memory,
    }) = behind(after)
    else {
        return None;
    };
    if ending == Ending::ByAnUnknownFault {
        let words = "the program ended by a fault whose kind this tool doesn't know: read the record's line on it first";
        return Some((Outcome::Failed, words.to_owned()));
    }
    if !ending.tells_of_memory() {
        return None;
    }
    Some(match memory {
        Some(Memory::Free) => (
            Outcome::Passed,
            "behind the program's end the record says that all its memory is free again".to_owned(),
        ),
        Some(Memory::NotAccountedFor) => (
            Outcome::Failed,
            "not all of the program's memory could be accounted for".to_owned(),
        ),
        Some(Memory::NotCounted) => (
            Outcome::Failed,
            "the program's memory could not be counted in time".to_owned(),
        ),
        None => (
            Outcome::Failed,
            format!(
                "the program had ended, and the record says nothing of its memory. This tool waits {} s for it",
                MEMORY_WITHIN.as_secs()
            ),
        ),
    })
}

/// Why nothing can be shown from `record`: each notice that lines of it were lost, with its place. `None` for a whole
/// record. A notice counts wherever it stands, inside another line too.
#[must_use]
pub fn holes(record: &Record) -> Option<String> {
    let found: Vec<String> = (1..)
        .zip(&record.lines)
        .flat_map(|(place, line)| {
            NOTICES
                .iter()
                .filter(|notice| line.contains(**notice))
                .map(move |notice| format!("line {place} says \"{notice}\""))
        })
        .collect();
    (!found.is_empty()).then(|| format!("the record isn't whole: {}", found.join("; ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Last;

    const FREE: &str = "all its memory is free again";
    const NOT_ALL: &str = "its memory could not be fully accounted for";
    const NOT_COUNTED: &str = "its memory could not be counted in time";

    /// These lines on the program, each with [`PROGRAM`] before it.
    fn lines(words: &[&str]) -> Vec<String> {
        words
            .iter()
            .map(|word| format!("{PROGRAM}{word}"))
            .collect()
    }

    fn read(words: &[&str]) -> Result<Program, String> {
        behind(&lines(words))
    }

    fn started(ending: Option<Ending>, memory: Option<Memory>) -> Result<Program, String> {
        Ok(Program::Started { ending, memory })
    }

    #[track_caller]
    fn refused(after: &[String], place: usize) {
        assert_eq!(behind(after), Err(cannot_stand(place)), "{after:?}");
    }

    #[test]
    fn each_line_that_can_stand_behind_the_checks_is_read() {
        use Ending::{ByAFault, ByAnUnknownFault, ByItself, GaveBack, TakenBack};
        assert_eq!(STARTED_LINE, format!("{PROGRAM}{STARTED}"));
        assert_eq!(behind(&[]), Ok(Program::Nothing));
        assert_eq!(behind(&[String::new()]), Ok(Program::Nothing));
        assert_eq!(read(&["did not start"]), Ok(Program::DidNotStart));
        assert_eq!(read(&["taken back"]), Ok(Program::TakenBackBeforeItBegan));
        assert_eq!(read(&["started"]), started(None, None));
        for (words, ending) in [
            ("gave the screen back", GaveBack),
            ("taken back", TakenBack),
        ] {
            assert_eq!(read(&["started", words]), started(Some(ending), None));
        }
        for (words, memory) in [
            (FREE, Memory::Free),
            (NOT_ALL, Memory::NotAccountedFor),
            (NOT_COUNTED, Memory::NotCounted),
        ] {
            assert_eq!(
                read(&["started", "ended by itself", words]),
                started(Some(ByItself), Some(memory))
            );
            assert_eq!(
                read(&["started", "ended by a fault: #PF page fault", words]),
                started(Some(ByAFault("#PF page fault")), Some(memory))
            );
        }
        assert_eq!(
            read(&["started", "ended by itself"]),
            started(Some(ByItself), None)
        );
        for kind in KINDS {
            assert_eq!(
                read(&["started", &format!("ended by a fault: {kind}")]),
                started(Some(ByAFault(kind)), None),
                "{kind}"
            );
        }
        // A kind that isn't on the list, and one with something behind it, are a fault all the same.
        for kind in [
            "#VC",
            "#PF page fault at 0x7000",
            "",
            "an error of its own.",
        ] {
            assert_eq!(
                read(&["started", &format!("ended by a fault: {kind}")]),
                started(Some(ByAnUnknownFault), None),
                "{kind}"
            );
        }
    }

    #[test]
    fn any_other_line_or_order_is_a_stop() {
        for (words, place) in [
            // Another word, another end, and another beginning.
            (
                &["started", "ended by itself", "all its memory is free now"][..],
                3,
            ),
            (
                &[
                    "started",
                    "ended by itself",
                    "all its memory is free again.",
                ],
                3,
            ),
            (&["started", "ended by itself."], 2),
            (&["Started"], 1),
            (&["not on this screen: 1920x1080"], 1),
            // Another order.
            (&["started", FREE, "ended by itself"], 2),
            (&["started", NOT_ALL], 2),
            (&["ended by itself"], 1),
            (&[FREE], 1),
            // Twice, or two of the three.
            (&["started", "started"], 2),
            (&["started", "ended by itself", "ended by itself"], 3),
            (&["started", "ended by itself", FREE, FREE], 4),
            (&["started", "ended by itself", FREE, NOT_ALL], 4),
            // On the memory where nothing can be said of it.
            (&["taken back", FREE], 2),
            (&["did not start", FREE], 2),
            (&["started", "taken back", FREE], 3),
            (&["started", "gave the screen back", FREE], 3),
            (
                &[
                    "started",
                    "ended by a fault: the kernel lost sight of it",
                    FREE,
                ],
                3,
            ),
            // Nothing more.
            (&["did not start", "started"], 2),
            (&["taken back", "started"], 2),
        ] {
            refused(&lines(words), place);
        }
        // The beginning counts, and a program in ring 3 can't write its own good end.
        for other in [
            FREE.to_owned(),
            format!("intuence-kernel: {FREE}"),
            format!("intuence-kernel: user mode: write: {PROGRAM}{FREE}"),
            format!("intuence-kernel: user mode: write: {FREE}"),
            "intuence-kernel: panic: panicked at made-up.rs:1:1".to_owned(),
        ] {
            let mut after = lines(&["started", "ended by itself"]);
            after.push(other);
            refused(&after, 3);
        }
    }

    /// A record of a package from TASKS item 444 on, with these lines on the program around the checks' last one.
    fn around(before: &[&str], after: &[&str]) -> Record {
        let last = Last::ChecksEnded;
        Record {
            lines: [lines(before), vec![last.line().to_owned()], lines(after)].concat(),
            last,
        }
    }

    #[test]
    fn a_program_that_does_not_come_says_why() {
        for why in [
            "not started, because its check did not pass",
            "not started, because a check that it rests on did not pass",
            "not on this screen: 1920x1080",
        ] {
            assert_eq!(why_not(&lines(&["of no kind", why])), Some(why));
            assert!(stays_away(&around(&[why], &[])), "{why}");
        }
        for other in [
            "not started",
            "not started, because its check did not pass.",
            "not on this screen: ",
            "not on this screen: 1920x",
            "not on this screen: 1920x1080 at 0x80000000",
            "started",
        ] {
            assert_eq!(why_not(&lines(&[other])), None, "{other}");
            assert!(!stays_away(&around(&[other], &[])), "{other}");
        }
        // Behind the last line: it did not start, or the keys were quicker.
        for (after, away) in [
            ("did not start", true),
            ("taken back", true),
            ("started", false),
        ] {
            assert_eq!(stays_away(&around(&[], &[after])), away, "{after}");
        }
        // Until the checks have ended nobody knows.
        let early = Record {
            lines: lines(&["did not start"]),
            last: Last::ChecksEnded,
        };
        assert!(!stays_away(&early));
    }

    #[test]
    fn our_own_starts_want_the_line_that_the_memory_is_free_again() {
        let row = |after: &[&str]| memory_row(&around(&[], after)).map(|(outcome, _)| outcome);
        let fault = "ended by a fault: #PF page fault";
        for ends in ["ended by itself", fault] {
            assert_eq!(row(&["started", ends, FREE]), Some(Outcome::Passed));
            for other in [&[NOT_ALL][..], &[NOT_COUNTED], &[]] {
                let after = [&["started", ends][..], other].concat();
                assert_eq!(row(&after), Some(Outcome::Failed), "{after:?}");
                assert_eq!(owes_memory(&around(&[], &after)), other.is_empty());
            }
        }
        // A kind that this tool doesn't know fails, whatever comes behind it.
        let unknown = ["started", "ended by a fault: made up", FREE];
        assert_eq!(row(&unknown), Some(Outcome::Failed));
        assert!(!owes_memory(&around(&[], &unknown)));
        // Nothing is asked where nothing can come.
        for after in [
            &[][..],
            &["did not start"],
            &["started"],
            &["started", "taken back"],
            &["started", "gave the screen back"],
            &["started", "ended by a fault: the kernel lost sight of it"],
        ] {
            assert_eq!(row(after), None, "{after:?}");
            assert!(!owes_memory(&around(&[], after)), "{after:?}");
        }
    }

    #[test]
    fn a_notice_is_no_stop_and_no_ending_and_its_record_shows_nothing() {
        let record = |lines: &[String]| Record {
            lines: lines.to_vec(),
            ..Record::default()
        };
        let right = lines(&["started", "ended by itself", FREE]);
        assert_eq!(holes(&record(&right)), None);
        for notice in NOTICES {
            // Before each line, and behind the last one.
            for at in 0..=right.len() {
                let mut after = right.clone();
                after.insert(at, notice.to_owned());
                assert_eq!(
                    behind(&after),
                    started(Some(Ending::ByItself), Some(Memory::Free)),
                    "{notice} at {at}"
                );
                assert_eq!(
                    holes(&record(&after)),
                    Some(format!(
                        "the record isn't whole: line {} says \"{notice}\"",
                        at + 1
                    ))
                );
            }
            // The program was still running.
            let running = [&lines(&["started"])[..], &[notice.to_owned()]].concat();
            assert_eq!(behind(&running), started(None, None));
            // With another end it is any other line.
            for other in [
                format!("{notice}."),
                format!("{notice}: 4"),
                notice[1..].to_owned(),
            ] {
                let after = [&lines(&["started"])[..], &[other]].concat();
                refused(&after, 2);
            }
            // Inside a long line.
            let inside = [format!("intuence-kernel: begins: memo{notice}ry objects")];
            assert!(holes(&record(&inside)).unwrap().contains(notice));
        }
        // The first can come more than once, and each is named.
        let twice = [NOTICES[0].to_owned(), String::new(), NOTICES[0].to_owned()];
        assert_eq!(behind(&twice), Ok(Program::Nothing));
        let words = holes(&record(&twice)).unwrap();
        assert!(
            words.contains("line 1 says") && words.contains("line 3 says"),
            "{words}"
        );
    }
}
