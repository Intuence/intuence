//! Row K8: five starts without a window, in which nobody can press a key (TASKS items 425 and 444).
//!
//! The start file ends such a start at the checks' last line. The kernel doesn't know whether there is a window, and
//! begins the typing program behind that line (ADR-0024, T12). So the program can begin for a moment, in one start and
//! not in the next. **Behind the checks' last line may stand nothing, or the one line that the program started.** Nothing
//! may stand there on its end, and nothing else. These are the Founder session's words of 2027-01-01.
//!
//! Each start has to end by itself, with status 0, and all five have to say the same.
//!
//! What stands behind the last line is never quoted. The result says how many lines there are, and no more.

use crate::program_lines::STARTED_LINE;
use crate::record::Record;
use crate::report::Outcome;

/// How many starts the row wants.
pub const STARTS: usize = 5;

/// What one start gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct One {
    /// Whether it ended by itself, before this tool's limit and unasked.
    pub by_itself: bool,
    /// Its status, or `None` where a signal ended it.
    pub status: Option<i32>,
    /// Its own record.
    pub record: Record,
    /// All that it said on its terminal.
    pub terminal: String,
}

/// Why `one` is not as the row wants it, or nothing. That all starts say the same is asked elsewhere.
fn wrong(one: &One) -> Option<String> {
    if !one.by_itself {
        return Some("did not end by itself, so it waited for something".to_owned());
    }
    if one.status != Some(0) {
        let status = one.status.map_or("none".to_owned(), |s| s.to_string());
        return Some(format!("ended with the status {status}, not 0"));
    }
    let Some((_, after)) = one.record.around_last() else {
        return Some("has no last line of the checks in its record".to_owned());
    };
    let behind: Vec<&str> = after
        .iter()
        .map(String::as_str)
        .filter(|line| !line.trim().is_empty())
        .collect();
    match behind.as_slice() {
        [] | [STARTED_LINE] => None,
        other => Some(format!(
            "has {} line(s) behind the checks' last one, and only the one that the typing program started may stand there",
            other.len()
        )),
    }
}

/// The row over all its starts.
#[must_use]
pub fn judge(starts: &[One]) -> (Outcome, String) {
    if starts.len() != STARTS {
        let words = format!(
            "{} starts were made, and the row wants {STARTS}",
            starts.len()
        );
        return (Outcome::NotRun, words);
    }
    let mut problems: Vec<String> = (1..)
        .zip(starts)
        .filter_map(|(number, one)| Some(format!("start {number} {}", wrong(one)?)))
        .collect();
    let first = &starts[0].terminal;
    for (number, one) in (1..).zip(starts) {
        if one.terminal != *first {
            problems.push(format!("start {number} said other words than start 1"));
        }
    }
    if !problems.is_empty() {
        return (Outcome::Failed, problems.join("; "));
    }
    let began = starts
        .iter()
        .filter(|one| one.record.lines.iter().any(|line| line == STARTED_LINE))
        .count();
    (
        Outcome::Passed,
        format!(
            "each of {STARTS} starts ended by itself with status 0, and all said the same. In {began} of them the typing program had started, and nothing else stands behind the checks' last line"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_lines::{NOTICES, PROGRAM};
    use crate::record::Last;

    /// A start as it has to be, with these lines behind the checks' last one.
    fn with(after: &[&str]) -> One {
        let lines = [&["intuence-kernel: a", Last::ChecksEnded.line()][..], after].concat();
        One {
            by_itself: true,
            status: Some(0),
            record: Record {
                lines: lines.into_iter().map(str::to_owned).collect(),
                last: Last::ChecksEnded,
            },
            terminal: "Its result: all 89 checks passed.".to_owned(),
        }
    }

    /// Five starts, of which the third is `one`. The program had started in the second.
    fn five(one: One) -> Vec<One> {
        vec![
            with(&[]),
            with(&[STARTED_LINE]),
            one,
            with(&[]),
            with(&[""]),
        ]
    }

    #[test]
    fn nothing_or_the_one_line_that_it_started_stands_behind_the_checks() {
        for (after, began) in [
            (&[][..], 1),
            (&[STARTED_LINE], 2),
            (&["", STARTED_LINE, ""], 2),
        ] {
            let (outcome, words) = judge(&five(with(after)));
            assert_eq!(outcome, Outcome::Passed, "{words}");
            let counted = format!("In {began} of them the typing program had started");
            assert!(words.contains(&counted), "{words}");
        }
    }

    #[test]
    fn anything_else_fails_the_row_and_names_the_start() {
        let ended = format!("{PROGRAM}ended by itself");
        let other = format!("{PROGRAM}did not start");
        let waits = One {
            by_itself: false,
            ..with(&[])
        };
        let signal = One {
            status: None,
            ..with(&[])
        };
        let one = One {
            status: Some(1),
            ..with(&[])
        };
        let mut early = with(&[]);
        early.record.lines.pop();
        for (what, start, says) in [
            ("its end", with(&[STARTED_LINE, &ended]), "has 2 line(s)"),
            (
                "another line of the kernel's",
                with(&["intuence-kernel: panic: made up"]),
                "has 1 line(s)",
            ),
            (
                "the same behind it",
                with(&[STARTED_LINE, "intuence-kernel: made up"]),
                "has 2 line(s)",
            ),
            (
                "twice",
                with(&[STARTED_LINE, STARTED_LINE]),
                "has 2 line(s)",
            ),
            ("it did not start", with(&[&other]), "has 1 line(s)"),
            ("lines were lost", with(&[NOTICES[0]]), "has 1 line(s)"),
            ("it waits", waits, "did not end by itself"),
            ("status 1", one, "ended with the status 1, not 0"),
            ("a signal", signal, "ended with the status none, not 0"),
            ("no end", early, "has no last line of the checks"),
        ] {
            let (outcome, words) = judge(&five(start));
            assert_eq!(outcome, Outcome::Failed, "{what}: {words}");
            assert!(
                words.starts_with(&format!("start 3 {says}")),
                "{what}: {words}"
            );
            assert!(!words.contains("made up"), "{what}: {words}");
        }
    }

    #[test]
    fn two_starts_with_different_words_fail_the_row() {
        let mut third = with(&[]);
        third.terminal = "Its result: 88 of 89 checks passed.".to_owned();
        let (outcome, words) = judge(&five(third));
        assert_eq!(outcome, Outcome::Failed, "{words}");
        assert_eq!(words, "start 3 said other words than start 1");
    }

    #[test]
    fn fewer_than_five_starts_show_nothing() {
        for made in 0..STARTS {
            let starts = vec![with(&[]); made];
            let (outcome, words) = judge(&starts);
            assert_eq!(outcome, Outcome::NotRun, "{words}");
        }
    }
}
