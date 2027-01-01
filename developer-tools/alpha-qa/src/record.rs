//! Reading the record, `intuence-log.txt`: the lines the machine wrote to its serial port.
//!
//! The firmware's lines come first, with the terminal codes it sends; they are taken away, and so
//! is every carriage return. What QA needs of the rest is a handful of lines, each found by words
//! that the kernel's own code gives them: the release identity, the boot's verdict, the alpha's
//! result, its picture, the two example programs' results, the last line, a panic, and the last
//! check that began.

use crate::{Result, error};

/// The kernel's lines begin so.
pub const KERNEL: &str = "intuence-kernel: ";
/// The boot loader's lines begin so.
pub const LOADER: &str = "intuence-boot: ";
/// The kernel's line with the release identity, after [`KERNEL`]: the product's name begins it.
pub const IDENTITY: &str = "Intuence Operating System ";
/// The verdict, after [`KERNEL`].
pub const VERDICT: &str = "boot verdict: ";
/// The alpha's result, after [`KERNEL`]: the same sentence as page 2's first.
pub const RESULT: &str = "alpha: RESULT: ";
/// The picture's line, after [`KERNEL`].
pub const PICTURE: &str = "alpha: the picture: ";
/// The last line of a boot that finished, in every package from before TASKS item 444.
pub const LAST: &str = "intuence-kernel: M1 entry complete; halting";
/// The line with which the checks end in every package from that item on. The typing program can begin behind it.
pub const CHECKS_ENDED: &str = "intuence-kernel: the checks have ended";
/// The parts of the computer that did not work, or were not tested, after [`KERNEL`]. The line is
/// there only if there is such a part.
pub const PARTS: &str = "alpha: did not work, or was not tested: ";
/// What a program in ring 3 wrote, after [`KERNEL`]: the kernel prefixes each line of it so.
pub const WRITTEN: &str = "user mode: write: ";
/// The isolation example's result, after [`KERNEL`] and [`WRITTEN`] (D5).
pub const ISOLATION: &str = "isolation: result: ";
/// The messages example's result, after [`KERNEL`] and [`WRITTEN`] (D5).
pub const MESSAGES: &str = "messages: result: ";
/// A panic's first line, after [`KERNEL`].
pub const PANIC: &str = "panic: ";
/// The line that a run of checks begins with, after [`KERNEL`], followed by the names of the
/// checks it decides, joined by [`BEGINS_BETWEEN`] (TASKS item 264, as its entry and
/// `framekernel`'s `bootproof::BEGINS` have it at `main` `3e63367a`).
pub const BEGINS: &str = "begins: ";
/// What stands between two names of one begin line.
pub const BEGINS_BETWEEN: &str = "; ";
/// A failed check's row, after [`KERNEL`], one line a check, under the result (TASKS item 264):
/// the last page's row, then ". " and its text where it has one. Above 1280 by 800, where the
/// pages are not shown, these rows say why the result is what it is (D9).
pub const FAILED_ROW: &str = "alpha: FAILED: ";
/// The line of a check that had nothing to test, after [`KERNEL`], one a check, under the result
/// (TASKS item 430): the check's name, then the reason in brackets.
pub const EMPTY_ROW: &str = "alpha: nothing to test: ";
/// How a result counts the checks that had nothing to test, after their number.
pub const HAD_NOTHING: &str = " had nothing to test";
/// What a kernel's line has where its timer came late, as on a busy computer, and its rate was right all the
/// same: `LATE_WORDS` in `framekernel/frame/src/apic.rs`, and no other line of the kernel's has it.
pub const LATE_TIMER: &str = "late under a hypervisor";
/// The mark of a failure that this machine expects, at the end of its row.
pub const EXPECTED_MARK: &str = " (expected here)";
/// How a result ends whose every failure is expected on this machine.
pub const AS_EXPECTED: &str = ", as expected here.";

/// The boot's verdict, as `boot verdict:` gives it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Verdict {
    /// Whether it says "degraded".
    pub degraded: bool,
    /// Checks that passed.
    pub passed: u32,
    /// Checks that ran.
    pub ran: u32,
    /// Checks that did not run.
    pub did_not_run: u32,
    /// The names of checks that could not be measured.
    pub not_measured: Vec<String>,
    /// The names of checks that could not check what they are for.
    pub not_checked: Vec<String>,
    /// The names of checks that ran and had nothing to test (TASKS item 430). They are not among
    /// those that passed.
    pub empty: Vec<String>,
    /// The names of checks that failed, each with what is withheld in brackets, as given.
    pub failed: Vec<String>,
}

impl Verdict {
    /// Every check of the boot: those that ran and those that did not.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.ran + self.did_not_run
    }

    /// How many checks that ran it names as not passed.
    #[must_use]
    pub fn named(&self) -> usize {
        self.not_measured.len() + self.not_checked.len() + self.empty.len() + self.failed.len()
    }

    /// Whether those that passed and those that it names make up all that ran, so that no check is
    /// counted twice and none is left out.
    #[must_use]
    pub fn adds_up(&self) -> bool {
        self.passed as usize + self.named() == self.ran as usize
    }

    /// Reads the words after "boot verdict: ".
    #[must_use]
    pub fn parse(words: &str) -> Option<Self> {
        let mut verdict = Self::default();
        let mut rest = words.trim_end();
        if let Some(after) = rest.strip_prefix("degraded: ") {
            verdict.degraded = true;
            rest = after;
        }
        let mut parts = rest.split("; ");
        let counts = parts.next()?.strip_suffix(" proofs passed")?;
        let (passed, ran) = counts.split_once(" of ")?;
        verdict.passed = passed.parse().ok()?;
        verdict.ran = ran.parse().ok()?;
        for part in parts {
            let names = |list: &str| list.split(", ").map(str::to_owned).collect();
            if let Some(skipped) = part.strip_suffix(" did not run") {
                verdict.did_not_run = skipped.parse().ok()?;
            } else if let Some(list) = part.strip_prefix("not measured: ") {
                verdict.not_measured = names(list);
            } else if let Some(list) = part.strip_prefix("not checked: ") {
                verdict.not_checked = names(list);
            } else if let Some(list) = part.strip_prefix("nothing to test: ") {
                verdict.empty = names(list);
            } else {
                // Any other part is a form this reader does not know.
                verdict.failed = names(part.strip_prefix("failed: ")?);
            }
        }
        Some(verdict)
    }

    /// The names of the failed checks without what is withheld: "NVMe (no storage)" is "NVMe".
    #[must_use]
    pub fn failed_names(&self) -> Vec<&str> {
        self.failed
            .iter()
            .map(|name| name.split(" (").next().unwrap_or(name))
            .collect()
    }
}

/// One failed check's row in the record ([`FAILED_ROW`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FailedRow<'a> {
    /// The check's name, as the verdict gives it.
    pub name: &'a str,
    /// Whether the row ends with [`EXPECTED_MARK`].
    pub expected: bool,
    /// The text after the row, if it has one.
    pub text: Option<&'a str>,
}

impl<'a> FailedRow<'a> {
    /// Reads the words after [`FAILED_ROW`].
    #[must_use]
    pub fn parse(words: &'a str) -> Self {
        let (row, text) = match words.split_once(". ") {
            Some((row, text)) => (row, Some(text)),
            None => (words.strip_suffix('.').unwrap_or(words), None),
        };
        Self {
            name: row.split(" (").next().unwrap_or(row),
            expected: row.ends_with(EXPECTED_MARK),
            text: text.filter(|t| !t.trim().is_empty()),
        }
    }
}

/// The record's line of one check that had nothing to test ([`EMPTY_ROW`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyRow<'a> {
    /// The check's name, as the verdict gives it.
    pub name: &'a str,
    /// The reason in brackets, or none if the line doesn't end with one.
    pub why: Option<&'a str>,
}

impl<'a> EmptyRow<'a> {
    /// Reads the words after [`EMPTY_ROW`].
    #[must_use]
    pub fn parse(words: &'a str) -> Self {
        let row = words
            .strip_suffix(')')
            .and_then(|rest| rest.rsplit_once(" ("));
        match row {
            Some((name, why)) => Self {
                name,
                why: Some(why).filter(|why| !why.trim().is_empty()),
            },
            None => Self {
                name: words,
                why: None,
            },
        }
    }
}

/// Which line ends the checks. A package's kernel writes it and its start file looks for it, so the start file says
/// which one it is (TASKS item 444). If the two don't fit each other, the record has no end for this tool either.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Last {
    /// [`LAST`].
    #[default]
    Halting,
    /// [`CHECKS_ENDED`].
    ChecksEnded,
}

impl Last {
    /// The line, whole.
    #[must_use]
    pub fn line(self) -> &'static str {
        match self {
            Self::Halting => LAST,
            Self::ChecksEnded => CHECKS_ENDED,
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Halting => Self::ChecksEnded,
            Self::ChecksEnded => Self::Halting,
        }
    }

    /// The one that `start_sh` looks for, the text of a package's own `start.sh`: one of the two, and not both.
    pub fn of(start_sh: &str) -> Result<Self> {
        match (start_sh.contains(LAST), start_sh.contains(CHECKS_ENDED)) {
            (true, false) => Ok(Self::Halting),
            (false, true) => Ok(Self::ChecksEnded),
            (both, _) => error(format!(
                "the package's start.sh looks for {} of the two lines that can end the checks, \"{LAST}\" and \"{CHECKS_ENDED}\"",
                if both { "both" } else { "neither" }
            )),
        }
    }
}

/// What QA reads in a record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    /// Every line, without terminal codes and carriage returns.
    pub lines: Vec<String>,
    /// Which line ends its checks.
    pub last: Last,
}

impl Record {
    /// [`Record::of`] a package from before TASKS item 444.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Self {
        Self::of(bytes, Last::Halting)
    }

    /// Reads the record's bytes. `last` is the package's. Bytes that are not UTF-8 are replaced, so a damaged record
    /// still reads up to its damage.
    #[must_use]
    pub fn of(bytes: &[u8], last: Last) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let lines = text
            .split('\n')
            .map(|line| without_codes(line).trim_end_matches('\r').to_owned())
            .collect::<Vec<_>>();
        let mut record = Self { lines, last };
        while record.lines.last().is_some_and(String::is_empty) {
            record.lines.pop();
        }
        record
    }

    /// The kernel's lines, each without [`KERNEL`].
    pub fn kernel(&self) -> impl Iterator<Item = &str> {
        self.lines
            .iter()
            .filter_map(|line| line.strip_prefix(KERNEL))
    }

    /// The words after `prefix` on the last kernel line that begins with it, or whose program
    /// wrote a line that begins with it ([`WRITTEN`]).
    #[must_use]
    pub fn last_after(&self, prefix: &str) -> Option<&str> {
        self.kernel().filter_map(|line| after(line, prefix)).last()
    }

    /// The lines before the first one that ends the checks, and those after it, or `None` if the boot did not write
    /// it.
    #[must_use]
    pub fn around_last(&self) -> Option<(&[String], &[String])> {
        let last = self.last.line();
        let at = self.lines.iter().position(|line| line == last)?;
        Some((&self.lines[..at], &self.lines[at + 1..]))
    }

    /// Why its end is the wrong one: it has the other line that can end the checks, which its package's start file
    /// doesn't look for.
    #[must_use]
    pub fn wrong_end(&self) -> Option<String> {
        let other = self.last.other().line();
        self.lines.iter().any(|line| line == other).then(|| {
            format!(
                "its record ends its checks with \"{other}\", and its start file looks for \"{}\"",
                self.last.line()
            )
        })
    }

    /// How many kernel lines begin with `prefix`, or have a program's line that does.
    #[must_use]
    pub fn count(&self, prefix: &str) -> usize {
        self.kernel()
            .filter(|line| after(line, prefix).is_some())
            .count()
    }

    /// The kernel's line with the release identity, without [`KERNEL`].
    #[must_use]
    pub fn identity(&self) -> Option<&str> {
        self.kernel().find(|line| line.starts_with(IDENTITY))
    }

    /// The boot's verdict, if the record has one that reads.
    #[must_use]
    pub fn verdict(&self) -> Option<Verdict> {
        self.last_after(VERDICT).and_then(Verdict::parse)
    }

    /// The alpha's result: the sentence after "RESULT: ".
    #[must_use]
    pub fn result(&self) -> Option<&str> {
        self.last_after(RESULT)
    }

    /// The picture's word: "worked", or what it says otherwise.
    #[must_use]
    pub fn picture(&self) -> Option<&str> {
        self.last_after(PICTURE)
    }

    /// Whether the boot wrote the line that ends its checks.
    #[must_use]
    pub fn finished(&self) -> bool {
        self.around_last().is_some()
    }

    /// The names on the last begin line (TASKS item 264): the run of checks that began last, one
    /// name where it decides one check. Only the kernel's own lines count, not a program's.
    #[must_use]
    pub fn last_begun(&self) -> Option<Vec<&str>> {
        self.kernel()
            .filter_map(|line| line.strip_prefix(BEGINS))
            .last()
            .map(|names| names.split(BEGINS_BETWEEN).collect())
    }

    /// How many begin lines the record has.
    #[must_use]
    pub fn begin_lines(&self) -> usize {
        self.kernel()
            .filter(|line| line.starts_with(BEGINS))
            .count()
    }

    /// Each failed check's row ([`FAILED_ROW`]), in the record's order.
    #[must_use]
    pub fn failed_rows(&self) -> Vec<FailedRow<'_>> {
        self.kernel()
            .filter_map(|line| line.strip_prefix(FAILED_ROW))
            .map(FailedRow::parse)
            .collect()
    }

    /// The line of each check that had nothing to test ([`EMPTY_ROW`]), in the record's order.
    #[must_use]
    pub fn empty_rows(&self) -> Vec<EmptyRow<'_>> {
        self.kernel()
            .filter_map(|line| line.strip_prefix(EMPTY_ROW))
            .map(EmptyRow::parse)
            .collect()
    }

    /// Why the result is what it is, as the record says it where no page is shown (TASKS item
    /// 264; D9 above 1280 by 800): a result that asks for no report, one row for each check the
    /// verdict names as failed, each marked expected here and with its text, and one line with its
    /// reason for each that had nothing to test (TASKS item 430). The words that say so, or what
    /// does not read so. Any other form is refused.
    pub fn reason(&self) -> std::result::Result<String, String> {
        let result = self.result().ok_or("the record has no result")?;
        let verdict = self
            .verdict()
            .ok_or("the record has no verdict that reads")?;
        let rows = self.failed_rows();
        let failed = verdict.failed_names();
        let (empty, empty_rows) = (&verdict.empty, self.empty_rows());
        let none_failed = failed.is_empty() && rows.is_empty();
        if none_failed && empty.is_empty() && empty_rows.is_empty() {
            return if result.starts_with("all ") && result.ends_with(" checks passed.") {
                Ok(format!("the result \"{result}\", and no check failed"))
            } else {
                Err(format!(
                    "no check failed, and the result \"{result}\" does not say all passed"
                ))
            };
        }
        if !result.ends_with(AS_EXPECTED) {
            return Err(format!(
                "the result \"{result}\" does not call its failures expected"
            ));
        }
        for name in &failed {
            let found = rows.iter().filter(|row| row.name == *name).count();
            if found != 1 {
                return Err(format!(
                    "the verdict's failed check \"{name}\" has {found} rows in the record, not 1"
                ));
            }
        }
        for row in &rows {
            if !failed.contains(&row.name) {
                return Err(format!(
                    "a row names \"{}\", which the verdict does not name as failed",
                    row.name
                ));
            }
            if !row.expected || row.text.is_none() {
                return Err(format!(
                    "the row for \"{}\" is not marked expected here with its text",
                    row.name
                ));
            }
        }
        for name in empty {
            let found = empty_rows.iter().filter(|row| row.name == name).count();
            if found != 1 {
                return Err(format!(
                    "\"{name}\", which had nothing to test by the verdict, has {found} lines in the record, not 1"
                ));
            }
        }
        for row in &empty_rows {
            if !empty.iter().any(|name| name == row.name) {
                return Err(format!(
                    "a line says that \"{}\" had nothing to test, and the verdict does not",
                    row.name
                ));
            }
            if row.why.is_none() {
                return Err(format!(
                    "the line for \"{}\", which had nothing to test, gives no reason",
                    row.name
                ));
            }
        }
        let mut words = format!("the result \"{result}\"");
        if !none_failed {
            let names: Vec<&str> = rows.iter().map(|row| row.name).collect();
            words += &format!(
                ", and a row with its text for each failed check, expected here: {}",
                names.join(", ")
            );
        }
        if !empty.is_empty() {
            words += &format!(
                ", and a line with its reason for each check that had nothing to test: {}",
                empty.join(", ")
            );
        }
        Ok(words)
    }

    /// The lines of a panic: from its first line to the end.
    #[must_use]
    pub fn panic(&self) -> &[String] {
        let first = self.lines.iter().position(|line| {
            line.strip_prefix(KERNEL)
                .is_some_and(|words| words.starts_with(PANIC))
        });
        first.map_or(&[], |at| &self.lines[at..])
    }

    /// Whether the record has its result before a panic's first line, both on the kernel's lines.
    #[must_use]
    pub fn result_before_panic(&self) -> bool {
        let first = |prefix: &str| {
            self.lines.iter().position(|line| {
                line.strip_prefix(KERNEL)
                    .is_some_and(|words| words.starts_with(prefix))
            })
        };
        matches!((first(RESULT), first(PANIC)), (Some(result), Some(panic)) if result < panic)
    }

    /// The record as text again, a line each.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = self.lines.join("\n");
        text.push('\n');
        text
    }
}

/// `line` without the terminal's control sequences (ESC, `[`, parameters, a final letter) and the
/// other control characters but tab.
fn without_codes(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&p) = chars.peek() {
                    chars.next();
                    if p.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else if c == '\t' || c == '\r' || !c.is_control() {
            out.push(c);
        }
    }
    out
}

/// The words after `prefix` in a kernel line: at its start, or at the start of what a program
/// wrote.
fn after<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    line.strip_prefix(prefix)
        .or_else(|| line.strip_prefix(WRITTEN)?.strip_prefix(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_parted_at_the_boots_first_last_line() {
        let text = |after: &str| format!("a\r\n{LAST}\r\n{after}");
        let of = |text: &str| {
            let record = Record::parse(text.as_bytes());
            let (before, after) = record.around_last()?;
            Some((before.join("|"), after.join("|")))
        };
        let parted = |after: &str| Some(("a".to_owned(), after.to_owned()));
        assert_eq!(of(&text("")), parted(""));
        assert_eq!(of(&text("b\r\nc\r\n")), parted("b|c"));
        // A second one is a line like any other.
        assert_eq!(of(&text(LAST)), parted(LAST));
        // A line that only holds the words is not that line.
        assert_eq!(of(&format!("a\n{LAST} no\n")), None);
        assert_eq!(of(""), None);
    }

    #[test]
    fn the_start_file_says_which_line_ends_the_checks() {
        assert_eq!(
            Last::of(include_str!("../tests/fixtures/start-alpha-1.sh")).unwrap(),
            Last::Halting
        );
        let of = |lines: &[&str]| {
            let text: String = lines
                .iter()
                .map(|line| format!("recorded '{line}'\n"))
                .collect();
            Last::of(&text).map_err(|why| why.0)
        };
        assert_eq!(of(&[CHECKS_ENDED]), Ok(Last::ChecksEnded));
        assert!(of(&[]).unwrap_err().contains("neither of the two"));
        assert!(
            of(&[LAST, CHECKS_ENDED])
                .unwrap_err()
                .contains("both of the two")
        );
    }

    #[test]
    fn a_kernel_and_a_start_file_that_do_not_fit_each_other_have_no_end() {
        for (last, line, other) in [
            (Last::Halting, LAST, CHECKS_ENDED),
            (Last::ChecksEnded, CHECKS_ENDED, LAST),
        ] {
            let of = |text: &str| Record::of(text.as_bytes(), last);
            let right = of(&format!("a\n{line}\nb\n"));
            assert!(right.finished());
            assert_eq!(right.wrong_end(), None);
            let wrong = of(&format!("a\n{other}\n"));
            assert!(!wrong.finished());
            let words = wrong.wrong_end().unwrap();
            assert!(
                words.contains(&format!("ends its checks with \"{other}\""))
                    && words.contains(&format!("looks for \"{line}\"")),
                "{words}"
            );
            // Both of them are wrong too, whichever comes first.
            for both in [format!("{line}\n{other}\n"), format!("{other}\n{line}\n")] {
                assert!(of(&both).wrong_end().is_some(), "{both}");
            }
        }
    }

    #[test]
    fn an_example_s_result_is_read_from_what_its_program_wrote() {
        let record = Record::parse(
            b"intuence-kernel: user mode: write: isolation: result: works. B could not change A's number.\n\
              intuence-kernel: isolation: the example began\n\
              intuence-kernel: user mode: write: messages: result: works. 3 messages went out.\n\
              intuence-kernel: user mode: write: a line that says isolation: result: elsewhere\n",
        );
        assert_eq!(record.count(ISOLATION), 1);
        assert_eq!(record.count(MESSAGES), 1);
        assert!(
            record
                .last_after(ISOLATION)
                .unwrap()
                .starts_with("works. B")
        );
        assert!(record.last_after(MESSAGES).unwrap().starts_with("works. 3"));
    }

    #[test]
    fn reads_a_verdict_in_each_form() {
        let one = Verdict::parse("degraded: 86 of 87 proofs passed; failed: speculation controls")
            .unwrap();
        assert!(one.degraded);
        assert_eq!((one.passed, one.ran, one.total()), (86, 87, 87));
        assert_eq!(one.failed, ["speculation controls"]);
        let all = Verdict::parse("87 of 87 proofs passed").unwrap();
        assert!(!all.degraded && all.failed.is_empty());
        let mixed = Verdict::parse(
            "degraded: 77 of 80 proofs passed; 7 did not run; not measured: wait timing; \
             not checked: network card; failed: NVMe (no storage), i8042",
        )
        .unwrap();
        assert_eq!(
            (mixed.passed, mixed.ran, mixed.did_not_run, mixed.total()),
            (77, 80, 7, 87)
        );
        assert_eq!(mixed.not_measured, ["wait timing"]);
        assert_eq!(mixed.not_checked, ["network card"]);
        assert_eq!(mixed.failed_names(), ["NVMe", "i8042"]);
        assert_eq!(Verdict::parse("degraded: lots"), None);
        assert_eq!(Verdict::parse("1 of 2 proofs passed; something else"), None);
    }

    /// TASKS item 430: the checks that had nothing to test stand in a list of their own, before
    /// the failed ones, and are among neither those nor the ones that passed.
    #[test]
    fn reads_the_checks_with_nothing_to_test_apart() {
        let one = Verdict::parse(
            "degraded: 86 of 88 proofs passed; nothing to test: IBPB at each change of process; \
             failed: speculation controls",
        )
        .unwrap();
        assert_eq!(one.empty, ["IBPB at each change of process"]);
        assert_eq!(one.failed, ["speculation controls"]);
        assert_eq!((one.passed, one.ran, one.named()), (86, 88, 2));
        assert!(one.degraded && one.adds_up());
        // Every part at once, in the verdict's order, and two names in one list.
        let every = Verdict::parse(
            "degraded: 76 of 82 proofs passed; 6 did not run; not measured: wait timing; \
             not checked: network card; nothing to test: i8042, keyboard; failed: NVMe (no \
             storage), display",
        )
        .unwrap();
        assert_eq!(every.empty, ["i8042", "keyboard"]);
        assert_eq!((every.named(), every.total()), (6, 88));
        assert!(every.adds_up());
        // Alone it isn't called degraded.
        let alone = Verdict::parse("87 of 88 proofs passed; nothing to test: i8042").unwrap();
        assert!(!alone.degraded && alone.adds_up());
        // Counted as passed too, or left out: then the numbers don't make up what ran.
        for wrong in [
            "88 of 88 proofs passed; nothing to test: i8042",
            "87 of 88 proofs passed",
            "86 of 88 proofs passed; nothing to test: i8042",
        ] {
            assert!(!Verdict::parse(wrong).unwrap().adds_up(), "{wrong}");
        }
    }

    #[test]
    fn reads_the_line_of_a_check_with_nothing_to_test() {
        let record = Record::parse(
            b"intuence-kernel: alpha: nothing to test: i8042 (not in this package yet)\n\
              intuence-kernel: user mode: write: alpha: nothing to test: a program's (words)\n\
              intuence-kernel: alpha: nothing to test: a name (with brackets) (no such guard here)\n\
              intuence-kernel: alpha: nothing to test: keyboard\n\
              intuence-kernel: alpha: nothing to test: display ( )\n",
        );
        let rows: Vec<_> = record
            .empty_rows()
            .iter()
            .map(|r| (r.name, r.why))
            .collect();
        assert_eq!(
            rows,
            [
                ("i8042", Some("not in this package yet")),
                ("a name (with brackets)", Some("no such guard here")),
                ("keyboard", None),
                ("display", None),
            ]
        );
    }

    #[test]
    fn takes_away_terminal_codes_and_returns() {
        let record = Record::parse(
            b"\x1b[2J\x1b[01;01H\x1b[=3hBdsDxe: loading\r\nintuence-kernel: Intuence Operating System 0.1.0-dev Framekernel (build 0)\r\n\n",
        );
        assert_eq!(record.lines[0], "BdsDxe: loading");
        assert_eq!(
            record.identity(),
            Some("Intuence Operating System 0.1.0-dev Framekernel (build 0)")
        );
        assert_eq!(record.lines.len(), 2);
    }

    #[test]
    fn finds_the_last_check_that_began_and_a_panic() {
        let record = Record::parse(
            b"intuence-kernel: begins: preemption; scheduler fairness\n\
              intuence-kernel: begins: rasterizer\n\
              intuence-kernel: a panic in a proof is not this\n\
              intuence-kernel: panic: panicked at src/x.rs:1:1: QA plant\n\
              intuence-kernel: backtrace: 3 frames\n",
        );
        assert_eq!(record.last_begun(), Some(vec!["rasterizer"]));
        assert_eq!(record.panic().len(), 2);
        assert!(!record.finished());
        assert_eq!(record.begin_lines(), 2);
    }

    #[test]
    fn a_begin_line_names_every_check_of_its_run() {
        let record = Record::parse(
            b"intuence-kernel: begins: clock sources\n\
              intuence-kernel: begins: NMI delivery; NMI stack\n",
        );
        assert_eq!(record.last_begun(), Some(vec!["NMI delivery", "NMI stack"]));
        assert_eq!(record.begin_lines(), 2);
    }

    #[test]
    fn the_provisional_prefix_and_a_program_s_line_are_no_begin_lines() {
        // The form this tool had before TASKS item 264 landed, and words a program wrote.
        let record = Record::parse(
            b"intuence-kernel: alpha: begins: rasterizer\n\
              intuence-kernel: user mode: write: begins: rasterizer\n\
              begins: rasterizer\n",
        );
        assert_eq!(record.last_begun(), None);
        assert_eq!(record.begin_lines(), 0);
    }

    #[test]
    fn reads_a_failure_s_row_in_each_form() {
        let row = FailedRow::parse(
            "speculation controls (expected here). QEMU's software processor has none of the guards.",
        );
        assert_eq!(row.name, "speculation controls");
        assert!(row.expected);
        assert!(row.text.unwrap().starts_with("QEMU's"));
        let row = FailedRow::parse("NVMe (no storage)");
        assert_eq!((row.name, row.expected, row.text), ("NVMe", false, None));
    }

    fn with_rows(result: &str, verdict: &str, rows: &[&str]) -> Record {
        let mut text = format!(
            "intuence-kernel: boot verdict: {verdict}\nintuence-kernel: alpha: RESULT: {result}\n"
        );
        for row in rows {
            text.push_str(&format!("intuence-kernel: alpha: FAILED: {row}\n"));
        }
        Record::parse(text.as_bytes())
    }

    #[test]
    fn a_reason_is_taken_only_in_item_264_s_form() {
        let verdict = "degraded: 86 of 87 proofs passed; failed: speculation controls";
        let good = "86 of 87 checks passed. 1 FAILED, as expected here.";
        let row = "speculation controls (expected here). QEMU's software processor has none.";
        let words = with_rows(good, verdict, &[row]).reason().unwrap();
        assert!(words.contains("speculation controls"), "{words}");
        let all = with_rows("all 87 checks passed.", "87 of 87 proofs passed", &[]);
        assert!(all.reason().is_ok());
        // Refused: no row, as before item 264; a result that asks for a report; a row not marked
        // expected; a row without its text; a row the verdict does not name; one row twice.
        let refused = [
            with_rows(good, verdict, &[]),
            with_rows(
                "86 of 87 checks passed. 1 FAILED (expected here). Please report it.",
                verdict,
                &[row],
            ),
            with_rows(
                good,
                verdict,
                &["speculation controls. QEMU's software processor."],
            ),
            with_rows(good, verdict, &["speculation controls (expected here)"]),
            with_rows(
                good,
                verdict,
                &[row, "NUMA distances (expected here). A text."],
            ),
            with_rows(good, verdict, &[row, row]),
            with_rows("all 87 checks passed.", "87 of 87 proofs passed", &[row]),
            Record::parse(b"intuence-kernel: alpha: RESULT: all 87 checks passed.\n"),
        ];
        for (at, record) in refused.iter().enumerate() {
            assert!(record.reason().is_err(), "{at}: {:?}", record.reason());
        }
    }

    /// TASKS item 430: above 1280 by 800 the record says too which checks had nothing to test, one
    /// line each with its reason, beside a failure and without one.
    #[test]
    fn a_reason_names_the_checks_with_nothing_to_test() {
        const LINE: &str = "intuence-kernel: alpha: nothing to test: IBPB at each change of process (no such guard here)\n";
        let row = "speculation controls (expected here). QEMU's software processor has none.";
        let record = |verdict: &str, result: &str, rows: &[&str], lines: &str| {
            let text = with_rows(result, verdict, rows).text() + lines;
            Record::parse(text.as_bytes())
        };
        let empty = "nothing to test: IBPB at each change of process";
        let beside =
            format!("degraded: 82 of 84 proofs passed; {empty}; failed: speculation controls");
        let both = "82 of 84 checks passed. 1 FAILED and 1 had nothing to test, as expected here.";
        let words = record(&beside, both, &[row], LINE).reason().unwrap();
        assert!(
            words.contains("expected here: speculation controls, and"),
            "{words}"
        );
        assert!(
            words.ends_with("nothing to test: IBPB at each change of process"),
            "{words}"
        );
        let alone = format!("83 of 84 proofs passed; {empty}");
        let one = "83 of 84 checks passed. 1 had nothing to test, as expected here.";
        let words = record(&alone, one, &[], LINE).reason().unwrap();
        assert!(!words.contains("failed check"), "{words}");
        // Refused: no line; two; one without its reason; one for a check that the verdict doesn't
        // name, beside its own or alone; a result that asks for a report, or says that all passed.
        let other = LINE.replace("IBPB at each change of process", "i8042");
        let all = "all 84 checks passed.";
        let refused = [
            record(&beside, both, &[row], ""),
            record(&beside, both, &[row], &LINE.repeat(2)),
            record(&alone, one, &[], &LINE.replace(" (no such guard here)", "")),
            record(&alone, one, &[], &(LINE.to_owned() + &other)),
            record("84 of 84 proofs passed", all, &[], LINE),
            record(
                &alone,
                "83 of 84 checks passed. 1 had nothing to test. Please report it.",
                &[],
                LINE,
            ),
            record(&alone, all, &[], LINE),
        ];
        for (at, record) in refused.iter().enumerate() {
            assert!(record.reason().is_err(), "{at}: {:?}", record.reason());
        }
    }
}
