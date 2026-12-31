//! Row S19: the last start's record can't be renamed, so no machine may start (TASKS items 425 and 454).
//!
//! Before each start, `start.sh` renames the last record. Alpha 1's didn't look whether that had worked, and could then
//! tell the last start's result as its own. This file has what the row needs and starts nothing itself: the words that
//! must come, what stands in the folder before and after, the judgement of one refused start, and what the control has
//! shown. The control is Alpha 1's own start file, beside the same record. The steps are in `groups`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::report::Outcome;
use crate::{Result, start, system};

/// The record's name, and the one that it is renamed to.
pub const RECORD: &str = "intuence-log.txt";
pub const BEFORE: &str = "intuence-log-before.txt";

/// The rows that must stand on the terminal, once and right after each other, the last two at its very end.
pub const REFUSED: [&str; 6] = [
    "The last start's record, intuence-log.txt, could not be renamed to",
    "intuence-log-before.txt. Is one of them locked, or open in another program?",
    "Please unlock or close it, and start this again. If that does not help,",
    "unpack the ZIP file into a new folder and start it there.",
    "",
    "Intuence Operating System was not started.",
];

/// How a start file begins to tell a result.
pub const TELLS: &str =
    "Intuence Operating System started, checked itself and finished. Its result:";

/// Alpha 1's published start file, byte for byte, and its SHA-256 in Alpha 1's own `MANIFEST.txt`.
pub const ALPHA_1: &[u8] = include_bytes!("../tests/fixtures/start-alpha-1.sh");
pub const ALPHA_1_SUM: &str = "ba26c4510d8521263b5370b811bd2c7cf0ae679f633d70319fee57869f6a81dd";
/// What it is called beside the package's own one, whose manifest doesn't name it.
pub const ALPHA_1_NAME: &str = "start-alpha-1.sh";
/// The words by which it knows that the checks have ended, anywhere in the record.
pub const ALPHA_1_END: &str = "intuence-kernel: M1 entry complete; halting";

/// How often the control in (a) is made at most, until it tells the old result: once, and three times more.
pub const TRIES: u32 = 4;

/// What stands in the way of the rename.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// (a) The record is locked.
    RecordLocked,
    /// (b) The one before it is locked.
    BeforeLocked,
    /// (c) A folder has the older one's name, with a folder of the record's name in it.
    FolderInTheWay,
}

impl Case {
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::RecordLocked => "(a), the last record locked",
            Self::BeforeLocked => "(b), the one before it locked",
            Self::FolderInTheWay => "(c), a folder in the way",
        }
    }
}

/// The last start that finished: its record, and the lines of its terminal that tell its result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub record: Vec<u8>,
    /// The result's own sentence, from the record.
    pub sentence: String,
    /// The terminal from [`TELLS`] to its end, without empty lines.
    pub told: Vec<String>,
}

impl Finished {
    /// From a start's record and its terminal, or why it can't stand for the last finished start.
    pub fn of(
        record: &[u8],
        sentence: Option<&str>,
        terminal: &str,
    ) -> std::result::Result<Self, String> {
        let sentence = sentence.ok_or("its record has no whole result")?;
        let told: Vec<String> = terminal
            .lines()
            .map(str::trim)
            .skip_while(|line| *line != TELLS)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        if !told.iter().any(|line| line.contains(sentence)) {
            return Err("its terminal doesn't tell its result".to_owned());
        }
        Ok(Self {
            record: record.to_vec(),
            sentence: sentence.to_owned(),
            told,
        })
    }

    /// The lines of this start's result that another terminal has too.
    #[must_use]
    pub fn found_in(&self, terminal: &str) -> Vec<&str> {
        let lines: Vec<&str> = terminal.lines().map(str::trim).collect();
        self.told
            .iter()
            .map(String::as_str)
            .filter(|told| lines.contains(told))
            .collect()
    }

    /// Whether Alpha 1's start file can find the end of the checks in this record, and so tell this result again.
    #[must_use]
    pub fn alpha_1_can_tell(&self) -> bool {
        String::from_utf8_lossy(&self.record).contains(ALPHA_1_END)
    }
}

/// Everything under the two names: each file with its bytes, and each folder with none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stands(Vec<(PathBuf, Option<Vec<u8>>)>);

impl Stands {
    /// Reads it. The bytes are read and never copied by the system, whose copies can take a lock with them.
    pub fn read(folder: &Path) -> Result<Self> {
        let mut found = Vec::new();
        let mut left = vec![PathBuf::from(BEFORE), PathBuf::from(RECORD)];
        while let Some(name) = left.pop() {
            let path = folder.join(&name);
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                for entry in std::fs::read_dir(&path)? {
                    left.push(name.join(entry?.file_name()));
                }
                found.push((name, None));
            } else {
                found.push((name, Some(std::fs::read(&path)?)));
            }
        }
        found.sort();
        Ok(Self(found))
    }
}

/// What a start that must be refused did.
#[derive(Debug, Clone)]
pub struct Refusal<'a> {
    pub case: Case,
    pub terminal: &'a str,
    pub status: Option<i32>,
    /// Whether the stand-in was asked for a machine, and not only for QEMU's version.
    pub machine: bool,
    /// Whether it left a record of its own that has the checks' last line.
    pub ran: bool,
    /// Whether everything under the two names has the same bytes as before.
    pub same: bool,
    /// Whether the lock is still on, in (a) and (b).
    pub locked: Option<bool>,
}

/// Whether [`REFUSED`] stands on the terminal once, whole, and with nothing after it.
fn refused(terminal: &str) -> bool {
    let lines: Vec<&str> = terminal.trim_end().lines().map(str::trim_end).collect();
    let times = lines
        .windows(REFUSED.len())
        .filter(|rows| **rows == REFUSED);
    times.count() == 1 && lines.ends_with(&REFUSED)
}

/// Judges one start that must be refused. The table "If something else comes" of the row, line by line.
#[must_use]
pub fn judge(it: &Refusal<'_>, last: &Finished) -> (Outcome, String) {
    let failed = |words: String| (Outcome::Failed, words);
    let status = it
        .status
        .map_or("no status".to_owned(), |status| format!("status {status}"));
    // First, since a start that ran tells its own result in rows that the last one's had too.
    if it.ran {
        return failed(format!(
            "it ran to its end, with {status}, so it took away what a person had put there: this goes to the Founder session"
        ));
    }
    let old = last.found_in(it.terminal);
    if !old.is_empty() {
        return failed(format!(
            "it told the last finished start's result, with {status}: {old:?}. That is the fault of TASKS item 454"
        ));
    }
    if refused(it.terminal) {
        if it.machine {
            return failed(format!(
                "the words are right, but it asked for a machine, with {status}"
            ));
        }
        if it.status != Some(1) {
            return failed(format!(
                "the words are right, but it ended with {status} and not with 1"
            ));
        }
        if !it.same {
            return failed(
                "the words are right, but it changed a record or the folder in the way".to_owned(),
            );
        }
        if it.locked == Some(false) {
            return failed("the words are right, but it took the lock away".to_owned());
        }
        return (
            Outcome::Passed,
            "refused with the row's words and status 1, no machine, and all files as before"
                .to_owned(),
        );
    }
    if start::says(it.terminal, "QEMU stopped with an error") {
        return failed(format!(
            "it went on to QEMU, which stopped with an error, with {status}"
        ));
    }
    failed(format!(
        "{} without the row's words, with {status}: somebody reads why",
        if it.machine {
            "it asked for a machine"
        } else {
            "another refusal"
        }
    ))
}

/// What the control has shown: Alpha 1's start file, beside the record that can't be renamed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Point {
    /// It told the last finished start's result as its own.
    ToldTheOld,
    /// It went on beside the record: it began a machine, or told some result.
    WentOn,
    /// Neither, so the row is not run, with the reason.
    Nothing(&'static str),
}

/// Reads what the control did.
#[must_use]
pub fn point(terminal: &str, machine: bool, last: &Finished) -> Point {
    if REFUSED[..4].iter().any(|row| terminal.contains(row)) {
        return Point::Nothing("Alpha 1's start file says the row's words, so it is not Alpha 1's");
    }
    let tells = terminal.lines().any(|line| line.trim() == TELLS);
    if tells && terminal.contains(&last.sentence) {
        Point::ToldTheOld
    } else if machine || tells {
        Point::WentOn
    } else {
        Point::Nothing("Alpha 1's start file neither began a machine nor told a result")
    }
}

/// Whether the tool's own rename fails, by the command that the start file uses. If it works, the files are put back.
pub fn rename_fails(folder: &Path) -> Result<bool> {
    let said = system::run(
        Command::new("/bin/mv")
            .args(["-f", RECORD, BEFORE])
            .current_dir(folder),
        Duration::from_secs(10),
    )?;
    if !said.ok() {
        return Ok(true);
    }
    let (record, before) = (folder.join(RECORD), folder.join(BEFORE));
    // Into a folder of that name, or onto the file.
    let went = if before.is_dir() {
        before.join(RECORD)
    } else {
        before
    };
    if went.exists() && !record.exists() {
        std::fs::rename(went, record)?;
    }
    Ok(false)
}

/// Puts Alpha 1's start file beside the package's own one, and holds it against its hash there.
pub fn put_alpha_1(folder: &Path) -> Result<PathBuf> {
    let file = folder.join(ALPHA_1_NAME);
    std::fs::write(&file, ALPHA_1)?;
    let sum = system::sha256(&file)?;
    if sum == ALPHA_1_SUM {
        Ok(file)
    } else {
        crate::error(format!(
            "Alpha 1's start file has the SHA-256 {sum}, and not its own"
        ))
    }
}

/// The whole row's outcome from its parts: a failure counts first, then a part that was not run.
#[must_use]
pub fn whole(parts: &[(Outcome, String)]) -> (Outcome, String) {
    let words: Vec<&str> = parts.iter().map(|(_, words)| words.as_str()).collect();
    let has = |outcome: Outcome| parts.iter().any(|(it, _)| *it == outcome);
    let outcome = if has(Outcome::Failed) {
        Outcome::Failed
    } else if has(Outcome::NotRun) || parts.is_empty() {
        Outcome::NotRun
    } else {
        Outcome::Passed
    };
    (outcome, words.join("; "))
}

#[cfg(test)]
mod tests;
