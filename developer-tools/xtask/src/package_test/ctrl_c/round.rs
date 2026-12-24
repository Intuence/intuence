//! What the control round of TASKS items 415 and 416 changes, on a branch of its own that is never merged: its controls
//! and its looks, as tables. `starts/control.rs` makes their starts, on Windows alone. The tables are read on every
//! system, so that a change which misses its place is found before a round is spent on it.
//!
//! **A control,** W1 to W7, takes one thing out of the start file or out of the command, for the one start that has to
//! notice. T1 and T2 do the same for a start of `package-test`. **A look,** L1 to L3, is a start whose Ctrl+C comes at a
//! moment that no lasting test can hit. It decides nothing.

use std::time::Duration;

use super::{CASES, Case, QUIET, RUN_FOLDER, START, quiet_record};

/// The controls of the command's own starts. T1 and T2 are made in another way.
#[cfg(test)]
const CONTROLS: [&str; 7] = ["W1", "W2", "W3", "W4", "W5", "W6", "W7"];

/// One control.
pub(super) struct Control {
    pub(super) what: &'static str,
    /// Every change in the start file, the case's own among them.
    pub(super) changes: Vec<(String, String)>,
    /// The start that has to notice.
    pub(super) case: Case,
    /// Whether Ctrl+C is turned on before it, as the command does before its own starts.
    pub(super) ctrl_c_on: bool,
}

/// The control `name`.
pub(super) fn control(name: &str) -> Option<Control> {
    let [s1, _, s3, s4] = CASES;
    let planted = |case: &Case, from: &str, to: &str| {
        let mut changes = case.changes();
        changes.push((from.to_owned(), to.to_owned()));
        changes
    };
    Some(match name {
        // The line is in the file twice. The one after it tells which of the two this is.
        "W1" => Control {
            what: "the line is out by which the watching half leaves once QEMU has ended (item 400)",
            changes: planted(
                &s1,
                "if defined gone exit /b\r\n\"%system%\\findstr.exe\" ",
                "rem W1 took a line out here.\r\n\"%system%\\findstr.exe\" ",
            ),
            case: s1,
            ctrl_c_on: true,
        },
        // The start file says that row after 15 looks, one each second, from `run\asked` on. S3 gives its start 10 s after
        // N, and that is over before. So this one gets 30 s.
        "W2" => Control {
            what: "the same line is out of the wait after \"quit\" (item 415), and the start has 30 s after N",
            changes: planted(
                &s3,
                "if defined gone exit /b\r\nif %waited% lss ",
                "rem W2 took a line out here.\r\nif %waited% lss ",
            ),
            case: Case {
                ends_within: Duration::from_secs(30),
                ..s3
            },
            ctrl_c_on: true,
        },
        "W3" => Control {
            what: "the line is out that counts the looks without a number file (item 415)",
            changes: planted(
                &s4,
                "if defined may_end if defined said_new if not defined begun if exist run\\qemu-said.txt set /a unseen+=1 >nul",
                "rem W3 took a line out here.",
            ),
            case: s4,
            ctrl_c_on: true,
        },
        "W4" => Control {
            what: "the watching half leaves without asking Windows whether QEMU's file is free",
            changes: planted(
                &s4,
                "unheld set \"begun=yes\"\r\nif defined begun if not exist run\\qemu.pid (2>nul (>>run\\qemu-said.txt set \"gone=yes\"))",
                "unheld set \"begun=yes\"\r\nif defined begun if not exist run\\qemu.pid set \"gone=yes\"",
            ),
            case: s4,
            ctrl_c_on: true,
        },
        "W5" => Control {
            what: "Ctrl+C is not turned on for the command's process",
            changes: s1.changes(),
            case: s1,
            ctrl_c_on: false,
        },
        "W6" => Control {
            what: "S3's own plant is out, so that QEMU hears \"quit\"",
            changes: quiet_record(START, QUIET),
            case: s3,
            ctrl_c_on: true,
        },
        "W7" => Control {
            what: "the look at run\\process goes to a file that nobody holds",
            changes: planted(
                &s4,
                "(>>run\\process set \"unheld=yes\")",
                "(>>run\\nobody-416.txt set \"unheld=yes\")",
            ),
            case: s4,
            ctrl_c_on: true,
        },
        _ => return None,
    })
}

/// T1: the start file finds its memory by its own path, as it did before item 443.
pub(super) fn own_path() -> [(String, String); 1] {
    [(
        "set \"given=%machine:* -m =%\"\r\nfor /f \"tokens=1\" %%m in (\"%given%\") do set \"given=%%m\"\r\n".into(),
        "set \"given=\"\r\nfor /f \"tokens=2\" %%m in ('^\"\"%system%\\findstr.exe\" /b /l /c:\" -m \" \"%~f0\"^\"') do if not defined given set \"given=%%m\"\r\n".into(),
    )]
}

/// T2: the letter M is asked for and taken off on one line, as it was before item 443's mend. That line fills in the
/// amount twice.
pub(super) fn old_letter() -> [(String, String); 1] {
    [(
        "set \"mib=\"\r\nif not defined gib if defined given if /i \"%given:~-1%\"==\"M\" set \"mib=yes\"\r\nif defined mib set \"given=%given:~0,-1%\"\r\n".into(),
        "if not defined gib if defined given if /i \"%given:~-1%\"==\"M\" set \"given=%given:~0,-1%\"\r\n".into(),
    )]
}

/// The row after which a person knows about Ctrl+C.
pub(super) const TO_LEAVE: &str = "To leave before, press Ctrl+C.";

/// What `cmd.exe` says where a start in a window waits for a key at its end, in English, as GitHub's Windows is.
pub(super) const PRESS_A_KEY: &str = "Press any key";

/// L1: the file that the machine's half writes before it waits.
pub(super) const WAITS: &str = "waits-416";

/// L1: the file that each half holds open for as long as it lasts, and whose it is. What the machine's half starts holds
/// that half's too, so a QEMU of its own does.
pub(super) const HALVES: [(&str, &str); 2] = [
    ("its-end-416", "the watching half"),
    (
        "the-machine-416",
        "the machine's half, or something that it started,",
    ),
];

/// L1: how long after Ctrl+C a late N comes at the latest.
pub(super) const LATEST_N: Duration = Duration::from_secs(40);

/// L1: how long a start is still watched once its watching half has gone.
pub(super) const WATCHED_ON: Duration = Duration::from_secs(30);

/// When a look types its Ctrl+C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum When {
    /// So long after [`TO_LEAVE`] came.
    Row(Duration),
    /// So long after the machine's half began to wait.
    Waits(Duration),
    /// The record has the kernel's first line.
    KernelBegan,
}

/// One look.
pub(super) struct Look {
    pub(super) name: &'static str,
    pub(super) what: &'static str,
    /// What stands after `start.cmd`.
    pub(super) options: &'static str,
    pub(super) changes: Vec<(String, String)>,
    pub(super) when: When,
    /// N waits until the watching half has gone, or for [`LATEST_N`].
    pub(super) late: bool,
    /// How long after Ctrl+C it is watched at most.
    pub(super) most: Duration,
}

/// The condition on QEMU's line that L1 tries.
const NOT_ASKED: &str = "if not exist run\\asked ";

/// L1: Ctrl+C comes before QEMU's own line. The quiet is 3 looks, and the machine's half waits about 5 s before that line.
pub(super) fn before_qemu_s_line() -> [Look; 4] {
    let changes = |condition: &str| {
        let mut changes = quiet_record(START, 3);
        // The quiet's own change alone. The record is this start's own.
        changes.truncate(1);
        changes.push((
            ".\\start.cmd --its-end | .\\start.cmd --the-machine".into(),
            format!(
                ".\\start.cmd --its-end 8>{RUN_FOLDER}\\{} | .\\start.cmd --the-machine 7>{RUN_FOLDER}\\{}",
                HALVES[0].0, HALVES[1].0
            ),
        ));
        changes.push((
            "\r\n:the_machine\r\n".into(),
            format!(
                "\r\n:the_machine\r\n(echo waits)>{RUN_FOLDER}\\{WAITS}\r\n\"%system%\\ping.exe\" -n 6 127.0.0.1 >nul\r\n{condition}"
            ),
        ));
        changes
    };
    let look = |name, what, condition, late| Look {
        name,
        what,
        options: " --headless",
        changes: changes(condition),
        when: When::Waits(Duration::from_millis(500)),
        late,
        most: Duration::from_secs(120),
    };
    [
        look(
            "L1a",
            "Ctrl+C before QEMU's line, which has the condition; N soon",
            NOT_ASKED,
            false,
        ),
        look(
            "L1b",
            "Ctrl+C before QEMU's line, which has the condition; N late",
            NOT_ASKED,
            true,
        ),
        look(
            "L1c",
            "Ctrl+C before QEMU's line, as it is today; N soon",
            "",
            false,
        ),
        look(
            "L1d",
            "Ctrl+C before QEMU's line, as it is today; N late",
            "",
            true,
        ),
    ]
}

/// L2: the real start file, with Ctrl+C when its row about it comes, and a little later.
pub(super) fn at_its_own_row() -> [Look; 3] {
    let look = |name, what, wait| Look {
        name,
        what,
        options: " --headless",
        changes: Vec::new(),
        when: When::Row(Duration::from_millis(wait)),
        late: false,
        most: Duration::from_secs(40),
    };
    [
        look("L2a", "the real file, Ctrl+C at its row about Ctrl+C", 0),
        look("L2b", "the real file, Ctrl+C 0.3 s after that row", 300),
        look("L2c", "the real file, Ctrl+C 0.6 s after that row", 600),
    ]
}

/// L3: the real start file in a window, if this computer can show one.
pub(super) fn in_a_window() -> Look {
    Look {
        name: "L3",
        what: "the real file in a window, Ctrl+C in its console while the system starts",
        options: "",
        changes: Vec::new(),
        when: When::KernelBegan,
        late: false,
        most: Duration::from_secs(60),
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{launcher, memory_alone, package, rewritten};
    use super::*;

    /// `start.cmd` as the package has it.
    fn start_file() -> String {
        let files = launcher::write(&package::texts());
        let file = files.into_iter().find(|file| file.name == START);
        String::from_utf8(file.expect(START).bytes).expect("UTF-8")
    }

    /// The line that is in the file twice, and the label between the two.
    const LEAVES: &str = "if defined gone exit /b\r\n";
    const WAIT: &str = "\r\n:end_wait\r\n";

    /// Each change of the round has its place in the packaged start file once, and takes out what it names.
    #[test]
    fn each_control_changes_the_packaged_start_file_as_it_says() {
        let file = start_file();
        assert_eq!(file.matches(LEAVES).count(), 2);
        let after_the_wait = |text: &str| {
            assert_eq!(text.matches(LEAVES).count(), 1);
            text.find(LEAVES) > text.find(WAIT)
        };
        for name in CONTROLS {
            let control = control(name).expect(name);
            assert!(!control.what.is_empty());
            assert_eq!(control.ctrl_c_on, name != "W5");
            let notices = match name {
                "W1" | "W5" => "S1",
                "W2" | "W6" => "S3",
                _ => "S4",
            };
            assert_eq!(control.case.name, notices, "{name}");
            let text = match rewritten(&file, &control.changes) {
                Ok(text) => text,
                Err(e) => panic!("{name}: {e}"),
            };
            // The plants of S3 and S4. The window's own line has `-monitor none` too, with the record's own name.
            let s3 = |text: &str| text.contains("-monitor none -serial file:run");
            let s4 = |text: &str| text.contains("number-416.txt");
            match name {
                "W1" => assert!(after_the_wait(&text)),
                "W2" => {
                    assert!(!after_the_wait(&text) && s3(&text));
                    assert_eq!(control.case.ends_within, Duration::from_secs(30));
                }
                "W3" => assert!(!text.contains("set /a unseen+=1") && s4(&text)),
                "W4" => {
                    assert_eq!(file.matches("(>>run\\qemu-said.txt set").count(), 2);
                    assert_eq!(text.matches("(>>run\\qemu-said.txt set").count(), 1);
                    assert!(s4(&text));
                }
                "W5" => assert_eq!(text, file),
                "W6" => {
                    assert!(text.contains("if %quiet% geq 10 "));
                    assert!(text.contains("-monitor stdio") && !s3(&text));
                }
                "W7" => {
                    assert!(!text.contains("(>>run\\process set"));
                    assert!(text.contains("(>>run\\nobody-416.txt set") && s4(&text));
                }
                _ => unreachable!("{name}"),
            }
        }
        assert!(control("S1").is_none());

        // T1's start is `package-test`'s, which makes its own change after this one.
        let old = rewritten(&file, &own_path()).expect("T1");
        assert!(
            old.contains("\"%~f0\"^\"') do if not defined given") && !old.contains("machine:* -m")
        );
        rewritten(&old, &memory_alone(START, "1G")).expect("T1's start");

        // T2's two starts are `package-test`'s too.
        let old = rewritten(&file, &old_letter()).expect("T2");
        assert!(!old.contains("mib="));
        assert!(old.contains("==\"M\" set \"given=%given:~0,-1%\"\r\n"));
        for amount in ["1G", "1T"] {
            rewritten(&old, &memory_alone(START, amount)).expect("T2's starts");
        }

        let missing = [("a line that is nowhere".to_owned(), String::new())];
        assert!(rewritten(&file, &missing).is_err());
    }

    /// Each look's changes have their places, and only L1 has any.
    #[test]
    fn each_look_changes_the_packaged_start_file_as_it_says() {
        let file = start_file();
        assert!(file.contains(&format!("\r\necho {TO_LEAVE}\r\n")));
        // `cmd.exe` says that itself, for the file's `pause`.
        assert!(file.contains("& pause\r\n") && !file.contains(PRESS_A_KEY));

        let qemu_s_line = "\"%qemu%\" %machine% -display none -pidfile run\\qemu.pid ";
        let ping = "\"%system%\\ping.exe\" -n 6 127.0.0.1 >nul\r\n";
        for look in before_qemu_s_line() {
            let text = match rewritten(&file, &look.changes) {
                Ok(text) => text,
                Err(e) => panic!("{}: {e}", look.name),
            };
            let condition = match look.name {
                "L1a" | "L1b" => NOT_ASKED,
                _ => "",
            };
            assert!(text.contains(&format!("{ping}{condition}{qemu_s_line}")));
            assert!(text.contains("if %quiet% geq 3 ") && text.contains(WAITS));
            assert!(HALVES.iter().all(|(name, _)| text.contains(name)));
            assert_eq!(look.late, matches!(look.name, "L1b" | "L1d"));
            assert_eq!(look.when, When::Waits(Duration::from_millis(500)));
            assert!(look.most > LATEST_N + WATCHED_ON);
        }
        for look in at_its_own_row() {
            assert!(look.changes.is_empty() && matches!(look.when, When::Row(_)));
            assert_eq!(look.options, " --headless");
        }
        let window = in_a_window();
        assert!(window.changes.is_empty() && window.when == When::KernelBegan);
        assert!(window.options.is_empty() && !window.what.is_empty());
    }
}
