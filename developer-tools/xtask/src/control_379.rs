//! TASKS item 379's second control, on the branch `ci-control/t379-boots-2` only and never merged: one commit's boots on
//! QEMU 11.1.3 and on 11.2.0, with nothing of what differs hidden behind the first difference.
//!
//! On `main`, a boot's test names the first line it misses, and a run stops at its first failed boot. Here:
//! - every missing line of a boot is listed ([`Missing::of`]). A boot that got to its last line all the same goes on to
//!   its later checks, whose results are said beside the list ([`also`], [`said`]). One that didn't get there has no
//!   later check, as on `main`;
//! - a failed boot doesn't stop the run. Each boot is recorded ([`ran`]), and [`closing`] lists the failures at the end
//!   and fails the command. So a command's own "passed" line says only that the command got to its end;
//! - every boot is listed at the end, and counted by its machine, so that a boot one version skipped can't look like a
//!   pass;
//! - a failure that comes after another one on the same machine says so;
//! - a panic boot is started again only when a late processor was all that was wrong ([`only_late`]), as on `main`;
//! - QEMU's error output is printed for every boot ([`say_stderr`]);
//! - an AMD boot's IVRS is printed where the boot has QEMU's monitor ([`say_ivrs`]). A reading that fails is the
//!   control's own fault and says so in words of its own. It fails no boot, and the comparison job counts it.
//!
//! Nothing here changes a line that a boot is tested for, or shortens a wait. A boot read from the screen alone still
//! names only the first line it misses.
//!
//! **A listed line can be a false one.** If the text of a missing line comes again further on, it is found there, and the
//! lines in between are listed in its place. `main`'s test has the same limit. So a boot whose missing lines are not the
//! predicted ones has its serial log read before anything is called a difference.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::{Result, serial};

/// What every line of this control begins with, for the comparison of the two versions' logs.
const FRONT: &str = "xtask: control 379: ";

/// The machine of a boot that was given no line to name it.
const NO_MACHINE: &str = "no machine named";

/// The words after the number of missing lines, which [`only_late`] looks for too.
const MISSING: &str = "line(s) missing, each looked for in its order:";

/// The words between two failed checks of one boot, which [`only_late`] looks for too.
const ALSO: &str = "\n    and also: ";

/// The lines a boot's test looked for and didn't find.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Missing {
    pub(crate) lines: Vec<String>,
    /// The last line of all was found, so the boot got to its end.
    pub(crate) reached_the_end: bool,
}

impl Missing {
    /// Looks for each of `markers` in `text` after the one found before it. Whether any is missing at all is what
    /// `main`'s own test says, `serial::first_missing`. A line that is missing leaves the place where the next one is
    /// looked for as it was.
    pub(crate) fn of(text: &str, markers: &[&str]) -> Missing {
        let mut lines = Vec::new();
        let mut reached_the_end = true;
        if serial::first_missing(text, markers).is_some() {
            let mut rest = text;
            for marker in markers {
                if let Some(at) = rest.find(marker) {
                    rest = rest.get(at + marker.len()..).unwrap_or("");
                    reached_the_end = true;
                } else {
                    lines.push((*marker).to_string());
                    reached_the_end = false;
                }
            }
        }
        Missing {
            lines,
            reached_the_end,
        }
    }
}

/// A boot whose time ran out. Its missing lines go into `missing`. It is no error yet if the boot got to its last line,
/// so that its later checks run.
pub(crate) fn ran_out(
    text: &str,
    markers: &[&str],
    missing: &mut Vec<String>,
    timeout: Duration,
) -> Result {
    let found = Missing::of(text, markers);
    *missing = found.lines;
    if found.reached_the_end {
        return Ok(());
    }
    Err(format!(
        "its last line did not come within {}s, so no later check ran",
        timeout.as_secs()
    ))
}

/// One more check of a boot. If the boot got to its last line (`ended`), the check runs whatever the ones before it came
/// to, and each failure is kept. If not, it doesn't run.
pub(crate) fn also(verdict: Result, ended: bool, check: impl FnOnce() -> Result) -> Result {
    if !ended {
        return verdict;
    }
    match (verdict, check()) {
        (verdict, Ok(())) => verdict,
        (Ok(()), Err(e)) => Err(e),
        (Err(first), Err(e)) => Err(format!("{first}{ALSO}{e}")),
    }
}

/// A boot's verdict, from its missing lines and from what else it came to.
pub(crate) fn said(missing: &[String], rest: Result) -> Result {
    if missing.is_empty() {
        return rest;
    }
    let mut text = format!("{} {MISSING}", missing.len());
    for (n, line) in missing.iter().enumerate() {
        text.push_str(&format!("\n    {}. {line:?}", n + 1));
    }
    match rest {
        Ok(()) => text.push_str("\n    every later check of this boot passed"),
        Err(e) => text.push_str(&format!("{ALSO}{e}")),
    }
    Err(text)
}

/// Whether `late` is all that was wrong with a boot that failed with `error`: no line was missing, and no other check
/// failed.
pub(crate) fn only_late(error: &str, late: &str) -> bool {
    error.contains(late) && !error.contains(MISSING) && !error.contains(ALSO)
}

/// One boot that was run.
struct Boot {
    machine: String,
    label: String,
    failure: Option<String>,
    /// An earlier boot on the same machine failed.
    after_a_failure: bool,
}

impl Boot {
    fn name(&self) -> String {
        format!("[{}] {}", self.machine, self.label)
    }

    fn whole(&self) -> String {
        let name = self.name();
        match &self.failure {
            None => format!("{name}: passed"),
            Some(e) if self.after_a_failure => {
                format!("{name}: FAILED, after a failure on this machine: {e}")
            }
            Some(e) => format!("{name}: FAILED: {e}"),
        }
    }
}

/// Every boot of this command, in the order they ran.
struct Record {
    boots: Vec<Boot>,
}

impl Record {
    const fn new() -> Record {
        Record { boots: Vec::new() }
    }

    /// Records a boot and returns the line that says so.
    fn add(&mut self, machine: Option<&str>, label: &str, verdict: Result) -> String {
        let machine = machine.unwrap_or(NO_MACHINE).to_string();
        let after_a_failure = self
            .boots
            .iter()
            .any(|boot| boot.machine == machine && boot.failure.is_some());
        let boot = Boot {
            machine,
            label: label.to_string(),
            failure: verdict.err(),
            after_a_failure,
        };
        let line = format!("{FRONT}boot {}: {}", self.boots.len() + 1, boot.whole());
        self.boots.push(boot);
        line
    }

    /// How many boots each machine had, in the order the machines came.
    fn counts(&self) -> Vec<(&str, usize)> {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for boot in &self.boots {
            match counts.iter_mut().find(|(name, _)| *name == boot.machine) {
                Some((_, n)) => *n += 1,
                None => counts.push((&boot.machine, 1)),
            }
        }
        counts
    }

    /// The command's last lines, and its result: `run`'s own error, the failed boots, or both.
    fn closing(&self, run: Result) -> (Vec<String>, Result) {
        if self.boots.is_empty() {
            return (Vec::new(), run);
        }
        let mut lines = Vec::new();
        for (n, boot) in self.boots.iter().enumerate() {
            lines.push(format!("{FRONT}ran {}: {}", n + 1, boot.name()));
        }
        for (machine, n) in self.counts() {
            lines.push(format!("{FRONT}{n} boot(s) on {machine}"));
        }
        let failed: Vec<&Boot> = self.boots.iter().filter(|b| b.failure.is_some()).collect();
        for boot in &failed {
            lines.push(format!("{FRONT}{}", boot.whole()));
        }
        lines.push(format!(
            "{FRONT}in all, {} boot(s) ran and {} failed",
            self.boots.len(),
            failed.len()
        ));
        if !failed.is_empty() {
            lines.push(format!(
                "{FRONT}a \"passed\" line of the whole command, above, says only that the command got to its end"
            ));
        }
        let result = match (run, failed.len()) {
            (run, 0) => run,
            (Ok(()), n) => Err(format!("{n} boot(s) failed, each listed above")),
            (Err(e), n) => Err(format!("{e}; and {n} boot(s) failed, each listed above")),
        };
        (lines, result)
    }
}

static RECORD: Mutex<Record> = Mutex::new(Record::new());

/// Records what a boot came to, and says it. The run goes on, so this is never an error.
pub(crate) fn ran(machine: Option<&str>, label: &str, verdict: Result) -> Result {
    let line = RECORD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .add(machine, label, verdict);
    println!("{line}");
    Ok(())
}

/// The end of a command that boots: its boots, its failures, and its result.
pub(crate) fn closing(run: Result) -> Result {
    let (lines, result) = RECORD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .closing(run);
    for line in lines {
        println!("{line}");
    }
    result
}

/// Prints what QEMU wrote on its standard error in a boot, passed or failed, each line named.
pub(crate) fn say_stderr(label: &str, stderr: &str) {
    for line in stderr_lines(label, stderr) {
        println!("{line}");
    }
}

fn stderr_lines(label: &str, stderr: &str) -> Vec<String> {
    let mut lines: Vec<String> = stderr
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| format!("{FRONT}{label}: QEMU's stderr: {line}"))
        .collect();
    if lines.is_empty() {
        lines.push(format!("{FRONT}{label}: QEMU's stderr has nothing"));
    }
    lines
}

/// Prints an AMD boot's IVRS, 16 bytes a row, each row with its offset, or that the control could not read it.
pub(crate) fn say_ivrs(label: &str, read: Result<Vec<u8>>) {
    for line in ivrs_lines(label, read) {
        println!("{line}");
    }
}

fn ivrs_lines(label: &str, read: Result<Vec<u8>>) -> Vec<String> {
    let bytes = match read {
        Ok(bytes) => bytes,
        Err(e) => {
            return vec![format!(
                "{FRONT}{label}: the control could not read the IVRS, which says nothing of this boot: {e}"
            )];
        }
    };
    let mut lines = vec![format!("{FRONT}{label}: IVRS: {} bytes", bytes.len())];
    for row in rows(&bytes) {
        lines.push(format!("{FRONT}{label}: IVRS: {row}"));
    }
    lines
}

fn rows(bytes: &[u8]) -> Vec<String> {
    bytes
        .chunks(16)
        .enumerate()
        .map(|(n, row)| {
            let hex: Vec<String> = row.iter().map(|byte| format!("{byte:02x}")).collect();
            format!("{:04x}: {}", n * 16, hex.join(" "))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn failed(e: &str) -> Result {
        Err(e.to_string())
    }

    #[test]
    fn a_boot_with_every_line_in_order_misses_none() {
        let missing = Missing::of("one\ntwo\nthree\n", &["one", "two", "three"]);
        assert_eq!(missing.lines, Vec::<String>::new());
        assert!(missing.reached_the_end);
    }

    #[test]
    fn every_missing_line_is_listed_and_the_ones_after_it_are_still_found() {
        let markers = ["one", "two", "three", "four", "five"];
        let missing = Missing::of("one\nthree\nfive\n", &markers);
        assert_eq!(missing.lines, ["two", "four"]);
        assert!(missing.reached_the_end);
    }

    #[test]
    fn a_line_out_of_its_order_is_missing() {
        let missing = Missing::of("two\none\nthree\n", &["one", "two", "three"]);
        assert_eq!(missing.lines, ["two"]);
        assert!(missing.reached_the_end);
    }

    #[test]
    fn a_boot_without_its_last_line_did_not_reach_its_end() {
        let missing = Missing::of("one\ntwo\n", &["one", "two", "three"]);
        assert_eq!(missing.lines, ["three"]);
        assert!(!missing.reached_the_end);
    }

    #[test]
    fn the_first_one_listed_is_the_one_main_s_test_names() {
        let markers = ["a", "b", "c"];
        for text in ["", "a", "a b c", "c b a", "b c", "a c", "a b", "a a b c"] {
            let missing = Missing::of(text, &markers);
            let first = missing.lines.first().map(String::as_str);
            assert_eq!(first, serial::first_missing(text, &markers), "{text:?}");
        }
    }

    #[test]
    fn a_boot_out_of_time_goes_on_only_if_it_got_to_its_last_line() {
        let markers = ["one", "two", "three"];
        let mut missing = Vec::new();
        assert_eq!(ran_out("one three", &markers, &mut missing, MINUTE), Ok(()));
        assert_eq!(missing, ["two"]);
        let e = ran_out("one", &markers, &mut missing, MINUTE).unwrap_err();
        assert_eq!(missing, ["two", "three"]);
        assert!(e.contains("within 60s"), "{e}");
    }

    #[test]
    fn a_later_check_runs_after_a_failed_one_only_if_the_boot_ended() {
        assert_eq!(also(Ok(()), true, || Ok(())), Ok(()));
        assert_eq!(also(Ok(()), true, || failed("b")), failed("b"));
        assert_eq!(also(failed("a"), true, || Ok(())), failed("a"));
        let both = also(failed("a"), true, || failed("b")).unwrap_err();
        assert_eq!(both, "a\n    and also: b");
        let mut checked = false;
        let verdict = also(failed("a"), false, || {
            checked = true;
            failed("b")
        });
        assert_eq!(verdict, failed("a"));
        assert!(!checked);
    }

    #[test]
    fn what_else_a_boot_came_to_is_said_beside_its_missing_lines() {
        let two = ["two".to_string()];
        assert_eq!(said(&[], Ok(())), Ok(()));
        assert_eq!(said(&[], failed("late")), failed("late"));
        let passed = said(&two, Ok(())).unwrap_err();
        assert!(passed.starts_with("1 line(s) missing"), "{passed}");
        assert!(passed.contains("1. \"two\""), "{passed}");
        assert!(passed.ends_with("every later check of this boot passed"));
        let both = said(&two, failed("late")).unwrap_err();
        assert!(both.contains("1. \"two\""), "{both}");
        assert!(both.ends_with("and also: late"), "{both}");
    }

    #[test]
    fn a_boot_is_only_late_if_nothing_else_was_wrong() {
        assert!(only_late("boot-test (x) failed: too late", "too late"));
        assert!(!only_late("boot-test (x) failed: another", "too late"));
        let missing = said(&["two".to_string()], failed("too late")).unwrap_err();
        assert!(!only_late(&missing, "too late"));
        let another = also(failed("too late"), true, || failed("another")).unwrap_err();
        assert!(!only_late(&another, "too late"));
    }

    #[test]
    fn a_later_failure_on_the_same_machine_says_it_came_after_one() {
        let mut record = Record::new();
        let line = record.add(Some("amd"), "kernel boot", failed("e1"));
        assert!(line.ends_with("boot 1: [amd] kernel boot: FAILED: e1"));
        let line = record.add(Some("amd"), "unsigned kernel", Ok(()));
        assert!(line.ends_with("boot 2: [amd] unsigned kernel: passed"));
        let line = record.add(Some("amd"), "wrong key", failed("e2"));
        assert!(line.ends_with("wrong key: FAILED, after a failure on this machine: e2"));
        // Another machine's first failure doesn't.
        let line = record.add(Some("intel"), "kernel boot", failed("e3"));
        assert!(line.ends_with("[intel] kernel boot: FAILED: e3"));
    }

    #[test]
    fn every_boot_is_listed_and_counted_whatever_it_came_to() {
        let mut record = Record::new();
        record.add(None, "a", Ok(()));
        record.add(Some("amd"), "b", failed("e"));
        record.add(None, "c", Ok(()));
        assert_eq!(record.counts(), [(NO_MACHINE, 2), ("amd", 1)]);
        let (lines, _) = record.closing(Ok(()));
        let said: Vec<&str> = lines
            .iter()
            .map(|line| line.strip_prefix(FRONT).unwrap())
            .collect();
        assert_eq!(
            said[..7],
            [
                "ran 1: [no machine named] a",
                "ran 2: [amd] b",
                "ran 3: [no machine named] c",
                "2 boot(s) on no machine named",
                "1 boot(s) on amd",
                "[amd] b: FAILED: e",
                "in all, 3 boot(s) ran and 1 failed",
            ]
        );
    }

    #[test]
    fn a_failed_boot_fails_the_command_and_the_command_s_own_error_is_kept() {
        let mut record = Record::new();
        assert_eq!(record.closing(Ok(())), (Vec::new(), Ok(())));
        assert_eq!(record.closing(failed("own")).1, failed("own"));
        record.add(None, "a", Ok(()));
        assert_eq!(record.closing(Ok(())).1, Ok(()));
        assert_eq!(record.closing(failed("own")).1, failed("own"));
        record.add(None, "b", failed("e"));
        let alone = record.closing(Ok(())).1.unwrap_err();
        assert!(alone.starts_with("1 boot(s) failed"), "{alone}");
        let both = record.closing(failed("own")).1.unwrap_err();
        assert!(both.starts_with("own; and 1 boot(s) failed"), "{both}");
    }

    #[test]
    fn qemu_s_error_output_is_named_line_by_line_and_silence_is_said() {
        assert_eq!(
            stderr_lines("x", "one\n\n  two\n"),
            [
                "xtask: control 379: x: QEMU's stderr: one",
                "xtask: control 379: x: QEMU's stderr:   two",
            ]
        );
        let nothing = ["xtask: control 379: x: QEMU's stderr has nothing"];
        assert_eq!(stderr_lines("x", " \n"), nothing);
    }

    #[test]
    fn a_line_whose_text_comes_later_has_the_lines_in_between_listed_in_its_place() {
        // The limit the header states: "b" is not in its place, and comes after "d".
        let missing = Missing::of("a c d b e", &["a", "b", "c", "d", "e"]);
        assert_eq!(missing.lines, ["c", "d"]);
        assert!(missing.reached_the_end);
    }

    #[test]
    fn a_table_that_was_not_read_has_words_of_its_own() {
        assert_eq!(
            ivrs_lines("x", Ok(vec![0x49, 0x56])),
            [
                "xtask: control 379: x: IVRS: 2 bytes",
                "xtask: control 379: x: IVRS: 0000: 49 56",
            ]
        );
        let lines = ivrs_lines("x", Err("no answer".into()));
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("the control could not read the IVRS"));
        assert!(lines[0].ends_with("no answer"));
        assert!(!lines[0].contains("FAILED"));
    }

    #[test]
    fn a_table_is_shown_in_rows_of_sixteen() {
        let bytes: Vec<u8> = (0..18).collect();
        assert_eq!(
            rows(&bytes),
            [
                "0000: 00 01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f",
                "0010: 10 11"
            ]
        );
        assert!(rows(&[]).is_empty());
    }
}
