//! The readers held against what one real start gave (TASKS item 302's real run, on `main`'s
//! package at `2d89ec5a`): a piece of a picture of page 1, both pages as they were read, and the
//! record's lines that the groups read. None holds a value of the computer it was made on (C6).
//!
//! Some rows are hand-made. Row 1 of `page1.txt`, `page2.txt` and `page2-one-letter.txt` was
//! changed by hand to Alpha 1's for TASKS item 403. Row 5 of `fixtures/page1.txt`, page 1's limit
//! line, was changed by hand to "Use it only in QEMU. It has never fully started elsewhere." for
//! TASKS item 376, which changes that line on page 1 and on the screens' page. They stay hand-made
//! until a later real run replaces them with the rows as they were read.
//!
//! **Each saved page is held against the screens' page of its own day.** These are of Alpha 1's:
//! `fixtures/alpha-1-screens.txt` is `docs/design/ALPHA_SCREENS.md` at Alpha 1's commit
//! `5067f416`, byte for byte (its Git blob is `eb8eac32`). Neither is changed when the screens'
//! page changes. Pages of a later day get their own, or today's.
//!
//! `item-430-page1.txt` and `item-430-page2.txt` are such a later day's: both pages of a
//! development build of 2026-12-30 with TASKS item 430 in it, as this tool read them, with no row
//! made or changed by hand. They are held against `fixtures/item-430-screens.txt`, the screens'
//! page as it was until TASKS item 444 changed three rows of page 1, byte for byte (its Git blob is
//! `655cb904`).
//!
//! **Their numbers are that day's kernel's.** It had five checks with nothing to test, as expected.
//! Since TASKS item 275 it may have three, and a start of today whose record has five is refused
//! (`empty.rs` has the test, on a made-up record).

use alpha_qa::empty;
use alpha_qa::letters::Letters;
use alpha_qa::ppm;
use alpha_qa::record::Record;
use alpha_qa::screens::{self, Form, Kind, Screens};

const LETTERS: &str = include_str!("fixtures/letters.txt");
/// The screens' page of the day of `page1.txt`, `page2.txt` and `record.txt`.
const ALPHA_1: &str = include_str!("fixtures/alpha-1-screens.txt");
/// Page 1 and the last page of the development build with TASKS item 430 in it.
const DEV_FIRST: &str = include_str!("fixtures/item-430-page1.txt");
const DEV_LAST: &str = include_str!("fixtures/item-430-page2.txt");
/// The screens' page of their day.
const DEV_SCREENS: &str = include_str!("fixtures/item-430-screens.txt");

/// The repository's screens' page, read as the tool reads it.
fn document() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap()
}

/// The screens' page of the development build's day, for the version of its package, whose machine had no
/// controller for a keyboard.
fn of_the_dev_build() -> Screens {
    let mut screens = Screens::parse(DEV_SCREENS).unwrap();
    screens.expect_version("0.1.0-alpha.1.dev");
    screens.expect_machine(&["-machine", "q35,i8042=off"].map(str::to_owned));
    screens
}

fn rows(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

#[test]
fn a_piece_of_a_real_picture_reads_as_its_letters() {
    let letters = Letters::parse(LETTERS).unwrap();
    let image = ppm::parse(include_bytes!("fixtures/crop-row.ppm")).unwrap();
    let screen = letters.read_at(&image, 2);
    assert!(
        screen.unknown.is_empty(),
        "cells with no letter: {:?}",
        screen.unknown
    );
    assert_eq!(
        screen.rows,
        [include_str!("fixtures/crop-row.txt").trim_end_matches('\n')]
    );
}

#[test]
fn both_real_pages_read_as_the_screens_page_has_them() {
    let screens = Screens::parse(ALPHA_1).unwrap();
    let first = rows(include_str!("fixtures/page1.txt"));
    let last = rows(include_str!("fixtures/page2.txt"));
    assert_eq!(screens::kind(&first), Kind::First);
    assert_eq!(screens::kind(&last), Kind::Last);
    let marks = screens.check_first(&first).unwrap();
    assert_eq!(marks.xs, 1);
    let page = screens.check_last(&last).unwrap();
    assert!(
        page.result.ends_with("1 FAILED, as expected here."),
        "{}",
        page.result
    );
    // The development build's pages count five checks that had nothing to test, and name the one
    // that is expected for good. The four that were there for a time that day gave way on a full
    // page.
    let screens = of_the_dev_build();
    let (first, last) = (rows(DEV_FIRST), rows(DEV_LAST));
    assert_eq!(screens::kind(&first), Kind::First);
    assert_eq!(screens::kind(&last), Kind::Last);
    let marks = screens.check_first(&first).unwrap();
    assert_eq!(
        (marks.dots, marks.xs, marks.queries, marks.dashes),
        (83, 1, 0, 5)
    );
    let page = screens.check_last(&last).unwrap();
    assert_eq!(
        page.result,
        "83 of 89 checks passed. 1 FAILED and 5 had nothing to test, as expected here."
    );
    assert!(page.full);
    let [row] = page.nothing.as_slice() else {
        panic!("not one row: {:?}", page.nothing);
    };
    assert_eq!(row.form, Form::ForGood);
    assert_eq!(row.names, ["IBPB at each change of process"]);
}

/// TASKS item 430: Alpha 1 counted a check with nothing to test as passed, and said so nowhere on
/// its pages. So its page 1 and its record don't pass for a system of today's screens' page. Since
/// TASKS item 444 the page also says that somebody can type, which neither page of those days does.
#[test]
fn alpha_1_s_pages_and_record_are_none_of_today() {
    let mut today = Screens::parse(&document()).unwrap();
    let first = rows(include_str!("fixtures/page1.txt"));
    let problems = today.check_first(&first).unwrap_err();
    let words = "the three rows on what it does, and the legend's two";
    assert_eq!(problems.len(), 5, "{words}: {problems:?}");
    let record = Record::parse(include_bytes!("fixtures/record.txt"));
    assert_eq!(record.verdict().unwrap().empty, Vec::<String>::new());
    // Alpha 1's machine had no controller for a keyboard, by its own start file.
    let machine = include_str!("fixtures/start-alpha-1.sh")
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("-machine "))
        .map(|line| line.trim_end_matches(" \\").split(' ').map(str::to_owned));
    let machines: Vec<Vec<String>> = machine.map(Iterator::collect).collect();
    assert_eq!(machines.len(), 2, "{machines:?}");
    for machine in &machines {
        assert_eq!(empty::Keyboard::of(machine), empty::Keyboard::Off);
    }
    let alpha_1 = empty::Package {
        testers: true,
        keyboard: empty::Keyboard::Off,
    };
    let problems = empty::problems(&record, alpha_1, true);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("\"IBPB at each change of process\" isn't named"));
    today.expect_version("0.1.0-alpha.1.dev");
    let problems = today.check_first(&rows(DEV_FIRST)).unwrap_err();
    assert_eq!(
        problems.len(),
        3,
        "the three rows on what it does: {problems:?}"
    );
}

#[test]
fn a_real_page_with_one_letter_changed_fails() {
    let screens = Screens::parse(ALPHA_1).unwrap();
    let changed = rows(include_str!("fixtures/page2-one-letter.txt"));
    let problems = screens.check_last(&changed).unwrap_err();
    assert!(
        problems.iter().any(|p| p.contains("for reel data.")),
        "{problems:?}"
    );
    let real = include_str!("fixtures/page2.txt");
    let differ = real
        .chars()
        .zip(include_str!("fixtures/page2-one-letter.txt").chars())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(differ, 1);
    // The same with each of the development build's pages, in a row that Alpha 1's didn't have.
    let screens = of_the_dev_build();
    let first = one_letter(DEV_FIRST, "nothing to test.", "nothing to text.");
    let problems = screens.check_first(&first).unwrap_err();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("nothing to text."), "{problems:?}");
    let last = one_letter(DEV_LAST, "(no such guard here)", "(no such guard hare)");
    let problems = screens.check_last(&last).unwrap_err();
    assert_eq!(problems.len(), 2, "the page and QA's list: {problems:?}");
    assert!(
        problems.iter().all(|p| p.contains("no such guard hare")),
        "{problems:?}"
    );
}

/// The rows of the real `page` with `right`, which it has once, as `wrong`: one other letter.
fn one_letter(page: &str, right: &str, wrong: &str) -> Vec<String> {
    assert_eq!(page.matches(right).count(), 1, "{right:?}");
    assert_eq!(right.len(), wrong.len());
    let differ = right.bytes().zip(wrong.bytes()).filter(|(a, b)| a != b);
    assert_eq!(differ.count(), 1, "{right:?} and {wrong:?}");
    rows(&page.replace(right, wrong))
}

#[test]
fn the_real_record_reads_into_its_checks() {
    let record = Record::parse(include_bytes!("fixtures/record.txt"));
    let verdict = record.verdict().unwrap();
    let counted = verdict.failed.len() + verdict.not_measured.len() + verdict.not_checked.len();
    assert_eq!(verdict.ran as usize, verdict.passed as usize + counted);
    assert_eq!(verdict.total(), verdict.ran + verdict.did_not_run);
    assert_eq!(verdict.failed_names(), ["speculation controls"]);
    assert!(record.finished());
    assert!(record.identity().is_some());
    assert_eq!(record.picture(), Some("worked"));
    assert!(
        record
            .last_after(alpha_qa::record::ISOLATION)
            .unwrap()
            .starts_with("works")
    );
    assert!(
        record
            .last_after(alpha_qa::record::MESSAGES)
            .unwrap()
            .starts_with("works")
    );
    assert!(record.panic().is_empty());
}
