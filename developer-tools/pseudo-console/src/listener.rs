//! The Ctrl+C listener: a small program that says whether a Ctrl+C reaches it (TASKS item 400's probe, round 3).
//!
//! It sets a handler that only counts, reads its console's input mode, says "ready", and looks at the count every 50 ms.
//! It ends when a Ctrl+C has come, or after 10 seconds without one. Each line goes to a file of its own first and then
//! to the screen, so a screen that loses a line loses no result. If its standard input is not a console's, it can't read
//! the mode, and ends as a fault.
//!
//! This crate's own test alone starts it, on Windows (`tests/ctrl_c.rs`; ADR-0011 T1). It is never put in the package.
//! On any other system it says so and ends.

#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(windows)]
mod listener_words;

#[cfg(windows)]
fn main() -> ExitCode {
    listening::run()
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("the Ctrl+C listener runs on Windows alone (TASKS item 400)");
    ExitCode::FAILURE
}

#[cfg(windows)]
mod listening {
    use std::ffi::OsStr;
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::windows::io::AsHandle;
    use std::process::ExitCode;
    use std::thread;
    use std::time::{Duration, Instant};

    use crate::listener_words::{
        AS_STARTED, CAME, EXIT_CAME, EXIT_FAULT, EXIT_NONE, FAULT, FRONT, IGNORED, LISTENS_SECONDS,
        NONE, READY, TURNED_ON,
    };

    /// How long it listens once it is ready. The test counts on it: it is never shorter.
    const LISTENS: Duration = Duration::from_secs(LISTENS_SECONDS);
    /// How often it looks at the count.
    const LOOKS: Duration = Duration::from_millis(50);

    /// Where its lines go.
    struct Said {
        file: File,
    }

    impl Said {
        /// Writes one line, whole and at once, to the file and then to the screen. A screen that refuses it is said in
        /// the file and is no fault: the file is what decides.
        fn line(&mut self, what: &str) -> Result<(), String> {
            let line = format!("{FRONT}{what}\n");
            self.file
                .write_all(line.as_bytes())
                .map_err(|e| format!("its file: {e}"))?;
            let mut screen = io::stdout().lock();
            if let Err(e) = screen
                .write_all(line.as_bytes())
                .and_then(|()| screen.flush())
            {
                self.file
                    .write_all(format!("{FRONT}the screen refused that line: {e}\n").as_bytes())
                    .map_err(|e| format!("its file: {e}"))?;
            }
            Ok(())
        }
    }

    /// Its two arguments are how it treats Ctrl+C, and the file it makes for its lines.
    pub(crate) fn run() -> ExitCode {
        let mut arguments = std::env::args_os().skip(1);
        let (Some(how), Some(path), None) = (arguments.next(), arguments.next(), arguments.next())
        else {
            eprintln!("usage: ctrl-c-listener {AS_STARTED}|{TURNED_ON}|{IGNORED} <new file>");
            return ExitCode::from(EXIT_FAULT);
        };
        let file = match File::create_new(&path) {
            Ok(file) => file,
            Err(e) => {
                eprintln!("{FRONT}{FAULT}: its file: {e}");
                return ExitCode::from(EXIT_FAULT);
            }
        };
        let mut said = Said { file };
        match listen(&mut said, &how) {
            Ok(code) => ExitCode::from(code),
            Err(e) => {
                // If this can't be written either, the exit code still says it.
                let _ = said.line(&format!("{FAULT}: {e}"));
                ExitCode::from(EXIT_FAULT)
            }
        }
    }

    /// Sets itself up as `how` says, says "ready", and listens. Gives back the exit code of what came.
    fn listen(said: &mut Said, how: &OsStr) -> Result<u8, String> {
        if how == TURNED_ON {
            pseudo_console::turn_ctrl_c_on()
                .map_err(|e| format!("SetConsoleCtrlHandler, to turn Ctrl+C on: {e}"))?;
        } else if how == IGNORED {
            pseudo_console::ignore_ctrl_c()
                .map_err(|e| format!("SetConsoleCtrlHandler, to ignore Ctrl+C: {e}"))?;
        } else if how != AS_STARTED {
            return Err(format!("it knows no {how:?}"));
        }
        pseudo_console::count_ctrl_c()
            .map_err(|e| format!("SetConsoleCtrlHandler, to add its handler: {e}"))?;
        let mode = pseudo_console::console_input_mode(io::stdin().as_handle())
            .map_err(|e| format!("GetConsoleMode on its standard input: {e}"))?;
        said.line(&format!(
            "its console's input mode is {mode:#06x}, so Ctrl+C goes {}",
            if mode & pseudo_console::PROCESSED_INPUT == 0 {
                "into the input"
            } else {
                "to the system"
            }
        ))?;
        said.line(READY)?;
        // Read after the ready line is written, so that the listening never ends sooner than its time after that line.
        let began = Instant::now();
        loop {
            let count = pseudo_console::ctrl_c_count();
            if count > 0 {
                said.line(&format!(
                    "{CAME}, {} ms after it was ready; counted: {count}",
                    began.elapsed().as_millis()
                ))?;
                return Ok(EXIT_CAME);
            }
            if began.elapsed() >= LISTENS {
                said.line(&format!("{NONE} in {LISTENS_SECONDS} s"))?;
                return Ok(EXIT_NONE);
            }
            thread::sleep(LOOKS);
        }
    }
}
