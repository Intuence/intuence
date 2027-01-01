//! TASKS item 444: what `start.cmd` says of the program that a person types into, and of lines that the record lacks, by
//! made-up records and a real `cmd.exe` (ADR-0021's Amendment 2, P5).
//!
//! `start.sh` has the same rows by the same rules, and its host tests (`start_script.rs` in `alpha-package`) try them in
//! real shells. A `cmd.exe` is on Windows alone, so there each record of [`records`] gets a start of its own here. The
//! table is the one that `start.sh`'s tests have, with three records more (40 to 42). [`tests`] holds it on every host.
//!
//! **A start in a window, without a window:** the start file is changed at two places for this alone ([`changes`]). It
//! keeps the record that is there, and where it would start QEMU with a window it asks QEMU for its version, which ends at
//! once with 0, as a QEMU does whose window was closed. Everything before that and behind it is the package's own file.
//!
//! **What a start says is judged whole,** from its first row on the result to its end: a row too many fails as well as one
//! that is missing.

use framekernel::alpha_page::Became;

use super::{LOG, LOG_BEFORE, package};

/// A made-up record, and what a start must make of it.
#[derive(Clone, Debug)]
pub(super) struct TypingRecord {
    /// Its number in the table, with a letter where one row of it has several starts.
    pub(super) number: String,
    /// What it is, for the log.
    pub(super) what: &'static str,
    /// Whether the start has a window.
    pub(super) window: bool,
    /// The record's lines.
    pub(super) lines: Vec<String>,
    /// Everything that the start says from its first row on the result, or on the stop, to its end.
    pub(super) says: Vec<String>,
    /// Texts that it may not say, where the table fixes no more than that.
    pub(super) never: Vec<&'static str>,
    pub(super) status: i32,
}

const REPORT: [&str; 2] = [
    "Please keep intuence-log.txt, in this folder, and report it.",
    "START-HERE.txt says how.",
];
const YOURS: &str = "That is the simulated computer's memory, and not yours.";
const TWICE: [&str; 2] = [
    "If this happens twice, please keep intuence-log.txt and report it.",
    "START-HERE.txt says how.",
];
const FULL: &str = "The full record is in intuence-log.txt, in this folder.";
/// `start.cmd`'s own form of the first two: Windows asks its own question after Ctrl+C, so the file can't know of the key,
/// as `start.sh` does.
const CLOSED: [&str; 3] = [
    "If you closed the window or pressed Ctrl+C to leave, nothing is wrong.",
    "If it closed by itself, or the program had stopped answering, please report it.",
    "START-HERE.txt says how.",
];
const LOST: [&str; 2] = [
    "The record is in intuence-log.txt, in this folder.",
    "Some of its lines were lost, but the result above is still right.",
];
const GAPS: &str = "  The end of the record is missing some lines.";
const ONE_OF_THEM: &str = "One of them may have said that the typing program failed.";
const DID_NOT_START: &str = "  The typing program FAILED: it did not start.";
const AN_ERROR: &str = "  The typing program FAILED: an error ended it.";
const NOT_YET: &str = "  The typing program had not started yet.";
const STILL_RUNNING: &str = "  The typing program was still running when the window closed.";
const MEMORY: &str = "  The system could not show that the typing program's memory was free again.";
const IN_TIME: &str = "  The typing program's memory could not be counted in time.";
const NOTHING: &str = "";

/// What an error's line says in record 42: signs that `cmd.exe` acts on wherever it takes a line apart.
const SIGNS: &str = "\"x\" & echo no | echo no > no.txt %OS% !window! ^& (x)";

/// The record's part before the checks' last line, and what the start says of it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Checks {
    /// Every check passed.
    Good,
    /// The same, and the line with the result is missing.
    NoResult,
    /// One check failed, as expected.
    Hoped,
    /// One check failed, and the result asks for a report.
    Bad,
}

/// The lines that the records are made of, each as the package's kernel writes it.
struct Lines {
    texts: alpha_package::launcher::Texts,
}

impl Lines {
    /// A line on the program, with `rest` behind its beginning.
    fn program(&self, rest: impl std::fmt::Display) -> String {
        format!("{}{rest}", self.texts.program.begins)
    }

    fn started(&self) -> String {
        self.program(self.texts.program.started)
    }

    /// The program ended by itself, and all its memory is free.
    fn ended_well(&self) -> [String; 2] {
        [
            self.program(Became::EndedByItself),
            self.program(framekernel::alpha_page::Memory::Free),
        ]
    }

    fn error(&self, kind: &str) -> String {
        self.program(format!("{}{kind}", self.texts.program.by_a_fault))
    }

    fn before(&self, checks: Checks) -> Vec<String> {
        let line = |begins: &str, rest: &str| format!("{begins}{rest}");
        let texts = &self.texts;
        let (verdict, result) = match checks {
            Checks::Good | Checks::NoResult => ("9 of 9 proofs passed", texts.passed.clone()),
            Checks::Hoped => (
                "8 of 9 proofs passed; failed: some check",
                format!("8 of 9 checks passed. 1 FAILED, {}", texts.expected),
            ),
            Checks::Bad => (
                "8 of 9 proofs passed; failed: some check",
                format!("8 of 9 checks passed. 1 FAILED. {}", texts.report),
            ),
        };
        let mut lines = vec![
            // So that it is a record of ours, with a line of the loader's.
            line(package::STOPS.loader_prefix, "a first line"),
            line(&texts.verdict, verdict),
        ];
        if checks != Checks::NoResult {
            lines.push(line(&texts.result, &result));
        }
        lines
    }

    /// What the start says of the checks: its first rows on the result.
    fn result(&self, checks: Checks) -> Vec<String> {
        let texts = &self.texts;
        let mut says = vec![
            String::new(),
            format!(
                "{} started, checked itself and finished. Its result:",
                texts.name
            ),
        ];
        match checks {
            Checks::Good => says.push(format!("  {}", texts.passed)),
            Checks::NoResult => says.push("  9 of 9 checks passed".into()),
            Checks::Hoped => says.extend([
                format!("  8 of 9 checks passed. 1 FAILED, {}", texts.expected),
                "  FAILED: some check".into(),
            ]),
            Checks::Bad => says.extend([
                format!("  8 of 9 checks passed. 1 FAILED. {}", texts.report),
                "  FAILED: some check".into(),
            ]),
        }
        says
    }
}

/// The table: each record with what `start.cmd` must say of it. Records with a notice of the console's are two each, one
/// for either notice.
pub(super) fn records() -> Vec<TypingRecord> {
    let lines = Lines {
        texts: package::texts(),
    };
    let texts = &lines.texts;
    let last = texts.last_line.clone();
    let started = lines.started();
    let [ended, free] = lines.ended_well();
    let well = || vec![started.clone(), ended.clone(), free.clone()];
    let did_not = lines.program(texts.program.did_not_start);
    let error = lines.error("an error of its own");
    let memory = lines.program(texts.program.not_accounted_for);
    let in_time = lines.program(texts.program.not_in_time);
    let back = lines.program(Became::TakenBack);
    let gave = lines.program(Became::GaveTheScreenBack);
    let not_whole = |line: &str| format!("a: {line}");

    // The blocks of rows that several records share.
    let begin_again: Vec<&str> = [
        "If you left at that moment, nothing is wrong.",
        "Please start it again: each start is a new one.",
    ]
    .into_iter()
    .chain(TWICE)
    .collect();
    let busy: Vec<&str> = [
        YOURS,
        "Your computer may only have been busy. Please close other programs and start",
        "it again: each start is a new one.",
    ]
    .into_iter()
    .chain(TWICE)
    .collect();
    let missing: Vec<&str> = [GAPS, NOTHING, ONE_OF_THEM]
        .into_iter()
        .chain(REPORT)
        .collect();

    let mut all = Vec::new();
    let mut add = |number: &str,
                   what: &'static str,
                   checks: Checks,
                   // What stands between the checks' lines and their last one, and what stands behind that.
                   (between, behind): (Vec<String>, Vec<String>),
                   says: &[&str],
                   status: i32| {
        all.push(TypingRecord {
            number: number.into(),
            what,
            window: true,
            lines: [lines.before(checks), between, vec![last.clone()], behind].concat(),
            says: [
                lines.result(checks),
                says.iter().map(|&row| row.to_owned()).collect(),
            ]
            .concat(),
            never: Vec::new(),
            status,
        });
    };
    let join = |parts: &[&[&'static str]]| -> Vec<&'static str> { parts.concat() };
    let none = Vec::new;
    let (good, bad) = (Checks::Good, Checks::Bad);
    let asks = |row: &'static str| join(&[&[row, NOTHING], &REPORT]);

    add(
        "1",
        "the three good lines",
        good,
        (none(), well()),
        &[FULL],
        0,
    );
    add(
        "2",
        "it did not start",
        good,
        (none(), vec![did_not.clone()]),
        &asks(DID_NOT_START),
        1,
    );
    add(
        "3",
        "started, an error, memory free",
        good,
        (none(), vec![started.clone(), error.clone(), free.clone()]),
        &asks(AN_ERROR),
        1,
    );
    add(
        "4",
        "an error of a kind that is not known",
        good,
        (none(), vec![started.clone(), lines.error("something new")]),
        &asks(AN_ERROR),
        1,
    );
    add(
        "5",
        "no line about it",
        good,
        (none(), none()),
        &join(&[&[NOT_YET, NOTHING], &begin_again]),
        1,
    );
    add(
        "6",
        "started alone",
        good,
        (none(), vec![started.clone()]),
        &join(&[&[STILL_RUNNING, NOTHING, FULL], &CLOSED]),
        0,
    );
    for (number, what, behind) in [
        (
            "7",
            "taken back by the keys",
            vec![started.clone(), back.clone()],
        ),
        ("8", "taken back before it began", vec![back]),
        ("9", "it gave the screen back", vec![started.clone(), gave]),
    ] {
        add(number, what, good, (none(), behind), &[FULL], 0);
    }
    add(
        "10",
        "memory not accounted for",
        good,
        (none(), vec![started.clone(), ended.clone(), memory.clone()]),
        &join(&[&[MEMORY, NOTHING, YOURS], &REPORT]),
        1,
    );
    add(
        "11",
        "memory not counted in time",
        good,
        (
            none(),
            vec![started.clone(), ended.clone(), in_time.clone()],
        ),
        &join(&[&[IN_TIME, NOTHING], &busy]),
        1,
    );
    for (number, what, line, row) in [
        (
            "12",
            "an error, and memory not accounted for",
            &memory,
            MEMORY,
        ),
        (
            "13",
            "an error, and memory not counted in time",
            &in_time,
            IN_TIME,
        ),
    ] {
        add(
            number,
            what,
            good,
            (none(), vec![started.clone(), error.clone(), line.clone()]),
            &join(&[&[AN_ERROR, row, NOTHING], &REPORT]),
            1,
        );
    }
    let nameless = format!(
        "{}{}",
        package::STOPS.kernel_prefix,
        texts.program.did_not_start
    );
    add(
        "14",
        "the words in other lines",
        good,
        (
            none(),
            [vec![not_whole(&did_not), nameless], well()].concat(),
        ),
        &[FULL],
        0,
    );
    add(
        "15",
        "an error before the line that it started",
        good,
        (none(), vec![error.clone(), started.clone(), free.clone()]),
        &asks(AN_ERROR),
        1,
    );
    add(
        "16",
        "its end before the line that it started",
        good,
        (none(), vec![ended.clone(), started.clone(), memory]),
        &join(&[&[MEMORY, NOTHING, YOURS], &REPORT]),
        1,
    );
    for (number, what, why) in [
        (
            "17",
            "not started, as its check did not pass",
            Became::CheckNotPassed { failed: true },
        ),
        (
            "18",
            "not started on this screen",
            Became::NotOnThisScreen(1920, 1080),
        ),
    ] {
        add(
            number,
            what,
            good,
            (vec![lines.program(why)], none()),
            &[FULL],
            0,
        );
    }
    add(
        "19",
        "started alone, under a result that asks",
        bad,
        (none(), vec![started.clone()]),
        &[STILL_RUNNING, NOTHING, FULL],
        1,
    );
    add(
        "20",
        "no line about it, under a result that asks",
        bad,
        (none(), none()),
        &[NOT_YET, NOTHING, FULL],
        1,
    );
    add(
        "21",
        "memory not counted in time, under a result that asks",
        bad,
        (
            none(),
            vec![started.clone(), ended.clone(), in_time.clone()],
        ),
        &[IN_TIME, NOTHING, FULL],
        1,
    );
    add(
        "22",
        "it did not start, under a result that asks",
        bad,
        (none(), vec![did_not.clone()]),
        &asks(DID_NOT_START),
        1,
    );
    add(
        "23",
        "the three good lines, under a result that asks",
        bad,
        (none(), well()),
        &[FULL],
        1,
    );
    add(
        "24",
        "no result, and it did not start",
        Checks::NoResult,
        (none(), vec![did_not.clone()]),
        &[FULL],
        1,
    );
    for (letter, notice) in ["a", "b"].into_iter().zip(texts.lost) {
        let notice = (*notice).to_owned();
        let numbered = |number: &str| format!("{number}{letter}");
        let with = |more: Vec<String>| [more, vec![notice.clone()]].concat();
        add(
            &numbered("25"),
            "a notice before the last line",
            good,
            (vec![notice.clone()], well()),
            &LOST,
            0,
        );
        add(
            &numbered("26"),
            "a notice before the last line, and started alone",
            good,
            (vec![notice.clone()], vec![started.clone()]),
            &join(&[&[STILL_RUNNING, NOTHING], &LOST, &CLOSED]),
            0,
        );
        add(
            &numbered("27"),
            "a notice before the last line, and no result",
            Checks::NoResult,
            (vec![notice.clone()], well()),
            &[LOST[0], "Some of its lines were lost."],
            1,
        );
        add(
            &numbered("28"),
            "a notice behind the three good lines",
            good,
            (none(), with(well())),
            &missing,
            1,
        );
        add(
            &numbered("29"),
            "a notice among them",
            good,
            (
                none(),
                vec![started.clone(), notice.clone(), ended.clone(), free.clone()],
            ),
            &missing,
            1,
        );
        add(
            &numbered("30"),
            "an error, and a notice",
            good,
            (none(), with(vec![started.clone(), error.clone()])),
            &join(&[&[AN_ERROR, GAPS, NOTHING], &REPORT]),
            1,
        );
        add(
            &numbered("31"),
            "memory not counted in time, and a notice",
            good,
            (
                none(),
                with(vec![started.clone(), ended.clone(), in_time.clone()]),
            ),
            &join(&[&[IN_TIME, GAPS, NOTHING], &REPORT]),
            1,
        );
        add(
            &numbered("32"),
            "started, and a notice",
            good,
            (none(), with(vec![started.clone()])),
            &join(&[&[STILL_RUNNING], &missing]),
            1,
        );
        add(
            &numbered("33"),
            "a notice alone",
            good,
            (none(), with(none())),
            &missing,
            1,
        );
        add(
            &numbered("34"),
            "a notice on either side",
            good,
            (vec![notice.clone()], with(well())),
            &missing,
            1,
        );
        add(
            &numbered("35"),
            "a notice, under a result that asks",
            bad,
            (none(), with(well())),
            &join(&[&[GAPS, NOTHING], &REPORT]),
            1,
        );
        add(
            &numbered("36"),
            "a notice, under a failure that was expected",
            Checks::Hoped,
            (none(), with(well())),
            &missing,
            1,
        );
    }
    let elsewhere = not_whole(texts.lost.first().copied().unwrap_or_default());
    add(
        "39",
        "a notice that is not a whole line, on either side",
        good,
        (vec![elsewhere.clone()], [well(), vec![elsewhere]].concat()),
        &[FULL],
        0,
    );
    add(
        "40",
        "an error's words further back in a line",
        good,
        (none(), [vec![not_whole(&error)], well()].concat()),
        &[FULL],
        0,
    );
    add(
        "41",
        "an error's line before the last one",
        good,
        (vec![error], well()),
        &[FULL],
        0,
    );
    add(
        "42",
        "an error with signs that cmd.exe acts on",
        good,
        (none(), vec![started.clone(), lines.error(SIGNS)]),
        &asks(AN_ERROR),
        1,
    );

    // Without a window the machine ends at the checks' last line, and behind it only a stop counts. What the same record
    // says then is its own result and where the record is.
    let without = |number: &str, says: &[&str], status: i32| {
        let one = all
            .iter()
            .find(|one: &&TypingRecord| one.number == number)
            .cloned()
            .unwrap_or_else(|| panic!("no record {number}"));
        TypingRecord {
            number: format!("{number}, --headless"),
            window: false,
            says: [
                lines.result(good),
                says.iter().map(|&row| row.to_owned()).collect(),
            ]
            .concat(),
            status,
            ..one
        }
    };
    let mut headless = vec![
        without("2", &[FULL], 0),
        without("25a", &LOST, 0),
        without("28a", &[FULL], 0),
        without("34b", &LOST, 0),
    ];

    // A stop behind the last line: neither the result nor the stop's own line is said, and the row on missing lines stands
    // among today's.
    for (letter, notice) in ["a", "b"].into_iter().zip(texts.lost) {
        for window in [true, false] {
            // The second notice without a window says nothing that the first one doesn't.
            if letter == "b" && !window {
                continue;
            }
            let mut says = vec![
                String::new(),
                format!(
                    "{} finished its checks, and then it stopped by itself.",
                    texts.name
                ),
                "That is a fault, even if every check passed.".into(),
                format!("What it said last is at the end of its record, {LOG}."),
            ];
            if window {
                says.push(GAPS.into());
            }
            says.push("Please keep that file and report it. START-HERE.txt says how.".into());
            headless.push(TypingRecord {
                number: format!("37{letter}{}", if window { "" } else { ", --headless" }),
                what: "a notice, and then a stop of the system's",
                window,
                lines: [
                    lines.before(good),
                    vec![
                        last.clone(),
                        started.clone(),
                        (*notice).to_owned(),
                        format!("{} panicked at src/x.rs:10:5:", package::STOPS.panic),
                    ],
                ]
                .concat(),
                says,
                never: Vec::new(),
                status: 1,
            });
        }
        // The checks never ended, so no result is above, and what a start says there is not this table's.
        headless.push(TypingRecord {
            number: format!("38{letter}"),
            what: "a notice, and no last line",
            window: true,
            lines: vec!["a: first".into(), (*notice).to_owned()],
            says: Vec::new(),
            never: vec!["the result above", "missing some lines", "were lost"],
            status: 1,
        });
    }
    all.extend(headless);
    all
}

/// The changes in `start.cmd` for a start in a window: the record that is there is kept, and QEMU opens no window and ends
/// at once with 0.
pub(super) fn changes() -> Vec<(String, String)> {
    vec![
        (
            format!("if exist {LOG} move /y {LOG} {LOG_BEFORE} >nul"),
            "rem package-test keeps the record.".into(),
        ),
        (
            format!("\"%qemu%\" %machine% -display %display% -monitor none -serial file:{LOG} >"),
            "\"%qemu%\" --version >".into(),
        ),
    ]
}

/// What is wrong with what a start said, `words`, for `record`. In a window the last question comes behind its rows: an
/// empty row, and `cmd.exe`'s own words in whatever language, which end no row.
pub(super) fn wrong(record: &TypingRecord, words: &str) -> Option<String> {
    if let Some(said) = record.never.iter().find(|text| words.contains(**text)) {
        return Some(format!("it said {said:?}"));
    }
    if record.says.is_empty() {
        return None;
    }
    let says: String = record.says.iter().map(|row| format!("{row}\n")).collect();
    let end = if record.window {
        // A `pause` without a person gets the end of its input, and may or may not end its row. Behind the split the rows
        // still have their own last line end if an empty row stands before the question.
        match words.trim_end_matches('\n').rsplit_once('\n') {
            Some((rows, question)) if !question.is_empty() && rows.ends_with('\n') => rows,
            _ => return Some(format!("no last question behind an empty row: {words:?}")),
        }
    } else {
        words
    };
    // Something was said before, so the line end in front of the first row, an empty one, is another's.
    if end.ends_with(&format!("\n{says}")) {
        return None;
    }
    // From the row that every such start has first.
    let first = record.says.get(1).map_or("", String::as_str);
    let from = end.rfind(first).unwrap_or(0);
    Some(format!(
        "it said at its end\n{}\nand not\n{}",
        end.get(from..).unwrap_or(end),
        says.trim_start()
    ))
}

#[cfg(test)]
mod tests;
