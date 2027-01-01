//! The table and its judge on every host. That a real `cmd.exe` says what stands here is for the starts on Windows.

use super::*;
use crate::package_test::rewritten;

/// The start file `name` as the package has it, with one kind of line end.
fn file(name: &str) -> String {
    let files = alpha_package::launcher::write(&package::texts());
    let file = files.iter().find(|file| file.name == name).unwrap();
    String::from_utf8(file.bytes.clone())
        .unwrap()
        .replace("\r\n", "\n")
}

/// The table is whole: each number from 1 to 42 stands in it, those with a notice of the console's twice, and none twice.
#[test]
fn the_table_has_each_of_its_records_once() {
    let all = records();
    let mut numbers: Vec<&str> = all.iter().map(|one| one.number.as_str()).collect();
    assert_eq!(numbers.len(), 61);
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(numbers.len(), 61, "a number stands twice");
    for number in 1..=42 {
        let name = number.to_string();
        let has = |name: &str| numbers.contains(&name);
        let twice = matches!(number, 25..=38);
        assert_eq!(has(&name), !twice, "{number}");
        assert_eq!(has(&format!("{name}a")), twice, "{number}, one notice");
        assert_eq!(has(&format!("{name}b")), twice, "{number}, the other");
    }
    let without: Vec<&str> = all
        .iter()
        .filter(|one| !one.window)
        .map(|one| one.number.as_str())
        .collect();
    assert_eq!(
        without,
        [
            "2, --headless",
            "25a, --headless",
            "28a, --headless",
            "34b, --headless",
            "37a, --headless"
        ]
    );
}

/// A start's status is 1 where it asks for something or has no good result, and 0 where it asks for nothing: for what
/// it says, and not by the table's own word alone.
#[test]
fn each_status_goes_with_what_the_start_asks_for() {
    let texts = package::texts();
    for one in records() {
        let result = |line: &String| line.strip_prefix(texts.result.as_str()).map(str::to_owned);
        let good = one
            .lines
            .iter()
            .find_map(result)
            .is_some_and(|result| framekernel::alpha_page::is_good(&result));
        let asks = one.says.iter().any(|row| {
            [REPORT[0], TWICE[0]].contains(&row.as_str()) || row.starts_with("That is a fault,")
        });
        assert_eq!(
            one.status,
            i32::from(asks || !good),
            "{} ({})",
            one.number,
            one.what
        );
    }
}

/// Every row that a start must say is one that `start.sh` can say too, so the two files never tell of one record in two
/// ways, but for the two rows that `start.cmd` has in a form of its own ([`CLOSED`]). The rows with the result have a text
/// of the record's, and the two of a stop name the record's file.
#[test]
fn each_row_stands_in_both_start_files() {
    let (batch, script) = (file("start.cmd"), file("start.sh"));
    for one in records() {
        for row in &one.says {
            let of_the_record = row.starts_with("  8 of 9 ")
                || row.starts_with("  9 of 9 ")
                || row.starts_with("  all ")
                || row == "  FAILED: some check";
            if row.is_empty() || of_the_record {
                continue;
            }
            assert!(
                batch.contains(&format!("echo {row}\n")),
                "{}: start.cmd: {row}",
                one.number
            );
            assert_eq!(
                script.contains(&format!("\"{row}\"")),
                !CLOSED[..2].contains(&row.as_str()),
                "{}: start.sh: {row}",
                one.number
            );
        }
    }
    assert_eq!(LOG, "intuence-log.txt", "the rows name the record's file");
}

/// The two places that are changed for a start in a window are in the package's file, each once, and the rest stays.
#[test]
fn the_start_file_has_each_changed_place_once() {
    let good = file("start.cmd");
    let changed = rewritten(&good, &changes()).unwrap();
    let differ = good
        .lines()
        .zip(changed.lines())
        .filter(|(was, is)| was != is)
        .count();
    assert_eq!((good.lines().count(), differ), (changed.lines().count(), 2));
    // What it asks QEMU in its place still ends in the file for QEMU's words, and its status is still taken.
    assert!(
        changed.contains(
            "\n\"%qemu%\" --version >run\\qemu-said.txt 2>&1\nset \"ended=%errorlevel%\"\n"
        )
    );
}

/// What a start says is judged from its first row on the result to its end.
#[test]
fn a_row_too_many_and_one_that_is_missing_are_both_seen() {
    let all = records();
    let one = |number: &str| all.iter().find(|one| one.number == number).unwrap().clone();
    let said = |one: &TypingRecord| {
        let mut words = String::from("QEMU: 11.1.1.\n");
        for row in &one.says {
            words += row;
            words.push('\n');
        }
        if one.window {
            // As `cmd.exe` wrote it on GitHub's Windows on 2027-01-01.
            words += " \nPress any key to continue . . . \n";
        }
        words
    };
    for record in &all {
        if record.says.is_empty() {
            continue;
        }
        let good = said(record);
        assert_eq!(wrong(record, &good), None, "{}", record.number);
        // Whether the question's own row is ended is nobody's matter, nor whether the row before it has its space. Without a
        // window an empty row more is one too many.
        if record.window {
            for other in [
                good.trim_end_matches('\n').to_owned(),
                good.replace("\n \nPress", "\n\nPress"),
            ] {
                assert_eq!(wrong(record, &other), None, "{}", record.number);
            }
        } else {
            assert!(
                wrong(record, &format!("{good}\n")).is_some(),
                "{}",
                record.number
            );
        }
        // Each row of it, missing.
        for row in 0..record.says.len() {
            let mut less = record.clone();
            less.says.remove(row);
            assert!(
                wrong(record, &said(&less)).is_some(),
                "{}: row {row} is missing",
                record.number
            );
            let mut more = record.clone();
            more.says.insert(row + 1, "one row more".into());
            assert!(
                wrong(record, &said(&more)).is_some(),
                "{}: a row more behind row {row}",
                record.number
            );
        }
    }
    // Without the empty row or the question, with a word in that row, and with a question where there is no window.
    let (first, headless) = (one("1"), one("2, --headless"));
    let good = said(&first);
    for (from, to) in [
        ("\n \nPress", "\nPress"),
        ("\n \nPress", "\nx \nPress"),
        ("\n \nPress", "\n  \nPress"),
        ("Press any key to continue . . . \n", ""),
    ] {
        let other = good.replace(from, to);
        assert_ne!(other, good);
        assert!(wrong(&first, &other).is_some(), "{other:?}");
    }
    assert!(wrong(&headless, &format!("{}\nPress any key", said(&headless))).is_some());
    // One where the table fixes only what may not be said.
    let open = one("38a");
    assert_eq!(wrong(&open, "There is no result"), None);
    for never in &open.never {
        assert!(wrong(&open, &format!("x {never} y")).is_some(), "{never}");
    }
}

/// No two records are the same start, and each notice is one of the console's.
#[test]
fn no_two_records_are_one_start() {
    let all = records();
    for (at, one) in all.iter().enumerate() {
        for other in &all[at + 1..] {
            assert!(
                (one.window, &one.lines) != (other.window, &other.lines),
                "{} and {}",
                one.number,
                other.number
            );
        }
    }
    let signs = all.iter().find(|one| one.number == "42").unwrap();
    for sign in ['"', '&', '|', '>', '%', '!', '^', '(', ')'] {
        assert!(
            signs.lines.last().unwrap().contains(sign),
            "record 42 has no {sign}"
        );
    }
}
