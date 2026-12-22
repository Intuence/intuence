//! TASKS item 400's probe, round 3: does a Ctrl+C typed into a pseudo console reach the child in it? On Windows only.
//!
//! **Two rules for this file, from the Chief Security Architect. Keep both.**
//! 1. **It holds exactly one `#[test]` function, and that one runs every case, in a fixed order.** Rust runs the tests of
//!    one program side by side, and L4 changes this whole process, so a second test could start a listener at the wrong
//!    moment. The judging's own tests are in `tests/ctrl_c_judging.rs`. Never add a test here.
//! 2. **Every case that rests on what this process inherited runs before L4.** Before L4 this process calls
//!    `turn_ctrl_c_on`. That holds for the whole process, passes to every program it starts afterwards, and can't be
//!    undone, so a later "Ctrl+C came" may be that call's doing. What this process inherited is read from L0 to L3
//!    alone. L5 comes last in both ways the test can go:
//!    - where L1 heard Ctrl+C, L4 is left out and the call is never made, so it can't change L5's answer;
//!    - where L1 heard none and L2 did, L5 comes after the call on purpose. It asks whether Ctrl+C gets through
//!      `cmd.exe` once it is turned on, which is the state the next round would use. Its answer says nothing about what
//!      this process inherited, and the log says so beside it.
//!
//! **Why it is a test of this crate's own:** a build tool starts no first-party program, and a test that starts one to
//! test that same program is not a build tool doing its work through another (ADR-0011 T1, decision item 310).
//!
//! **What a case needs:** the listener reads its console's input mode, and ends as a fault if its standard input is not a
//! console's. So it answers only where the standard handles are named and null, as in round 2's start 2.
//!
//! **What this can't show:** `xtask`'s own start. The chain above this process is of the same kind, a shell and then
//! Cargo, but only the package's six starts, in a later round, show it for `xtask`. Nor does it show a person's own
//! window: this console is one that the test made.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod judging;

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use judging::{
    Came, Case, FIRST, L4, L5, LISTENER, Next, Result, batch_file, has_ended, is_ready, judge,
    listened_on, pieces, reading, six_may_run,
};
use pseudo_console::{AttributeValue, Given, PseudoConsole, StandardHandles};

/// Round 2's start 2, the first that put its child in the pseudo console with its standard handles there (CI's Windows
/// job 157288268804, at `013a3601`).
const AS_START_2: Given = Given {
    console: AttributeValue::HandleItself,
    handles: StandardHandles::NamedNull,
};

/// How often a case is looked at.
const LOOKS: Duration = Duration::from_millis(50);
/// How long the listener may take to be ready. After that the case is "not ready".
const READY_BOUND: Duration = Duration::from_secs(30);
/// How long a case may go on once the listener listens. The listener ends by itself after 10 s.
const LISTENS_BOUND: Duration = Duration::from_secs(20);
/// How long `cmd.exe` is given after the listener's last line, so that a question of its own reaches the screen.
const CMD_BOUND: Duration = Duration::from_secs(3);
/// How long the reader may take to end once the pseudo console is closed.
const READER_BOUND: Duration = Duration::from_secs(5);

/// The only test of this file (the first rule above).
#[test]
fn a_typed_ctrl_c_reaches_a_child_in_the_pseudo_console() -> Result {
    let began = Instant::now();
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ctrl-c-400-{}", std::process::id()));
    fs::create_dir(&root).map_err(|e| format!("the test's own folder: {e}"))?;
    let done = cases(&root, began);
    if let Err(e) = fs::remove_dir_all(&root) {
        say(
            began,
            &format!("the test's own folder was left, so something may still run from it: {e}"),
        )?;
    }
    match &done {
        Ok(()) => say(began, "no STOP")?,
        Err(e) => say(began, &format!("a STOP: {e}"))?,
    }
    done
}

/// Prints one line of evidence to standard output, whole, and flushes it, with the time since the test began. Each
/// case's lines are there before the next begins, so a crash leaves the lines before it.
fn say(began: Instant, line: &str) -> Result {
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Ctrl+C's listener, {} ms: {line} (TASKS item 400)",
        began.elapsed().as_millis()
    )
    .and_then(|()| out.flush())
    .map_err(|e| format!("standard output: {e}"))
}

/// Every case, in the plan's order (the second rule above).
fn cases(root: &Path, began: Instant) -> Result {
    let terminal = |is: bool| if is { "a terminal" } else { "not a terminal" };
    say(
        began,
        &format!(
            "this process's own standard input is {}, its output {}, its error {}; each case is given {AS_START_2:?}",
            terminal(io::stdin().is_terminal()),
            terminal(io::stdout().is_terminal()),
            terminal(io::stderr().is_terminal())
        ),
    )?;
    // Beside the cases' files, since L5's batch file names it by its own folder.
    let listener = root.join(LISTENER);
    fs::copy(env!("CARGO_BIN_EXE_ctrl-c-listener"), &listener)
        .map_err(|e| format!("the listener: {e}"))?;

    let mut first = [Came::Nothing; 4];
    for (came, case) in first.iter_mut().zip(&FIRST) {
        *came = one_case(case, &listener, root, began)?;
    }
    let mut last = Vec::new();
    let state = match reading(first) {
        Next::Stop(why) => return Err(why.to_owned()),
        Next::AsItIs => {
            say(
                began,
                "Ctrl+C reaches a child of this process as it is. So L4 is left out, this process changes nothing, and L5 rests on what it inherited",
            )?;
            "as they are"
        }
        Next::TurnOnFirst => {
            pseudo_console::turn_ctrl_c_on()
                .map_err(|e| format!("this process could not turn Ctrl+C on for itself: {e}"))?;
            say(
                began,
                "a child of this process ignores Ctrl+C as it is started. So this process turned Ctrl+C on, for itself and every later child. From here on, \"Ctrl+C came\" is about that state, and says nothing of what this process inherited",
            )?;
            last.push((L4.name, one_case(&L4, &listener, root, began)?));
            "once what starts them has turned Ctrl+C on for itself"
        }
    };
    last.push((L5.name, one_case(&L5, &listener, root, began)?));
    six_may_run(&last)?;
    say(
        began,
        &format!("the package's six starts may run in the next round, {state}"),
    )
}

/// One case: starts the listener, types Ctrl+C once it listens if the case says so, prints what came, and judges it. A
/// case that does not end in its time is ended by the closing of its pseudo console, which ends what is in it (page 2).
fn one_case(case: &Case, listener: &Path, root: &Path, began: Instant) -> Result<Came> {
    let name = case.name;
    say(began, &format!("{name} begins: {}", case.what))?;
    let said_at = root.join(format!("{name}.txt"));
    let line = if case.through_cmd {
        let file = format!("{name}.cmd");
        fs::write(root.join(&file), batch_file(case))
            .map_err(|e| format!("{name}'s batch file: {e}"))?;
        format!("\"{}\" /d /c .\\{file}", cmd_exe()?.display())
    } else {
        format!(
            "\"{}\" {} \"{}\"",
            listener.display(),
            case.how,
            said_at.display()
        )
    };

    // Started before the process is, so that the first look's time is never later than the listener's ready line.
    let clock = Instant::now();
    let mut console = PseudoConsole::start(OsStr::new(&line), root, 120, 40, AS_START_2)
        .map_err(|e| format!("{name}: no process was created: {e}"))?;
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let reader = read_into(
        console
            .take_output()
            .ok_or("the pseudo console gave no output")?,
        Arc::clone(&bytes),
    );
    let received = || bytes.lock().map(|b| b.clone()).unwrap_or_default();
    let said = || {
        fs::read(&said_at)
            .map(|said| String::from_utf8_lossy(&said).into_owned())
            .unwrap_or_default()
    };

    // When the last look began that did not find the listener ready.
    let mut without = Duration::ZERO;
    // When the listener was seen to listen, right after the typing if there was any, and how many bytes had come before.
    let mut listening: Option<(Duration, usize)> = None;
    let waited = |e: io::Error| format!("{name}: waiting failed: {e}");
    let code = loop {
        if let Some(code) = console.wait(LOOKS).map_err(waited)? {
            break Some(code);
        }
        let looked = clock.elapsed();
        let text = said();
        if case.through_cmd && has_ended(&text) {
            // The listener is done. cmd.exe may now ask a question of its own: nobody answers it.
            break console.wait(CMD_BOUND).map_err(waited)?;
        }
        if let Some((at, _)) = listening {
            if looked >= at + LISTENS_BOUND {
                break None;
            }
        } else if is_ready(&text) && !has_ended(&text) {
            let before = received().len();
            if case.typed {
                console
                    .type_bytes(&[0x03])
                    .map_err(|e| format!("{name}: Ctrl+C: {e}"))?;
            }
            listening = Some((clock.elapsed(), before));
        } else if looked >= READY_BOUND {
            break None;
        } else if !is_ready(&text) {
            without = looked;
        }
    };
    let went_on = listening
        .filter(|_| case.typed)
        .map(|(typed, _)| listened_on(without, typed));
    say(
        began,
        &format!(
            "{name}: process {}: {}; {} ms; {}",
            console.process_id(),
            code.map_or_else(
                || "not ended by itself, so the closing of its console ends it".to_owned(),
                |code| format!("exit code {code}")
            ),
            clock.elapsed().as_millis(),
            match (listening, went_on) {
                (None, _) => "never seen to listen, so nothing was typed".to_owned(),
                (Some((at, _)), None) => format!(
                    "it listened at {} ms, and nothing was typed",
                    at.as_millis()
                ),
                (Some((at, _)), Some(went_on)) => format!(
                    "it listened, and Ctrl+C was typed at {} ms; without one it listens for at least {} ms more",
                    at.as_millis(),
                    went_on.as_millis()
                ),
            }
        ),
    )?;

    // Said before the call, which has no bound of its own: if it hangs, this is the log's last line.
    say(began, &format!("{name}: closing the pseudo console"))?;
    drop(console);
    let closed = Instant::now();
    while !reader.is_finished() && closed.elapsed() < READER_BOUND {
        thread::sleep(LOOKS);
    }
    let bytes = received();
    say(
        began,
        &format!(
            "{name}: {} bytes from the pseudo console, {}{}",
            bytes.len(),
            if reader.is_finished() {
                "read to its end"
            } else {
                "NOT read to its end in time"
            },
            listening.map_or_else(String::new, |(_, before)| format!(
                "; those from byte {before} on came once it listened"
            ))
        ),
    )?;
    for piece in pieces(&bytes) {
        say(began, &format!("{name}: {piece}"))?;
    }
    if case.through_cmd {
        say(
            began,
            &format!(
                "{name}: a question of cmd.exe's own in those bytes is a finding and not a failure: nobody answered it"
            ),
        )?;
    }
    let said = said();
    for line in said.lines() {
        say(
            began,
            &format!("{name}: its file: {}", line.escape_default()),
        )?;
    }

    let came = judge(case, &said, code, went_on)?;
    say(
        began,
        &format!(
            "{name} says: {}",
            match came {
                Came::Printed => "Ctrl+C came",
                Came::Nothing => "none",
            }
        ),
    )?;
    Ok(came)
}

/// `cmd.exe`, by the system's own folder, never by a search of PATH.
fn cmd_exe() -> Result<PathBuf> {
    let system = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
    Ok(Path::new(&system).join("System32").join("cmd.exe"))
}

/// Reads `output` to its end on a thread of its own, into `bytes` (page 16: each channel on its own thread).
fn read_into(mut output: File, bytes: Arc<Mutex<Vec<u8>>>) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut buffer = [0u8; 4096];
        while let Ok(read) = output.read(&mut buffer) {
            if read == 0 {
                break;
            }
            if let Ok(mut bytes) = bytes.lock() {
                bytes.extend_from_slice(&buffer[..read]);
            }
        }
    })
}
