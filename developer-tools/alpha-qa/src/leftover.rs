//! The process group of each start, noted in the results' folder while it runs, and the groups a
//! run cut short left running (TASKS item 302, T11).
//!
//! A start is put in a process group of its own (`system`), so a run of this tool that is cut
//! short, stopped or killed leaves that group running (an error while a start is watched ends
//! that start first: `start`, T12). A start in a window
//! holds its last page, and QEMU with it, until something ends it: on 2026-12-12 one such start
//! had run for 14 hours while other sessions measured.
//!
//! So each start's group is noted in the results' folder as soon as it is started, with when its
//! first process began, and with QEMU's process and when it began once the stand-in names it.
//! The note is removed once the start is done and its group is gone. At its next run with the
//! same results' folder, before it does anything else, the tool ends each noted group that is
//! still running and is still the one it started, and says so.
//!
//! It never touches a process it did not start (C4). A group's number is given to no other
//! group while one process of it lives, but once the group is gone its number can be. A noted
//! group is ended only while its first process, or the noted QEMU, is still in it, each known by
//! its process number and the second it began, which `ps` gives. A group that cannot be shown to
//! be the tool's own is left alone, and the tool says so.
//!
//! A start's temporary folder, which holds the stand-in and QEMU's monitor socket, is noted with
//! its group, by its path and its device and inode numbers (T13). Once the group is gone, the
//! folder is removed: at the start's own end, or at the next run if the run was cut short. It is
//! removed only while it is still the folder the tool made: named as the tool names its folders,
//! in the system's temporary folder, a folder and not a link, with the noted device and inode
//! numbers, and this user's. Anything else is left alone, and the tool says so.
//!
//! A start in a terminal of its own has its QEMU outside the noted group, in a group that
//! `script` made, which the tool never signals (T14). Ending the noted group ends `script`, and
//! whether QEMU ends with it is not the tool's to make sure of. So once a noted group is gone, the
//! noted QEMU is looked for in any group, by its number and the second it began. While it is still
//! running, the note stays, with the start's folder and the monitor socket in it, and the tool
//! says so at each next run.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use crate::system;
use crate::{Error, Result, error};

/// The folder in the results' folder that holds the notes, one file for each start's group.
pub const FOLDER: &str = "noted-groups";

/// One process as `ps` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Process {
    pid: u32,
    group: u32,
    /// When it began, to the second, in UTC, as `ps` gives it.
    began: String,
}

/// What a note holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Noted {
    group: u32,
    /// When the group's first process began, if `ps` could say.
    began: Option<String>,
    /// The package's folder the start ran in, for the words.
    folder: String,
    /// QEMU's process and when it began, once the stand-in has named it.
    qemu: Option<(u32, String)>,
    /// The start's temporary folder, if it had one.
    temporary: Option<Temporary>,
}

impl Noted {
    fn text(&self) -> String {
        let mut text = format!("group {}\n", self.group);
        if let Some(began) = &self.began {
            text += &format!("began {began}\n");
        }
        text += &format!("folder {}\n", self.folder);
        if let Some((pid, began)) = &self.qemu {
            text += &format!("qemu {pid} {began}\n");
        }
        if let Some(t) = &self.temporary {
            // The path last, so that a space in it does no harm.
            text += &format!("temporary {} {} {}\n", t.device, t.inode, t.path.display());
        }
        text
    }

    fn parse(text: &str) -> Option<Self> {
        let (mut group, mut began, mut folder, mut qemu) = (None, None, None, None);
        let mut temporary = None;
        for line in text.lines() {
            let (key, value) = line.split_once(' ')?;
            match key {
                "group" => group = Some(value.parse().ok()?),
                "began" => began = Some(value.to_owned()),
                "folder" => folder = Some(value.to_owned()),
                "qemu" => {
                    let (pid, began) = value.split_once(' ')?;
                    qemu = Some((pid.parse().ok()?, began.to_owned()));
                }
                "temporary" => {
                    let (device, rest) = value.split_once(' ')?;
                    let (inode, path) = rest.split_once(' ')?;
                    temporary = Some(Temporary {
                        device: device.parse().ok()?,
                        inode: inode.parse().ok()?,
                        path: PathBuf::from(path),
                    });
                }
                _ => return None,
            }
        }
        Some(Self {
            group: group?,
            began,
            folder: folder?,
            qemu,
            temporary,
        })
    }

    /// The noted QEMU's number, if it is still running, in any group, after up to `wait`: the
    /// same number, begun in the same second, and not ended. `None` if none was noted, or it has
    /// ended.
    fn qemu_running(&self, wait: Duration) -> Result<Option<u32>> {
        let Some((pid, began)) = &self.qemu else {
            return Ok(None);
        };
        let since = Instant::now();
        loop {
            if began_if_running(*pid)?.as_ref() != Some(began) {
                return Ok(None);
            }
            if since.elapsed() >= wait {
                return Ok(Some(*pid));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// What became of the start's temporary folder, now that its group is gone, as a clause to
    /// add to the note's line: nothing if it had none.
    fn temporary_removed(&self) -> String {
        self.temporary
            .as_ref()
            .map_or_else(String::new, |t| format!("; {}", t.remove()))
    }

    /// Whether the group in `table` is still the one this tool started: its first process, or
    /// the noted QEMU, is in it, each with the second it began.
    fn ours(&self, table: &[Process]) -> bool {
        let leader = table.iter().find(|p| p.pid == self.group);
        let leader_ours =
            leader.is_some_and(|p| p.group == self.group && Some(&p.began) == self.began.as_ref());
        let qemu_ours = self.qemu.as_ref().is_some_and(|(pid, began)| {
            table
                .iter()
                .any(|p| p.pid == *pid && p.group == self.group && p.began == *began)
        });
        leader_ours || qemu_ours
    }

    /// Whether the group's number is now another group's: its first process is there, and began
    /// at another time.
    fn number_taken(&self, table: &[Process]) -> bool {
        self.began.as_ref().is_some_and(|began| {
            table
                .iter()
                .any(|p| p.pid == self.group && p.group == self.group && p.began != *began)
        })
    }
}

/// A start's temporary folder, as noted: its path, and its device and inode numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Temporary {
    device: u64,
    inode: u64,
    path: PathBuf,
}

/// Whether a noted temporary folder is still the one the tool made.
#[derive(Debug, PartialEq, Eq)]
enum Found {
    /// It is: it may be removed.
    Ours,
    /// Nothing is at its path.
    Gone,
    /// Something else is, or it cannot be shown to be the tool's: why, in words.
    Not(&'static str),
}

impl Temporary {
    /// The folder at `path`, as it is now.
    fn of(path: &Path) -> Result<Self> {
        let meta = std::fs::symlink_metadata(path).map_err(|e| {
            Error(format!(
                "the start's temporary folder {} could not be read: {e}",
                path.display()
            ))
        })?;
        Ok(Self {
            device: meta.dev(),
            inode: meta.ino(),
            path: path.to_path_buf(),
        })
    }

    /// Whether what is at the noted path is still the folder the tool made.
    fn found(&self) -> Found {
        let named = self
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(tools_name);
        if !named {
            return Found::Not("is not named as this tool names its folders");
        }
        // In the folder `system::temporary` makes it in, both resolved.
        let in_temporary = self.path.is_absolute()
            && self
                .path
                .parent()
                .and_then(|p| p.canonicalize().ok())
                .zip(std::env::temp_dir().canonicalize().ok())
                .is_some_and(|(parent, temporary)| parent == temporary);
        if !in_temporary {
            return Found::Not("is not in the system's temporary folder");
        }
        let meta = match std::fs::symlink_metadata(&self.path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Found::Gone,
            Err(_) => return Found::Not("could not be read"),
        };
        if !meta.file_type().is_dir() {
            return Found::Not("is a link or a file, not a folder");
        }
        if (meta.dev(), meta.ino()) != (self.device, self.inode) {
            return Found::Not("is another folder than the one noted");
        }
        match own_user() {
            Some(me) if me == meta.uid() => Found::Ours,
            Some(_) => Found::Not("belongs to another user"),
            None => Found::Not("cannot be shown to be this user's"),
        }
    }

    /// Removes the folder if it is still the one the tool made, and says what became of it.
    fn remove(&self) -> String {
        let shown = format!("its temporary folder {}", self.path.display());
        match self.found() {
            Found::Ours => {}
            Found::Gone => return format!("{shown} was gone already"),
            Found::Not(why) => return format!("{shown} {why}, so it is left alone"),
        }
        // On the pinned toolchain (Rust 1.100.1), `remove_dir_all` does not follow symbolic links,
        // in the folder or at its path: it removes a link itself, never what the link points to.
        // On macOS and Linux it also guards against a link put in a folder's place after the
        // checks above (its documentation, "Time-of-check to time-of-use").
        match std::fs::remove_dir_all(&self.path) {
            Ok(()) => format!("{shown} was removed"),
            Err(e) => format!("{shown} could not be removed: {e}"),
        }
    }
}

/// Whether `name` is as `system::temporary` names a start's folder: `alpha-qa-<pid>-start-<n>`.
fn tools_name(name: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    name.strip_prefix("alpha-qa-")
        .and_then(|rest| rest.split_once("-start-"))
        .is_some_and(|(pid, n)| digits(pid) && digits(n))
}

/// This process's user number, from the system's `id`, read once.
pub(crate) fn own_user() -> Option<u32> {
    static USER: OnceLock<Option<u32>> = OnceLock::new();
    *USER.get_or_init(|| {
        system::run(
            Command::new("/usr/bin/id").arg("-u"),
            Duration::from_secs(10),
        )
        .ok()
        .filter(system::Said::ok)
        .and_then(|said| said.out.trim().parse().ok())
    })
}

/// A start's group, noted in the results' folder while the start runs.
#[derive(Debug)]
pub struct Note {
    path: PathBuf,
    noted: Noted,
}

impl Note {
    /// Notes `group`, which a start has just made, in `out`, the results' folder, with when its
    /// first process began, and the start's temporary folder.
    pub fn write(out: &Path, group: u32, folder: &Path, temporary: Option<&Path>) -> Result<Self> {
        let began = listing(&["-p", &group.to_string()])
            .ok()
            .and_then(|table| table.into_iter().find(|p| p.pid == group))
            .map(|p| p.began);
        Self::write_noted(
            out,
            Noted {
                group,
                began,
                folder: folder.display().to_string(),
                qemu: None,
                temporary: temporary.map(Temporary::of).transpose()?,
            },
        )
    }

    fn write_noted(out: &Path, noted: Noted) -> Result<Self> {
        let notes = out.join(FOLDER);
        std::fs::create_dir_all(&notes)?;
        let note = Self {
            path: notes.join(format!("{}.txt", noted.group)),
            noted,
        };
        note.save()?;
        Ok(note)
    }

    /// Adds QEMU's process, which the stand-in has named, and when it began.
    pub fn qemu(&mut self, pid: u32) -> Result<()> {
        let began = listing(&["-p", &pid.to_string()])?
            .into_iter()
            .find(|p| p.pid == pid)
            .ok_or_else(|| Error(format!("QEMU's process {pid} is not there")))?
            .began;
        self.noted.qemu = Some((pid, began));
        self.save()
    }

    /// Removes the note once the start is done, if its group is gone within two seconds: a group
    /// just sent TERM takes a moment to go. The start's temporary folder is removed first, so no
    /// moment comes when the folder is there and no longer noted. Gives whether it is gone.
    pub fn done(&self) -> Result<bool> {
        if !gone_within(self.noted.group, Duration::from_secs(2)) {
            return Ok(false);
        }
        let _ = self.noted.temporary_removed();
        std::fs::remove_file(&self.path)?;
        Ok(true)
    }

    /// Writes the note whole, under another name first, so a run cut short never leaves half.
    fn save(&self) -> Result<()> {
        let new = self.path.with_extension("new");
        std::fs::write(&new, self.noted.text())?;
        std::fs::rename(&new, &self.path)?;
        Ok(())
    }
}

/// Ends each group noted in `out`, the results' folder, that is still running and still the one
/// this tool started, and gives what it did, a line for each note. A run calls it before it does
/// anything else.
pub fn end_left(out: &Path) -> Result<Vec<String>> {
    let Ok(entries) = std::fs::read_dir(out.join(FOLDER)) else {
        return Ok(Vec::new());
    };
    let mut notes = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "txt") {
            notes.push(path);
        }
    }
    if notes.is_empty() {
        return Ok(Vec::new());
    }
    notes.sort();
    let table = listing(&["-A"])?;
    if table.is_empty() {
        return error("ps listed no process, so the noted groups could not be checked");
    }
    let mut said = Vec::new();
    for path in notes {
        let Some(noted) = std::fs::read_to_string(&path)
            .ok()
            .as_deref()
            .and_then(Noted::parse)
        else {
            said.push(format!(
                "the note {} could not be read: it is left as it is",
                path.display()
            ));
            continue;
        };
        let group = noted.group;
        let members = table.iter().filter(|p| p.group == group).count();
        let start = format!(
            "process group {group} of a start in {}, noted by a run of this tool that did not end it,",
            noted.folder
        );
        if members == 0 {
            said.push(gone(
                &path,
                &noted,
                format!("{start} had ended already"),
                Duration::ZERO,
            )?);
        } else if noted.ours(&table) {
            if end_group(group) {
                said.push(gone(
                    &path,
                    &noted,
                    format!(
                        "{start} was still running, {members} process{}: it was ended",
                        if members == 1 { "" } else { "es" }
                    ),
                    QEMU_GOES,
                )?);
            } else {
                said.push(format!(
                    "{start} was still running, and could not be ended: it is still there, and stays noted"
                ));
            }
        } else if noted.number_taken(&table) {
            said.push(gone(
                &path,
                &noted,
                format!(
                    "{start} had ended: its number is another group's now, which is left alone"
                ),
                Duration::ZERO,
            )?);
        } else {
            said.push(format!(
                "{start} has {members} process{} in it, but neither its first process nor its QEMU, so it cannot be shown to be this tool's: it is left alone, and stays noted",
                if members == 1 { "" } else { "es" }
            ));
        }
    }
    Ok(said)
}

/// How long the next run waits for the noted QEMU to end once it has ended the noted group: a
/// QEMU whose start file, or whose terminal, has just gone takes a moment to end.
const QEMU_GOES: Duration = Duration::from_secs(5);

/// The line for a noted group that is gone, which begins with `line`, and what becomes of its
/// note (T14). A start in a terminal of its own has its QEMU outside the noted group, in a group
/// that `script` made, which this tool never signals. So the group being gone does not show that
/// QEMU is: the noted QEMU is looked for, by its number and the second it began, in any group,
/// for up to `wait`. While it is still running, the note stays, and the start's temporary folder
/// with it, which holds QEMU's monitor socket; the line says so, and nothing more is ended.
/// Otherwise the folder is removed, then the note.
fn gone(path: &Path, noted: &Noted, line: String, wait: Duration) -> Result<String> {
    match noted.qemu_running(wait) {
        Ok(None) => {
            let removed = noted.temporary_removed();
            std::fs::remove_file(path)?;
            Ok(format!("{line}{removed}"))
        }
        Ok(Some(pid)) => Ok(format!(
            "{line}; its QEMU, process {pid}, is still running outside it, in a group this tool does not signal: it stays noted"
        )),
        Err(e) => Ok(format!(
            "{line}; whether its QEMU is still running could not be checked ({e}): it stays noted"
        )),
    }
}

/// Ends a group this tool started: TERM, then KILL if it is still there after two seconds.
/// Gives whether it is gone. It is watched every 50 ms throughout, and its number stays its own
/// while one process of it lives, so KILL goes to the same group as TERM.
fn end_group(group: u32) -> bool {
    let _ = system::signal_group(group, "TERM");
    if gone_within(group, Duration::from_secs(2)) {
        return true;
    }
    let _ = system::signal_group(group, "KILL");
    gone_within(group, Duration::from_secs(5))
}

fn gone_within(group: u32, limit: Duration) -> bool {
    let began = Instant::now();
    loop {
        if !system::group_alive(group) {
            return true;
        }
        if began.elapsed() >= limit {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// The processes `ps` lists with `selection` (`-A` for all, or `-p` and a number), each with its
/// group and when it began. In UTC and the C locale, so that two readings of one process agree
/// whatever the operator's settings.
fn listing(selection: &[&str]) -> Result<Vec<Process>> {
    Ok(ps(selection, "pid=,pgid=,lstart=")?
        .lines()
        .filter_map(parse_line)
        .collect())
}

/// What `ps` lists with `selection` in the columns `columns`, in UTC and the C locale, which are
/// set for that command alone. `start_file` reads start.sh's own process with it too.
pub(crate) fn ps(selection: &[&str], columns: &str) -> Result<String> {
    let said = system::run(
        Command::new("ps")
            .args(selection)
            .args(["-o", columns])
            .env("TZ", "UTC")
            .env("LC_ALL", "C"),
        Duration::from_secs(20),
    )?;
    // `ps -p` with a process that is gone ends with status 1, and says and lists nothing.
    if said.status.is_none() || (!said.ok() && !said.err.trim().is_empty()) {
        return error(format!(
            "ps could not list the processes: {}",
            said.err.trim()
        ));
    }
    Ok(said.out)
}

/// When process `pid` began, as [`listing`] gives it, if it is there and has not ended: `ps`
/// still lists a process that has ended until its parent has read how it ended (`Z`).
fn began_if_running(pid: u32) -> Result<Option<String>> {
    let out = ps(&["-p", &pid.to_string()], "stat=,lstart=")?;
    Ok(out.lines().next().and_then(|line| {
        let mut words = line.split_whitespace();
        let state = words.next()?;
        let began = words.collect::<Vec<_>>().join(" ");
        (!state.starts_with('Z') && !began.is_empty()).then_some(began)
    }))
}

/// One line of `ps -o pid=,pgid=,lstart=`: two numbers, and the time it began in words.
fn parse_line(line: &str) -> Option<Process> {
    let mut words = line.split_whitespace();
    let pid = words.next()?.parse().ok()?;
    let group = words.next()?.parse().ok()?;
    let began = words.collect::<Vec<_>>().join(" ");
    (!began.is_empty()).then_some(Process { pid, group, began })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Started;

    /// A group the test planted: KILL goes to it however the test ends, so nothing runs on.
    struct Planted(u32);

    impl Drop for Planted {
        fn drop(&mut self) {
            if system::group_alive(self.0) {
                let _ = system::signal_group(self.0, "KILL");
            }
        }
    }

    fn results_folder(name: &str) -> PathBuf {
        system::temporary(&format!("leftover-{name}")).unwrap()
    }

    #[test]
    fn reads_what_ps_lists() {
        assert_eq!(
            parse_line("  4321   4300 Sat Dec 12 16:47:15 2026"),
            Some(Process {
                pid: 4321,
                group: 4300,
                began: "Sat Dec 12 16:47:15 2026".to_owned()
            })
        );
        assert_eq!(parse_line("4321 4300"), None);
        assert_eq!(parse_line("PID PGID STARTED"), None);
        let me = listing(&["-p", &std::process::id().to_string()]).unwrap();
        assert_eq!(me.len(), 1);
        assert_eq!(me[0].pid, std::process::id());
        // A process that is gone is listed as nothing, not as trouble.
        let mut gone = Started::spawn(Command::new("/bin/sh").args(["-c", "exit 0"])).unwrap();
        gone.wait(Duration::from_secs(10)).unwrap().unwrap();
        assert_eq!(
            listing(&["-p", &gone.group.to_string()]).unwrap(),
            Vec::new()
        );
    }

    #[test]
    fn a_process_that_has_ended_is_not_running() {
        // This process: running, begun when the listing says.
        let me = std::process::id();
        let listed = listing(&["-p", &me.to_string()]).unwrap();
        assert_eq!(began_if_running(me).unwrap(), Some(listed[0].began.clone()));
        // A child that has ended and whose end this test has not read: `ps` lists it, as `Z`.
        let mut ended = Started::spawn(Command::new("/bin/sh").args(["-c", "exit 0"])).unwrap();
        let pid = ended.group;
        let since = Instant::now();
        while began_if_running(pid).unwrap().is_some() && since.elapsed() < Duration::from_secs(10)
        {
            thread::sleep(Duration::from_millis(20));
        }
        let listed = !listing(&["-p", &pid.to_string()]).unwrap().is_empty();
        let running = began_if_running(pid).unwrap();
        ended.wait(Duration::from_secs(10)).unwrap().unwrap();
        assert!(
            listed,
            "ps no longer lists the child before its end was read"
        );
        assert_eq!(running, None);
        assert_eq!(began_if_running(pid).unwrap(), None);
    }

    #[test]
    fn a_note_reads_back_as_it_was_written() {
        let noted = Noted {
            group: 4300,
            began: Some("Sat Dec 12 16:47:15 2026".to_owned()),
            folder: "/t/start/intuence-alpha".to_owned(),
            qemu: Some((4321, "Sat Dec 12 16:47:16 2026".to_owned())),
            temporary: Some(Temporary {
                device: 16_777_234,
                inode: 98_765,
                path: PathBuf::from("/t/a folder/alpha-qa-4300-start-0"),
            }),
        };
        assert_eq!(Noted::parse(&noted.text()), Some(noted.clone()));
        let without = Noted {
            began: None,
            qemu: None,
            temporary: None,
            ..noted
        };
        assert_eq!(Noted::parse(&without.text()), Some(without));
        assert_eq!(Noted::parse("group 4300\n"), None);
        assert_eq!(Noted::parse("group x\nfolder /t\n"), None);
    }

    #[test]
    fn a_start_left_running_is_ended_at_the_next_run() {
        let out = results_folder("left");
        // A start as the tool makes one: a start file in a group of its own, which waits for
        // the program it started, here `sleep` in QEMU's place. It is noted as a start is.
        let mut start =
            Started::spawn(Command::new("/bin/sh").args(["-c", "sleep 30; true"])).unwrap();
        let group = start.group;
        let planted = Planted(group);
        let note = Note::write(&out, group, Path::new("/t/start/intuence-alpha"), None).unwrap();
        assert!(note.noted.began.is_some(), "{:?}", note.noted);
        // The run is cut short here, and nothing ends the start. Its start file is reaped by
        // the system once its group is ended, as the leftover's would be.
        let reaper = thread::spawn(move || start.wait(Duration::from_secs(15)).unwrap());
        // The next run, before anything else.
        let said = end_left(&out).unwrap();
        let status = reaper.join().unwrap();
        assert!(
            status.is_some(),
            "the start left running is still running after the next run began: {said:?}"
        );
        assert!(!system::group_alive(group), "its group is still there");
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].contains(&format!("process group {group} ")),
            "{said:?}"
        );
        assert!(said[0].ends_with("it was ended"), "{said:?}");
        assert!(!out.join(FOLDER).join(format!("{group}.txt")).exists());
        drop(planted);
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_start_whose_start_file_ended_is_ended_by_its_qemu() {
        let out = results_folder("qemu");
        // A start file that ended and left its QEMU, here `sleep`, in its group: the group's
        // first process is gone, and only the noted QEMU shows that the group is the tool's.
        let said = system::run(
            Command::new("/bin/sh").args(["-c", "sleep 30 >/dev/null 2>&1 & echo $$ $!"]),
            Duration::from_secs(10),
        )
        .unwrap();
        let numbers: Vec<u32> = said
            .out
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        let [group, qemu] = numbers[..] else {
            panic!("{said:?}")
        };
        let planted = Planted(group);
        assert!(system::group_alive(group));
        let mut note = Note::write_noted(
            &out,
            Noted {
                group,
                began: Some("Thu Jan  1 00:00:00 1970".to_owned()),
                folder: "/t/start/intuence-alpha".to_owned(),
                qemu: None,
                temporary: None,
            },
        )
        .unwrap();
        note.qemu(qemu).unwrap();
        let said = end_left(&out).unwrap();
        assert!(
            gone_within(group, Duration::from_secs(5)),
            "the QEMU left in the group is still running after the next run began: {said:?}"
        );
        assert!(said[0].ends_with("it was ended"), "{said:?}");
        drop(planted);
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn nothing_this_tool_did_not_start_is_touched() {
        let out = results_folder("control");
        // Not noted at all: another program's group, such as another session's QEMU.
        let mut unrelated = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _unrelated = Planted(unrelated.group);
        // Noted, but its number is now another group's, whose first process began at another
        // time: the noted group ended, and its number was given again.
        let mut reused = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _reused = Planted(reused.group);
        Note::write_noted(
            &out,
            Noted {
                group: reused.group,
                began: Some("Thu Jan  1 00:00:00 1970".to_owned()),
                folder: "/t/start/a".to_owned(),
                qemu: Some((reused.group, "Thu Jan  1 00:00:01 1970".to_owned())),
                temporary: None,
            },
        )
        .unwrap();
        // Noted, and gone.
        let mut ended = Started::spawn(Command::new("/bin/sh").args(["-c", "exit 0"])).unwrap();
        ended.wait(Duration::from_secs(10)).unwrap().unwrap();
        Note::write(&out, ended.group, Path::new("/t/start/b"), None).unwrap();
        let said = end_left(&out).unwrap();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(unrelated.ended().unwrap(), None, "{said:?}");
        assert_eq!(reused.ended().unwrap(), None, "{said:?}");
        assert_eq!(said.len(), 2, "{said:?}");
        let about = |group: u32| {
            said.iter()
                .find(|s| s.contains(&format!("process group {group} ")))
                .unwrap()
        };
        assert!(about(reused.group).contains("is left alone"), "{said:?}");
        assert!(
            about(ended.group).ends_with("had ended already"),
            "{said:?}"
        );
        // Both notes are done with: neither group is the tool's any more.
        assert_eq!(std::fs::read_dir(out.join(FOLDER)).unwrap().count(), 0);
        let _ = unrelated.end();
        let _ = reused.end();
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_group_that_cannot_be_shown_to_be_the_tools_is_left_alone() {
        let out = results_folder("unsure");
        // Noted without when it began, and without QEMU: nothing shows the group is the tool's.
        let mut group = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _planted = Planted(group.group);
        Note::write_noted(
            &out,
            Noted {
                group: group.group,
                began: None,
                folder: "/t/start/c".to_owned(),
                qemu: None,
                temporary: None,
            },
        )
        .unwrap();
        let said = end_left(&out).unwrap();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(group.ended().unwrap(), None, "{said:?}");
        assert!(said[0].contains("stays noted"), "{said:?}");
        assert!(
            out.join(FOLDER)
                .join(format!("{}.txt", group.group))
                .exists()
        );
        let _ = group.end();
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_note_is_removed_once_its_start_is_done() {
        let out = results_folder("done");
        let mut start = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _planted = Planted(start.group);
        let temporary = start_folder();
        let note =
            Note::write(&out, start.group, Path::new("/t/start/d"), Some(&temporary)).unwrap();
        // Still running: the note stays, for the next run, and so does the start's folder.
        assert!(!note.done().unwrap());
        assert!(note.path.exists());
        assert!(temporary.exists());
        start.end().unwrap();
        assert!(note.done().unwrap());
        assert!(!note.path.exists());
        let left = temporary.exists();
        let _ = std::fs::remove_dir_all(&temporary);
        assert!(
            !left,
            "the start's temporary folder is still there once it is done"
        );
        std::fs::remove_dir_all(&out).unwrap();
    }

    /// A start's temporary folder, as `start::start` makes it, with a file in it.
    fn start_folder() -> PathBuf {
        let folder = system::temporary("start").unwrap();
        std::fs::write(folder.join("command-line.txt"), "-display none\n").unwrap();
        folder
    }

    /// The number of a group that has ended.
    fn ended_group() -> u32 {
        let mut ended = Started::spawn(Command::new("/bin/sh").args(["-c", "exit 0"])).unwrap();
        ended.wait(Duration::from_secs(10)).unwrap().unwrap();
        ended.group
    }

    fn line_about(said: &[String], group: u32) -> String {
        said.iter()
            .find(|s| s.contains(&format!("process group {group} ")))
            .cloned()
            .unwrap_or_else(|| panic!("no line about group {group}: {said:?}"))
    }

    #[test]
    fn a_cut_short_runs_temporary_folder_is_removed_at_the_next_run() {
        let out = results_folder("temporary");
        // A start left running by a run cut short, with its temporary folder.
        let mut start =
            Started::spawn(Command::new("/bin/sh").args(["-c", "sleep 30; true"])).unwrap();
        let running = start.group;
        let _planted = Planted(running);
        let running_folder = start_folder();
        Note::write(&out, running, Path::new("/t/a"), Some(&running_folder)).unwrap();
        // A start that ended, but whose run was cut short before it removed the folder.
        let ended = ended_group();
        let ended_folder = start_folder();
        Note::write(&out, ended, Path::new("/t/b"), Some(&ended_folder)).unwrap();
        let reaper = thread::spawn(move || start.wait(Duration::from_secs(15)).unwrap());
        // The next run, before anything else.
        let said = end_left(&out).unwrap();
        let _ = reaper.join();
        let left = [running_folder.exists(), ended_folder.exists()];
        let _ = std::fs::remove_dir_all(&running_folder);
        let _ = std::fs::remove_dir_all(&ended_folder);
        assert_eq!(
            left,
            [false, false],
            "a cut-short run's temporary folder is still there after the next run began: {said:?}"
        );
        assert!(
            line_about(&said, running).ends_with(&format!(
                "it was ended; its temporary folder {} was removed",
                running_folder.display()
            )),
            "{said:?}"
        );
        assert!(
            line_about(&said, ended).ends_with(&format!(
                "had ended already; its temporary folder {} was removed",
                ended_folder.display()
            )),
            "{said:?}"
        );
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_temporary_folder_that_is_not_the_ones_noted_is_left_alone() {
        let out = results_folder("not-ours");
        let mut cases: Vec<(u32, PathBuf, &str)> = Vec::new();
        // Noted with another inode than the folder at its path has, as when the folder was
        // removed and another made at the same path.
        let again = start_folder();
        let mut noted = Temporary::of(&again).unwrap();
        noted.inode += 1;
        let group = ended_group();
        Note::write_noted(&out, noted_with(group, noted)).unwrap();
        cases.push((group, again, "is another folder than the one noted"));
        // Not named as this tool names a start's folder.
        let other_name = system::temporary("other").unwrap();
        let group = ended_group();
        Note::write(&out, group, Path::new("/t/c"), Some(&other_name)).unwrap();
        cases.push((
            group,
            other_name,
            "is not named as this tool names its folders",
        ));
        // Named so, with its own inode, but in another folder than the system's temporary one. A 0
        // stands before its number, which `system::temporary` never writes, so no test gets this name.
        let elsewhere = results_folder("elsewhere");
        let inside = elsewhere.join(format!("alpha-qa-{}-start-0999", std::process::id()));
        std::fs::create_dir(&inside).unwrap();
        let group = ended_group();
        Note::write(&out, group, Path::new("/t/d"), Some(&inside)).unwrap();
        cases.push((group, inside, "is not in the system's temporary folder"));
        // A link where the folder was, named as the tool names its folders, to a folder of
        // another's: the link is noted as it is, and neither it nor that folder is touched.
        let target = results_folder("target");
        let link = std::env::temp_dir().join(format!("alpha-qa-{}-start-0998", std::process::id()));
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let group = ended_group();
        Note::write(&out, group, Path::new("/t/e"), Some(&link)).unwrap();
        cases.push((group, link.clone(), "is a link or a file, not a folder"));
        // A group that cannot be shown to be the tool's keeps its folder, and stays noted.
        let mut unsure = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _planted = Planted(unsure.group);
        let unsure_folder = start_folder();
        let mut noted = noted_with(unsure.group, Temporary::of(&unsure_folder).unwrap());
        noted.began = None;
        Note::write_noted(&out, noted).unwrap();
        // A folder that is gone already.
        let gone = start_folder();
        let group = ended_group();
        Note::write(&out, group, Path::new("/t/f"), Some(&gone)).unwrap();
        std::fs::remove_dir_all(&gone).unwrap();

        let said = end_left(&out).unwrap();
        thread::sleep(Duration::from_millis(300));
        let mut wrong = Vec::new();
        for (group, folder, why) in &cases {
            let line = line_about(&said, *group);
            if !folder.exists() {
                wrong.push(format!("{} was removed", folder.display()));
            }
            if !line.ends_with(&format!(
                "had ended already; its temporary folder {} {why}, so it is left alone",
                folder.display()
            )) {
                wrong.push(format!("the line {line:?} does not say {why:?}"));
            }
        }
        let target_there = target.exists();
        let unsure_there = unsure_folder.exists();
        let unsure_running = unsure.ended().unwrap().is_none();
        let gone_line = line_about(&said, group);
        // Everything the test made is removed before it judges, so nothing is left behind.
        for (_, folder, _) in &cases {
            if folder == &link {
                let _ = std::fs::remove_file(folder);
            } else {
                let _ = std::fs::remove_dir_all(folder);
            }
        }
        let _ = std::fs::remove_dir_all(&elsewhere);
        let _ = std::fs::remove_dir_all(&target);
        let _ = std::fs::remove_dir_all(&unsure_folder);
        let _ = unsure.end();
        assert_eq!(wrong, Vec::<String>::new(), "{said:?}");
        assert!(target_there, "the folder the link points to was removed");
        assert!(unsure_there && unsure_running, "{said:?}");
        assert!(
            line_about(&said, unsure.group).ends_with("stays noted"),
            "{said:?}"
        );
        assert!(
            gone_line.ends_with(&format!(
                "had ended already; its temporary folder {} was gone already",
                gone.display()
            )),
            "{said:?}"
        );
        std::fs::remove_dir_all(&out).unwrap();
    }

    /// A note of `group`, begun at a time no process of today began at, with `temporary`.
    fn noted_with(group: u32, temporary: Temporary) -> Noted {
        Noted {
            group,
            began: Some("Thu Jan  1 00:00:00 1970".to_owned()),
            folder: "/t/start/g".to_owned(),
            qemu: None,
            temporary: Some(temporary),
        }
    }

    #[test]
    fn a_qemu_outside_the_noted_group_keeps_the_note() {
        let out = results_folder("outside");
        // A start in a terminal of its own: the noted group is `script`'s, here a start file
        // that waits, and its QEMU, here `sleep`, runs in a group of its own that the tool never
        // signals, as the group `script` makes does.
        let mut start =
            Started::spawn(Command::new("/bin/sh").args(["-c", "sleep 30; true"])).unwrap();
        let group = start.group;
        let _planted = Planted(group);
        let mut qemu = Started::spawn(Command::new("/bin/sleep").arg("30")).unwrap();
        let _qemu_planted = Planted(qemu.group);
        let folder = start_folder();
        let mut note = Note::write(&out, group, Path::new("/t/h"), Some(&folder)).unwrap();
        note.qemu(qemu.group).unwrap();
        let reaper = thread::spawn(move || start.wait(Duration::from_secs(15)).unwrap());
        // The next run ends the noted group; QEMU, outside it, runs on.
        let said = end_left(&out).unwrap();
        let _ = reaper.join();
        let qemu_running = qemu.ended().unwrap().is_none();
        let kept = [note.path.exists(), folder.exists()];
        let line = line_about(&said, group);
        // Once QEMU has ended, the run after it lets the note and the folder go.
        let _ = qemu.end();
        let after = end_left(&out).unwrap();
        let let_go = [note.path.exists(), folder.exists()];
        let _ = std::fs::remove_dir_all(&folder);
        assert!(
            qemu_running,
            "the QEMU outside the group was ended: {said:?}"
        );
        assert_eq!(
            kept,
            [true, true],
            "the note and the folder of a start whose QEMU still runs were not kept: {said:?}"
        );
        assert!(
            line.ends_with(&format!(
                "it was ended; its QEMU, process {}, is still running outside it, in a group this tool does not signal: it stays noted",
                qemu.group
            )),
            "{said:?}"
        );
        assert_eq!(let_go, [false, false], "{after:?}");
        assert!(
            line_about(&after, group).ends_with(&format!(
                "had ended already; its temporary folder {} was removed",
                folder.display()
            )),
            "{after:?}"
        );
        std::fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_start_folders_name_is_known() {
        assert!(tools_name("alpha-qa-87520-start-0"));
        assert!(tools_name("alpha-qa-1-start-12"));
        // `system::temporary` counts on for the whole process, so a number can have any length.
        assert!(tools_name("alpha-qa-87520-start-1000"));
        assert!(tools_name("alpha-qa-87520-start-4294967295"));
        assert!(!tools_name("alpha-qa-87520-start-"));
        assert!(!tools_name("alpha-qa--start-0"));
        assert!(!tools_name("alpha-qa-87520-id-0"));
        assert!(!tools_name("alpha-qa-87520-start-0x"));
        assert!(!tools_name("x-alpha-qa-87520-start-0"));
    }
}
