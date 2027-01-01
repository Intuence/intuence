//! A second QEMU monitor for a boot, on a socket of its own: to look at the screen while the kernel goes on
//! (TASKS item 255). The first one shares the serial port's way out, so it can only be asked once the kernel
//! has nothing more to say.

use std::io::{ErrorKind, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};

use crate::{Result, dump_screen, qemu_path_arg, screen, system};

/// How long [`SecondMonitor::look`] waits for the screen to show what it must.
const PATIENCE: Duration = Duration::from_secs(5);

/// How long [`SecondMonitor::send`] waits for QEMU's answers.
const ANSWERED: Duration = Duration::from_secs(15);

/// QEMU's monitor prompt.
const PROMPT: &str = "(qemu)";

/// The socket. It is not under the work directory, since a socket's path has room for about 100 bytes.
pub(crate) struct SecondMonitor(PathBuf);

impl SecondMonitor {
    pub(crate) fn new() -> Self {
        let path = env::temp_dir().join(format!("xtask-{}.monitor", process::id()));
        let _ = fs::remove_file(&path);
        Self(path)
    }

    /// QEMU's arguments for it.
    pub(crate) fn args(&self) -> Result<[String; 2]> {
        let socket = qemu_path_arg("unix:", &self.0)?;
        Ok(["-monitor".into(), format!("{socket},server=on,wait=off")])
    }

    /// The screen as it is now, at `path`. The kernel may be drawing, so the screen is looked at until `seen`
    /// accepts what it shows or the time is up. The last picture is returned in both cases: the scenario's
    /// check judges it again, with the whole log, and says what is wrong with it.
    pub(crate) fn look(
        &self,
        path: &Path,
        seen: impl Fn(&screen::Image) -> Result,
    ) -> Result<screen::Image> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let mut socket = system::connect(&self.0)
                .map_err(|e| format!("cannot reach QEMU's second monitor: {e}"))?;
            let image = dump_screen(&mut socket, path, false)?;
            if seen(&image).is_ok() || Instant::now() > deadline {
                return Ok(image);
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Sends `commands` to QEMU, in order, on one connection, each followed by its pause in milliseconds
    /// (TASKS item 289, K3: `sendkey`, ADR-0022 KB7). Then waits until QEMU has answered each with its
    /// prompt, so that none is lost when the connection closes: QEMU prompts once when the connection
    /// opens and once after each command.
    pub(crate) fn send(&self, commands: &[(&str, u64)]) -> Result {
        self.said(commands).map(|_| ())
    }

    /// QEMU's pointing devices, a row each, as its own list has them (`info mice`): a star stands before the current one,
    /// and "(absolute)" behind one that says where on the screen it is (TASKS item 444).
    pub(crate) fn pointers(&self) -> Result<Vec<String>> {
        self.said(&[("info mice", 0)])
            .map(|said| pointers_in(&said))
    }

    /// [`send`](Self::send), and all that QEMU said on that connection.
    fn said(&self, commands: &[(&str, u64)]) -> Result<Vec<u8>> {
        let mut socket = system::connect(&self.0)
            .map_err(|e| format!("cannot reach QEMU's second monitor: {e}"))?;
        for &(command, pause) in commands {
            socket
                .write_all(format!("{command}\n").as_bytes())
                .map_err(|e| format!("cannot send {command:?} to QEMU's second monitor: {e}"))?;
            thread::sleep(Duration::from_millis(pause));
        }
        socket
            .set_read_timeout(Some(Duration::from_millis(200)))
            .map_err(|e| format!("QEMU's second monitor: {e}"))?;
        let deadline = Instant::now() + ANSWERED;
        let mut answer = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let prompts = String::from_utf8_lossy(&answer).matches(PROMPT).count();
            if prompts > commands.len() {
                return Ok(answer);
            }
            if Instant::now() > deadline {
                return Err(format!(
                    "QEMU's second monitor gave {prompts} prompts for {} commands in {} s",
                    commands.len(),
                    ANSWERED.as_secs()
                ));
            }
            match socket.read(&mut chunk) {
                Ok(0) => return Err("QEMU's second monitor closed the connection".into()),
                Ok(n) => answer.extend_from_slice(chunk.get(..n).unwrap_or_default()),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(e) => return Err(format!("QEMU's second monitor: {e}")),
            }
        }
    }
}

impl SecondMonitor {
    /// Asks QEMU to end, as closing its window does (TASKS item 373), and waits until it has: until it closes the
    /// connection as it ends, within [`ANSWERED`].
    pub(crate) fn quit(&self) -> Result {
        quit_on(&self.0, ANSWERED)
    }
}

/// The rows of the list of pointing devices in `said`. The monitor echoes the command letter by letter, and moves the
/// terminal between two of them.
pub(crate) fn pointers_in(said: &[u8]) -> Vec<String> {
    crate::serial::clean(said)
        .lines()
        .map(str::trim)
        .filter(|row| row.strip_prefix("* ").unwrap_or(row).starts_with("Mouse #"))
        .map(str::to_owned)
        .collect()
}

/// Sends `quit` to the monitor at `path` once it has given its prompt, and then keeps the connection open until the
/// monitor closes it, within `within`. A command whose connection closes at once can be lost, as [`SecondMonitor::send`]
/// says: Ubuntu's QEMU 8.2.2 lost one so on CI, and its machine ran on.
fn quit_on(path: &Path, within: Duration) -> Result {
    let mut socket =
        system::connect(path).map_err(|e| format!("cannot reach QEMU's second monitor: {e}"))?;
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(|e| format!("QEMU's second monitor: {e}"))?;
    let deadline = Instant::now() + within;
    let mut answer = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut sent = false;
    loop {
        if !sent && String::from_utf8_lossy(&answer).contains(PROMPT) {
            socket
                .write_all(b"quit\n")
                .map_err(|e| format!("cannot send \"quit\" to QEMU's second monitor: {e}"))?;
            sent = true;
        }
        if Instant::now() > deadline {
            return Err(if sent {
                format!(
                    "QEMU had not ended {} s after \"quit\" on its second monitor",
                    within.as_secs()
                )
            } else {
                format!(
                    "QEMU's second monitor gave no prompt in {} s",
                    within.as_secs()
                )
            });
        }
        match socket.read(&mut chunk) {
            Ok(0) if sent => return Ok(()),
            Ok(0) => {
                return Err("QEMU's second monitor closed the connection before its prompt".into());
            }
            Ok(n) => answer.extend_from_slice(chunk.get(..n).unwrap_or_default()),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            // A QEMU that ends may reset the connection rather than close it.
            Err(e)
                if sent
                    && matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::BrokenPipe) =>
            {
                return Ok(());
            }
            Err(e) => return Err(format!("QEMU's second monitor: {e}")),
        }
    }
}

impl Drop for SecondMonitor {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::io::{ErrorKind, Read as _, Write as _};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;
    use std::time::{Duration, Instant};
    use std::{env, fs, process, thread};

    use super::{PROMPT, pointers_in, quit_on};

    /// What QEMU 11.2.0 really said to `info mice` on 2026-12-31, byte for byte, but for the letters between the first of
    /// the command and the last. The echo's own "info mice" is no row.
    #[test]
    fn the_pointing_devices_are_read_from_qemus_own_answer() {
        let said = b"QEMU 11.2.0 monitor - type 'help' for more information\r\n(qemu) i\x1b[K\x1b[Din\x1b[K\
            \x1b[D\x1b[Dinfo mice\x1b[K\r\n  Mouse #3: QEMU Virtio Tablet (absolute)\r\n* Mouse #2: QEMU PS/2 Mouse\r\n(qemu) ";
        assert_eq!(
            pointers_in(said),
            [
                "Mouse #3: QEMU Virtio Tablet (absolute)",
                "* Mouse #2: QEMU PS/2 Mouse"
            ]
        );
        assert!(pointers_in(b"No mouse devices connected\r\n(qemu) ").is_empty());
    }

    /// A socket of its own for each test, as [`super::SecondMonitor::new`] makes one.
    fn socket(name: &str) -> (PathBuf, UnixListener) {
        let path = env::temp_dir().join(format!("xtask-{}-{name}.monitor", process::id()));
        let _ = fs::remove_file(&path);
        let listener = UnixListener::bind(&path).expect("a socket");
        (path, listener)
    }

    /// What `stream` sends within `time`.
    fn read_for(stream: &mut UnixStream, time: Duration) -> Vec<u8> {
        stream
            .set_read_timeout(Some(Duration::from_millis(50)))
            .expect("a timeout");
        let end = Instant::now() + time;
        let mut got = Vec::new();
        let mut chunk = [0u8; 256];
        while Instant::now() < end {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => got.extend_from_slice(&chunk[..n]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(e) => panic!("{e}"),
            }
        }
        got
    }

    /// A monitor as QEMU's is: it prompts a moment after the connection opens, and on `quit` it ends after
    /// `ending`, which closes the connection. What came before its prompt is returned, and whether `quit` came.
    fn qemu(listener: UnixListener, ending: Duration) -> thread::JoinHandle<(Vec<u8>, bool)> {
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("a connection");
            let early = read_for(&mut stream, Duration::from_millis(300));
            stream
                .write_all(
                    format!("QEMU 8.2.2 monitor - type 'help' for more information\r\n{PROMPT} ")
                        .as_bytes(),
                )
                .expect("its prompt");
            let after = read_for(&mut stream, Duration::from_secs(1));
            let quit = String::from_utf8_lossy(&after).contains("quit\n");
            thread::sleep(ending);
            (early, quit)
        })
    }

    /// TASKS item 373, after Ubuntu's QEMU 8.2.2 lost a `quit` whose connection closed at once: `quit` is sent only
    /// after the monitor's prompt, and the connection is kept until QEMU closes it as it ends.
    #[test]
    fn quit_waits_for_the_prompt_and_for_qemu_to_end() {
        let (path, listener) = socket("quit");
        let monitor = qemu(listener, Duration::from_millis(700));
        let began = Instant::now();
        quit_on(&path, Duration::from_secs(10)).expect("QEMU ended");
        let took = began.elapsed();
        let (early, quit) = monitor.join().expect("the monitor");
        let _ = fs::remove_file(&path);
        assert!(early.is_empty(), "sent before the prompt: {early:?}");
        assert!(quit, "no quit came");
        assert!(
            took >= Duration::from_millis(900),
            "it did not wait for QEMU to end: {took:?}"
        );
    }

    /// A QEMU that does not end on `quit` is a failure, which says so.
    #[test]
    fn quit_fails_where_qemu_does_not_end() {
        let (path, listener) = socket("stays");
        let monitor = qemu(listener, Duration::from_secs(1));
        let error = quit_on(&path, Duration::from_secs(1)).expect_err("QEMU did not end");
        let _ = monitor.join();
        let _ = fs::remove_file(&path);
        assert!(
            error.contains("had not ended 1 s after \"quit\""),
            "{error}"
        );
    }

    /// A monitor that gives no prompt is never sent `quit`, and that is a failure too.
    #[test]
    fn quit_fails_without_a_prompt() {
        let (path, listener) = socket("silent");
        let monitor = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("a connection");
            read_for(&mut stream, Duration::from_secs(2))
        });
        let error = quit_on(&path, Duration::from_secs(1)).expect_err("no prompt");
        let sent = monitor.join().expect("the monitor");
        let _ = fs::remove_file(&path);
        assert!(error.contains("gave no prompt in 1 s"), "{error}");
        assert!(sent.is_empty(), "sent without a prompt: {sent:?}");
    }
}
