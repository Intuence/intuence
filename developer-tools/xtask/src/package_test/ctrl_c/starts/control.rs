//! The starts of the second control round of TASKS items 415 and 454, on a branch of its own that is never merged. `cargo
//! xtask package-ctrl-c` makes them where the environment has `CONTROL_415` with the name of one (`round.rs`). Without it,
//! the command makes its seven starts, by the lines that land.
//!
//! Each start is driven, judged and printed by the command's own lines ([`one`], [`judge`], [`report`]), and the workflow's
//! step says what has to come of it. Nothing here ends a process, by its name or by its number.

use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt as _;
use std::path::Path;

use super::super::super::{
    FOLDER, LOG, Package, RUN_FOLDER, Result, Settings, Tester, package, target_dir,
};
use super::super::round::{Control, Old, TIMES, control};
use super::super::{Case, Seen, judge};
use super::{leave, one, report, say};

/// What `CONTROL_415` names.
pub(super) fn run(settings: &Settings, name: &str) -> Result {
    if name == "S5" {
        return again(settings);
    }
    match control(name) {
        Some(control) => one_control(settings, name, &control),
        None => Err(format!(
            "CONTROL_415 is {name:?}, which is no start of this round"
        )),
    }
}

/// `package`, unpacked for the start `name`, with `changes` in its start file.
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

/// Puts `old` into `folder`. What it gives back has to live as long as the start does: an open file is closed with it.
fn put(old: Old, folder: &Path) -> Result<Option<File>> {
    /// Windows' own numbers for what others may do with a file that is open: read it, and write it. The third one is
    /// left out here. Without it nobody can rename the file.
    const READ_AND_WRITE: u32 = 1 | 2;
    let wrong = |e: std::io::Error| format!("what an earlier start left, {old:?}: {e}");
    let run = folder.join(RUN_FOLDER);
    fs::create_dir_all(&run).map_err(wrong)?;
    match old {
        Old::Nothing => {}
        Old::File(name) => fs::write(run.join(name), "an earlier start's\r\n").map_err(wrong)?,
        Old::Folder(name) => fs::create_dir(run.join(name)).map_err(wrong)?,
        Old::ReadRecord => {
            let record = folder.join(LOG);
            fs::write(&record, "an earlier start's\r\n").map_err(wrong)?;
            let reads = OpenOptions::new()
                .read(true)
                .share_mode(READ_AND_WRITE)
                .open(record)
                .map_err(wrong)?;
            return Ok(Some(reads));
        }
    }
    Ok(None)
}

/// The start of `case` from `folder`, judged and printed. `halves` is whether both halves have to run before Ctrl+C.
fn judged(case: &Case, folder: &Path, halves: bool) -> Result<(Seen, Vec<String>)> {
    let seen = one(case, folder)?;
    let mut faults = judge(case, &seen);
    if halves && let Err(e) = seen.before.shells() {
        faults.push(e);
    }
    report(case, &seen, &faults)?;
    Ok((seen, faults))
}

/// Makes one start of the round. It passes where nothing was red.
fn one_control(settings: &Settings, name: &str, control: &Control) -> Result {
    let case = &control.case;
    let package = package::build()?;
    let tester = unpacked(&package, settings, name, &control.changes)?;
    leave(case, &tester.folder)?;
    let open = put(control.old, &tester.folder)?;
    say(&format!("{name}: as {}: {}", case.name, control.what))?;
    turn_ctrl_c_on()?;
    let (_, faults) = judged(case, &tester.folder, control.halves)?;
    drop(open);
    if faults.is_empty() {
        return say(&format!("{name}: nothing was red"));
    }
    Err(format!(
        "package-ctrl-c: {name}: {}: {}",
        case.name,
        faults.join("; ")
    ))
}

/// S5 [`TIMES`] times, each from a folder of its own. After one of which something is left there is no other.
fn again(settings: &Settings) -> Result {
    let [_, _, _, _, s5, _, _] = super::CASES;
    let package = package::build()?;
    let testers = (1..=TIMES)
        .map(|time| {
            let tester = unpacked(&package, settings, &format!("S5-{time}"), &s5.changes())?;
            leave(&s5, &tester.folder)?;
            Ok(tester)
        })
        .collect::<Result<Vec<_>>>()?;
    turn_ctrl_c_on()?;
    let mut red = Vec::new();
    for (number, tester) in testers.iter().enumerate() {
        let time = number + 1;
        say(&format!("S5: time {time} of {TIMES}"))?;
        let (seen, faults) = judged(&s5, &tester.folder, false)?;
        if !faults.is_empty() {
            red.push(format!("time {time}: {}", faults.join("; ")));
        }
        if !seen.goes_on() {
            red.push(format!("after time {time} there was no other"));
            break;
        }
    }
    if !red.is_empty() {
        return Err(format!("package-ctrl-c: S5: {}", red.join("\n")));
    }
    say(&format!("S5: nothing was red in {TIMES} starts"))
}
