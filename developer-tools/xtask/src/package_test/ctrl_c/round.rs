//! What the second control round of TASKS items 415 and 454 changes, on a branch of its own that is never merged. These
//! are its tables. `starts/control.rs` makes the starts, on Windows alone. The tables are read on every system, so that a
//! change which misses its place is found before a round is spent on it.
//!
//! **F** is the fault itself: the start file without this change, with Ctrl+C before QEMU's line, answered with Y. A QEMU
//! has to start there, or the fault was misread. **A control,** H1 to H16, takes one thing out of the start file, for the
//! one start that has to notice. **A start beside something,** G1 to G8, is one that has to go as well as it does today, or
//! has to be refused. **O1** is a look, and decides nothing.

use super::{CASES, Case, Moment, QUIET, START, UNBEGUN, quiet_record};

/// The names of the round's single starts, in their order.
#[cfg(test)]
const NAMES: [&str; 26] = [
    "F", "H1", "H2", "H3", "H4", "G1", "H5", "G2", "H6", "G3", "H7", "G4", "H8", "H9", "H10", "G5",
    "H11", "H12", "O1", "G6", "H13", "H14", "G7", "H15", "G8", "H16",
];

/// How often S5 is made one after the other, each time from a folder of its own.
pub(super) const TIMES: usize = 5;

/// What is there before a start, beside its case's own, as an earlier start or another program can have left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Old {
    Nothing,
    /// This file in `run`, which nobody has open.
    File(&'static str),
    /// A folder of this name in `run`, which the start file's `del` leaves there.
    Folder(&'static str),
    /// The record of an earlier start, which another program reads for as long as this start lasts. It keeps the file from
    /// being renamed, and lets others read and write it.
    ReadRecord,
}

/// One start of the round.
pub(super) struct Control {
    pub(super) what: &'static str,
    /// Every change in the start file, the case's own among them.
    pub(super) changes: Vec<(String, String)>,
    pub(super) case: Case,
    pub(super) old: Old,
    /// Both halves of the start have to run directly before Ctrl+C, also where the case does not ask for it.
    pub(super) halves: bool,
}

/// The line that starts the two halves.
const HALVES: &str = ".\\start.cmd --its-end %hold%| .\\start.cmd --the-machine";

/// The same line, whose watching half begins about 2 s later than the machine's half.
const LATE: &str = "(\"%system%\\ping.exe\" -n 3 127.0.0.1 >nul & .\\start.cmd --its-end %hold%)| .\\start.cmd --the-machine";

/// The two conditions of the look in QEMU's line.
const LOOK: &str = "(if defined hold if exist run\\watching (";

/// Which old files make a start go as today.
const NOT_LEFT: &str = "if not exist run\\status if not exist run\\watching set";

/// What the start file removes, and the same without the watching half's file.
const REMOVED: &str = " run\\asked-2 run\\watching run\\qemu.pid ";
const NOT_REMOVED: &str = " run\\asked-2 run\\qemu.pid ";

/// The look whether this folder keeps an open file closed to others, and the same for a file that nobody has open. Then the
/// start goes as in a folder that does not.
const KEEPS: &str = "2>nul (>>run\\process set \"hold=\")";
const KEEPS_NOT: &str = "2>nul (>>run\\nobody-415.txt set \"hold=\")";

/// The line that counts the looks without a QEMU.
const COUNTS: &str = "if defined hold if defined said_new if not exist run\\qemu-said.txt set /a unbegun+=1 >nul\r\n";

/// The look whether the old record is still there after its renaming.
const STILL_THERE: &str = "& if exist intuence-log.txt goto not_moved\r\n";

/// Takes this item's three pieces out again, one place after the other. What is left is the start file as the first round
/// had it.
fn without_the_change() -> Vec<(String, String)> {
    [
        (" run\\asked run\\asked-2 run\\watching ", " run\\asked "),
        (
            "set \"asked=asked\"\r\nif exist run\\asked set \"asked=asked-2\"\r\n",
            "",
        ),
        (
            "set \"hold=\"\r\nif not exist run\\status if not exist run\\watching set \"hold=8>run\\watching \"\r\n2>nul (>>run\\process set \"hold=\")\r\n",
            "",
        ),
        ("--its-end %hold%| ", "--its-end | "),
        ("if not exist run\\%asked% set", "if not exist run\\asked set"),
        (
            "set \"left=\"\r\n(if defined hold if exist run\\watching (2>nul (>>run\\watching set \"left=yes\"))) & if not defined left \"%qemu%\"",
            "\"%qemu%\"",
        ),
        ("if defined left (echo 0)>run\\status& exit /b\r\n", ""),
        ("set \"unbegun=0\"\r\n", ""),
        (COUNTS, ""),
        ("if %unbegun% geq 30 echo quit& exit /b\r\n", ""),
        ("(echo asked)>run\\%asked%", "(echo asked)>run\\asked"),
    ]
    .map(|(from, to)| (from.to_owned(), to.to_owned()))
    .to_vec()
}

/// The start `name` of the round.
pub(super) fn control(name: &str) -> Option<Control> {
    let [s1, _, s3, _, s5, s6, s7] = CASES;
    let start = |case: Case, what: &'static str, places: &[(&str, &str)]| {
        let mut changes = case.changes();
        changes.extend(
            places
                .iter()
                .map(|(from, to)| ((*from).to_owned(), (*to).to_owned())),
        );
        Control {
            what,
            changes,
            case,
            old: Old::Nothing,
            halves: false,
        }
    };
    // Beside an old `run\asked`, which is a folder here. This start's own word would be `run\asked-2`.
    let old_word = |what: &'static str, places: &[(&str, &str)]| {
        let case = Case {
            no_files: &["quiet", "asked-2", "ended-nothing"],
            ..s1
        };
        Control {
            old: Old::Folder("asked"),
            ..start(case, what, places)
        }
    };
    // The same in a start that nobody stops. Its record stays quiet, so it asks its QEMU to quit after 10 looks, and is over
    // long before Ctrl+C would come.
    let by_itself = |what: &'static str, places: &[(&str, &str)]| {
        let case = Case {
            moment: Moment::NumberUnseen,
            ..s3
        };
        let mut changes = quiet_record(START, QUIET);
        changes.extend(
            places
                .iter()
                .map(|(from, to)| ((*from).to_owned(), (*to).to_owned())),
        );
        Control {
            what,
            changes,
            case,
            old: Old::Folder("asked"),
            halves: false,
        }
    };
    let leaves = format!("if %unbegun% geq {UNBEGUN} echo quit& exit /b\r\n");
    Some(match name {
        "F" => {
            let mut fault = start(s5, "the start file without this change", &[]);
            fault.changes.extend(without_the_change());
            fault
        }
        "H1" => start(
            s5,
            "QEMU's line does not ask whether the watching half has gone",
            &[("& if not defined left \"%qemu%\"", "& \"%qemu%\"")],
        ),
        "H2" => start(
            s5,
            "an earlier start's run\\watching is not removed, and the start goes as today",
            &[(REMOVED, NOT_REMOVED)],
        ),
        "H3" => start(
            s5,
            "the folder does not keep an open file closed, and the start goes as today",
            &[(KEEPS, KEEPS_NOT)],
        ),
        "H4" => start(
            s7,
            "the watching half does not have its file open, and the file is there",
            &[(
                HALVES,
                "(echo nobody)>run\\watching\r\n.\\start.cmd --its-end | .\\start.cmd --the-machine",
            )],
        ),
        "G1" => start(
            s1,
            "the watching half begins after QEMU's line",
            &[(HALVES, LATE)],
        ),
        "H5" => start(
            s1,
            "the same, and QEMU's line does not ask whether the file is there",
            &[(HALVES, LATE), (LOOK, "(if defined hold (")],
        ),
        "G2" => Control {
            old: Old::File("watching"),
            ..start(
                s1,
                "an earlier start's run\\watching stays",
                &[(REMOVED, NOT_REMOVED)],
            )
        },
        "H6" => Control {
            old: Old::File("watching"),
            ..start(
                s1,
                "the same, and QEMU's line goes by that file",
                &[(REMOVED, NOT_REMOVED), (LOOK, "(if exist run\\watching (")],
            )
        },
        "G3" => Control {
            old: Old::Folder("watching"),
            halves: true,
            ..start(s1, "a folder run\\watching is in the way", &[])
        },
        "H7" => Control {
            old: Old::Folder("watching"),
            halves: true,
            ..start(
                s1,
                "the same, and the watching half is to make its file there",
                &[(NOT_LEFT, "if not exist run\\status set")],
            )
        },
        "G4" => Control {
            old: Old::Folder("status"),
            ..start(s7, "a folder run\\status is in the way", &[])
        },
        "H8" => Control {
            old: Old::Folder("status"),
            ..start(
                s7,
                "the same, and the start goes by the watching half's file",
                &[(NOT_LEFT, "if not exist run\\watching set")],
            )
        },
        "H9" => start(
            s6,
            "the looks without a QEMU are not counted",
            &[(COUNTS, "rem H9 took a line out here.\r\n")],
        ),
        "H10" => start(
            s6,
            "the watching half does not leave where no QEMU has begun",
            &[(leaves.as_str(), "rem H10 took a line out here.\r\n")],
        ),
        "G5" => start(
            s6,
            "the folder does not keep an open file closed, and the watching half stays as today",
            &[(KEEPS, KEEPS_NOT)],
        ),
        "H11" => start(
            s6,
            "the same, and the watching half leaves all the same",
            &[
                (KEEPS, KEEPS_NOT),
                ("if defined hold if defined said_new", "if defined said_new"),
            ],
        ),
        "H12" => start(
            s6,
            "the machine's half writes another status than 0 where it left QEMU out",
            &[(
                "if defined left (echo 0)>run\\status",
                "if defined left (echo 1)>run\\status",
            )],
        ),
        "O1" => start(
            s6,
            "a look: the machine's half has no status of its own, and writes the one that it finds",
            &[(
                "if defined left (echo 0)>run\\status& exit /b\r\n",
                "rem O1 took a line out here.\r\n",
            )],
        ),
        "G6" => old_word("an earlier start's run\\asked stays", &[]),
        "H13" => old_word(
            "the same, and this start's word has no other name",
            &[(
                "if exist run\\asked set \"asked=asked-2\"\r\n",
                "rem H13 took a line out here.\r\n",
            )],
        ),
        "H14" => old_word(
            "the same, and the word is read by its first name",
            &[(
                "if not exist run\\%asked% set",
                "if not exist run\\asked set",
            )],
        ),
        "G7" => by_itself(
            "an earlier start's run\\asked stays, and nobody stops the start",
            &[],
        ),
        "H15" => by_itself(
            "the same, and the word is written by its first name",
            &[("(echo asked)>run\\%asked%", "(echo asked)>run\\asked")],
        ),
        "G8" => Control {
            old: Old::ReadRecord,
            ..start(s1, "the old record cannot be renamed", &[])
        },
        "H16" => Control {
            old: Old::ReadRecord,
            ..start(
                s1,
                "the same, and nobody looks whether it is still there",
                &[(STILL_THERE, "\r\n")],
            )
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::{launcher, package, rewritten};
    use super::super::{NOT_ENDED_BY_THEM, WAITS};
    use super::*;

    /// `start.cmd` as the package has it.
    fn start_file() -> String {
        let files = launcher::write(&package::texts());
        let file = files.into_iter().find(|file| file.name == START);
        String::from_utf8(file.expect(START).bytes).expect("UTF-8")
    }

    /// The start file `name` of the round.
    fn changed(name: &str) -> String {
        let control = control(name).expect(name);
        match rewritten(&start_file(), &control.changes) {
            Ok(text) => text,
            Err(e) => panic!("{name}: {e}"),
        }
    }

    /// The lines of `text` that are no comment.
    fn code(text: &str) -> String {
        text.lines()
            .filter(|line| !line.starts_with("rem "))
            .flat_map(|line| [line, "\n"])
            .collect()
    }

    /// Each change has its place in the packaged start file once, and is for the start that has to notice it.
    #[test]
    fn each_start_changes_the_packaged_start_file_as_it_says() {
        let file = start_file();
        for name in NAMES {
            let control = control(name).expect(name);
            assert!(!control.what.is_empty(), "{name}");
            let case = match name {
                "F" | "H1" | "H2" | "H3" => "S5",
                "H4" | "G4" | "H8" => "S7",
                "H9" | "H10" | "G5" | "H11" | "H12" | "O1" => "S6",
                "G7" | "H15" => "S3",
                _ => "S1",
            };
            assert_eq!(control.case.name, case, "{name}");
            let old = match name {
                "G2" | "H6" => Old::File("watching"),
                "G3" | "H7" => Old::Folder("watching"),
                "G4" | "H8" => Old::Folder("status"),
                "G6" | "H13" | "H14" | "G7" | "H15" => Old::Folder("asked"),
                "G8" | "H16" => Old::ReadRecord,
                _ => Old::Nothing,
            };
            assert_eq!(control.old, old, "{name}");
            assert_eq!(control.halves, matches!(name, "G3" | "H7"), "{name}");

            let text = changed(name);
            // Without a change of their own, three of them are the package's own file beside something.
            assert_eq!(text == file, matches!(name, "G3" | "G6" | "G8"), "{name}");
            let waits = matches!(case, "S5" | "S6" | "S7");
            assert_eq!(text.contains(WAITS), waits, "{name}");
        }
        assert!(control("S1").is_none());
    }

    /// A control differs from the start beside it in what it takes out, and in nothing else.
    #[test]
    fn each_control_goes_one_step_beyond_its_start() {
        for (start, control, from, to) in [
            ("G1", "H5", LOOK, "(if defined hold ("),
            ("G2", "H6", LOOK, "(if exist run\\watching ("),
            ("G3", "H7", NOT_LEFT, "if not exist run\\status set"),
            ("G4", "H8", NOT_LEFT, "if not exist run\\watching set"),
            (
                "G5",
                "H11",
                "if defined hold if defined said_new",
                "if defined said_new",
            ),
            (
                "G6",
                "H14",
                "if not exist run\\%asked% set",
                "if not exist run\\asked set",
            ),
            (
                "G7",
                "H15",
                "(echo asked)>run\\%asked%",
                "(echo asked)>run\\asked",
            ),
            ("G8", "H16", STILL_THERE, "\r\n"),
        ] {
            let one = [(from.to_owned(), to.to_owned())];
            let step = rewritten(&changed(start), &one).expect(control);
            assert_eq!(step, changed(control), "{control}");
        }
    }

    /// F has nothing of this item's three pieces, and its machine's half is the old one with the planted wait. The packaged
    /// start file has all of them, so it would fail here in F's place. They are pieces of code: a word alone can stand in a
    /// line of the kernel's that the start file looks for, as "hold" does.
    #[test]
    fn the_fault_s_start_file_is_the_one_without_this_change() {
        let fault = code(&changed("F"));
        for word in [
            "run\\watching",
            "hold=",
            "%hold%",
            "defined hold",
            "left=",
            "defined left",
            "unbegun",
            "asked-2",
            "%asked%",
        ] {
            assert!(code(&start_file()).contains(word), "{word}");
            assert!(!fault.contains(word), "{word}");
        }
        let half = "\n:the_machine\n(echo waits)>run\\waits-415.txt\n\"%system%\\ping.exe\" -n 16 127.0.0.1 >nul\n\"%qemu%\" %machine% -display none -pidfile run\\qemu.pid -monitor stdio -serial file:intuence-log.txt >nul 2>run\\qemu-said.txt\n(echo %errorlevel%)>run\\status\nexit /b\n:its_end\n";
        assert!(fault.contains(half), "{fault}");
        assert!(fault.contains("\n.\\start.cmd --its-end | .\\start.cmd --the-machine\n"));
        assert!(fault.contains("\nif \"%ended%\"==\"0\" if not exist run\\asked set "));
        assert!(fault.contains("\n:asked\n(echo asked)>run\\asked\necho quit\n"));
    }

    /// The starts beside an old word are judged as S1 is, but for the word's own name. The two that nobody stops are over
    /// before Ctrl+C would come.
    #[test]
    fn the_starts_beside_an_old_word_are_judged_without_it() {
        let g6 = control("G6").expect("G6").case;
        let without: Vec<&str> = NOT_ENDED_BY_THEM
            .iter()
            .copied()
            .filter(|name| *name != "asked")
            .collect();
        assert_eq!(g6.no_files, without);
        let g7 = control("G7").expect("G7");
        assert_eq!(g7.case.moment, Moment::NumberUnseen);
        assert!(g7.case.record().is_none());
        let text = changed("G7");
        assert!(text.contains("if %quiet% geq 10 ") && text.contains("-monitor stdio"));
        assert_eq!(TIMES, 5);
    }
}
