//! TASKS item 400's probe, round 2: which way of starting a child puts it in the pseudo console, and where its
//! standard handles then go. On Windows only; elsewhere the judging alone is built, for its host tests.
//!
//! Seven starts, each differing from another by one thing: a negative control that is given no pseudo console, then
//! page 16's form and page 6's form of giving it, each with three settings of the standard handles (the pages are
//! `docs/research/2026-12-20-windows-pseudo-console.md`'s). Ctrl+C's cases run only once one start shows its child
//! in the pseudo console with its output and its input going there, and the control has shown that a child outside
//! it is not mistaken for one. Each start's evidence is printed and flushed before the next begins, so a crash
//! leaves the lines before it. Everything the probe writes is in a folder of its own, never in the package's.

use super::screen_text;

/// What a child writes, by the letter its mark carries. The first two reach for the console by name; the last three
/// use the standard handles, whatever they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    /// D: written to CONOUT$. In the pseudo console's output, the child is attached to it.
    DirectOut,
    /// K: a line read from CONIN$, joined to the mark. The child reads what is typed there.
    DirectIn,
    /// O: written to standard output.
    StandardOut,
    /// I: a line read from standard input, joined to the mark.
    StandardIn,
    /// E: written to standard error. Printed as information; it decides nothing.
    StandardError,
}

const MARKS: [Mark; 5] = [
    Mark::DirectOut,
    Mark::DirectIn,
    Mark::StandardOut,
    Mark::StandardIn,
    Mark::StandardError,
];

/// The marks a start must show to pass: its output and its input, by name and by standard handle.
const DECIDING: [Mark; 4] = [
    Mark::DirectOut,
    Mark::DirectIn,
    Mark::StandardOut,
    Mark::StandardIn,
];

impl Mark {
    fn letter(self) -> char {
        match self {
            Mark::DirectOut => 'D',
            Mark::DirectIn => 'K',
            Mark::StandardOut => 'O',
            Mark::StandardIn => 'I',
            Mark::StandardError => 'E',
        }
    }
}

/// The front of every mark of start `start`, so that a mark found anywhere names its start.
fn front(start: usize) -> String {
    format!("mark-400-{start}-")
}

/// Start `start`'s mark, as its child writes it.
fn text_of(start: usize, mark: Mark) -> String {
    format!("{}{}", front(start), mark.letter())
}

/// The line typed for the child to read: the first for K, the second for I, never the same.
fn typed_for(start: usize, mark: Mark) -> String {
    let which = if mark == Mark::DirectIn { "one" } else { "two" };
    format!("typed-400-{start}-{which}")
}

/// What only a child that read the exact line can write: its own mark joined to that line. A console may echo what is
/// typed, so the typed line alone shows nothing.
fn joined(start: usize, mark: Mark) -> String {
    format!("{}:{}", text_of(start, mark), typed_for(start, mark))
}

/// The first line of the child's file: it ran, whatever its handles are.
const RAN: &str = "ran";

/// The file the child writes beside itself, by name, so that it needs no standard handle.
const SAID: &str = "said.txt";

/// The child: a batch file, as the package's start file is. Each redirection stands before its command, so that a digit
/// that ends a mark is never read as a handle's number.
fn child_file(start: usize) -> String {
    let [d, k, o, i, e] = MARKS.map(|mark| text_of(start, mark));
    [
        "@echo off".to_owned(),
        "setlocal EnableDelayedExpansion".to_owned(),
        format!("set \"said=%~dp0{SAID}\""),
        format!(">\"%said%\" echo {RAN}"),
        format!(
            "(>CONOUT$ echo {d}) && (>>\"%said%\" echo CONOUT$ opened) || (>>\"%said%\" echo CONOUT$ refused)"
        ),
        format!("echo {o}"),
        format!(">&2 echo {e}"),
        "(<CONIN$ set \"opened=1\") && (>>\"%said%\" echo CONIN$ opened) || (>>\"%said%\" echo CONIN$ refused)"
            .to_owned(),
        "set \"line=\"".to_owned(),
        "<CONIN$ set /p \"line=\"".to_owned(),
        format!(
            "if defined line (>>\"%said%\" echo {k}:!line!) else (>>\"%said%\" echo CONIN$ gave no line)"
        ),
        format!("if defined line (>CONOUT$ echo {k}:!line!)"),
        "set \"line=\"".to_owned(),
        "set /p \"line=\"".to_owned(),
        format!(
            "if defined line (>>\"%said%\" echo {i}:!line!) else (>>\"%said%\" echo standard input gave no line)"
        ),
        format!("if defined line (>CONOUT$ echo {i}:!line!)"),
        "exit 40".to_owned(),
        String::new(),
    ]
    .join("\r\n")
}

/// What one start showed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Judged {
    /// The child's file says it ran.
    ran: bool,
    /// The marks that reached the pseudo console: a written one in its output; a read one there and in the file, joined
    /// to the exact line.
    reached: Vec<Mark>,
    /// Any mark of this start's at all is in the pseudo console's output, whole or in part.
    anything: bool,
}

impl Judged {
    fn has(&self, mark: Mark) -> bool {
        self.reached.contains(&mark)
    }

    /// Attached, with output and input both going to the pseudo console.
    fn passes(&self) -> bool {
        self.ran && DECIDING.into_iter().all(|mark| self.has(mark))
    }

    /// The negative control: its child ran, and nothing of it is in the pseudo console's output.
    fn is_a_control(&self) -> bool {
        self.ran && !self.anything
    }

    /// The standard handles go to a console that the child can't reach by name: nothing the design explains.
    fn is_unexplained(&self) -> bool {
        !self.has(Mark::DirectOut)
            && !self.has(Mark::DirectIn)
            && self.has(Mark::StandardOut)
            && self.has(Mark::StandardIn)
    }

    /// The deciding marks that did not reach it, by letter.
    fn missing(&self) -> String {
        DECIDING
            .into_iter()
            .filter(|&mark| !self.has(mark))
            .map(|mark| mark.letter().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Judges start `start` by what came out of the pseudo console and what the child's file says.
fn judge(start: usize, console: &[u8], said: &str) -> Judged {
    let screen = screen_text(console);
    let in_file = |line: &str| said.lines().any(|said| said.trim_end() == line);
    let reached = MARKS
        .into_iter()
        .filter(|&mark| match mark {
            Mark::DirectIn | Mark::StandardIn => {
                let line = joined(start, mark);
                screen.contains(&line) && in_file(&line)
            }
            Mark::DirectOut | Mark::StandardOut | Mark::StandardError => {
                screen.contains(&text_of(start, mark))
            }
        })
        .collect();
    Judged {
        ran: said.lines().next().map(str::trim_end) == Some(RAN),
        reached,
        anything: screen.contains(&front(start)),
    }
}

#[cfg(windows)]
mod starts {
    use std::ffi::OsStr;
    use std::fs;
    use std::io::{self, IsTerminal, Write};
    use std::path::Path;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use pseudo_console::{AttributeValue, Given, PseudoConsole, StandardHandles};

    use super::super::{Result, cmd_exe, process_tree, read_into, screen_text, system};
    use super::{Judged, Mark, SAID, child_file, front, joined, judge, text_of, typed_for};

    /// The child's name in its start's folder.
    const CHILD: &str = "child-400.cmd";
    /// How long the probe waits for a sign from the child before it types the next line anyway.
    const TYPE_ANYWAY: Duration = Duration::from_secs(5);
    /// How long one start may take before its child is ended by number.
    const BOUND: Duration = Duration::from_secs(20);
    /// How long the reader may take to end once the pseudo console is closed.
    const READER_BOUND: Duration = Duration::from_secs(5);
    /// How many of the pseudo console's bytes are printed.
    const PRINTED: usize = 2048;

    const fn given(console: AttributeValue, handles: StandardHandles) -> Given {
        Given { console, handles }
    }

    /// The starts, in order. 1 differs from the control by the attribute, 2 from 1 by the flag, 3 from 2 by inheritance,
    /// and 4 to 6 from 1 to 3 by the form. Page 6's form is last, since a wrong form might take xtask down.
    const STARTS: [Given; 7] = [
        given(AttributeValue::NotGiven, StandardHandles::NotNamed),
        given(AttributeValue::HandleItself, StandardHandles::NotNamed),
        given(AttributeValue::HandleItself, StandardHandles::NamedNull),
        given(
            AttributeValue::HandleItself,
            StandardHandles::NamedNullInherited,
        ),
        given(AttributeValue::PointerToHandle, StandardHandles::NotNamed),
        given(AttributeValue::PointerToHandle, StandardHandles::NamedNull),
        given(
            AttributeValue::PointerToHandle,
            StandardHandles::NamedNullInherited,
        ),
    ];

    /// Prints one line of evidence to standard output, whole, and flushes it, with the time since the probe began.
    fn say(began: Instant, line: &str) -> Result {
        let mut out = io::stdout().lock();
        writeln!(
            out,
            "xtask: package-test: console probe, {} ms: {line} (TASKS item 400)",
            began.elapsed().as_millis()
        )
        .and_then(|()| out.flush())
        .map_err(|e| format!("standard output: {e}"))
    }

    /// Runs the seven starts, and `cases` with the first start that passes: right after page 16's three if one of them
    /// does, and otherwise after page 6's. Once every start has run, it fails if the control does not hold, if no start
    /// passes, if a start shows what the design does not explain, or if `cases` failed. A fault of the probe's own, such
    /// as a file it can't write, ends it at once.
    pub(in super::super) fn run(cases: impl Fn(Given) -> Result) -> Result {
        let began = Instant::now();
        let root = std::env::temp_dir().join(format!("pseudo-console-400-{}", std::process::id()));
        fs::create_dir(&root).map_err(|e| format!("the probe's own folder: {e}"))?;
        let terminal = |is: bool| if is { "a terminal" } else { "not a terminal" };
        say(
            began,
            &format!(
                "xtask's own standard input is {}, its output {}, its error {}",
                terminal(io::stdin().is_terminal()),
                terminal(io::stdout().is_terminal()),
                terminal(io::stderr().is_terminal())
            ),
        )?;

        // What makes the probe a STOP by itself, and what each start that did not pass lacks, which is one only if no
        // start passes.
        let mut faults: Vec<String> = Vec::new();
        let mut lacking: Vec<String> = Vec::new();
        let mut control = false;
        let mut passed: Option<usize> = None;
        for (at, &start) in STARTS.iter().enumerate() {
            let judged = one_start(at, start, &root, began)?;
            if at == 0 {
                control = judged.is_a_control();
                say(
                    began,
                    if control {
                        "start 0, the control, holds: its child ran, and nothing of it came out of the pseudo console"
                    } else {
                        "start 0, the control, does NOT hold, so no Ctrl+C case will run"
                    },
                )?;
                if !control {
                    faults.push("the control does not hold".to_owned());
                }
                continue;
            }
            if judged.is_unexplained() {
                faults.push(format!(
                    "start {at} shows its standard handles in a console it can't reach by name"
                ));
            }
            if judged.passes() {
                say(began, &format!("start {at} passes: {start:?}"))?;
                // The setting's limit, said with the pass (the coordinating session, 2026-12-22). The same form without
                // the setting ran before, so if no start had passed yet, that one did not.
                if start.handles != StandardHandles::NotNamed {
                    let needed = if passed.is_none() {
                        "the same form without this setting did not pass here, so it was needed with xtask's own standard handles as said above"
                    } else {
                        "it was not needed here, since an earlier start passed"
                    };
                    say(
                        began,
                        &format!(
                            "start {at}'s limit: {needed}; this does not show what a tester's own window does"
                        ),
                    )?;
                }
                if passed.is_none() {
                    passed = Some(at);
                }
            } else {
                say(
                    began,
                    &format!(
                        "start {at} does not pass: ran: {}; not shown: {}",
                        judged.ran,
                        judged.missing()
                    ),
                )?;
                lacking.push(format!(
                    "start {at} (ran: {}) lacks {}",
                    judged.ran,
                    judged.missing()
                ));
            }
            // After page 16's three starts, and after page 6's only if none of page 16's passed.
            let due = match (at, passed) {
                (3, Some(best)) => Some(best),
                (6, Some(best)) if best > 3 => Some(best),
                _ => None,
            };
            if let (true, Some(best)) = (control, due) {
                say(
                    began,
                    &format!("Ctrl+C's cases begin, as start {best} was given"),
                )?;
                if let Err(e) = cases(STARTS[best]) {
                    say(began, &format!("Ctrl+C's cases failed: {e}"))?;
                    faults.push(format!("Ctrl+C's cases failed: {e}"));
                } else {
                    say(began, "Ctrl+C's cases ended")?;
                }
            }
        }
        if let Err(e) = fs::remove_dir_all(&root) {
            say(began, &format!("the probe's own folder was left: {e}"))?;
        }

        if passed.is_none() {
            faults.push(format!("no start passed: {}", lacking.join("; ")));
        }
        if faults.is_empty() {
            return Ok(());
        }
        Err(format!(
            "the console probe: a STOP: {} (TASKS item 400)",
            faults.join("; ")
        ))
    }

    /// One start: prints what it is given, starts its child, types the two lines, ends the child if it does not end, and
    /// prints what came. A process that was not created is evidence, not a failure of the probe.
    fn one_start(at: usize, start: Given, root: &Path, began: Instant) -> Result<Judged> {
        say(began, &format!("start {at} begins: {start:?}"))?;
        let folder = root.join(format!("start-{at}"));
        fs::create_dir(&folder).map_err(|e| format!("start {at}'s folder: {e}"))?;
        fs::write(folder.join(CHILD), child_file(at))
            .map_err(|e| format!("start {at}'s child: {e}"))?;
        let line = format!("\"{}\" /d /c .\\{CHILD}", cmd_exe()?.display());
        let clock = Instant::now();
        let mut console = match PseudoConsole::start(OsStr::new(&line), &folder, 120, 40, start) {
            Ok(console) => console,
            Err(e) => {
                say(began, &format!("start {at}: no process was created: {e}"))?;
                return Ok(judge(at, b"", ""));
            }
        };
        let child = console.process_id();
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let reader = read_into(
            console
                .take_output()
                .ok_or("the pseudo console gave no output")?,
            Arc::clone(&bytes),
        );
        let received = || bytes.lock().map(|b| b.clone()).unwrap_or_default();

        // The first line is typed once D is seen, the second once K's answer is, and each anyway after a while, so that
        // a start whose output is lost still has its input tried.
        let mut typed = 0;
        let mut type_by = TYPE_ANYWAY;
        let mut notes: Vec<String> = Vec::new();
        let code = loop {
            match console.wait(Duration::from_millis(100)) {
                Ok(Some(code)) => break Some(code),
                Ok(None) => {}
                Err(e) => {
                    notes.push(format!("waiting failed: {e}"));
                    break None;
                }
            }
            let passed = clock.elapsed();
            if passed >= BOUND {
                break None;
            }
            let (reads, sign) = match typed {
                0 => (Mark::DirectIn, text_of(at, Mark::DirectOut)),
                1 => (Mark::StandardIn, joined(at, Mark::DirectIn)),
                _ => continue,
            };
            let seen = screen_text(&received()).contains(&sign);
            if seen || passed >= type_by {
                typed += 1;
                type_by = passed + TYPE_ANYWAY;
                let why = if seen {
                    "at its sign"
                } else {
                    "without a sign"
                };
                match console.type_bytes(format!("{}\r", typed_for(at, reads)).as_bytes()) {
                    Ok(()) => notes.push(format!(
                        "line {typed} typed {why} at {} ms",
                        passed.as_millis()
                    )),
                    Err(e) => notes.push(format!("line {typed} not typed: {e}")),
                }
            }
        };
        let took = clock.elapsed().as_millis();

        // Ended by number before the pseudo console is closed: closing ends only what is attached to it, and the
        // process's handle is still held here, so its number is still its own.
        let end = if let Some(code) = code {
            format!("exit code {code} ({code:#010x})")
        } else {
            let mut numbers = vec![child];
            for number in process_tree::beneath(child)? {
                if !numbers.contains(&number) {
                    numbers.push(number);
                }
            }
            let alive = system::commands(&numbers)?;
            if alive.is_empty() {
                "not ended by itself in time, and gone when looked for".to_owned()
            } else {
                let numbers: Vec<u32> = alive.iter().map(|(number, _)| *number).collect();
                system::signal("KILL", &numbers)?;
                let names: Vec<String> = alive
                    .iter()
                    .map(|(number, command)| format!("{number} {command}"))
                    .collect();
                format!(
                    "not ended by itself in time, so ended by number: {}",
                    names.join("; ")
                )
            }
        };
        say(
            began,
            &format!(
                "start {at}: process {child}: {end}; {took} ms; {}",
                if notes.is_empty() {
                    "nothing typed".to_owned()
                } else {
                    notes.join("; ")
                }
            ),
        )?;

        // Said before the call, which has no bound of its own: if it hangs, this is the log's last line.
        say(began, &format!("start {at}: closing the pseudo console"))?;
        drop(console);
        let closed = Instant::now();
        while !reader.is_finished() && closed.elapsed() < READER_BOUND {
            thread::sleep(Duration::from_millis(50));
        }
        let to_its_end = reader.is_finished();
        if !to_its_end {
            say(
                began,
                &format!(
                    "start {at}: the reader did not end within {} s of the pseudo console's closing, so something may still hold its output open; the pages do not say whether the handles CreatePseudoConsole keeps are inheritable",
                    READER_BOUND.as_secs()
                ),
            )?;
        }
        let bytes = received();
        let shown = &bytes[..bytes.len().min(PRINTED)];
        say(
            began,
            &format!(
                "start {at}: {} bytes from the pseudo console, {}: \"{}\"; {} more not printed",
                bytes.len(),
                if to_its_end {
                    "read to its end"
                } else {
                    "NOT read to its end in time"
                },
                shown.escape_ascii(),
                bytes.len() - shown.len()
            ),
        )?;

        let said = fs::read(folder.join(SAID))
            .map(|said| String::from_utf8_lossy(&said).into_owned())
            .unwrap_or_default();
        let lines: Vec<String> = said
            .lines()
            .map(|line| line.trim_end().escape_default().to_string())
            .collect();
        let mut files: Vec<String> = fs::read_dir(&folder)
            .map_err(|e| format!("start {at}'s folder: {e}"))?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        files.sort();
        say(
            began,
            &format!(
                "start {at}: its file says: {}; its folder holds {}",
                if lines.is_empty() {
                    "nothing".to_owned()
                } else {
                    lines.join(" | ")
                },
                files.join(", ")
            ),
        )?;

        let judged = judge(at, &bytes, &said);
        let answer = |mark: Mark| if judged.has(mark) { "yes" } else { "no" };
        say(
            began,
            &format!(
                "start {at}: attached: output (D) {}, input (K) {}; standard handles there: output (O) {}, input (I) {}, error (E) {}; a mark not there may be in this log by itself: {}",
                answer(Mark::DirectOut),
                answer(Mark::DirectIn),
                answer(Mark::StandardOut),
                answer(Mark::StandardIn),
                answer(Mark::StandardError),
                front(at)
            ),
        )?;
        Ok(judged)
    }
}

#[cfg(windows)]
pub(super) use starts::run;

#[cfg(test)]
mod tests {
    use super::{DECIDING, MARKS, Mark, child_file, joined, judge, text_of, typed_for};

    /// A pseudo console's output with `lines` on it, and the escape sequences around them.
    fn console(lines: &[String]) -> Vec<u8> {
        format!("\x1b[?25l\x1b[2J\x1b[H{}\x1b[?25h", lines.join("\r\n")).into_bytes()
    }

    /// Every mark of start `start`'s, as a child that is wholly in the pseudo console writes them.
    fn all_of(start: usize) -> Vec<String> {
        vec![
            text_of(start, Mark::DirectOut),
            text_of(start, Mark::StandardOut),
            text_of(start, Mark::StandardError),
            joined(start, Mark::DirectIn),
            joined(start, Mark::StandardIn),
        ]
    }

    /// The child's file when it read both lines.
    fn file_of(start: usize) -> String {
        format!(
            "ran\r\nCONOUT$ opened\r\nCONIN$ opened\r\n{}\r\n{}\r\n",
            joined(start, Mark::DirectIn),
            joined(start, Mark::StandardIn)
        )
    }

    /// A child whose five marks all came passes, and is no control.
    #[test]
    fn a_child_wholly_in_the_console_passes() {
        let judged = judge(3, &console(&all_of(3)), &file_of(3));
        assert_eq!(judged.reached, MARKS);
        assert!(judged.passes() && !judged.is_a_control() && !judged.is_unexplained());
        assert_eq!(judged.missing(), "");
    }

    /// Each deciding mark is needed: without it the start does not pass, and it is the one named.
    #[test]
    fn each_deciding_mark_is_needed() {
        for mark in DECIDING {
            let lines: Vec<String> = all_of(2)
                .into_iter()
                .filter(|line| !line.starts_with(&text_of(2, mark)))
                .collect();
            let judged = judge(2, &console(&lines), &file_of(2));
            assert!(!judged.passes(), "{mark:?}");
            assert_eq!(judged.missing(), mark.letter().to_string());
        }
    }

    /// The typed lines on the screen alone are an echo: they show no read, whatever the file says.
    #[test]
    fn an_echo_is_not_a_read() {
        let echoed = [
            text_of(1, Mark::DirectOut),
            text_of(1, Mark::StandardOut),
            typed_for(1, Mark::DirectIn),
            typed_for(1, Mark::StandardIn),
        ];
        let judged = judge(1, &console(&echoed), &file_of(1));
        assert_eq!(judged.missing(), "K, I");
        // And a joined line on the screen that the child's file does not hold is not one either.
        let judged = judge(1, &console(&all_of(1)), "ran\r\n");
        assert_eq!(judged.missing(), "K, I");
    }

    /// A child that read another line than the one typed for it did not read the right one.
    #[test]
    fn the_exact_line_counts() {
        let other = format!(
            "{}:{}",
            text_of(4, Mark::StandardIn),
            typed_for(4, Mark::DirectIn)
        );
        let said = format!("ran\r\n{other}\r\n");
        let judged = judge(4, &console(&[other]), &said);
        assert!(!judged.has(Mark::StandardIn));
    }

    /// The control holds only if its child ran and nothing of it is on the screen, not even a part of a mark.
    #[test]
    fn the_control_must_run_and_show_nothing() {
        assert!(judge(0, &console(&[]), "ran\r\nCONOUT$ refused\r\n").is_a_control());
        assert!(!judge(0, &console(&[]), "").is_a_control());
        assert!(!judge(0, &console(&["mark-400-0-".to_owned()]), "ran\r\n").is_a_control());
        // Another start's mark is not the control's.
        assert!(judge(0, &console(&all_of(5)), "ran\r\n").is_a_control());
    }

    /// Standard handles in a console that the child can't reach by name are said to be unexplained, never a pass.
    #[test]
    fn standard_handles_alone_are_unexplained() {
        let lines = [text_of(6, Mark::StandardOut), joined(6, Mark::StandardIn)];
        let judged = judge(6, &console(&lines), &file_of(6));
        assert!(judged.is_unexplained() && !judged.passes());
    }

    /// The batch file is ASCII with CR LF ends, writes each mark, and puts each redirection before its command, so that a
    /// digit beside `>` is only ever the 2 of `>&2`.
    #[test]
    fn the_child_s_file_writes_each_mark() {
        let file = child_file(5);
        assert!(file.is_ascii() && file.ends_with("exit 40\r\n"));
        assert_eq!(file.matches('\n').count(), file.matches("\r\n").count());
        for mark in MARKS {
            assert!(
                file.contains(&format!("echo {}", text_of(5, mark))),
                "{mark:?}"
            );
        }
        for (at, _) in file.match_indices(['>', '<']) {
            let before = file[..at].chars().next_back();
            assert!(!before.is_some_and(|c| c.is_ascii_digit()), "at {at}");
        }
    }
}
