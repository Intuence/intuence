//! QEMU's second control line, which speaks JSON: a key pressed, and let go later (TASKS items 258 and 425).
//!
//! **Why there is a second one.** `sendkey` has a queue. A key that it holds is let go before the next one goes
//! down, so no other key can come while it's held. This line sends the press and the release apart. QEMU 11.2.0
//! showed both in its own trace: ten seconds passed between a Shift held for five and the next letter by
//! `sendkey`, and other keys went down and up at once under a key held by this line.
//!
//! **A key counts as taken only by QEMU's empty answer.** An error means that it was refused. Any other words, and
//! no answer in time, mean that nobody knows.
//!
//! **Nothing stays down.** A key that this line presses stays down even when the line is closed. So [`Events`]
//! keeps each key that may be down, and one that nobody has let go is let go when the value is dropped. A key
//! whose answer never came is one of them.

use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::{Error, Result, error};

/// How its first line begins.
const GREETING: &str = "{\"QMP\": ";
/// Its answer to a command that it took and that gives nothing back.
const TAKEN: &str = "{\"return\": {}}";
/// How its answer to a command begins that it refused.
const REFUSED: &str = "{\"error\": ";
/// How a report of its own begins. One can come at any time, and it answers nothing.
const REPORT: &str = "{\"timestamp\": ";
/// The longest line that is read. Its greeting and its answers have about a hundred bytes.
const LONGEST: usize = 1 << 16;
/// How long QEMU may take for each key that is let go when the value is dropped.
const AT_THE_END: Duration = Duration::from_secs(2);

/// The line, and the keys that it holds down.
#[derive(Debug)]
pub struct Events {
    /// `None` where the start has no second line.
    socket: Option<PathBuf>,
    /// Open from the first key on.
    line: Option<Line>,
    /// Each key that may be down, in the order of their first presses.
    down: Vec<&'static str>,
}

impl Events {
    /// For the line at `socket`. Nothing is opened yet.
    #[must_use]
    pub fn new(socket: Option<PathBuf>) -> Self {
        Self {
            socket,
            line: None,
            down: Vec::new(),
        }
    }

    /// Presses the key with this name, or lets it go. Gives `None` if QEMU took it, and else the words with which
    /// it refused it. An error says that nobody knows what became of the key. Pressing one that is down already
    /// sends a second press, as a keyboard does that repeats.
    pub fn key(
        &mut self,
        name: &'static str,
        down: bool,
        within: Duration,
    ) -> Result<Option<String>> {
        let new = down && !self.down.contains(&name);
        if new {
            // Before it goes out, since it may be down without an answer.
            self.down.push(name);
        }
        let said = self.send(name, down, within);
        let up = match &said {
            Ok(None) => !down,
            Ok(Some(_)) => new,
            Err(_) => false,
        };
        if up {
            self.down.retain(|held| *held != name);
        }
        said
    }

    /// The key that was pressed last among those that may be down.
    #[must_use]
    pub fn held(&self) -> Option<&'static str> {
        self.down.last().copied()
    }

    /// Lets the key go for good: whatever QEMU says, it isn't tried again.
    pub fn let_go(&mut self, name: &'static str, within: Duration) -> Result<Option<String>> {
        let said = self.key(name, false, within);
        self.down.retain(|held| *held != name);
        said
    }

    fn send(&mut self, name: &str, down: bool, within: Duration) -> Result<Option<String>> {
        let until = Instant::now() + within;
        let socket = self
            .socket
            .as_deref()
            .ok_or_else(|| Error("this start has no second control line".into()))?;
        // It goes back only with an answer. Without one it's closed, or a late answer would count for the next key.
        let mut line = match self.line.take() {
            Some(line) => line,
            None => Line::open(socket, until)?,
        };
        let said = line.ask(&event(name, down), until)?;
        self.line = Some(line);
        Ok(said)
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        while let Some(name) = self.held() {
            // Nobody is left to tell. If QEMU is gone, its keys are gone with it.
            let _ = self.let_go(name, AT_THE_END);
        }
    }
}

/// The command that presses a key, or lets it go. No name in [`crate::keys::KEYS`] has a sign that JSON writes in
/// another way.
fn event(name: &str, down: bool) -> String {
    format!(
        "{{\"execute\": \"input-send-event\", \"arguments\": {{\"events\": [{{\"type\": \"key\", \"data\": \
         {{\"down\": {down}, \"key\": {{\"type\": \"qcode\", \"data\": \"{name}\"}}}}}}]}}}}"
    )
}

/// An open line.
#[derive(Debug)]
struct Line {
    stream: UnixStream,
    /// What was read and not yet used.
    rest: Vec<u8>,
}

impl Line {
    /// Connects, reads the greeting, and sends the command that QEMU wants before any other.
    fn open(socket: &Path, until: Instant) -> Result<Self> {
        let stream = UnixStream::connect(socket)
            .map_err(|e| Error(format!("QEMU's second control line: {e}")))?;
        stream.set_read_timeout(Some(Duration::from_millis(50)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut line = Self {
            stream,
            rest: Vec::new(),
        };
        let greeting = line.read(until)?;
        if !greeting.starts_with(GREETING) {
            return error(format!(
                "QEMU's second control line began with other words than its greeting: {greeting:?}"
            ));
        }
        match line.ask("{\"execute\": \"qmp_capabilities\"}", until)? {
            None => Ok(line),
            Some(words) => error(format!(
                "QEMU's second control line refused its first command: {words}"
            )),
        }
    }

    /// Sends `command` and reads its answer: `None` for an empty one, or the words of an error.
    fn ask(&mut self, command: &str, until: Instant) -> Result<Option<String>> {
        self.stream.write_all(format!("{command}\n").as_bytes())?;
        loop {
            let said = self.read(until)?;
            if said == TAKEN {
                return Ok(None);
            }
            if said.starts_with(REFUSED) {
                return Ok(Some(said));
            }
            if !said.starts_with(REPORT) {
                return error(format!(
                    "QEMU's second control line gave an answer that is not known here: {said:?}"
                ));
            }
        }
    }

    /// The next whole line, without its end.
    fn read(&mut self, until: Instant) -> Result<String> {
        let mut buffer = [0u8; 4096];
        loop {
            if let Some(at) = self.rest.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = self.rest.drain(..=at).collect();
                return Ok(String::from_utf8_lossy(&line).trim_end().to_owned());
            }
            if self.rest.len() > LONGEST {
                return error("QEMU's second control line sent a line without an end");
            }
            if Instant::now() >= until {
                return error("QEMU's second control line did not answer in time");
            }
            match self.stream.read(&mut buffer) {
                Ok(0) => return error("QEMU closed its second control line"),
                Ok(n) => self.rest.extend_from_slice(&buffer[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e.into()),
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::sync::{Arc, Mutex};

    /// What came to a made-up QEMU, by both its lines, in one order.
    pub(crate) type Came = Arc<Mutex<Vec<String>>>;

    /// What the made-up line does with a key.
    #[derive(Debug, Clone, Copy)]
    pub(crate) enum Says {
        /// This line.
        This(&'static str),
        /// The same, half a second later.
        Late(&'static str),
        /// Nothing.
        Nothing,
    }

    pub(crate) const YES: Says = Says::This(TAKEN);
    const NO: &str = "{\"error\": {\"class\": \"GenericError\", \"desc\": \"made up\"}}";
    /// What QEMU 11.2.0 said on the development Mac, its first line and its answer to a key. The error is made
    /// up: no key was refused there.
    pub(crate) const FIRST: &str = concat!(
        r#"{"QMP": {"version": {"qemu": {"micro": 0, "minor": 2, "major": 11}, "#,
        r#""package": ""}, "capabilities": ["oob"]}}"#
    );
    const OWN_REPORT: &str = r#"{"timestamp": {"seconds": 1}, "event": "RTC_CHANGE", "data": {}}"#;
    const WITHIN: Duration = Duration::from_millis(300);

    /// A made-up second line at `socket`, for one connection after the other. It begins with `first`, reports
    /// something of its own before each answer, and does with the keys what `says` has for them, the last one
    /// again and again. Each key goes into `came`, as `down ctrl`.
    pub(crate) fn made_up_line(socket: &Path, first: &'static str, says: Vec<Says>, came: Came) {
        let listener = UnixListener::bind(socket).unwrap();
        // It ends with the test's program.
        std::thread::spawn(move || {
            let mut keys = 0;
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                if stream.write_all(format!("{first}\r\n").as_bytes()).is_err() {
                    continue;
                }
                let mut line = Vec::new();
                let mut byte = [0u8; 1];
                while stream.read(&mut byte).is_ok_and(|n| n == 1) {
                    if byte[0] != b'\n' {
                        line.push(byte[0]);
                        continue;
                    }
                    let command = String::from_utf8(std::mem::take(&mut line)).unwrap();
                    let answer = if command.contains("qmp_capabilities") {
                        YES
                    } else {
                        let way = if command.contains("\"down\": true") {
                            "down"
                        } else {
                            "up"
                        };
                        let name = command.rsplit("\"data\": \"").next().unwrap();
                        let name = name.split('"').next().unwrap();
                        came.lock().unwrap().push(format!("{way} {name}"));
                        keys += 1;
                        says[(keys - 1).min(says.len() - 1)]
                    };
                    let words = match answer {
                        Says::This(words) => words,
                        Says::Late(words) => {
                            std::thread::sleep(Duration::from_millis(500));
                            words
                        }
                        Says::Nothing => continue,
                    };
                    // The other side may have gone away while this one was late.
                    let _ = stream.write_all(format!("{OWN_REPORT}\r\n{words}\r\n").as_bytes());
                }
            }
        });
    }

    /// A line of the tool to a made-up one that does this with the keys, and what came there.
    fn to_a_made_up(name: &str, first: &'static str, says: &[Says]) -> (PathBuf, Events, Came) {
        let folder = crate::system::temporary(name).unwrap();
        let socket = folder.join("e.sock");
        let came = Came::default();
        made_up_line(&socket, first, says.to_vec(), Arc::clone(&came));
        (folder, Events::new(Some(socket)), came)
    }

    fn all(came: &Came) -> Vec<String> {
        came.lock().unwrap().clone()
    }

    #[test]
    fn a_key_goes_down_and_another_one_under_it() {
        // The words that QEMU 11.2.0 took.
        let press = concat!(
            r#"{"execute": "input-send-event", "arguments": {"events": [{"type": "key", "#,
            r#""data": {"down": true, "key": {"type": "qcode", "data": "ctrl"}}}]}}"#
        );
        assert_eq!(event("ctrl", true), press);
        assert_eq!(event("ctrl", false), press.replace("true", "false"));
        for key in crate::keys::KEYS {
            let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
            assert!(key.name.chars().all(plain), "{:?}", key.name);
        }

        let (folder, mut events, came) = to_a_made_up("events-under", FIRST, &[YES]);
        for (name, down, held) in [
            ("ctrl", true, Some("ctrl")),
            ("x", true, Some("x")),
            // A second press of a key that is down goes out too, and one release ends both.
            ("x", true, Some("x")),
            ("x", false, Some("ctrl")),
            ("ctrl", false, None),
        ] {
            assert_eq!(events.key(name, down, WITHIN).unwrap(), None);
            assert_eq!(events.held(), held);
        }
        let sent = ["down ctrl", "down x", "down x", "up x", "up ctrl"];
        assert_eq!(all(&came), sent);
        drop(events);
        assert_eq!(all(&came), sent, "a key that was up already is let go");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_key_that_is_down_is_let_go_with_the_value() {
        let (folder, mut events, came) = to_a_made_up("events-drop", FIRST, &[YES]);
        events.key("ctrl", true, WITHIN).unwrap();
        events.key("alt", true, WITHIN).unwrap();
        drop(events);
        assert_eq!(all(&came), ["down ctrl", "down alt", "up alt", "up ctrl"]);

        // Let go by hand it's tried once, whatever QEMU says.
        let (other, mut events, came) =
            to_a_made_up("events-by-hand", FIRST, &[YES, Says::This(NO)]);
        events.key("ctrl", true, WITHIN).unwrap();
        assert_eq!(events.let_go("ctrl", WITHIN).unwrap(), Some(NO.to_owned()));
        assert_eq!(events.held(), None);
        drop(events);
        assert_eq!(all(&came), ["down ctrl", "up ctrl"]);
        for folder in [folder, other] {
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn a_refused_press_is_not_down_and_one_without_an_answer_may_be() {
        let says = [Says::This(NO), YES, Says::This(NO), Says::Nothing, YES];
        let (folder, mut events, came) = to_a_made_up("events-refused", FIRST, &says);
        assert_eq!(events.key("x", true, WITHIN).unwrap(), Some(NO.to_owned()));
        assert_eq!(events.held(), None);
        // The second press of a key is refused: it's still down from the first.
        assert_eq!(events.key("x", true, WITHIN).unwrap(), None);
        assert!(events.key("x", true, WITHIN).unwrap().is_some());
        assert_eq!(events.held(), Some("x"));
        let why = events.key("esc", true, WITHIN).unwrap_err();
        assert!(why.0.contains("in time"), "{why}");
        assert_eq!(events.held(), Some("esc"));
        drop(events);
        assert_eq!(
            all(&came),
            ["down x", "down x", "down x", "down esc", "up esc", "up x"]
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_late_answer_counts_for_no_other_key() {
        let says = [Says::Late(TAKEN), Says::This(NO)];
        let (folder, mut events, _) = to_a_made_up("events-late", FIRST, &says);
        assert!(events.key("x", true, WITHIN).is_err());
        let next = events.key("esc", true, Duration::from_secs(3)).unwrap();
        assert_eq!(next, Some(NO.to_owned()));
        drop(events);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_is_not_known_here_is_no_answer() {
        for (first, says, why) in [
            (FIRST, "{\"return\": {\"more\": 1}}", "is not known here"),
            (FIRST, "", "is not known here"),
            ("(qemu) ", TAKEN, "other words than its greeting"),
        ] {
            let (folder, mut events, _) = to_a_made_up("events-other", first, &[Says::This(says)]);
            let said = events.key("x", true, WITHIN).unwrap_err();
            assert!(said.0.contains(why), "{said}");
            // It may be down, so it's let go like any other.
            assert_eq!(events.held(), Some("x"));
            drop(events);
            std::fs::remove_dir_all(folder).unwrap();
        }
        let nowhere = Events::new(Some("/nowhere/e.sock".into())).key("x", true, WITHIN);
        assert!(nowhere.unwrap_err().0.contains("second control line: "));
        let none = Events::new(None).key("x", true, WITHIN).unwrap_err();
        assert_eq!(none.0, "this start has no second control line");
    }
}
