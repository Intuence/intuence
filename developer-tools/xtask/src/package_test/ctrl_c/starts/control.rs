//! The starts of the control round of TASKS items 415 and 416, on a branch of its own that is never merged. `cargo xtask
//! package-ctrl-c` makes them where the environment has `CONTROL_416` with the name of a control or of a look (`round.rs`).
//! Without it, the command makes its four starts, by the lines that land.
//!
//! A control's start is driven, judged and printed by the command's own lines ([`one`], [`judge`], [`report`]). It has to be
//! red, and the workflow's step wants its own words. A look prints what comes. It fails only where it could not be made, or
//! where something of it is left.
//!
//! Nothing here ends a process, by its name or by its number. Each start's console is closed, as the command closes it.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use pseudo_console::PseudoConsole;

use super::super::super::{
    FOLDER, LOG, OTHER_LETTERS, Package, RUN_FOLDER, Result, Settings, Tester, package, target_dir,
};
use super::super::round::{
    Control, HALVES, LATEST_N, Look, PRESS_A_KEY, TO_LEAVE, WAITS, WATCHED_ON, When,
    at_its_own_row, before_qemu_s_line, control, in_a_window, old_letter, own_path,
};
use super::super::{
    Case, Ended, Left, Moment, ROWS, Reply, START, Screen, Seen, Shown, Step, Typed, at, judge,
    named, output_rows, place_rows, places, reply_rows, seconds,
};
use super::{
    MOMENT_WITHIN, Output, cmd_exe, has_the_kernel_s_line, left, look, names_in, one, report, say,
};

/// What `CONTROL_416` names.
pub(super) fn run(settings: &Settings, name: &str) -> Result {
    match name {
        "T1" => other_letters(settings),
        "T2" => empty_amount(settings),
        "L1" => looks(settings, &before_qemu_s_line()),
        "L2" => looks(settings, &at_its_own_row()),
        "L3" => looks(settings, &[in_a_window()]),
        _ => match control(name) {
            Some(control) => one_control(settings, name, &control),
            None => Err(format!(
                "CONTROL_416 is {name:?}, which is no control and no look"
            )),
        },
    }
}

/// `package`, unpacked for the control or the look `name`, with `changes` in its start file.
fn unpacked<'a>(
    package: &'a Package,
    settings: &'a Settings,
    name: &str,
    changes: &[(String, String)],
) -> Result<Tester<'a>> {
    let work = target_dir()
        .join("package")
        .join(format!("{FOLDER}, {name}"));
    let tester = Tester::unpacked(package, settings, &work)?;
    if !changes.is_empty() {
        tester.change_start_file(changes)?;
    }
    Ok(tester)
}

fn turn_ctrl_c_on() -> Result {
    pseudo_console::turn_ctrl_c_on().map_err(|e| format!("Ctrl+C could not be turned on: {e}"))
}

/// Makes the start of one control. It passes where nothing was red, and then the workflow's step refuses it.
fn one_control(settings: &Settings, name: &str, control: &Control) -> Result {
    let case = &control.case;
    let package = package::build()?;
    let tester = unpacked(&package, settings, name, &control.changes)?;
    if let Some(record) = case.record() {
        fs::write(tester.folder.join(LOG), record).map_err(|e| format!("{name}'s record: {e}"))?;
    }
    say(&format!(
        "{name}: {} has to notice this: {}",
        case.name, control.what
    ))?;
    if control.ctrl_c_on {
        turn_ctrl_c_on()?;
    }
    let seen = one(case, &tester.folder)?;
    let faults = judge(case, &seen);
    report(case, &seen, &faults)?;
    if faults.is_empty() {
        return say(&format!("{name}: this control caught nothing"));
    }
    Err(format!(
        "package-ctrl-c: {name}: {}: {}",
        case.name,
        faults.join("; ")
    ))
}

/// T1: the start file finds its memory by its own path once more, as it did before item 443. In a folder whose letters
/// this Windows has in its code page that has to work, or the change is no plant. In a folder of other letters
/// `package-test`'s own start has to be red.
fn other_letters(settings: &Settings) -> Result {
    let package = package::build()?;
    unpacked(&package, settings, "T1", &own_path())?
        .says_a_changed_memory_after_an_error()
        .map_err(|e| {
            format!(
                "T1 shows nothing: with its old line the start file finds its memory nowhere: {e}"
            )
        })?;
    say("T1: in a folder whose letters this Windows has, the old line finds the memory")?;
    let work = target_dir().join("package").join(OTHER_LETTERS);
    let tester = Tester::unpacked(&package, settings, &work)?;
    tester.change_start_file(&own_path())?;
    match tester.says_a_changed_memory_after_an_error() {
        Ok(()) => say("T1: this control caught nothing"),
        Err(e) => {
            say(&format!("T1: RED: in a folder of other letters: {e}"))?;
            Err("package-ctrl-c: T1: the start in a folder of other letters was red".into())
        }
    }
}

/// T2: the start file has its old line on the letter M once more. With 1G that has to work, or the change does more than
/// it says. With 1T, which leaves the amount empty, `package-test`'s own start has to be red.
fn empty_amount(settings: &Settings) -> Result {
    let package = package::build()?;
    let tester = unpacked(&package, settings, "T2", &old_letter())?;
    tester.says_a_changed_memory_after_an_error().map_err(|e| {
        format!("T2 shows nothing: with its old line the start with 1G fails too: {e}")
    })?;
    say("T2: with 1G, the old line does no harm")?;
    match tester.ends_whole_with_a_memory_it_does_not_read() {
        Ok(()) => say("T2: this control caught nothing"),
        Err(e) => {
            say(&format!("T2: RED: with 1T: {e}"))?;
            Err("package-ctrl-c: T2: the start with 1T was red".into())
        }
    }
}

/// Between two looks at a start.
const TICK: Duration = Duration::from_millis(20);

impl Look {
    /// Whether the moment for its Ctrl+C has come `now`.
    fn has_come(&self, now: Duration, shown: &Shown, run: &Folder, folder: &Path) -> bool {
        let since =
            |came: Option<Duration>, wait: Duration| came.is_some_and(|came| now >= came + wait);
        match self.when {
            When::Row(wait) => {
                let screen = Screen::of(&shown.bytes);
                let row = screen.places_of(TO_LEAVE).first().copied();
                since(row.and_then(|byte| shown.came(byte)), wait)
            }
            When::Waits(wait) => since(run.came(WAITS), wait),
            When::KernelBegan => has_the_kernel_s_line(folder),
        }
    }

    /// The case by which the command's own [`Case::step`] says when N is typed.
    fn case(&self) -> Case {
        Case {
            name: self.name,
            what: self.what,
            moment: Moment::KernelBegan,
            answer: 'N',
            ends_within: self.most,
            status: None,
            rows: &[],
            never: &[],
            no_files: &[],
        }
    }
}

/// What a look has seen of its start's folder `run`.
#[derive(Default)]
struct Folder {
    /// The names that were in it at the last look.
    there: Vec<String>,
    /// When each name was first there.
    came: Vec<(String, Duration)>,
    /// When each of [`HALVES`] was first seen, and when it was first seen to have gone.
    began: [Option<Duration>; 2],
    gone: [Option<Duration>; 2],
}

impl Folder {
    fn came(&self, name: &str) -> Option<Duration> {
        let came = self.came.iter().find(|(there, _)| there == name);
        came.map(|(_, time)| *time)
    }

    /// How many of QEMU's own two files have come: the one of its errors, which `cmd.exe` makes with QEMU's line, and the
    /// one of its number, which QEMU makes.
    fn of_qemu(&self) -> usize {
        let files = ["qemu-said.txt", "qemu.pid"];
        files
            .iter()
            .filter(|name| self.came(name).is_some())
            .count()
    }

    /// Looks at `run` `now`, and gives a row for each thing that is new.
    fn look(&mut self, run: &Path, now: Duration) -> Vec<String> {
        let mut rows = Vec::new();
        let there = names_in(run).unwrap_or_default();
        for name in there.iter().filter(|name| !self.there.contains(name)) {
            rows.push(format!("{RUN_FOLDER}\\{name} came at {}", seconds(now)));
            if self.came(name).is_none() {
                self.came.push((name.clone(), now));
            }
        }
        for name in self.there.iter().filter(|name| !there.contains(name)) {
            rows.push(format!("{RUN_FOLDER}\\{name} went at {}", seconds(now)));
        }
        self.there = there;
        for (half, (file, who)) in HALVES.iter().enumerate() {
            match is_held(&run.join(file)) {
                Some(true) if self.began[half].is_none() => {
                    self.began[half] = Some(now);
                    rows.push(format!("{who} runs at {}", seconds(now)));
                }
                Some(false) if self.began[half].is_some() && self.gone[half].is_none() => {
                    self.gone[half] = Some(now);
                    rows.push(format!("{who} had gone at {}", seconds(now)));
                }
                _ => {}
            }
        }
        rows
    }

    /// The times that a look is made for.
    fn times(&self) -> String {
        let files = [
            "asked",
            "ended-nothing",
            "qemu-said.txt",
            "qemu.pid",
            "status",
        ];
        let mut times: Vec<String> = files
            .iter()
            .map(|name| format!("{RUN_FOLDER}\\{name} {}", at(self.came(name))))
            .collect();
        for (half, (_, who)) in HALVES.iter().enumerate() {
            if self.began[half].is_some() {
                times.push(format!("the end of {who} {}", at(self.gone[half])));
            }
        }
        times.join("; ")
    }
}

/// Whether a program has `file` open, as `start.cmd` asks it of `run\process`. Nothing where the file is not there.
fn is_held(file: &Path) -> Option<bool> {
    match OpenOptions::new().append(true).open(file) {
        Ok(_) => Some(false),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(_) => Some(true),
    }
}

/// Makes `looks`, each in a folder of its own. All folders are made before Ctrl+C is turned on. After one that could not
/// be made, or of which something is left, there is no other.
fn looks(settings: &Settings, looks: &[Look]) -> Result {
    let package = package::build()?;
    let testers = looks
        .iter()
        .map(|look| unpacked(&package, settings, look.name, &look.changes))
        .collect::<Result<Vec<_>>>()?;
    turn_ctrl_c_on()?;
    let names: Vec<&str> = looks.iter().map(|look| look.name).collect();
    for (number, (look, tester)) in looks.iter().zip(&testers).enumerate() {
        if let Err(e) = make(look, &tester.folder) {
            let rest = names[number + 1..].join(", ");
            return Err(format!(
                "package-ctrl-c: {}: {e}; not made after it: {}",
                look.name,
                if rest.is_empty() {
                    "none"
                } else {
                    rest.as_str()
                }
            ));
        }
    }
    say(&format!(
        "the looks {} were made; they decide nothing",
        names.join(", ")
    ))
}

/// One look, to its console's closing and to a last look for what is left of it.
fn make(one: &Look, folder: &Path) -> Result {
    let tell = |text: &str| say(&format!("{}: {text}", one.name));
    tell(&format!("begins: {}", one.what))?;
    let line = format!(
        "\"{}\" /d /c .\\{START}{}",
        cmd_exe()?.display(),
        one.options
    );
    let began = Instant::now();
    let mut console = PseudoConsole::start(OsStr::new(&line), folder, 120, 40)
        .map_err(|e| format!("the pseudo console: {e}"))?;
    let pipe = console
        .take_output()
        .ok_or("the pseudo console gave no output")?;
    let output = Output::of(pipe, began);
    let mut seen = Seen::default();
    let mut run = Folder::default();
    let watched = watch(
        one,
        &mut console,
        &output,
        folder,
        began,
        &mut seen,
        &mut run,
    );

    // The evidence comes first: closing the console has no bound of its own.
    let root = console.process_id();
    let so_far = output.so_far().bytes;
    for row in output_rows(&so_far) {
        tell(&row)?;
    }
    let listed = if let Some(ended) = seen.ended {
        let mut beneath = seen.programs.clone();
        beneath.retain(|(pid, _)| *pid != root);
        tell(&format!(
            "it ended with status {} at {}; left of it: {}",
            ended.status,
            seconds(ended.when),
            left(&beneath, folder)
                .words()
                .unwrap_or_else(|| "nothing".into())
        ))
    } else {
        look(root, &mut seen).and_then(|running| {
            tell(&format!(
                "it has not ended at {}, and this runs: {}",
                seconds(began.elapsed()),
                named(&running)
            ))
        })
    };
    tell("closing its console")?;
    drop(console);
    if !output.is_whole() {
        tell("its output was not read to its end")?;
    }
    seen.shown = output.so_far();
    let later = &seen.shown.bytes[so_far.len()..];
    if !later.is_empty() {
        tell("and while its console closed, counted from there:")?;
        for row in output_rows(later) {
            tell(&row)?;
        }
    }

    let typed_at = seen.typed.map(|typed| typed.at);
    let found = places(&seen.shown, typed_at, Duration::MAX);
    for row in place_rows(&seen.shown, &found) {
        tell(&row)?;
    }
    for row in reply_rows(&one.case(), &seen.replies) {
        tell(&row)?;
    }
    tell(&format!("it said {}", said_at(&seen.shown)))?;
    tell(&format!("came: {}", run.times()))?;
    let status = fs::read_to_string(folder.join(RUN_FOLDER).join("status"));
    tell(&match status {
        Ok(status) => format!("QEMU's status, in {RUN_FOLDER}\\status: {}", status.trim()),
        Err(_) => format!("there is no {RUN_FOLDER}\\status to read"),
    })?;
    let left = left(&seen.programs, folder);
    tell(&format!(
        "left of it, now that its console is closed: {}",
        left.words().unwrap_or_else(|| "nothing".into())
    ))?;
    watched.and(listed)?;
    if left != Left::Nothing {
        return Err("something of it is left, or that is not known".into());
    }
    Ok(())
}

/// Which of [`ROWS`] are there, each with the time at which it first began.
fn said_at(shown: &Shown) -> String {
    let screen = Screen::of(&shown.bytes);
    let said: Vec<String> = ROWS
        .iter()
        .filter_map(|row| {
            let byte = *screen.places_of(row).first()?;
            Some(format!("\"{row}\" {}", at(shown.came(byte))))
        })
        .collect();
    if said.is_empty() {
        "none of the rows that are looked for".into()
    } else {
        said.join(", ")
    }
}

/// The start of a look, from its `began` to its end or to the look's own bounds. What changes is printed as it comes. The
/// processes are listed only after Ctrl+C, since that takes a second or so.
fn watch(
    one: &Look,
    console: &mut PseudoConsole,
    output: &Output,
    folder: &Path,
    began: Instant,
    seen: &mut Seen,
    run: &mut Folder,
) -> Result {
    let tell = |text: &str| say(&format!("{}: {text}", one.name));
    let case = one.case();
    let mut listed = false;
    let mut pressed = false;
    let mut given_up = false;
    loop {
        let status = console
            .wait(TICK)
            .map_err(|e| format!("waiting for its cmd.exe: {e}"))?;
        let now = began.elapsed();
        let of_qemu = run.of_qemu();
        for row in run.look(&folder.join(RUN_FOLDER), now) {
            tell(&row)?;
        }
        if let Some(status) = status {
            seen.ended = Some(Ended { status, when: now });
            return Ok(());
        }
        let shown = output.so_far();
        let asked_from = seen.typed.map_or(0, |typed| typed.at);
        let screen = Screen::of(&shown.bytes);
        if !pressed && screen.text_at(asked_from).contains(PRESS_A_KEY) {
            pressed = true;
            tell(&format!(
                "it asks for a key at {}, and gets Enter",
                seconds(now)
            ))?;
            console
                .type_bytes(b"\r")
                .map_err(|e| format!("typing Enter: {e}"))?;
        }

        let Some(typed) = seen.typed else {
            if !pressed && one.has_come(now, &shown, run, folder) {
                let typed = Typed {
                    at: output.so_far().bytes.len(),
                    when: began.elapsed(),
                };
                console
                    .type_bytes(&[0x03])
                    .map_err(|e| format!("typing Ctrl+C: {e}"))?;
                seen.typed = Some(typed);
                tell(&format!(
                    "Ctrl+C typed at {}, at byte {} of its output",
                    seconds(typed.when),
                    typed.at
                ))?;
            } else if now >= MOMENT_WITHIN {
                return Err(format!(
                    "its moment for Ctrl+C had not come after {}",
                    seconds(MOMENT_WITHIN)
                ));
            }
            continue;
        };

        if run.of_qemu() > of_qemu {
            let running = look(console.process_id(), seen)?;
            tell(&format!("and then this runs: {}", named(&running)))?;
        }
        let after = now.saturating_sub(typed.when);
        let half_gone = run.gone[0];
        if after >= one.most || half_gone.is_some_and(|gone| now >= gone + WATCHED_ON) {
            return Ok(());
        }
        if one.late && half_gone.is_none() && after < LATEST_N {
            continue;
        }
        let found = places(&shown, Some(typed.at), now);
        match case.step(after, &found, &seen.replies, listed) {
            Step::Wait => {}
            Step::GiveUp if given_up => {}
            Step::GiveUp => {
                given_up = true;
                tell("no question came in its time, so no N is typed; it is watched on")?;
            }
            Step::List => {
                listed = true;
                let running = look(console.process_id(), seen)?;
                tell(&format!(
                    "before the first N, this runs: {}",
                    named(&running)
                ))?;
            }
            Step::Answer(question) => {
                let answered = console.type_bytes(b"N\r");
                seen.replies.push(Reply {
                    place: question.byte,
                    reading: question.reading,
                    after: began.elapsed().saturating_sub(typed.when),
                    untyped: answered.err().map(|e| e.to_string()),
                });
                tell(&format!(
                    "N and Enter typed at {}",
                    seconds(began.elapsed())
                ))?;
            }
        }
    }
}
