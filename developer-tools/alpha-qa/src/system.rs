//! The system's own programs, each with a time limit, and the process groups this tool starts.
//!
//! Every program the tool starts is put in a process group of its own, and a signal goes only to
//! such a group, by its number, never to a program found by its name (C4): another session's
//! QEMU is never touched. The one exception is `start_file`'s SIGINT to start.sh's own process
//! alone (TASKS item 340).

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Error, Result, error};

/// What a program said, and how it ended.
#[derive(Debug, Clone)]
pub struct Said {
    /// Its exit status; `None` if it was stopped at its time limit.
    pub status: Option<ExitStatus>,
    /// Its standard output.
    pub out: String,
    /// Its standard error.
    pub err: String,
}

impl Said {
    /// Whether it ended by itself with status 0.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.status.is_some_and(|s| s.success())
    }
}

/// A program this tool started, in a process group of its own.
#[derive(Debug)]
pub struct Started {
    child: Child,
    /// Its process group, which is its own process number.
    pub group: u32,
    /// When it started.
    pub since: Instant,
}

impl Started {
    /// Starts `command` in a process group of its own.
    pub fn spawn(command: &mut Command) -> Result<Self> {
        command.process_group(0);
        let child = command.spawn().map_err(|e| {
            Error(format!(
                "{:?} could not be started: {e}",
                command.get_program()
            ))
        })?;
        let group = child.id();
        Ok(Self {
            child,
            group,
            since: Instant::now(),
        })
    }

    /// Writes `bytes` to its input, which must have been given as a pipe.
    pub fn input(&mut self, bytes: &[u8]) -> Result<()> {
        use std::io::Write;
        let stdin =
            self.child.stdin.as_mut().ok_or_else(|| {
                Error("its input is not a pipe of this tool's, or is closed".into())
            })?;
        stdin.write_all(bytes)?;
        stdin.flush()?;
        Ok(())
    }

    /// Closes its input, as the end of a person's typing does.
    pub fn close_input(&mut self) {
        drop(self.child.stdin.take());
    }

    /// The first line that it writes to its output, which must have been given as a pipe, or `None` if none came within
    /// `limit`. What it writes after that line is lost.
    pub fn first_line(&mut self, limit: Duration) -> Result<Option<String>> {
        use std::io::BufRead;
        let stdout = self.child.stdout.take().ok_or_else(|| {
            Error("its output is not a pipe of this tool's, or was read before".into())
        })?;
        let (tell, told) = std::sync::mpsc::channel();
        // Reading can't be given a limit, so a thread reads. It ends with the program.
        thread::spawn(move || {
            let mut stdout = std::io::BufReader::new(stdout);
            let mut line = String::new();
            let read = stdout.read_line(&mut line);
            let _ = tell.send(read.is_ok_and(|bytes| bytes > 0).then_some(line));
            // It reads on, since a program that writes to a pipe nobody reads any more is ended by a signal.
            let _ = std::io::copy(&mut stdout, &mut std::io::sink());
        });
        let line = told.recv_timeout(limit).ok().flatten();
        Ok(line.map(|line| line.trim_end().to_owned()))
    }

    /// Its exit status if it has ended.
    pub fn ended(&mut self) -> Result<Option<ExitStatus>> {
        Ok(self.child.try_wait()?)
    }

    /// Waits up to `limit` for it to end: often in its first 50 ms, since most programs here
    /// end within a few (`kill` among them, which the timer group sends a hundred times a
    /// second), and then every 25 ms.
    pub fn wait(&mut self, limit: Duration) -> Result<Option<ExitStatus>> {
        let began = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(Some(status));
            }
            let waited = began.elapsed();
            if waited >= limit {
                return Ok(None);
            }
            thread::sleep(if waited < Duration::from_millis(50) {
                Duration::from_micros(250)
            } else {
                Duration::from_millis(25)
            });
        }
    }

    /// Sends `signal` (such as `INT`, `TERM`, `KILL`, `STOP`, `CONT`) to its process group: only
    /// ever to a group this tool started (C4).
    pub fn signal(&self, signal: &str) -> Result<()> {
        signal_group(self.group, signal)
    }

    /// Its process group, to signal from another thread.
    #[must_use]
    pub fn handle(&self) -> Group {
        Group(self.group)
    }

    /// Ends its group: TERM, then KILL after two seconds if anything is left, and waits for it.
    pub fn end(&mut self) -> Result<Option<ExitStatus>> {
        if let Some(status) = self.child.try_wait()? {
            // The leader has ended; what else was in its group is asked to end too.
            let _ = signal_group(self.group, "TERM");
            return Ok(Some(status));
        }
        let _ = self.signal("TERM");
        if let Some(status) = self.wait(Duration::from_secs(2))? {
            return Ok(Some(status));
        }
        let _ = self.signal("KILL");
        self.wait(Duration::from_secs(5))
    }
}

/// The process group of a program this tool started, to signal from another thread. It is made
/// only from a [`Started`], so a signal still goes only to a group this tool started (C4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group(u32);

impl Group {
    /// Sends `signal` to the group.
    pub fn signal(self, signal: &str) -> Result<()> {
        signal_group(self.0, signal)
    }
}

/// Sends `signal` to process group `group` with the system's `kill`. Callers give only groups
/// this tool started: its own starts, and a start an earlier run of it left running, once that
/// group is shown to be the one it started (`leftover`).
pub(crate) fn signal_group(group: u32, signal: &str) -> Result<()> {
    if group <= 1 {
        return error(format!("no signal goes to process group {group}"));
    }
    let said = run(
        Command::new("/bin/kill")
            .arg(format!("-{signal}"))
            .arg("--")
            .arg(format!("-{group}")),
        Duration::from_secs(5),
    )?;
    if said.ok() {
        Ok(())
    } else {
        error(format!(
            "kill -{signal} of group {group}: {}",
            said.err.trim()
        ))
    }
}

/// Whether process `pid` is still there, asked with the system's `kill -0`, which sends nothing.
#[must_use]
pub fn alive(pid: u32) -> bool {
    pid > 1
        && run(
            Command::new("/bin/kill").arg("-0").arg(pid.to_string()),
            Duration::from_secs(5),
        )
        .is_ok_and(|said| said.ok())
}

/// Whether process group `group` still has a process in it, asked with the system's `kill -0`,
/// which sends nothing.
#[must_use]
pub fn group_alive(group: u32) -> bool {
    group > 1
        && run(
            Command::new("/bin/kill")
                .arg("-0")
                .arg("--")
                .arg(format!("-{group}")),
            Duration::from_secs(5),
        )
        .is_ok_and(|said| said.ok())
}

/// Runs `command` with no input, reads what it says, and stops its group at `limit`.
pub fn run(command: &mut Command, limit: Duration) -> Result<Said> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut started = Started::spawn(command)?;
    let out = drain(started.child.stdout.take());
    let err = drain(started.child.stderr.take());
    let status = started.wait(limit)?;
    if status.is_none() {
        let _ = started.end();
    }
    Ok(Said {
        status,
        out: out.join().unwrap_or_default(),
        err: err.join().unwrap_or_default(),
    })
}

/// Reads all of `pipe` on a thread of its own, so that a program that says much never waits on it.
fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut text);
        }
        String::from_utf8_lossy(&text).into_owned()
    })
}

/// The SHA-256 of `file` in hexadecimal, from the system's own tool, as the tester's page says:
/// `shasum -a 256` on macOS, `sha256sum` on Linux.
pub fn sha256(file: &Path) -> Result<String> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = Command::new("shasum");
        c.args(["-a", "256"]);
        c
    } else {
        Command::new("sha256sum")
    };
    let said = run(command.arg(file), Duration::from_secs(120))?;
    let hash = said.out.split_whitespace().next().unwrap_or("");
    if said.ok() && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(hash.to_ascii_lowercase())
    } else {
        error(format!(
            "the SHA-256 of {} could not be worked out: {}",
            file.display(),
            said.err.trim()
        ))
    }
}

/// Unpacks the ZIP file `zip` into the new folder `into` with what the system brings: `ditto` on
/// macOS, `unzip` on Linux. Gives the folders it holds at its top.
pub fn unpack(zip: &Path, into: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(into)?;
    let said = if cfg!(target_os = "macos") {
        run(
            Command::new("ditto").arg("-x").arg("-k").arg(zip).arg(into),
            Duration::from_secs(300),
        )?
    } else {
        run(
            Command::new("unzip").arg("-q").arg(zip).arg("-d").arg(into),
            Duration::from_secs(300),
        )?
    };
    if !said.ok() {
        return error(format!(
            "{} could not be unpacked: {}",
            zip.display(),
            said.err.trim()
        ));
    }
    let mut top = Vec::new();
    for entry in std::fs::read_dir(into)? {
        top.push(entry?.path());
    }
    top.sort();
    Ok(top)
}

/// The real QEMU: `given`, or the first `qemu-system-x86_64` in `PATH`, as a canonical path.
pub fn real_qemu(given: Option<&Path>) -> Result<PathBuf> {
    let found = match given {
        Some(path) => path.to_path_buf(),
        None => std::env::var_os("PATH")
            .iter()
            .flat_map(std::env::split_paths)
            .map(|folder| folder.join("qemu-system-x86_64"))
            .find(|path| path.is_file())
            .ok_or_else(|| Error("no qemu-system-x86_64 in PATH: give --qemu".into()))?,
    };
    Ok(found.canonicalize()?)
}

/// A new folder of this tool's own in the system's temporary folder. No name is given twice in one
/// process, not even after its folder was removed (TASKS item 450): whoever still has the name of a
/// folder that is gone would otherwise find, or remove, somebody else's.
pub fn temporary(name: &str) -> Result<PathBuf> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    numbered(&std::env::temp_dir(), name, &NEXT)
}

/// The same in `base`, with the number that `next` has. Each try takes a number, also one that finds a
/// folder there already: a process that had this one's number can have left it.
fn numbered(base: &Path, name: &str, next: &AtomicU32) -> Result<PathBuf> {
    for _ in 0..1000 {
        let n = next.fetch_add(1, Ordering::Relaxed);
        let folder = base.join(format!("alpha-qa-{}-{name}-{n}", std::process::id()));
        if std::fs::create_dir(&folder).is_ok() {
            return Ok(folder);
        }
    }
    error("no new temporary folder could be made")
}

/// Whether Control+C's signal, SIGINT, reaches the programs this tool starts (T15).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    /// It reaches them: a shell started as every start is could trap it.
    Reaches,
    /// It is ignored in this run: this tool was started with SIGINT ignored, as a script's
    /// background job is, and everything it starts inherits that.
    Ignored,
    /// The check could not tell, for the reason given.
    Unknown(String),
}

/// The check's shell: it ends with 7 if its INT trap runs, and with 0 if SIGINT was ignored when
/// it started, since a shell that is not interactive cannot trap a signal ignored on its entry.
const CONTROL_C_PROBE: &str = r#"trap "exit 7" INT; kill -INT $$; exit 0"#;

/// Whether Control+C's signal reaches what this tool starts. A shell of this tool's own is
/// started as every start is, in a process group of its own, and sends itself SIGINT. Nothing of
/// the package is read, so no start file, whatever its traps, can make this say "ignored".
#[must_use]
pub fn control_c() -> Reach {
    control_c_through(&[])
}

/// [`control_c`], with its shell started through `wrapper`: a program and its arguments, which
/// then starts the shell. The tests set SIGINT's disposition so, as a parent does.
pub(crate) fn control_c_through(wrapper: &[&str]) -> Reach {
    let mut command = match wrapper.split_first() {
        Some((program, args)) => {
            let mut c = Command::new(program);
            c.args(args).arg("/bin/sh");
            c
        }
        None => Command::new("/bin/sh"),
    };
    command.args(["-c", CONTROL_C_PROBE]);
    match run(&mut command, Duration::from_secs(10)) {
        Err(e) => Reach::Unknown(format!("its shell could not be started: {e}")),
        Ok(said) => match said.status.map(|s| s.code()) {
            None => Reach::Unknown("its shell did not end within 10 s".to_owned()),
            Some(Some(7)) => Reach::Reaches,
            Some(Some(0)) => Reach::Ignored,
            Some(Some(code)) => Reach::Unknown(format!("its shell ended with status {code}")),
            Some(None) => Reach::Unknown("its shell was ended by a signal".to_owned()),
        },
    }
}

/// perl, which sets SIGINT's disposition to `disposition` ("IGNORE" or "DEFAULT") and then
/// starts what follows it, as a parent does: for [`control_c_through`] in the tests.
#[cfg(test)]
pub(crate) fn with_sigint(disposition: &'static str) -> [&'static str; 5] {
    [
        "perl",
        "-e",
        "$SIG{INT} = shift; exec @ARGV",
        "--",
        disposition,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_tells_an_ignored_control_c_from_one_that_reaches() {
        // The real run of TASKS item 302's T12 to T14: alpha-qa, started as a script's background
        // job, had SIGINT ignored, so the start file's Control+C traps never ran, and two rows
        // said FAILED for a cause in the tool's own surroundings.
        assert_eq!(control_c_through(&with_sigint("IGNORE")), Reach::Ignored);
        assert_eq!(control_c_through(&with_sigint("DEFAULT")), Reach::Reaches);
    }

    #[test]
    fn the_first_line_comes_while_the_program_runs_on() {
        let start = |script: &str| {
            Started::spawn(
                Command::new("/bin/sh")
                    .args(["-c", script])
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped()),
            )
            .unwrap()
        };
        let said = |script: &str, limit: u64| {
            let mut started = start(script);
            let line = started.first_line(Duration::from_secs(limit)).unwrap();
            let runs = started.ended().unwrap().is_none();
            let _ = started.end();
            // It can be read once.
            assert!(started.first_line(Duration::ZERO).is_err());
            (line, runs)
        };
        let one = Some("one".to_owned());
        assert_eq!(said("echo one; exec sleep 60", 20), (one.clone(), true));
        // Nothing within the limit, and a program that ends without a word.
        assert_eq!(said("exec sleep 60", 1), (None, true));
        assert_eq!(said("exit 0", 20).0, None);
        // One that writes again, a second after its line was read, comes to its own end.
        let mut later = start("echo one; sleep 1; echo two && exit 7");
        assert_eq!(later.first_line(Duration::from_secs(20)).unwrap(), one);
        let ended = later.wait(Duration::from_secs(20)).unwrap();
        assert_eq!(ended.and_then(|status| status.code()), Some(7));
    }

    #[test]
    fn a_program_past_its_limit_is_stopped_with_its_group() {
        let said = run(
            Command::new("/bin/sh").args(["-c", "sleep 30"]),
            Duration::from_millis(300),
        )
        .unwrap();
        assert!(said.status.is_none());
        let said = run(
            Command::new("/bin/sh").args(["-c", "echo out; echo err >&2; exit 3"]),
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!((said.out.as_str(), said.err.as_str()), ("out\n", "err\n"));
        assert_eq!(said.status.and_then(|s| s.code()), Some(3));
    }

    #[test]
    fn no_temporary_folders_name_is_given_twice() {
        let first = temporary("twice").unwrap();
        std::fs::remove_dir(&first).unwrap();
        let second = temporary("twice").unwrap();
        std::fs::remove_dir(&second).unwrap();
        assert_ne!(first, second);

        // A folder that is there already is passed over, and stays as it is.
        let base = temporary("numbers").unwrap();
        let next = AtomicU32::new(7);
        let named = |n: u32| base.join(format!("alpha-qa-{}-x-{n}", std::process::id()));
        std::fs::create_dir(named(7)).unwrap();
        std::fs::write(named(7).join("kept.txt"), "kept\n").unwrap();
        let given: Vec<PathBuf> = (0..3)
            .map(|_| {
                let folder = numbered(&base, "x", &next).unwrap();
                std::fs::remove_dir(&folder).unwrap();
                folder
            })
            .collect();
        let kept = named(7).join("kept.txt").exists();

        // The limit counts the tries and not the numbers, and it is still there.
        let past = AtomicU32::new(5000);
        let large = numbered(&base, "x", &past);
        let nowhere = numbered(&base.join("nowhere"), "x", &past);
        std::fs::remove_dir_all(&base).unwrap();
        assert_eq!(given, [named(8), named(9), named(10)]);
        assert!(kept);
        assert_eq!(large.unwrap(), named(5000));
        assert!(nowhere.is_err());
        assert_eq!(past.into_inner(), 6001);
    }

    #[test]
    fn works_out_a_known_hash() {
        let folder = temporary("hash").unwrap();
        let file = folder.join("abc.txt");
        std::fs::write(&file, b"abc").unwrap();
        assert_eq!(
            sha256(&file).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn refuses_to_signal_a_group_it_cannot_have_started() {
        assert!(signal_group(0, "TERM").is_err());
        assert!(signal_group(1, "TERM").is_err());
        assert!(!alive(0));
        assert!(alive(std::process::id()));
        assert!(!group_alive(0));
        assert!(!group_alive(1));
    }
}
