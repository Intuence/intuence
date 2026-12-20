//! `cargo xtask same-records BEFORE AFTER --count N` (TASKS items 384 and 386; the Founder session's first
//! addition to batch b36's plan, owner item 441): for every start the loader refuses in the tests, the whole serial
//! record with the batch's loader is the same, byte for byte, as with the loader built from main.
//!
//! BEFORE and AFTER are folders of serial records, `boot-test-<label>.log` as a boot command writes them, each from
//! one side's own run: main's tree before, the batch's after. A record is a refusal's if one of its lines is the first
//! of the loader's closing lines ([`LOADER_CLOSING`]) or its hand-back line ([`HAND_BACK`]). In every build but
//! the one for a real computer, every refusal ends under one of the two (`intuence_boot_uefi::ending`), and a panic of
//! the loader's under the first. Every other record is left out, whatever it holds.
//!
//! It stops, with lines that begin `STOP:`, if the two sides do not have the same refusal records by name, if either
//! side has other than `N` of them, or if any pair differs in a byte; for a pair that differs it names the first line
//! that does. Every pair is compared before it stops, so the report is whole. It boots nothing and takes no turn: the
//! boots are the two runs'.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::Result;
use crate::alpha::LOADER_CLOSING;
use crate::real_computer::HAND_BACK;

/// `cargo xtask same-records BEFORE AFTER --count N`: prints each refusal record's name, both sizes and the result,
/// then the verdict; fails if anything stopped.
pub(crate) fn run(before: &str, after: &str, count: &str) -> Result {
    let count: usize = count
        .parse()
        .map_err(|_| format!("same-records: --count {count:?} is not a number"))?;
    let report = compare(Path::new(before), Path::new(after), count)?;
    for pair in &report.pairs {
        let result = match &pair.differs {
            None => "the same".to_string(),
            Some(at) => format!("DIFFERENT, {at}"),
        };
        println!(
            "xtask: same-records: {}: {} bytes before, {} after: {result}",
            pair.name, pair.before, pair.after
        );
    }
    if report.stops.is_empty() {
        println!(
            "xtask: same-records: {count} refusal records, each the same byte for byte in {before} and {after}"
        );
        Ok(())
    } else {
        for stop in &report.stops {
            println!("STOP: same-records: {stop}");
        }
        Err(format!(
            "same-records: {} STOP lines, above",
            report.stops.len()
        ))
    }
}

/// What [`compare`] found: each pair of records of the same name, and each reason to stop.
#[derive(Debug, Default)]
struct Report {
    pairs: Vec<Pair>,
    stops: Vec<String>,
}

/// One refusal record of the same name on both sides.
#[derive(Debug)]
struct Pair {
    name: String,
    before: usize,
    after: usize,
    /// Where the two differ first, if they do.
    differs: Option<String>,
}

/// Compares the refusal records of `before` and `after`. `Err` only if a folder cannot be read; a difference is a
/// stop in the report.
fn compare(before: &Path, after: &Path, count: usize) -> Result<Report> {
    let mut report = Report::default();
    let canonical = |dir: &Path| {
        dir.canonicalize()
            .map_err(|e| format!("same-records: {}: {e}", dir.display()))
    };
    if canonical(before)? == canonical(after)? {
        report.stops.push(format!(
            "{} is BEFORE and AFTER both: a folder compared with itself shows nothing",
            before.display()
        ));
        return Ok(report);
    }
    let old = refusal_records(before)?;
    let new = refusal_records(after)?;
    for (side, records) in [("BEFORE", &old), ("AFTER", &new)] {
        if records.len() != count {
            report.stops.push(format!(
                "{side} has {} refusal records, not {count}",
                records.len()
            ));
        }
    }
    let old_names: BTreeSet<&String> = old.iter().map(|(name, _)| name).collect();
    let new_names: BTreeSet<&String> = new.iter().map(|(name, _)| name).collect();
    for name in old_names.difference(&new_names) {
        report
            .stops
            .push(format!("{name} is a refusal record in BEFORE only"));
    }
    for name in new_names.difference(&old_names) {
        report
            .stops
            .push(format!("{name} is a refusal record in AFTER only"));
    }
    for (name, old_path) in &old {
        let Some((_, new_path)) = new.iter().find(|(other, _)| other == name) else {
            continue;
        };
        let a = read(old_path)?;
        let b = read(new_path)?;
        let differs = (a != b).then(|| first_difference(&a, &b));
        if let Some(at) = &differs {
            report.stops.push(format!("{name}: {at}"));
        }
        report.pairs.push(Pair {
            name: name.clone(),
            before: a.len(),
            after: b.len(),
            differs,
        });
    }
    Ok(report)
}

/// The `*.log` files directly in `dir` that are a refusal's record ([`is_refusal`]), by name, in order.
fn refusal_records(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let entries = fs::read_dir(dir).map_err(|e| format!("same-records: {}: {e}", dir.display()))?;
    let mut records = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("same-records: {}: {e}", dir.display()))?
            .path();
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string)
        else {
            continue;
        };
        if !name.ends_with(".log") || !path.is_file() {
            continue;
        }
        if is_refusal(&read(&path)?) {
            records.push((name, path));
        }
    }
    records.sort();
    Ok(records)
}

/// Whether one line of `record`, without a carriage return at its end, is the loader's first closing line or its
/// hand-back line, whole.
fn is_refusal(record: &[u8]) -> bool {
    record.split(|&b| b == b'\n').any(|line| {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        line == LOADER_CLOSING[0].as_bytes() || line == HAND_BACK.as_bytes()
    })
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("same-records: {}: {e}", path.display()))
}

/// The first line, counted from 1, at which `a` and `b` differ, with both sides of it, newline included, so that a
/// line that only one side ends is named too.
fn first_difference(a: &[u8], b: &[u8]) -> String {
    let mut old = a.split_inclusive(|&x| x == b'\n');
    let mut new = b.split_inclusive(|&x| x == b'\n');
    let mut line = 1;
    loop {
        match (old.next(), new.next()) {
            (Some(x), Some(y)) if x == y => line += 1,
            (x, y) => {
                let show = |side: Option<&[u8]>| {
                    side.map_or_else(
                        || "nothing".to_string(),
                        |s| format!("{:?}", String::from_utf8_lossy(s)),
                    )
                };
                return format!("line {line} differs: before {}, after {}", show(x), show(y));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A refusal's record as a boot leaves it: the firmware's lines, the loader's reason, the closing lines.
    fn refused(reason: &str) -> String {
        format!(
            "BdsDxe: loading Boot0002 \"UEFI QEMU HARDDISK\"\nintuence-boot: {reason}\n{}\n{}\n",
            LOADER_CLOSING[0], LOADER_CLOSING[1]
        )
    }

    /// A refusal's record whose watchdog could not be disarmed.
    fn handed_back(reason: &str) -> String {
        format!("intuence-boot: {reason}\n{HAND_BACK}\nBdsDxe: failed to start Boot0002\n")
    }

    /// A kernel boot's record, which is no refusal's.
    const BOOTED: &str = "intuence-boot: exiting boot services\nintuence-kernel: boot complete\n";

    /// Two new, empty folders for one test, under the target directory, each filled with `files`.
    fn sides(test: &str, before: &[(&str, &str)], after: &[(&str, &str)]) -> (PathBuf, PathBuf) {
        let root = crate::target_dir()
            .join("xtask")
            .join("same-records-tests")
            .join(test);
        let _ = fs::remove_dir_all(&root);
        let fill = |side: &str, files: &[(&str, &str)]| {
            let dir = root.join(side);
            fs::create_dir_all(&dir).expect("a scratch directory");
            for (name, text) in files {
                fs::write(dir.join(name), text).expect("a record");
            }
            dir
        };
        (fill("before", before), fill("after", after))
    }

    fn stops(
        test: &str,
        before: &[(&str, &str)],
        after: &[(&str, &str)],
        count: usize,
    ) -> Vec<String> {
        let (old, new) = sides(test, before, after);
        compare(&old, &new, count).expect("readable folders").stops
    }

    /// The pass: each refusal record the same on both sides, by either ending, and the kernel's boot left out.
    #[test]
    fn the_same_records_pass() {
        let tampered = refused("kernel rejected: bad signature");
        let held = handed_back("this processor is below");
        let files = [
            ("boot-test-tampered-kernel.log", tampered.as_str()),
            ("boot-test-held.log", held.as_str()),
            ("boot-test-kernel-boot.log", BOOTED),
        ];
        let (old, new) = sides("pass", &files, &files);
        let report = compare(&old, &new, 2).expect("readable folders");
        assert_eq!(report.stops, Vec::<String>::new());
        let names: Vec<&str> = report.pairs.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["boot-test-held.log", "boot-test-tampered-kernel.log"]
        );
        assert!(
            report
                .pairs
                .iter()
                .all(|p| p.before == p.after && p.differs.is_none())
        );
    }

    /// Control: one byte planted in the second line stops, naming that line.
    #[test]
    fn one_byte_planted_stops() {
        let old = refused("kernel rejected: bad signature");
        let new = old.replacen("bad", "bAd", 1);
        let found = stops("byte", &[("a.log", &old)], &[("a.log", &new)], 1);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("a.log: line 2 differs: "), "{found:?}");
    }

    /// Control: a refusal record on one side only stops, on either side, and so does the count it leaves.
    #[test]
    fn a_record_on_one_side_only_stops() {
        let text = refused("kernel rejected");
        let both = [("a.log", text.as_str())];
        let more = [("a.log", text.as_str()), ("b.log", text.as_str())];
        let found = stops("one-side-after", &both, &more, 1);
        assert!(
            found.contains(&"b.log is a refusal record in AFTER only".to_string()),
            "{found:?}"
        );
        assert!(
            found.contains(&"AFTER has 2 refusal records, not 1".to_string()),
            "{found:?}"
        );
        let found = stops("one-side-before", &more, &both, 2);
        assert!(
            found.contains(&"b.log is a refusal record in BEFORE only".to_string()),
            "{found:?}"
        );
    }

    /// Control: a byte more at the end, a newline here, stops at the line only one side has.
    #[test]
    fn a_trailing_byte_stops() {
        let old = refused("kernel rejected");
        let new = format!("{old}\n");
        let found = stops("trailing", &[("a.log", &old)], &[("a.log", &new)], 1);
        assert_eq!(
            found,
            ["a.log: line 5 differs: before nothing, after \"\\n\"".to_string()]
        );
    }

    /// Control: fewer refusal records than the count stops, on each side, and so do more.
    #[test]
    fn too_few_stops() {
        let text = refused("kernel rejected");
        let one = [("a.log", text.as_str())];
        assert_eq!(
            stops("too-few", &one, &one, 13),
            [
                "BEFORE has 1 refusal records, not 13".to_string(),
                "AFTER has 1 refusal records, not 13".to_string()
            ]
        );
        assert_eq!(stops("too-many", &one, &one, 0).len(), 2);
    }

    /// Control: a log that is no refusal's is left out, even on one side only and different; so is a line that only
    /// holds the closing words inside it, a file that is not a `.log`, and a real computer's key lines.
    #[test]
    fn a_log_that_is_no_refusal_s_is_left_out() {
        let text = refused("kernel rejected");
        let inside = format!("x {}\n", LOADER_CLOSING[0]);
        let keys = format!(
            "{}\n{}\n",
            crate::real_computer::KEY_LINES[0],
            crate::real_computer::KEY_LINES[1]
        );
        let found = stops(
            "left-out",
            &[("a.log", &text), ("kernel.log", BOOTED)],
            &[
                ("a.log", &text),
                ("kernel.log", "intuence-kernel: other\n"),
                ("only-after.log", BOOTED),
                ("inside.log", &inside),
                ("keys.log", &keys),
                ("a.txt", &text),
            ],
            1,
        );
        assert_eq!(found, Vec::<String>::new());
    }

    /// Control: the same folder on both sides shows nothing, so it stops.
    #[test]
    fn one_folder_twice_stops() {
        let text = refused("kernel rejected");
        let (old, _) = sides("twice", &[("a.log", &text)], &[]);
        let report = compare(&old, &old, 1).expect("a readable folder");
        assert_eq!(report.stops.len(), 1, "{:?}", report.stops);
        assert!(report.stops[0].ends_with("a folder compared with itself shows nothing"));
    }

    /// The tie to the loader: the two lines that make a record a refusal's are the loader's own, in its source, so
    /// a change of its words fails here and not in a turn that compares nothing.
    #[test]
    fn the_lines_it_looks_for_are_the_loader_s() {
        let path = "boot/uefi/src/ending.rs";
        let source = fs::read_to_string(crate::repo_root().join(path)).expect(path);
        assert!(
            source.contains(&format!(
                "pub const CLOSING: [&str; 2] = [\n    \"{}\",\n",
                LOADER_CLOSING[0]
            )),
            "{path} does not begin CLOSING with {:?}",
            LOADER_CLOSING[0]
        );
        assert!(
            source.contains(&format!(
                "pub const HAND_BACK: &str =\n    \"{HAND_BACK}\";\n"
            )),
            "{path} does not have HAND_BACK as {HAND_BACK:?}"
        );
    }
}
