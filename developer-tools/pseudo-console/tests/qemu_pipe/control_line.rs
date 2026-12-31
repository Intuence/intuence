//! QEMU's control line on a named pipe of Windows, as a test uses it: open it, ask, and close it by dropping it.
//!
//! QEMU gets `-chardev pipe,id=line,path=NAME -mon chardev=line,mode=readline`, and Windows then has the pipe
//! `\\.\pipe\NAME`. This end is `std` alone: no `unsafe`, no network port, no other program.
//!
//! **Each question has a limit.** A read of `std`'s cannot be broken off, and while one waits, a write on the same handle
//! would wait too. So each question runs in a thread of its own, which has the handle for that time. Once the limit has
//! passed, the line is given up: that thread keeps the handle until QEMU ends, and every later question says so.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// What QEMU writes when it is ready for the next line.
const PROMPT: &[u8] = b"(qemu) ";
/// How often a pipe that is not there yet is looked for.
const LOOKS: Duration = Duration::from_millis(50);

/// This end of the control line of one QEMU.
pub(crate) struct ControlLine {
    name: String,
    /// `None` once a question had no answer within its limit, or QEMU has closed the line.
    handle: Option<File>,
}

/// How a read of the line ended.
enum End {
    /// At the next prompt, with what stood before it.
    Prompt(String),
    /// The line closed, with what Windows said of it.
    Closed(String),
}

impl ControlLine {
    /// Opens the pipe `name`. Where there is none yet, it looks again until `limit` is over. Any other refusal of Windows'
    /// is an error at once.
    pub(crate) fn open(name: &str, limit: Duration) -> Result<ControlLine, String> {
        let path = format!(r"\\.\pipe\{name}");
        let from = Instant::now();
        loop {
            match OpenOptions::new().read(true).write(true).open(&path) {
                Ok(handle) => {
                    return Ok(ControlLine {
                        name: name.to_owned(),
                        handle: Some(handle),
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound && from.elapsed() < limit => {
                    thread::sleep(LOOKS);
                }
                Err(e) => return Err(format!("the pipe {name} could not be opened: {e}")),
            }
        }
    }

    /// Waits for the first prompt, and gives what QEMU says before it.
    pub(crate) fn ready(&mut self, limit: Duration) -> Result<String, String> {
        match self.exchange(None, limit)? {
            End::Prompt(said) => Ok(said),
            End::Closed(why) => Err(format!("the line {} closed: {why}", self.name)),
        }
    }

    /// Sends `line`, and gives all that QEMU says up to its next prompt. The line itself comes back first, since QEMU
    /// writes what it is sent.
    pub(crate) fn ask(&mut self, line: &str, limit: Duration) -> Result<String, String> {
        match self.exchange(Some(line), limit)? {
            End::Prompt(said) => Ok(said),
            End::Closed(why) => Err(format!(
                "the line {} closed at \"{line}\": {why}",
                self.name
            )),
        }
    }

    /// Sends "quit", behind which the line has to close. It gives what Windows says of that.
    pub(crate) fn quit(mut self, limit: Duration) -> Result<String, String> {
        match self.exchange(Some("quit"), limit)? {
            End::Prompt(_) => Err(format!(
                "the line {} is still there after \"quit\"",
                self.name
            )),
            End::Closed(why) => Ok(why),
        }
    }

    fn exchange(&mut self, line: Option<&str>, limit: Duration) -> Result<End, String> {
        let name = &self.name;
        let mut handle = self
            .handle
            .take()
            .ok_or_else(|| format!("the line {name} was given up before"))?;
        let sent = line.map(|line| format!("{line}\n"));
        let (tells, told) = mpsc::channel();
        thread::spawn(move || {
            let end = up_to_the_prompt(&mut handle, sent.as_deref());
            // Nobody listens any more once the limit has passed.
            let _ = tells.send((handle, end));
        });
        match told.recv_timeout(limit) {
            Ok((handle, Ok(End::Prompt(said)))) => {
                self.handle = Some(handle);
                Ok(End::Prompt(said))
            }
            Ok((_, Ok(closed))) => Ok(closed),
            Ok((_, Err(e))) => Err(format!("the line {name} took nothing: {e}")),
            Err(_) => Err(format!(
                "no prompt within {} s, so the line {name} is given up",
                limit.as_secs()
            )),
        }
    }
}

/// Writes `sent`, if there is something to send, and then reads up to the next prompt. An error is one of the writing.
fn up_to_the_prompt(handle: &mut File, sent: Option<&str>) -> io::Result<End> {
    if let Some(sent) = sent {
        handle.write_all(sent.as_bytes())?;
    }
    let mut said = Vec::new();
    let mut some = [0; 4096];
    while !said.ends_with(PROMPT) {
        match handle.read(&mut some) {
            Ok(0) => return Ok(End::Closed("nothing more comes".to_owned())),
            Ok(count) => said.extend_from_slice(&some[..count]),
            Err(e) => return Ok(End::Closed(e.to_string())),
        }
    }
    said.truncate(said.len() - PROMPT.len());
    Ok(End::Prompt(String::from_utf8_lossy(&said).into_owned()))
}
