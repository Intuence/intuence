//! A try of QEMU's control line on Windows (TASKS item 444), on a control branch only, never merged.
//!
//! Can a program with Rust's standard library alone talk to QEMU over a named pipe there? [`control_line`] is that program's
//! end of it. Each case starts a QEMU of its own, without a window, a network, a sound device or a disk, and ends it. What
//! runs in it is QEMU's own older firmware, which waits at "Press ESC for boot menu". Nothing of the system is needed.
//!
//! **What makes it red:** cases 2, 3, 5 and 6. Cases 1, 4 and 7 are findings: what they show is written down, and is no
//! failure. Case 7 has a control of its own, and says "NOT RUN" where that fails. Each step has a limit, and a red case does
//! not stop the next one.

#![cfg(windows)]
#![forbid(unsafe_code)]

mod control_line;

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use control_line::ControlLine;

type Result<T = ()> = std::result::Result<T, String>;

/// How long a new QEMU's pipe is looked for, and how long an answer may take.
const LIMIT: Duration = Duration::from_secs(10);
/// How long a pipe is looked for that is not there.
const NONE_THERE: Duration = Duration::from_secs(2);
/// How long the firmware may take to draw, and to draw anew once a key has come.
const DRAWS: Duration = Duration::from_secs(15);
/// How often something is looked at.
const LOOKS: Duration = Duration::from_millis(250);
/// So many pixels at least are others once the firmware has shown its menu. Its cursor blinks, and that alone changes far
/// fewer: a character has 9 by 16.
const ANOTHER_PICTURE: usize = 600;

/// The machine's options where a case needs no others: the one with a keyboard's controller.
const PLAIN: [&str; 2] = ["-machine", "q35"];

/// One QEMU, which ends with this.
struct Machine {
    process: Child,
    /// The name of its pipe.
    pipe: String,
    /// Its folder, where it writes its files.
    folder: PathBuf,
}

impl Machine {
    /// Starts it in a new folder of `root`, with `options` beside the ones that every case has.
    fn start(root: &Path, case: &str, options: &[&str]) -> Result<Machine> {
        let folder = root.join(case);
        fs::create_dir(&folder).map_err(|e| format!("its folder: {e}"))?;
        let programs = std::env::var_os("ProgramFiles").ok_or("ProgramFiles is not set")?;
        let qemu = Path::new(&programs)
            .join("qemu")
            .join("qemu-system-x86_64.exe");
        let pipe = format!("intuence-try-{}-{case}", std::process::id());
        let said = File::create(folder.join("said.txt")).map_err(|e| format!("its words: {e}"))?;
        let process = Command::new(qemu)
            .current_dir(&folder)
            .args(options)
            .args(["-no-user-config", "-m", "128M", "-display", "none"])
            .args(["-vga", "std", "-nic", "none", "-serial", "none"])
            .args(["-parallel", "none", "-boot", "menu=on,splash-time=60000"])
            .args(["-chardev", "file,id=firmware,path=firmware.txt"])
            .args(["-device", "isa-debugcon,iobase=0x402,chardev=firmware"])
            .args(["-chardev", &format!("pipe,id=line,path={pipe}")])
            .args(["-mon", "chardev=line,mode=readline"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(said)
            .spawn()
            .map_err(|e| format!("QEMU could not be started: {e}"))?;
        Ok(Machine {
            process,
            pipe,
            folder,
        })
    }

    /// Its control line, open and at its first prompt, and what QEMU said before that. An error has QEMU's own words too,
    /// since a QEMU that refuses its options has no pipe.
    fn line(&self) -> Result<(ControlLine, String)> {
        let opened = ControlLine::open(&self.pipe, LIMIT).and_then(|mut line| {
            let greeting = line.ready(LIMIT)?;
            Ok((line, greeting))
        });
        opened.map_err(|e| format!("{e}; QEMU said: {}", self.said()))
    }

    /// What its firmware has written into its own log so far.
    fn firmware(&self) -> String {
        let bytes = fs::read(self.folder.join("firmware.txt")).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Waits until the firmware asks for its key.
    fn asks_for_a_key(&self) -> Result {
        within(DRAWS, || self.firmware().contains("ESC"))
            .map(|_| ())
            .ok_or_else(|| "the firmware did not come to its question for a key".to_owned())
    }

    /// A picture of its screen, by way of a file of that name.
    fn picture(&self, line: &mut ControlLine, name: &str) -> Result<Picture> {
        line.ask(&format!("screendump {name}"), LIMIT)?;
        let bytes = fs::read(self.folder.join(name)).map_err(|e| format!("{name}: {e}"))?;
        Picture::read(&bytes)
            .ok_or_else(|| format!("{name}: {} bytes are no whole picture", bytes.len()))
    }

    /// Whether it has ended by itself, and with which status.
    fn ended(&mut self) -> Result<Option<i32>> {
        let status = self.process.try_wait().map_err(|e| e.to_string())?;
        Ok(status.map(|status| status.code().unwrap_or(-1)))
    }

    /// What QEMU itself said, for a red case.
    fn said(&self) -> String {
        let bytes = fs::read(self.folder.join("said.txt")).unwrap_or_default();
        bytes.escape_ascii().to_string()
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        // It may have ended already.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The time until `holds` does, or `None` once `limit` is over.
fn within(limit: Duration, mut holds: impl FnMut() -> bool) -> Option<Duration> {
    let from = Instant::now();
    loop {
        if holds() {
            return Some(from.elapsed());
        }
        if from.elapsed() >= limit {
            return None;
        }
        thread::sleep(LOOKS);
    }
}

/// A picture as `screendump` writes it: "P6", its width and its height, 255, and three bytes for each pixel.
struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Picture {
    /// `None` unless the file is one whole picture, with nothing missing and nothing more.
    fn read(bytes: &[u8]) -> Option<Picture> {
        let mut fields = Vec::new();
        let mut at = 0;
        while fields.len() < 4 {
            let length = bytes.get(at..)?.iter().position(u8::is_ascii_whitespace)?;
            fields.push(std::str::from_utf8(&bytes[at..at + length]).ok()?);
            at += length + 1;
        }
        let (width, height) = (fields[1].parse().ok()?, fields[2].parse().ok()?);
        let pixels = bytes.get(at..)?.to_vec();
        let whole = usize::checked_mul(width, height)?.checked_mul(3)?;
        (fields[0] == "P6" && fields[3] == "255" && whole > 0 && pixels.len() == whole).then_some(
            Picture {
                width,
                height,
                pixels,
            },
        )
    }

    /// How many pixels are not black.
    fn lit(&self) -> usize {
        let lit = |pixel: &&[u8; 3]| pixel.iter().any(|part| *part != 0);
        let (pixels, _) = self.pixels.as_chunks::<3>();
        pixels.iter().filter(lit).count()
    }

    /// How many pixels are others than in `before`. All of them, where the size is another one.
    fn others(&self, before: &Picture) -> usize {
        if (self.width, self.height) != (before.width, before.height) {
            return self.width * self.height;
        }
        let (now, _) = self.pixels.as_chunks::<3>();
        let (then, _) = before.pixels.as_chunks::<3>();
        now.iter().zip(then).filter(|(a, b)| a != b).count()
    }
}

/// `text` for the log: on one row, in printable ASCII.
fn row(text: &str) -> String {
    text.as_bytes().escape_ascii().to_string()
}

/// Prints one line with the time since the try began.
fn say(began: Instant, line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(
        out,
        "the control line, {} ms: {line}",
        began.elapsed().as_millis()
    );
    let _ = out.flush();
}

/// Case 1, a finding: whether QEMU waits at its start until somebody opens the pipe.
fn waits_at_its_start(root: &Path) -> Result<String> {
    let mut machine = Machine::start(root, "1", &PLAIN)?;
    thread::sleep(Duration::from_secs(1));
    if let Some(status) = machine.ended()? {
        return Err(format!("QEMU ended with {status}: {}", machine.said()));
    }
    let before = machine.firmware().len();
    let from = Instant::now();
    let (_line, _) = machine.line()?;
    let opened = from.elapsed().as_millis();
    let runs = within(DRAWS, || !machine.firmware().is_empty());
    Ok(format!(
        "after a second with nobody at the pipe QEMU runs, and its firmware has written {before} bytes; opened and at the prompt within {opened} ms; the firmware writes after {:?} ms more",
        runs.map(|time| time.as_millis())
    ))
}

/// Case 2: the prompt, and two answers whole. A long answer behind them is a finding.
fn answers(root: &Path) -> Result<String> {
    let machine = Machine::start(root, "2", &PLAIN)?;
    let (mut line, greeting) = machine.line()?;
    if !greeting.contains("QEMU 11.2.0 monitor") {
        return Err(format!("the greeting is {}", row(&greeting)));
    }
    for (question, answer) in [
        ("info version", "11.2.0"),
        ("info status", "VM status: running"),
    ] {
        let said = line.ask(question, LIMIT)?;
        if !said.contains(answer) || !said.ends_with('\n') {
            return Err(format!("\"{question}\" was answered with {}", row(&said)));
        }
    }
    let long = match line.ask("info qtree", LIMIT) {
        Ok(said) => {
            let next = line.ask("info status", LIMIT);
            let in_step = next.is_ok_and(|said| said.contains("VM status: running"));
            format!(
                "{} bytes, and the next answer is right: {in_step}",
                said.len()
            )
        }
        Err(e) => format!("not answered: {e}"),
    };
    Ok(format!(
        "greeted, and two questions answered; a long answer: {long}"
    ))
}

/// Case 3: a picture, a key, and another picture.
fn keys_and_pictures(root: &Path) -> Result<String> {
    let machine = Machine::start(root, "3", &PLAIN)?;
    let (mut line, _) = machine.line()?;
    machine.asks_for_a_key()?;
    // Two pictures a second apart, with no key between them, are the control: what changes by itself.
    let first = machine.picture(&mut line, "first.ppm")?;
    thread::sleep(Duration::from_secs(1));
    let before = machine.picture(&mut line, "before.ppm")?;
    let by_itself = before.others(&first);
    if before.lit() < ANOTHER_PICTURE || by_itself >= ANOTHER_PICTURE {
        return Err(format!(
            "the picture is no ground for the key: {} pixels are lit, and {by_itself} changed by themselves",
            before.lit()
        ));
    }
    let answer = line.ask("sendkey esc", LIMIT)?;
    let from = Instant::now();
    let mut changed = 0;
    while changed < ANOTHER_PICTURE && from.elapsed() < DRAWS {
        thread::sleep(LOOKS);
        changed = machine.picture(&mut line, "after.ppm")?.others(&before);
    }
    if changed < ANOTHER_PICTURE {
        return Err(format!(
            "the key changed {changed} pixels alone; QEMU said {}",
            row(&answer)
        ));
    }
    Ok(format!(
        "pictures of {} by {}, whole; {by_itself} pixels changed by themselves, and {changed} within {} ms after the key",
        before.width,
        before.height,
        from.elapsed().as_millis()
    ))
}

/// Case 4, a finding: whether the line answers again once it was closed and opened anew.
fn opened_again(root: &Path) -> Result<String> {
    let mut machine = Machine::start(root, "4", &PLAIN)?;
    let (mut line, _) = machine.line()?;
    line.ask("info status", LIMIT)?;
    drop(line);
    let from = Instant::now();
    let again = ControlLine::open(&machine.pipe, NONE_THERE).and_then(|mut line| {
        // A new greeting may stand before the answer, so there are two chances for it.
        let first = line.ask("info status", LIMIT)?;
        let second = line.ask("info status", LIMIT);
        let said = format!("{first}{}", second.unwrap_or_default());
        Ok(said.contains("VM status: running"))
    });
    let took = from.elapsed().as_millis();
    let runs = machine.ended()?.is_none();
    Ok(match again {
        Ok(right) => format!(
            "it opens a second time, and answers rightly: {right}; {took} ms; QEMU still runs: {runs}"
        ),
        Err(e) => format!("no second time: {e}; {took} ms; QEMU still runs: {runs}"),
    })
}

/// Case 5: "quit" ends QEMU, with 0.
fn quits(root: &Path) -> Result<String> {
    let mut machine = Machine::start(root, "5", &PLAIN)?;
    let (line, _) = machine.line()?;
    let from = Instant::now();
    let closed = line.quit(LIMIT)?;
    let mut status = None;
    while status.is_none() && from.elapsed() < LIMIT {
        status = machine.ended()?;
        thread::sleep(Duration::from_millis(20));
    }
    match status {
        Some(0) => Ok(format!(
            "QEMU ended with 0 within {} ms; the line: {closed}",
            from.elapsed().as_millis()
        )),
        Some(other) => Err(format!("QEMU ended with {other}; the line: {closed}")),
        None => Err("QEMU still runs after \"quit\"".to_owned()),
    }
}

/// Case 6, the control: a pipe that no QEMU has cannot be opened, and the error names it. Once with no QEMU, and once
/// beside a running one, with a name that is longer by one letter.
fn no_such_pipe(root: &Path) -> Result<String> {
    let refused = |name: &str| {
        let from = Instant::now();
        match ControlLine::open(name, NONE_THERE) {
            Ok(_) => Err(format!("{name} was opened, and nobody has it")),
            Err(e) if !e.contains(name) => Err(format!("the error does not name {name}: {e}")),
            Err(_) if from.elapsed() > 2 * NONE_THERE => Err(format!("{name} took too long")),
            Err(e) => Ok(format!("{e}, after {} ms", from.elapsed().as_millis())),
        }
    };
    let alone = refused(&format!("intuence-try-{}-none", std::process::id()))?;
    let machine = Machine::start(root, "6", &PLAIN)?;
    let (mut line, _) = machine.line()?;
    let beside = refused(&format!("{}x", machine.pipe))?;
    line.ask("info status", LIMIT)?;
    Ok(format!("{alone}; beside a running QEMU: {beside}"))
}

/// Case 7, a finding: which pointing device QEMU takes for the current one, in three machines. The third is the control of
/// the first two: with the keyboard's controller and no tablet, the controller's own mouse has to be it.
fn pointing_devices(began: Instant, root: &Path) -> Result<String> {
    const TABLET: [&str; 2] = ["-device", "virtio-tablet-pci,disable-legacy=on"];
    let without = ["-machine", "q35,i8042=off"];
    let mut last = String::new();
    for (name, options) in [
        (
            "7a, the tablet without the controller",
            [&without[..], &TABLET].concat(),
        ),
        (
            "7b, the controller and the tablet",
            [&PLAIN[..], &TABLET].concat(),
        ),
        ("7c, the controller without the tablet", PLAIN.to_vec()),
    ] {
        let machine = Machine::start(root, &name[..2], &options)?;
        let (mut line, _) = machine.line()?;
        let at_once = line.ask("info mice", LIMIT)?;
        machine.asks_for_a_key()?;
        let drawn = line.ask("info mice", LIMIT)?;
        say(began, &format!("case {name}, at once: {}", row(&at_once)));
        say(began, &format!("case {name}, once drawn: {}", row(&drawn)));
        last = drawn;
    }
    let current = last.lines().find(|line| line.starts_with('*'));
    if current.is_some_and(|line| line.contains("PS/2")) {
        Ok("the control has the controller's mouse as the current one".to_owned())
    } else {
        Err(format!(
            "NOT RUN: the control's current device is {current:?}, so 7a and 7b say nothing"
        ))
    }
}

/// The only test of this file, with every case in a fixed order.
#[test]
fn qemu_can_be_talked_to_over_a_pipe() -> Result {
    let began = Instant::now();
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("control-line-{}", std::process::id()));
    fs::create_dir(&root).map_err(|e| format!("the try's own folder: {e}"))?;
    let mut red = Vec::new();
    for case in 1..=7 {
        say(began, &format!("case {case}: begins"));
        let (came, judged) = match case {
            1 => (waits_at_its_start(&root), false),
            2 => (answers(&root), true),
            3 => (keys_and_pictures(&root), true),
            4 => (opened_again(&root), false),
            5 => (quits(&root), true),
            6 => (no_such_pipe(&root), true),
            _ => (pointing_devices(began, &root), false),
        };
        match came {
            Ok(shown) => say(began, &format!("case {case}: {shown}")),
            Err(e) => {
                let word = if judged { "RED" } else { "no finding" };
                say(began, &format!("case {case}: {word}: {e}"));
                if judged {
                    red.push(format!("case {case}: {e}"));
                }
            }
        }
    }
    if red.is_empty() {
        say(began, "nothing is red");
        return Ok(());
    }
    Err(format!("{} red:\n{}", red.len(), red.join("\n")))
}
