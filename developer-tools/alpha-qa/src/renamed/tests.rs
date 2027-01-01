//! The tests of row S19's judgement. The terminals and records are made up, the words are `start.sh`'s own, and no machine
//! is started.

use super::*;
use crate::start_sh;

const SENTENCE: &str = "84 of 87 checks passed. 3 FAILED, as expected here.";

/// The record of a start that finished. `ends` is how its checks end.
fn record(ends: &str) -> Vec<u8> {
    format!("intuence-kernel: alpha: RESULT: {SENTENCE}\r\n{ends}\r\n").into_bytes()
}

/// The terminal of a start that finished.
fn finished_terminal() -> String {
    format!(
        "To leave before, press Ctrl+C. If nothing happens, press it again.\n\n{TELLS}\n  {SENTENCE}\n  FAILED: speculation controls\n\
         The full record is in intuence-log.txt, in this folder.\n"
    )
}

fn last() -> Finished {
    Finished::of(&record(ALPHA_1_END), Some(SENTENCE), &finished_terminal()).unwrap()
}

/// The terminal of a start that was refused with the row's words, with `mv`'s own line before them.
fn right() -> String {
    format!(
        "Intuence Operating System, Alpha 2\n\nmv: rename intuence-log.txt to intuence-log-before.txt: Operation not permitted\n\n{}\n",
        REFUSED.join("\n")
    )
}

/// A start in (a) that did all as it must.
fn good(terminal: &str) -> Refusal<'_> {
    Refusal {
        case: Case::RecordLocked,
        terminal,
        status: Some(1),
        machine: false,
        ran: false,
        same: true,
        locked: Some(true),
    }
}

/// That the start fails, and with these words.
fn fails(it: &Refusal<'_>, words: &str) {
    let (outcome, said) = judge(it, &last());
    assert_eq!(outcome, Outcome::Failed, "not {words:?}, but {said:?}");
    assert!(said.contains(words), "not {words:?}, but {said:?}");
}

#[test]
fn the_words_are_the_start_file_s_own() {
    let rows = [
        "The last start's record, @LOG@, could not be renamed to",
        "@LOG_BEFORE@. Is one of them locked, or open in another program?",
        "Please unlock or close it, and start this again. If that does not help,",
        "unpack the ZIP file into a new folder and start it there.",
        "",
        "@NAME@ was not started.",
    ];
    let said = start_sh::rows(&rows, &[("@LOG_BEFORE@", BEFORE)]);
    assert_eq!(said, REFUSED.join("\n") + "\n");
    let tells = start_sh::rows(
        &["@NAME@ started, checked itself and finished. Its result:"],
        &[],
    );
    assert_eq!(tells, format!("{TELLS}\n"));
}

#[test]
fn a_start_that_was_refused_as_it_must_passes() {
    let terminal = right();
    for (case, locked) in [
        (Case::RecordLocked, Some(true)),
        (Case::BeforeLocked, Some(true)),
        (Case::FolderInTheWay, None),
    ] {
        let it = Refusal {
            case,
            locked,
            ..good(&terminal)
        };
        assert_eq!(judge(&it, &last()).0, Outcome::Passed, "{case:?}");
    }
}

/// Each line of the row's table "If something else comes" that a refused start can show.
#[test]
fn everything_else_fails_and_says_what_it_was() {
    let terminal = right();
    // The last finished start's result, with any status, also as one line above the right words.
    let old =
        format!("{TELLS}\n  {SENTENCE}\nThe full record is in intuence-log.txt, in this folder.\n");
    for status in [Some(0), Some(1), None] {
        let it = Refusal {
            status,
            ..good(&old)
        };
        fails(&it, "That is the fault of TASKS item 454");
    }
    let one_line = format!("  FAILED: speculation controls\n{terminal}");
    fails(&good(&one_line), "That is the fault of TASKS item 454");
    // The right words, and one thing beside them that is wrong.
    for status in [Some(0), Some(130), None] {
        let it = Refusal {
            status,
            ..good(&terminal)
        };
        fails(&it, "and not with 1");
    }
    let it = Refusal {
        machine: true,
        ..good(&terminal)
    };
    fails(&it, "but it asked for a machine");
    let it = Refusal {
        same: false,
        ..good(&terminal)
    };
    fails(&it, "but it changed a record or the folder in the way");
    let it = Refusal {
        locked: Some(false),
        ..good(&terminal)
    };
    fails(&it, "but it took the lock away");
    // It went on, was refused for another reason, or ran.
    let error = "QEMU stopped with an error. It said:\nqemu: could not open the record\n";
    let it = Refusal {
        machine: true,
        ..good(error)
    };
    fails(&it, "it went on to QEMU, which stopped with an error");
    let other = "These files are missing or damaged. Unpack the ZIP file again:\n  start.sh\n\nIntuence Operating System was not started.\n";
    fails(&good(other), "another refusal without the row's words");
    // Its own result has rows that the last one's had, too, so its own record decides.
    let ran = finished_terminal();
    let it = Refusal {
        status: Some(0),
        machine: true,
        ran: true,
        same: false,
        ..good(&ran)
    };
    fails(&it, "this goes to the Founder session");
    fails(
        &Refusal {
            machine: true,
            ..good("nothing of it\n")
        },
        "it asked for a machine without the row's words",
    );
}

#[test]
fn the_words_must_stand_there_whole_once_and_last() {
    let terminal = right();
    let block = REFUSED.join("\n");
    let mut turned = REFUSED;
    turned.swap(2, 3);
    let last_row = "Intuence Operating System was not started.";
    for (what, wrong) in [
        (
            "one row is another one",
            terminal.replace("Please unlock", "Please open"),
        ),
        (
            "one row is missing",
            terminal.replace(
                "unpack the ZIP file into a new folder and start it there.\n",
                "",
            ),
        ),
        (
            "two rows have changed places",
            terminal.replace(&block, &turned.join("\n")),
        ),
        ("they stand there twice", format!("{terminal}\n{block}\n")),
        (
            "something stands after them",
            format!("{terminal}It is running without a window.\n"),
        ),
        ("the last row alone", format!("{last_row}\n")),
        (
            "the rows without the last one",
            terminal.replace(&format!("\n\n{last_row}"), ""),
        ),
    ] {
        assert_ne!(wrong, terminal, "{what}");
        let (outcome, said) = judge(&good(&wrong), &last());
        assert_eq!(outcome, Outcome::Failed, "{what}: {said}");
        let words = "another refusal without the row's words";
        assert!(said.contains(words), "{what}: {said}");
    }
}

#[test]
fn the_last_start_s_result_is_found_by_each_of_its_lines() {
    let last = last();
    assert_eq!(last.told.len(), 4);
    // The search finds them all where they are, and none in a start that was refused.
    assert_eq!(last.found_in(&finished_terminal()).len(), 4);
    assert!(last.found_in(&right()).is_empty());
    assert_eq!(last.found_in("  FAILED: speculation controls\n").len(), 1);
    // A start without a whole result, or one whose terminal tells another, can't stand for it.
    let ended = record(ALPHA_1_END);
    assert!(Finished::of(&ended, None, &finished_terminal()).is_err());
    assert!(Finished::of(&ended, Some("all 87 checks passed."), &finished_terminal()).is_err());
    assert!(Finished::of(&ended, Some(SENTENCE), &right()).is_err());
}

#[test]
fn the_control_shows_its_point_only_where_the_old_file_went_on() {
    let last = last();
    let old = finished_terminal();
    let other = format!("{TELLS}\n  all 87 checks passed.\n");
    let error = "QEMU stopped with an error. It said:\nno such thing\n";
    for (terminal, machine, wanted) in [
        (old.as_str(), true, Point::ToldTheOld),
        // It ends QEMU as soon as it finds the old result, perhaps before the stand-in noted a machine.
        (old.as_str(), false, Point::ToldTheOld),
        (other.as_str(), false, Point::WentOn),
        (error, true, Point::WentOn),
        ("", true, Point::WentOn),
    ] {
        assert_eq!(point(terminal, machine, &last), wanted, "{terminal}");
    }
    // Neither a machine nor a result, or one of the words that only the mended file has.
    assert!(matches!(point(error, false, &last), Point::Nothing(_)));
    for row in &REFUSED[..4] {
        let said = format!("{old}{row}\n");
        assert!(
            matches!(point(&said, true, &last), Point::Nothing(_)),
            "{row}"
        );
    }
}

/// From TASKS item 444 on the package's record ends its checks with another line. Then the control can't tell the old
/// result, and the tool must know that by looking.
#[test]
fn whether_alpha_1_can_find_the_old_result_is_read_in_the_record() {
    let of = |ends: &str| {
        let last = Finished::of(&record(ends), Some(SENTENCE), &finished_terminal());
        last.unwrap().alpha_1_can_tell()
    };
    assert!(of(ALPHA_1_END));
    assert!(!of("intuence-kernel: the checks have ended"));
    // It searches the whole record for the words, as that start file does, and not for a whole line.
    assert!(of(&format!("intuence-kernel: x: {ALPHA_1_END} no")));
}

#[test]
fn alpha_1_s_start_file_is_the_published_one() {
    let folder = system::temporary("alpha-1").unwrap();
    let file = put_alpha_1(&folder).unwrap();
    assert_eq!(system::sha256(&file).unwrap(), ALPHA_1_SUM);
    std::fs::remove_dir_all(&folder).unwrap();
    let text = std::str::from_utf8(ALPHA_1).unwrap();
    // It looks for these words at the end of the checks, and nobody looks whether its rename worked.
    assert!(text.contains(&format!("finished() {{ recorded '{ALPHA_1_END}'; }}")));
    let rename = format!("[ ! -f {RECORD} ] || mv -f {RECORD} {BEFORE}");
    assert!(text.lines().any(|line| line == rename));
    assert!(REFUSED[..4].iter().all(|row| !text.contains(row)));
}

#[test]
fn everything_under_the_two_names_is_read_and_held() {
    let folder = system::temporary("stands").unwrap();
    let read = || Stands::read(&folder).unwrap();
    let nothing = read();
    std::fs::write(folder.join(RECORD), "a\n").unwrap();
    let record = read();
    let inner = folder.join(BEFORE).join(RECORD);
    std::fs::create_dir_all(&inner).unwrap();
    let folders = read();
    std::fs::write(inner.join("alpha-qa.txt"), "b\n").unwrap();
    let whole = read();
    std::fs::write(inner.join("alpha-qa.txt"), "c\n").unwrap();
    let changed = read();
    // Another file in the folder is nobody's business here.
    std::fs::write(folder.join("other.txt"), "d\n").unwrap();
    assert_eq!(read(), changed);
    let all = [nothing, record, folders, whole, changed];
    for (at, one) in all.iter().enumerate() {
        for (other, two) in all.iter().enumerate() {
            assert_eq!(one == two, at == other, "{at} and {other}");
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The start file's own command fails on the folder in the way, and works without it. Where it works, the files are put
/// back.
#[test]
fn the_tool_s_own_rename_fails_only_where_something_is_in_the_way() {
    let folder = system::temporary("rename").unwrap();
    std::fs::write(folder.join(RECORD), "a\n").unwrap();
    let stood = Stands::read(&folder).unwrap();
    assert!(!rename_fails(&folder).unwrap());
    assert_eq!(Stands::read(&folder).unwrap(), stood);
    std::fs::create_dir_all(folder.join(BEFORE).join(RECORD)).unwrap();
    std::fs::write(folder.join(BEFORE).join(RECORD).join("b.txt"), "b\n").unwrap();
    let stood = Stands::read(&folder).unwrap();
    assert!(rename_fails(&folder).unwrap());
    assert_eq!(Stands::read(&folder).unwrap(), stood);
    // A plain empty folder stops nothing: the record goes into it. It is put back all the same.
    std::fs::remove_dir_all(folder.join(BEFORE)).unwrap();
    std::fs::create_dir(folder.join(BEFORE)).unwrap();
    assert!(!rename_fails(&folder).unwrap());
    assert_eq!(std::fs::read(folder.join(RECORD)).unwrap(), b"a\n");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn one_failure_fails_the_row_and_one_part_not_run_leaves_it_open() {
    let part = |outcome, words: &str| (outcome, words.to_owned());
    let (passed, not_run, failed) = (
        part(Outcome::Passed, "p"),
        part(Outcome::NotRun, "n"),
        part(Outcome::Failed, "f"),
    );
    let of = |parts: &[&Part]| whole(&parts.iter().map(|&it| it.clone()).collect::<Vec<_>>());
    assert_eq!(of(&[&passed, &passed]), part(Outcome::Passed, "p; p"));
    assert_eq!(of(&[&passed, &not_run]).0, Outcome::NotRun);
    assert_eq!(
        of(&[&not_run, &failed, &passed]),
        part(Outcome::Failed, "n; f; p")
    );
    assert_eq!(of(&[]).0, Outcome::NotRun);
}

type Part = (Outcome, String);
