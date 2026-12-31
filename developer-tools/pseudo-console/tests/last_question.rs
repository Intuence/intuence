//! A try of the start file's last question on Windows (TASKS item 444), on a control branch only, never merged.
//!
//! The package's start file for Windows ends with a question under the result, `pause`. This asks which keys that question
//! takes, for three forms of it: today's, and two others. Each stands in a small batch file of the try's own, and a real
//! `cmd.exe` runs it in a pseudo console (this crate's). There is no package and no QEMU in it.
//!
//! **What makes it red:** a control that fails, a key that does not end a question, or one of the two other forms that does
//! not do what it is for. What today's form does is written down, and is no failure.
//!
//! **Case 18 is the control for keys that come before the result:** no question at all stands between them and the prompt,
//! so the early line has to run there. If it does not, no case of this try says anything of such keys. Cases 19 and 20 are
//! findings: their figures are written down, and are not judged.
//!
//! **It holds one `#[test]`,** which runs every case in a fixed order: `turn_ctrl_c_on` is for the whole process.

#![cfg(windows)]
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use pseudo_console::PseudoConsole;

type Result<T = ()> = std::result::Result<T, String>;

/// How often a file or the screen is looked at.
const LOOKS: Duration = Duration::from_millis(20);
/// How long `cmd.exe` may take to be ready, and a batch file to come to its result.
const READY: Duration = Duration::from_secs(30);
/// How long the question is watched with no new key. Both other forms wait two seconds, so theirs are over by then.
const WATCHED: Duration = Duration::from_millis(4500);
/// How long a key, or a line at the prompt, may take to show what it did.
const TAKES: Duration = Duration::from_secs(5);
/// How long keys keep coming once the result is there, in the cases for that: less than the two seconds.
const STEADY: Duration = Duration::from_millis(1500);

/// How long before the result the early line has to be typed at least, in case 18. The batch file is at work for three
/// seconds, and the line is typed at its beginning.
const EARLY_BY: Duration = Duration::from_secs(1);

/// The line that is typed while the batch file is still at work. Its first character is for a question that takes one.
const EARLY: &str = "zecho ran>during.txt\r";
/// The same line for the two forms that leave it whole.
const EARLY_WHOLE: &str = "echo ran>during.txt\r";
/// The word of it that stands nowhere else.
const EARLY_WORD: &str = "during";

/// The three forms of the question, and two others in its place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    /// As the start file has it.
    Today,
    /// A key counts once a second `cmd.exe` has written a file, two seconds later.
    Mark,
    /// A key counts once a file is free that `ping.exe` holds open for two seconds.
    Held,
    /// No question at all: the batch file ends right after its result.
    Without,
    /// `set /p`, which reads a line. What it got is written down, and is never a failure.
    Line,
}

impl Form {
    /// The line that is typed early, where one is.
    fn early(self) -> &'static str {
        match self {
            Form::Today | Form::Mark | Form::Held => EARLY,
            Form::Without | Form::Line => EARLY_WHOLE,
        }
    }

    /// The person's own key: Enter where a line is read.
    fn key(self) -> &'static str {
        match self {
            Form::Line => "\r",
            Form::Today | Form::Mark | Form::Held | Form::Without => "k",
        }
    }
}

/// Where the batch file runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    /// At a prompt that was open before, and is there again afterwards.
    Prompt,
    /// In a window of its own, as after a double-click: `cmd.exe /c`, which ends with it.
    Window,
}

/// What is typed before the person's own key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Typed {
    Nothing,
    /// One key, while the batch file is at work.
    Key,
    /// The form's early line, while the batch file is at work.
    Line,
    /// A key every tenth of a second, from the result on, for [`STEADY`].
    Steady,
    /// Ctrl+C at the question, and Y as the answer to what `cmd.exe` asks then.
    CtrlC,
    /// Nothing, and a folder lies where the form would write its file. The question is the plain one then, so the person's
    /// key counts at once: it is typed half a second after the result.
    NoFile,
}

const CASES: [(Form, Place, Typed); 20] = [
    (Form::Today, Place::Prompt, Typed::Nothing),
    (Form::Today, Place::Prompt, Typed::Key),
    (Form::Today, Place::Prompt, Typed::Line),
    (Form::Today, Place::Window, Typed::Line),
    (Form::Today, Place::Prompt, Typed::CtrlC),
    (Form::Mark, Place::Prompt, Typed::Nothing),
    (Form::Mark, Place::Prompt, Typed::Line),
    (Form::Mark, Place::Window, Typed::Line),
    (Form::Mark, Place::Prompt, Typed::Steady),
    (Form::Mark, Place::Prompt, Typed::CtrlC),
    (Form::Mark, Place::Prompt, Typed::NoFile),
    (Form::Held, Place::Prompt, Typed::Nothing),
    (Form::Held, Place::Prompt, Typed::Line),
    (Form::Held, Place::Window, Typed::Line),
    (Form::Held, Place::Prompt, Typed::Steady),
    (Form::Held, Place::Prompt, Typed::CtrlC),
    (Form::Held, Place::Prompt, Typed::NoFile),
    (Form::Without, Place::Prompt, Typed::Line),
    (Form::Line, Place::Prompt, Typed::Line),
    (Form::Today, Place::Prompt, Typed::Steady),
];

/// The batch file of a form. Between `:over` and `:leave` it is the start file's text, but for the file's own name; what
/// stands around that is the try's own. `counted` adds a line after each `pause` that counts the keys it took.
fn batch_file(form: Form, counted: bool) -> String {
    let first = match form {
        Form::Mark => "if \"%~1\"==\"--the-mark\" goto the_mark\n",
        Form::Today | Form::Held | Form::Without | Form::Line => "",
    };
    let question = match form {
        Form::Today => "if \"%window%\"==\"yes\" echo( & pause\n",
        Form::Mark => {
            "\
if not \"%window%\"==\"yes\" goto leave
echo(
if not defined ended goto ask
2>nul (>run\\now echo now)
if not exist run\\now goto ask
del /f /q run\\now 2>nul
if exist run\\now goto ask
start \"\" /b cmd /d /c .\\question.cmd --the-mark
pause
:too_soon
if exist run\\now goto leave
pause >nul
goto too_soon
:ask
pause
"
        }
        Form::Held => {
            "\
if not \"%window%\"==\"yes\" goto leave
echo(
if not defined ended goto ask
set \"soon=yes\"
2>nul (>run\\waiting set \"soon=\")
if defined soon goto ask
2>nul (8>run\\waiting start \"\" /b \"%system%\\ping.exe\" -n 3 127.0.0.1 >nul)
pause
:too_soon
set \"soon=yes\"
2>nul (>>run\\waiting set \"soon=\")
if not defined soon goto leave
pause >nul
goto too_soon
:ask
pause
"
        }
        Form::Without => "",
        // Said with delayed expansion, so that the line's own `>` is no redirection.
        Form::Line => {
            "\
set \"got=\"
set /p \"got=\"
setlocal EnableDelayedExpansion
>got.txt echo(!got!
endlocal
"
        }
    };
    let last = match form {
        Form::Mark => {
            ":the_mark\n\"%system%\\ping.exe\" -n 3 127.0.0.1 >nul\n2>nul (>run\\now echo now)\nexit /b\n"
        }
        Form::Today | Form::Held | Form::Without | Form::Line => "",
    };
    let count = "set /a took+=1 >nul\n";
    let question = if counted {
        question
            .replace("pause >nul\n", &format!("pause >nul\n{count}"))
            .replace("pause\n", &format!("pause\n{count}"))
    } else {
        question.to_owned()
    };
    let took = if counted {
        ">took.txt echo %took%\n"
    } else {
        ""
    };
    format!(
        "\
@echo off
setlocal EnableExtensions DisableDelayedExpansion
set \"system=%SystemRoot%\\System32\"
{first}set \"window=yes\"
set \"took=0\"
mkdir run 2>nul
>at-start echo x
\"%system%\\ping.exe\" -n 4 127.0.0.1 >nul
set \"ended=0\"
echo The result.
>at-result echo x
:over
{question}:leave
{took}>at-answer echo x
exit /b 0
{last}"
    )
    .replace('\n', "\r\n")
}

/// What a case showed.
#[derive(Debug, Default)]
struct Found {
    /// The question was answered before the person's own key, so many milliseconds after the result.
    by_an_old_key: Option<u128>,
    /// How many keys the person needed, and how long the last one took, in milliseconds; or none was enough.
    by_a_new_key: Option<(usize, u128)>,
    /// How many keys came between the result and the person's own.
    steady: usize,
    /// How many keys the question took, where the batch file counts them.
    took: Option<usize>,
    /// Something of the early line reached the prompt: its file is there. `cmd.exe` makes that also for a command that it
    /// does not know.
    early_reached: bool,
    /// The early line ran at the prompt: its file has what the line writes.
    early_ran: bool,
    /// A line typed at the prompt afterwards ran: its file has what the line writes.
    later_ran: bool,
    /// The prompt's history has the later line, and has [`EARLY_WORD`].
    history: (bool, bool),
    /// [`EARLY_WORD`] is on the screen.
    on_screen: bool,
    /// The window's `cmd.exe` ended by itself, with this code.
    code: Option<u32>,
    /// What still runs of `cmd.exe` and `ping.exe` that did not before.
    left: Vec<String>,
    /// In cases 18 to 20: when the first key had been typed, and when the result was there, both in milliseconds after the
    /// batch file's beginning.
    times: Option<(u128, u128)>,
    /// What `set /p` got, where it stands in the question's place.
    got: Option<String>,
}

impl Found {
    /// Its fields as numbers, in their order here: 0 for none and for no. The last two fields only where they are there.
    fn numbers(&self) -> String {
        let (keys, key_time) = self.by_a_new_key.unwrap_or_default();
        let mut numbers = vec![
            u128::from(self.by_an_old_key.is_some()),
            self.by_an_old_key.unwrap_or_default(),
            keys as u128,
            key_time,
            self.steady as u128,
            self.took.unwrap_or_default() as u128,
            u128::from(self.early_reached),
            u128::from(self.early_ran),
            u128::from(self.later_ran),
            u128::from(self.history.0),
            u128::from(self.history.1),
            u128::from(self.on_screen),
            u128::from(self.code.is_some()),
            u128::from(self.code.unwrap_or_default()),
            self.left.len() as u128,
        ];
        if let Some((typed, result)) = self.times {
            numbers.extend([typed, result]);
        }
        if let Some(got) = &self.got {
            let whole = got == EARLY_WHOLE.trim_end();
            numbers.extend([u128::from(whole), got.len() as u128]);
        }
        let numbers: Vec<String> = numbers.iter().map(u128::to_string).collect();
        numbers.join(" ")
    }
}

/// The only test of this file. Its log has one line of figures for each case, and for a red one also what was wrong, what was
/// found, and the screen.
#[test]
fn which_keys_the_last_question_takes() -> Result {
    let began = Instant::now();
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("last-question-{}", std::process::id()));
    fs::create_dir(&root).map_err(|e| format!("the try's own folder: {e}"))?;
    pseudo_console::turn_ctrl_c_on().map_err(|e| format!("Ctrl+C could not be turned on: {e}"))?;
    let mut red = Vec::new();
    for (number, (form, place, typed)) in CASES.into_iter().enumerate() {
        let name = format!("case {:02}", number + 1);
        say(began, &format!("{name}: begins"));
        let folder = root.join(format!("case-{:02}", number + 1));
        let (found, screen) = one_case(form, place, typed, &folder);
        let wrong = match &found {
            Ok(found) => judge(form, place, typed, found),
            Err(e) => vec![e.clone()],
        };
        if let Ok(found) = &found {
            say(began, &format!("{name}: {}", found.numbers()));
        }
        if !wrong.is_empty() {
            say(
                began,
                &format!("{name} is {form:?}, {place:?}, {typed:?}: {found:?}"),
            );
            for piece in screen.as_bytes().chunks(400) {
                say(
                    began,
                    &format!("{name}: its screen: {}", piece.escape_ascii()),
                );
            }
        }
        for wrong in wrong {
            say(began, &format!("{name}: RED: {wrong}"));
            red.push(format!("{name}: {wrong}"));
        }
    }
    if red.is_empty() {
        say(began, "nothing is red");
        return Ok(());
    }
    Err(format!("{} red:\n{}", red.len(), red.join("\n")))
}

/// Prints one line with the time since the try began.
fn say(began: Instant, line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(
        out,
        "the last question, {} ms: {line}",
        began.elapsed().as_millis()
    );
    let _ = out.flush();
}

/// Cases 19 and 20, which are not judged.
fn is_a_finding(form: Form, typed: Typed) -> bool {
    form == Form::Line || (form == Form::Today && typed == Typed::Steady)
}

/// What is not as it has to be. For today's form only the controls are judged.
fn judge(form: Form, place: Place, typed: Typed, found: &Found) -> Vec<String> {
    let mut wrong = Vec::new();
    if is_a_finding(form, typed) {
        return wrong;
    }
    let mut must = |holds: bool, what: &str| {
        if !holds {
            wrong.push(what.to_owned());
        }
    };
    if place == Place::Prompt {
        must(
            found.later_ran,
            "a line typed at the prompt afterwards did not run",
        );
        must(
            found.history.0,
            "the prompt's history does not have that line, so it says nothing of another",
        );
    }
    must(
        found.left.is_empty(),
        "a cmd.exe or ping.exe of this case still runs",
    );
    if typed == Typed::CtrlC {
        return wrong;
    }
    if form == Form::Without {
        let early = EARLY_BY.as_millis();
        must(
            found.times.is_some_and(|(sent, end)| end >= sent + early),
            "THE EARLY LINE WAS TYPED TOO LATE to be early, so this case says nothing",
        );
        must(
            found.early_ran,
            "THE EARLY LINE DID NOT RUN, with no question before it: deaf to early keys",
        );
        return wrong;
    }
    if matches!(typed, Typed::Nothing | Typed::NoFile) {
        must(
            found.by_an_old_key.is_none(),
            "the question was answered, and nobody had pressed a key",
        );
    }
    must(
        found.by_an_old_key.is_some() || found.by_a_new_key.is_some(),
        "NO KEY ENDS THE QUESTION",
    );
    if form == Form::Today {
        return wrong;
    }
    must(
        found.by_an_old_key.is_none(),
        "a key from before the question answered it",
    );
    must(
        found.by_a_new_key.is_none_or(|(keys, _)| keys == 1),
        "the person's first key did not end the question",
    );
    must(
        !found.early_reached,
        "something of the early line reached the prompt",
    );
    must(
        !found.history.1,
        "the early line's word is in the prompt's history",
    );
    must(!found.on_screen, "the early line's word is on the screen");
    if place == Place::Window {
        must(
            found.code == Some(0),
            "the window's cmd.exe did not end by itself with 0",
        );
    }
    if typed == Typed::Steady {
        must(
            found.took == Some(found.steady + 1),
            "the question did not take each of the keys that kept coming, and the person's own",
        );
    }
    wrong
}

/// One `cmd.exe` in a pseudo console, its screen, and the folder it works in.
struct Screen {
    console: PseudoConsole,
    bytes: Arc<Mutex<Vec<u8>>>,
    reader: JoinHandle<()>,
    folder: PathBuf,
}

impl Screen {
    fn start(line: &str, folder: &Path) -> Result<Screen> {
        let mut console = PseudoConsole::start(OsStr::new(line), folder, 120, 40)
            .map_err(|e| format!("no process was created: {e}"))?;
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let output = console
            .take_output()
            .ok_or("the pseudo console gave no output")?;
        let reader = read_into(output, Arc::clone(&bytes));
        Ok(Screen {
            console,
            bytes,
            reader,
            folder: folder.to_owned(),
        })
    }

    fn text(&self) -> String {
        let bytes = self.bytes.lock().map(|b| b.clone()).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn types(&mut self, keys: &str) -> Result {
        self.console
            .type_bytes(keys.as_bytes())
            .map_err(|e| format!("typing: {e}"))
    }

    /// The time until `holds` does, or `None` once `bound` is over.
    fn until(&self, bound: Duration, mut holds: impl FnMut(&Screen) -> bool) -> Option<Duration> {
        let from = Instant::now();
        loop {
            if holds(self) {
                return Some(from.elapsed());
            }
            if from.elapsed() >= bound {
                return None;
            }
            thread::sleep(LOOKS);
        }
    }

    /// Whether `file` is there and has `word` in it.
    fn has(&self, file: &str, word: &str) -> bool {
        fs::read(self.folder.join(file))
            .is_ok_and(|text| String::from_utf8_lossy(&text).contains(word))
    }

    /// The time until the batch file or the prompt has made `file`.
    fn until_file(&self, file: &str, bound: Duration) -> Option<Duration> {
        let file = self.folder.join(file);
        self.until(bound, |_| file.exists())
    }
}

/// One case, and what was on its screen, also where it ended with an error.
fn one_case(form: Form, place: Place, typed: Typed, folder: &Path) -> (Result<Found>, String) {
    let (mut screen, before) = match begun(form, place, typed, folder) {
        Ok(begun) => begun,
        Err(e) => return (Err(e), String::new()),
    };
    let found = watch(&mut screen, form, place, typed, &before);
    let text = screen.text();
    let Screen {
        console, reader, ..
    } = screen;
    drop(console);
    let closed = Instant::now();
    while !reader.is_finished() && closed.elapsed() < TAKES {
        thread::sleep(LOOKS);
    }
    (found, text)
}

/// A case's files and its `cmd.exe`, and what ran before that.
fn begun(
    form: Form,
    place: Place,
    typed: Typed,
    folder: &Path,
) -> Result<(Screen, BTreeMap<u32, String>)> {
    fs::create_dir(folder).map_err(|e| format!("its folder: {e}"))?;
    let batch = batch_file(form, typed == Typed::Steady);
    fs::write(folder.join("question.cmd"), batch).map_err(|e| format!("its batch file: {e}"))?;
    if typed == Typed::NoFile {
        for file in ["now", "waiting"] {
            fs::create_dir_all(folder.join("run").join(file))
                .map_err(|e| format!("the folder in its file's place: {e}"))?;
        }
    }
    let cmd = system("cmd.exe")?;
    let before = running()?;
    let line = match place {
        Place::Prompt => format!("\"{}\" /d", cmd.display()),
        Place::Window => format!("\"{}\" /d /c .\\question.cmd", cmd.display()),
    };
    let mut screen = Screen::start(&line, folder)?;
    if place == Place::Prompt {
        screen
            .until(READY, |screen| screen.text().contains('>'))
            .ok_or("no prompt came")?;
        screen.types(".\\question.cmd\r")?;
    }
    Ok((screen, before))
}

fn watch(
    screen: &mut Screen,
    form: Form,
    place: Place,
    typed: Typed,
    before: &BTreeMap<u32, String>,
) -> Result<Found> {
    let mut found = Found::default();
    screen
        .until_file("at-start", READY)
        .ok_or("the batch file did not begin")?;
    let start = Instant::now();
    match typed {
        Typed::Key => screen.types("z")?,
        Typed::Line => screen.types(form.early())?,
        Typed::Nothing | Typed::Steady | Typed::CtrlC | Typed::NoFile => {}
    }
    let mut first = start.elapsed();
    screen
        .until_file("at-result", READY)
        .ok_or("the batch file did not come to its result")?;
    let result = Instant::now();
    if typed == Typed::Steady {
        while result.elapsed() < STEADY && screen.until_file("at-answer", Duration::ZERO).is_none()
        {
            screen.types("a")?;
            if found.steady == 0 {
                first = start.elapsed();
            }
            found.steady += 1;
            thread::sleep(Duration::from_millis(100));
        }
    }
    if form == Form::Without || is_a_finding(form, typed) {
        let end = result.duration_since(start);
        found.times = Some((first.as_millis(), end.as_millis()));
    }
    let watched = match typed {
        Typed::NoFile => Duration::from_millis(500),
        _ => WATCHED.saturating_sub(result.elapsed()),
    };
    if form == Form::Without {
        screen
            .until_file("at-answer", TAKES)
            .ok_or("the batch file without a question did not end by itself")?;
    } else if screen.until_file("at-answer", watched).is_some() {
        found.by_an_old_key = Some(result.elapsed().as_millis());
    } else if typed == Typed::CtrlC {
        screen.types("\u{3}")?;
        thread::sleep(Duration::from_secs(2));
        screen.types("Y\r")?;
        thread::sleep(Duration::from_secs(2));
    } else {
        for keys in 1..=3 {
            screen.types(form.key())?;
            if let Some(time) = screen.until_file("at-answer", TAKES) {
                found.by_a_new_key = Some((keys, time.as_millis()));
                break;
            }
        }
    }
    if let Ok(took) = fs::read_to_string(screen.folder.join("took.txt")) {
        found.took = took.trim().parse().ok();
    }
    if let Ok(got) = fs::read_to_string(screen.folder.join("got.txt")) {
        found.got = Some(got.trim_end().to_owned());
    }

    // Long enough for a line that was left over to run.
    thread::sleep(Duration::from_millis(1500));
    if form == Form::Without {
        // It has to run here, so a slow computer gets more time for it.
        screen.until(TAKES, |screen| screen.has("during.txt", "ran"));
    }
    match place {
        Place::Prompt => {
            found.early_reached = screen.folder.join("during.txt").exists();
            found.early_ran = screen.has("during.txt", "ran");
            if form == Form::Today && typed == Typed::Steady {
                // One of the keys can have come after the answer. It lies at the prompt, and must not begin the next line.
                screen.types("\r")?;
            }
            screen.types("echo ran>after.txt\r")?;
            found.later_ran = screen
                .until(TAKES, |screen| screen.has("after.txt", "ran"))
                .is_some();
            screen.types("doskey /history>history.txt\r")?;
            screen.until(TAKES, |screen| screen.has("history.txt", "after.txt"));
            found.history = (
                screen.has("history.txt", "after.txt"),
                screen.has("history.txt", EARLY_WORD),
            );
        }
        Place::Window => {
            found.code = screen
                .console
                .wait(TAKES)
                .map_err(|e| format!("waiting for cmd.exe: {e}"))?;
        }
    }
    found.on_screen = screen.text().contains(EARLY_WORD);
    let own = screen.console.process_id();
    found.left = running()?
        .into_iter()
        .filter(|(id, _)| *id != own && !before.contains_key(id))
        .map(|(id, name)| format!("{name} {id}"))
        .collect();
    if place == Place::Prompt {
        screen.types("exit\r")?;
        screen
            .console
            .wait(TAKES)
            .map_err(|e| format!("waiting for the prompt's end: {e}"))?;
    }
    Ok(found)
}

/// A program of Windows by the system's own folder, never by a search of PATH.
fn system(program: &str) -> Result<PathBuf> {
    let root = std::env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
    Ok(Path::new(&root).join("System32").join(program))
}

/// Every `cmd.exe` and `ping.exe` that runs on this computer, by its number.
fn running() -> Result<BTreeMap<u32, String>> {
    let said = Command::new(system("tasklist.exe")?)
        .args(["/fo", "csv", "/nh"])
        .output()
        .map_err(|e| format!("tasklist.exe: {e}"))?;
    if !said.status.success() {
        return Err(format!("tasklist.exe ended with {}", said.status));
    }
    Ok(String::from_utf8_lossy(&said.stdout)
        .lines()
        .filter_map(|line| {
            let mut cells = line.trim_matches('"').split("\",\"");
            let name = cells.next()?.to_ascii_lowercase();
            let id = cells.next()?.parse().ok()?;
            (name == "cmd.exe" || name == "ping.exe").then_some((id, name))
        })
        .collect())
}

/// Reads `output` to its end on a thread of its own, into `bytes`.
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
