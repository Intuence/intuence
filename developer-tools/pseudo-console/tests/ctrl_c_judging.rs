//! The judging of the test that types Ctrl+C at the listener (TASKS items 400 and 416), held to its table on any host.
//! These tests start nothing. The one that starts the listener is alone in `tests/ctrl_c.rs`, on Windows, and must stay
//! alone there.

#![forbid(unsafe_code)]

mod judging;

use std::time::Duration;

use judging::Came::{Nothing, Printed};
use judging::{
    COUNTS_FROM, Case, FIRST, L4, L5, Next, PIECE, batch_file, has_ended, heard_in_each, is_ready,
    judge, listened_on, pieces, reading, words,
};

/// The listener's file with `lines` on it, each with its front.
fn file(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| format!("{}{line}\n", words::FRONT))
        .collect()
}

const MODE: &str = "its console's input mode is 0x0007, so Ctrl+C goes to the system";
const CAME: &str = "Ctrl+C came, 12 ms after it was ready; counted: 1";
const NONE: &str = "none in 10 s";
/// A Ctrl+C typed at once: the listener listens for nearly all its time after it.
const IN_TIME: Option<Duration> = Some(Duration::from_millis(9_900));

/// The table's first row: L0 heard what nobody typed, whatever the others say.
#[test]
fn a_ctrl_c_that_was_not_typed_is_a_stop() {
    for l1 in [Printed, Nothing] {
        for l2 in [Printed, Nothing] {
            for l3 in [Printed, Nothing] {
                let Next::Stop(why) = reading([Printed, l1, l2, l3]) else {
                    panic!("{l1:?} {l2:?} {l3:?}");
                };
                assert!(why.starts_with("L0 "), "{why}");
            }
        }
    }
}

/// The second row: L3 heard what it ignored. The pages don't say that Windows never calls a handler then, so the words
/// name both causes.
#[test]
fn a_ctrl_c_that_was_ignored_is_a_stop() {
    for l1 in [Printed, Nothing] {
        for l2 in [Printed, Nothing] {
            let Next::Stop(why) = reading([Nothing, l1, l2, Printed]) else {
                panic!("{l1:?} {l2:?}");
            };
            assert!(why.starts_with("L3 "), "{why}");
            assert!(
                why.contains("the test itself is wrong")
                    && why.contains("Windows calls a handler even then"),
                "{why}"
            );
        }
    }
}

/// The third row: none of the four heard any, so L4 and L5 don't run.
#[test]
fn none_anywhere_is_a_stop() {
    let Next::Stop(why) = reading([Nothing; 4]) else {
        panic!("it went on");
    };
    assert!(why.contains("not the only one"), "{why}");
}

/// The fourth row: a child hears Ctrl+C only once it is turned on, so the test's process turns it on first.
#[test]
fn a_child_that_ignored_it_has_it_turned_on_first() {
    assert_eq!(
        reading([Nothing, Nothing, Printed, Nothing]),
        Next::TurnOnFirst
    );
}

/// The fifth row: a child hears Ctrl+C as it is.
#[test]
fn a_child_that_hears_it_needs_no_change() {
    assert_eq!(reading([Nothing, Printed, Printed, Nothing]), Next::AsItIs);
}

/// The sixth row: L1 heard it and L2 did not, which nothing explains.
#[test]
fn what_nothing_explains_is_a_stop() {
    let Next::Stop(why) = reading([Nothing, Printed, Nothing, Nothing]) else {
        panic!("it went on");
    };
    assert!(why.contains("nothing explains"), "{why}");
}

/// The test passes only if Ctrl+C reached every case after the first four, and never after no case.
#[test]
fn every_last_case_has_to_hear_it() {
    assert!(heard_in_each(&[("L5", Printed)]).is_ok());
    assert!(heard_in_each(&[("L4", Printed), ("L5", Printed)]).is_ok());
    let refused = heard_in_each(&[("L4", Printed), ("L5", Nothing)]).unwrap_err();
    assert!(
        refused.contains("L5") && !refused.contains("L4"),
        "{refused}"
    );
    assert!(heard_in_each(&[("L4", Nothing), ("L5", Printed)]).is_err());
    assert!(heard_in_each(&[]).is_err());
}

/// What the listener says, with the exit code that goes with it.
#[test]
fn the_file_and_the_code_together_are_a_result() {
    let [l0, l1, ..] = FIRST;
    let came = file(&[MODE, words::READY, CAME]);
    let none = file(&[MODE, words::READY, NONE]);
    assert_eq!(judge(&l1, &came, Some(10), IN_TIME), Ok(Printed));
    assert_eq!(judge(&l1, &none, Some(11), IN_TIME), Ok(Nothing));
    // Nothing is typed in L0, so there is no typing to be late.
    assert_eq!(judge(&l0, &none, Some(11), None), Ok(Nothing));
    assert_eq!(judge(&l0, &came, Some(10), None), Ok(Printed));
}

/// A code that is not the file's is a STOP, an ordinary end's 0 among them, and so is a start that never ended.
#[test]
fn a_code_that_is_not_the_file_s_is_a_stop() {
    let [_, l1, ..] = FIRST;
    for code in [Some(0), Some(1), Some(11), None] {
        assert!(
            judge(&l1, &file(&[MODE, words::READY, CAME]), code, IN_TIME).is_err(),
            "{code:?}"
        );
    }
}

/// Through `cmd.exe` the code may be `cmd.exe`'s own, so the file alone decides.
#[test]
fn through_cmd_the_file_alone_decides() {
    for code in [Some(0), Some(1), Some(12), None] {
        assert_eq!(
            judge(&L5, &file(&[MODE, words::READY, CAME]), code, IN_TIME),
            Ok(Printed),
            "{code:?}"
        );
    }
    assert!(judge(&L5, &file(&[MODE, words::READY]), Some(10), IN_TIME).is_err());
}

/// Not ready, a fault, two results and no result are each a STOP that says which it is.
#[test]
fn what_is_no_result_is_a_stop() {
    let [_, l1, ..] = FIRST;
    let fault = format!("{}: GetConsoleMode: os error 6", words::FAULT);
    for (said, code, why) in [
        (String::new(), None, "not ready"),
        (file(&[MODE]), Some(1), "not ready"),
        // The word inside another line is not the line.
        (file(&[MODE, "ready soon"]), Some(1), "not ready"),
        (file(&[&fault]), Some(12), "os error 6"),
        (String::new(), Some(12), "it wrote no line"),
        (file(&[MODE, words::READY]), Some(10), "never said"),
        (file(&[MODE, words::READY, CAME, NONE]), Some(10), "both"),
    ] {
        let stop = judge(&l1, &said, code, IN_TIME).unwrap_err();
        assert!(stop.contains(why), "{stop}");
    }
}

/// "None" counts from exactly the plan's 5 seconds on, and one millisecond less is a STOP. "Ctrl+C came" counts however
/// late. Both times are written out here, not taken from the code, so that a changed bound is seen.
#[test]
fn a_ctrl_c_typed_too_late_is_no_none() {
    let [_, l1, ..] = FIRST;
    let none = file(&[MODE, words::READY, NONE]);
    let in_time = Duration::from_secs(5);
    let just_late = Duration::from_millis(4_999);
    for case in [l1, L5] {
        assert_eq!(judge(&case, &none, Some(11), Some(in_time)), Ok(Nothing));
        let stop = judge(&case, &none, Some(11), Some(just_late)).unwrap_err();
        assert!(stop.contains("typed too late to count"), "{stop}");
    }
    let came = file(&[MODE, words::READY, CAME]);
    assert_eq!(judge(&l1, &came, Some(10), Some(just_late)), Ok(Printed));
}

/// A typed case in which nothing was typed is a STOP, whatever the listener says.
#[test]
fn a_ctrl_c_that_was_never_typed_is_a_stop() {
    let [_, l1, ..] = FIRST;
    for (line, code) in [(CAME, 10), (NONE, 11)] {
        let said = file(&[MODE, words::READY, line]);
        let stop = judge(&l1, &said, Some(code), None).unwrap_err();
        assert!(stop.contains("no Ctrl+C was typed"), "{stop}");
    }
}

/// The listener's time after the typing is counted from the last look that did not find it ready, so a starter that is
/// held up, before the typing or between two looks, only makes it shorter.
#[test]
fn a_held_up_starter_only_shortens_the_time() {
    let at = Duration::from_millis;
    // Looked at 200 ms, ready by the next look, typed at 260 ms.
    assert_eq!(listened_on(at(200), at(260)), at(9_940));
    // The bound itself, and either hold-up one millisecond longer.
    assert_eq!(listened_on(at(200), at(5_200)), COUNTS_FROM);
    assert!(listened_on(at(200), at(5_201)) < COUNTS_FROM);
    assert!(listened_on(at(199), at(5_200)) < COUNTS_FROM);
    // Typed after the listener must have ended: no time at all, and no overflow.
    assert_eq!(listened_on(at(200), at(60_000)), Duration::ZERO);
}

/// Ready is one whole line, and each way of ending is seen as an end.
#[test]
fn ready_and_the_end_are_lines_of_their_own() {
    assert!(!is_ready("") && !has_ended(""));
    assert!(!is_ready(&file(&[MODE])) && !has_ended(&file(&[MODE])));
    let ready = file(&[MODE, words::READY]);
    assert!(is_ready(&ready) && !has_ended(&ready));
    for end in [CAME, NONE, words::FAULT] {
        assert!(has_ended(&file(&[MODE, words::READY, end])), "{end}");
    }
    // A line without the listener's front is not the listener's.
    assert!(!is_ready("ready\n") && !has_ended("none in 10 s\n"));
}

/// The cases stand in their order, L0 alone has nothing typed, L5 alone goes through `cmd.exe`, and L4 differs from L1
/// only by what was done before it.
#[test]
fn the_cases_stand_in_their_order() {
    let all: Vec<Case> = FIRST.into_iter().chain([L4, L5]).collect();
    let names: Vec<&str> = all.iter().map(|case| case.name).collect();
    assert_eq!(names, ["L0", "L1", "L2", "L3", "L4", "L5"]);
    for case in &all {
        assert_eq!(case.typed, case.name != "L0", "{}", case.name);
        assert_eq!(case.through_cmd, case.name == "L5", "{}", case.name);
        assert!(!case.what.is_empty());
    }
    let told: Vec<&str> = all.iter().map(|case| case.how).collect();
    assert_eq!(
        told,
        [
            words::AS_STARTED,
            words::AS_STARTED,
            words::TURNED_ON,
            words::IGNORED,
            words::AS_STARTED,
            words::AS_STARTED
        ]
    );
}

/// The batch file is ASCII with CR LF ends, and names the listener and its file by its own folder.
#[test]
fn the_batch_file_starts_the_listener() {
    let file = batch_file(&L5);
    assert!(file.is_ascii() && file.ends_with("\r\n"));
    assert_eq!(file.matches('\n').count(), file.matches("\r\n").count());
    assert!(file.contains("\"%~dp0ctrl-c-listener.exe\" as-started \"%~dp0L5.txt\""));
}

/// Every byte is in a piece, in its place, and the escape sequences show as text.
#[test]
fn the_raw_bytes_are_whole() {
    let all = pieces(&[b'a'; PIECE + 3]);
    assert_eq!(all.len(), 2);
    assert_eq!(all[1], format!("from byte {PIECE}: \"aaa\""));
    assert_eq!(pieces(b"\x1b[5;1H^C"), ["from byte 0: \"\\x1b[5;1H^C\""]);
    assert!(pieces(b"").is_empty());
}
