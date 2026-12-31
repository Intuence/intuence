//! The two files that row S19 locks, and how each lock comes off again (TASKS items 425 and 454). macOS alone: the
//! tool locks nothing elsewhere, since that needs an administrator there.
//!
//! Nothing else in this tool can lock a file, and this can lock two names alone, in a folder that the tool has just
//! unpacked for the row. No path comes in from outside. A link is refused, and so is a file with a second name, since a
//! lock on one name locks the other one too, wherever that is.
//!
//! A lock comes off in three ways, each for what the one before can't do:
//!
//! 1. [`Lock`] takes itself off when it goes out of scope: after a pass, a failure, an error or a panic.
//! 2. A helper, begun before the lock is on, waits on a pipe from this tool and unlocks once the pipe closes: after
//!    Control and C, or where this tool was killed. The tool can't catch a signal itself.
//! 3. A note in the results' folder lets the next run unlock ([`end_left`]), where the helper is gone as well.
//!
//! All three hold the folder against its device and inode first, so that none unlocks a file in another folder that has
//! the same name by then.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::start::Unpacked;
use crate::{Error, Result, error, leftover, system};

/// The folder in the results' folder that holds the notes, one file for each lock that is on.
pub const FOLDER: &str = "noted-locks";

/// What the helper does. Its two arguments are the folder's device and inode. It says [`WAITS`] once no signal of a person
/// or a closed terminal can end it any more. It ends without unlocking only if it is told that the lock is off already, so
/// that it can't take a later one away.
const HELPER: &str = "trap '' HUP INT QUIT TERM
echo waits
read -r word
[ \"$word\" != off ] || exit 0
[ \"$(/usr/bin/stat -f '%d %i' .)\" = \"$1 $2\" ] || exit 1
/usr/bin/chflags -h nouchg intuence-log.txt
/usr/bin/chflags -h nouchg intuence-log-before.txt";

/// The helper's one line.
const WAITS: &str = "waits";

/// How long one of the system's programs, or the helper at its beginning and at its end, may take.
const SOON: Duration = Duration::from_secs(10);

/// The files that can be locked, and there is no third.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The last start's record.
    Record,
    /// The one before it.
    Before,
}

impl Which {
    const ALL: [Self; 2] = [Self::Record, Self::Before];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Record => "intuence-log.txt",
            Self::Before => "intuence-log-before.txt",
        }
    }
}

/// The folder of a package that was unpacked for the row, known by its device and inode as well as by its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowFolder {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl RowFolder {
    /// The folder of `unpacked`, which must lie in `results`, this run's own folder.
    pub fn of(unpacked: &Unpacked, results: &Path) -> Result<Self> {
        let (path, results) = (unpacked.folder.canonicalize()?, results.canonicalize()?);
        if path == results || !path.starts_with(&results) {
            return error("the folder of a lock must lie in the results' folder");
        }
        let meta = std::fs::symlink_metadata(&path)?;
        Ok(Self {
            path,
            device: meta.dev(),
            inode: meta.ino(),
        })
    }

    /// That the folder is still the one it was.
    fn still(&self) -> Result<()> {
        let meta = std::fs::symlink_metadata(&self.path)?;
        if meta.is_dir() && (meta.dev(), meta.ino()) == (self.device, self.inode) {
            Ok(())
        } else {
            error("the folder of the lock is another one by now, so nothing in it is touched")
        }
    }

    /// The device and inode of a file that may be locked: a plain one of this user's, with one name.
    fn plain(&self, which: Which) -> Result<(u64, u64)> {
        let name = which.name();
        let meta = std::fs::symlink_metadata(self.path.join(name))?;
        if !meta.is_file() {
            return error(format!("{name} is no plain file, so it is not locked"));
        }
        if meta.nlink() != 1 {
            return error(format!(
                "{name} has {} names, and a lock would be on each of them, so it is not locked",
                meta.nlink()
            ));
        }
        if leftover::own_user() != Some(meta.uid()) {
            return error(format!("{name} is another user's, so it is not locked"));
        }
        Ok((meta.dev(), meta.ino()))
    }

    /// Calls the system's `chflags` for one of the two names. `-h` never follows a link.
    fn chflags(&self, flag: &str, which: Which) -> Result<()> {
        self.still()?;
        let said = system::run(
            Command::new("/usr/bin/chflags")
                .args(["-h", flag, which.name()])
                .current_dir(&self.path),
            SOON,
        )?;
        if said.ok() {
            Ok(())
        } else {
            error(format!("chflags {flag}: {}", said.err.trim()))
        }
    }

    /// Whether the file is locked, and its device and inode, by the system's `stat`.
    fn locked(&self, which: Which) -> Result<(bool, (u64, u64))> {
        let said = system::run(
            Command::new("/usr/bin/stat")
                .args(["-f", "%d %i %Sf", which.name()])
                .current_dir(&self.path),
            SOON,
        )?;
        let mut words = said.out.split_whitespace();
        let mut number = || words.next().and_then(|word| word.parse::<u64>().ok());
        let (Some(device), Some(inode)) = (number(), number()) else {
            return error(format!(
                "whether {} is locked can't be read: {}",
                which.name(),
                said.err.trim()
            ));
        };
        let flags = words.next().unwrap_or_default();
        Ok((flags.split(',').any(|flag| flag == "uchg"), (device, inode)))
    }

    /// Takes the lock off, and looks whether it is.
    fn unlock(&self, which: Which) -> Result<()> {
        let done = self
            .chflags("nouchg", which)
            .and_then(|()| self.locked(which));
        match done {
            Ok((false, _)) => Ok(()),
            Ok((true, _)) => error(self.by_hand(which, "it is still on")),
            Err(why) => error(self.by_hand(which, &why.0)),
        }
    }

    /// The words for a lock that could not be taken off, with the line that does it.
    fn by_hand(&self, which: Which, why: &str) -> String {
        format!(
            "THE LOCK ON A FILE COULD NOT BE TAKEN OFF: {why}. This line does it: chflags nouchg '{}'",
            self.path.join(which.name()).display()
        )
    }
}

/// A lock that is on, and that takes itself off.
#[derive(Debug)]
pub struct Lock {
    folder: RowFolder,
    which: Which,
    helper: Option<system::Started>,
    note: PathBuf,
    on: bool,
}

impl Lock {
    /// Locks one of the two files in `folder`, with the helper waiting and the note in `results` written before.
    pub fn on(folder: &RowFolder, which: Which, results: &Path) -> Result<Self> {
        Self::with(folder, which, results, true)
    }

    /// The same. Without a helper it is for the tests alone, which have to see what each layer does by itself.
    fn with(folder: &RowFolder, which: Which, results: &Path, helped: bool) -> Result<Self> {
        folder.still()?;
        let plain = folder.plain(which)?;
        if folder.locked(which)?.0 {
            return error(format!(
                "{} is locked already, and not by this tool",
                which.name()
            ));
        }
        let helper = if helped {
            Some(helper(&folder.path, folder.device, folder.inode)?)
        } else {
            None
        };
        let note = note(folder, which, results, helper.as_ref().map(|h| h.group))?;
        // From here on each way out of this function takes the lock off again.
        let lock = Self {
            folder: folder.clone(),
            which,
            helper,
            note,
            on: true,
        };
        folder.chflags("uchg", which)?;
        match folder.locked(which)? {
            (true, file) if file == plain => Ok(lock),
            _ => error(format!("the lock on {} did not take", which.name())),
        }
    }

    /// Whether it is still on: a start file could have taken it away.
    pub fn is_on(&self) -> Result<bool> {
        Ok(self.folder.locked(self.which)?.0)
    }

    /// Takes it off, and says so if that fails. What is left then is the note, for the next run.
    pub fn take_off(mut self) -> Result<()> {
        self.end()
    }

    fn end(&mut self) -> Result<()> {
        if !std::mem::take(&mut self.on) {
            return Ok(());
        }
        // The helper stays where this fails: it tries once more when its pipe closes.
        self.folder.unlock(self.which)?;
        if let Some(mut helper) = self.helper.take() {
            let _ = helper.input(b"off\n");
            helper.close_input();
            if helper.wait(SOON)?.is_none() {
                let _ = helper.end();
            }
        }
        std::fs::remove_file(&self.note)?;
        Ok(())
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Nobody is left to tell. A lock that is still on has its note.
        let _ = self.end();
    }
}

/// Starts the helper in `path`, for the folder with that device and inode, and gives it once it has said that it waits. It
/// is in a process group of its own, so Control and C doesn't reach it.
fn helper(path: &Path, device: u64, inode: u64) -> Result<system::Started> {
    let mut helper = system::Started::spawn(
        Command::new("/bin/sh")
            .args(["-c", HELPER, "alpha-qa-unlocks"])
            .args([device.to_string(), inode.to_string()])
            .current_dir(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )?;
    if helper.first_line(SOON)?.as_deref() == Some(WAITS) {
        return Ok(helper);
    }
    let _ = helper.end();
    error("the helper that takes the lock off didn't say that it waits, so nothing is locked")
}

/// Writes the note for a lock, whole: under another name first.
fn note(folder: &RowFolder, which: Which, results: &Path, helper: Option<u32>) -> Result<PathBuf> {
    let notes = results.join(FOLDER);
    std::fs::create_dir_all(&notes)?;
    let note = notes.join(format!("{}-{}.txt", folder.inode, which.name()));
    let text = format!(
        "name={}\ndevice={}\ninode={}\nhelper={}\nfolder={}\n",
        which.name(),
        folder.device,
        folder.inode,
        helper.unwrap_or_default(),
        folder.path.display()
    );
    let new = note.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, &note)?;
    Ok(note)
}

/// The lock that a note names, if it is one of this tool's.
fn noted(text: &str) -> Option<(RowFolder, Which)> {
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
    };
    let which = Which::ALL
        .into_iter()
        .find(|which| value("name") == Some(which.name()))?;
    let folder = RowFolder {
        path: PathBuf::from(value("folder")?),
        device: value("device")?.parse().ok()?,
        inode: value("inode")?.parse().ok()?,
    };
    Some((folder, which))
}

/// Takes off each lock that a run of this tool left on, by its notes in `results`, and gives a line for each. A run
/// calls it before it does anything else. A folder that isn't the noted one any more is left alone, with its note.
pub fn end_left(results: &Path) -> Result<Vec<String>> {
    let Ok(entries) = std::fs::read_dir(results.join(FOLDER)) else {
        return Ok(Vec::new());
    };
    let mut notes: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .collect();
    notes.sort();
    let inside = results.canonicalize()?;
    let mut said = Vec::new();
    for path in notes {
        let text = std::fs::read_to_string(&path)?;
        let Some((folder, which)) = noted(&text) else {
            said.push(format!(
                "the note {} could not be read: it is left as it is",
                path.display()
            ));
            continue;
        };
        let name = which.name();
        let done = if folder.path.starts_with(&inside) {
            folder.unlock(which)
        } else {
            Err(Error("its folder isn't in these results".to_owned()))
        };
        said.push(match done {
            Ok(()) => {
                std::fs::remove_file(&path)?;
                format!(
                    "{name} was locked by a run of this tool that was cut short: the lock is off"
                )
            }
            Err(why) => format!(
                "{name}, noted as locked by a run that was cut short, is left as it is: {why}"
            ),
        });
    }
    Ok(said)
}

#[cfg(test)]
mod tests;
