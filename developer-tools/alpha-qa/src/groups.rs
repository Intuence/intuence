//! The groups of tests, each a few starts of the package, and each start's results held against
//! `docs/engineering/QA.md`'s list.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::each_start::{self, Asked};
use crate::empty;
use crate::host_checks::{self, Personal};
use crate::keys::Sent;
use crate::leftover;
use crate::letters::{Letters, Screen};
use crate::memory::{self, Place};
use crate::no_window;
use crate::options::{Group, Options, Run, SCREEN, USAGE};
use crate::part;
use crate::plant::{self, PLANTS};
use crate::ppm;
use crate::printed::Terminals;
use crate::program_lines;
use crate::record::{self, Record};
use crate::renamed::{self, BEFORE, Case, Finished, Point, RECORD, Refusal, Stands};
use crate::report::{Outcome, Report};
use crate::same_files;
use crate::screens::{self, Last, Screens};
use crate::shim::{self, Change};
use crate::start::{self, Answer, Ending, Hold, HoldFrom, Plan, Seen, Unpacked};
use crate::start_file::Unsure;
use crate::status::{self, End, Shown, Statuses};
use crate::system::{self, Reach};
use crate::typed_field;
use crate::typed_files::Look;
use crate::typed_search::Word;
use crate::typed_start::{self, Gave, KEPT, LINES, Made, One, Page, Stop, Typed, WayOut, Words};
use crate::window;
use crate::{Error, PRODUCT, Result, error};

/// The letters built in: the glyphs the pages use.
const LETTERS: &str = include_str!("../tests/fixtures/letters.txt");

/// The tests no group of this tool runs, each with why: a person does them.
pub const FOR_A_PERSON: &[(&str, &str)] = &[
    (
        "A2",
        "whether the unpacked folder plainly shows the one thing to start is a person's to judge",
    ),
    (
        "C4",
        "the time from opening the tester's page to the last page is a person's",
    ),
    (
        "D7",
        "making the window larger and smaller is a person's; the tool reads its first size",
    ),
    (
        "D7, its place",
        "where the window opens, and whether a person sees it, is a person's: the tool's own size of it says nothing of that",
    ),
    ("D8", "clicking into the window and out again is a person's"),
    ("E10", "reporting a fault as the page says is a person's"),
    (
        "F1",
        "closing the window and answering QEMU's question is a person's; the tool ends it from outside",
    ),
    (
        "F4",
        "letting the computer sleep is never done by this tool",
    ),
    (
        "The lines to paste, owner item 472",
        "the lines a person pastes into a terminal: the tool opens no port to fetch from",
    ),
];

/// Runs what `options` asks for.
pub fn run(options: &Options, out: &mut dyn Write) -> Result<u8> {
    match options {
        Options::Help => {
            writeln!(out, "{USAGE}")?;
            Ok(0)
        }
        Options::List => {
            list(out)?;
            Ok(0)
        }
        Options::Read { letters, pictures } => {
            let letters = load_letters(letters.as_deref())?;
            let mut unknown = 0;
            for picture in pictures {
                let image = ppm::parse(&std::fs::read(picture)?)?;
                let screen = letters.read(&image);
                writeln!(
                    out,
                    "== {}: {} by {}, read at {} times the font's size, {:?}",
                    picture.display(),
                    image.width,
                    image.height,
                    screen.scale,
                    screens::kind(&screen.rows)
                )?;
                out.write_all(screen.text().as_bytes())?;
                for (row, column) in &screen.unknown {
                    writeln!(
                        out,
                        "!! row {}, column {}: no letter of the table",
                        row + 1,
                        column + 1
                    )?;
                }
                unknown += screen.unknown.len();
            }
            Ok(u8::from(unknown > 0))
        }
        Options::Plant {
            source,
            into,
            names,
        } => {
            let copied = plant::copy(source, into, names)?;
            for file in &copied.files {
                writeln!(out, "planted: {}", file.display())?;
            }
            writeln!(
                out,
                "The copy is in {}, a repository of its own: one commit, {}, under the made-up name {} <{}>. A package built from it names that commit, not the project's. Never push the copy, and never publish what is built from it.",
                into.display(),
                copied.commit,
                plant::COPY_NAME,
                plant::COPY_EMAIL
            )?;
            writeln!(
                out,
                "Build it there with `cargo xtask package`, then run the faults group on its file."
            )?;
            Ok(0)
        }
        Options::CheckPlants { source } => match plant::check(source) {
            Ok(lines) => {
                for line in lines {
                    writeln!(out, "{line}")?;
                }
                Ok(0)
            }
            Err(e) => {
                writeln!(out, "{e}")?;
                Ok(1)
            }
        },
        Options::Run(run) => run_groups(run, out),
    }
}

/// `alpha-qa list`.
fn list(out: &mut dyn Write) -> Result<()> {
    writeln!(
        out,
        "Groups, and the tests of docs/engineering/QA.md each runs:"
    )?;
    for (group, name) in Group::ALL {
        let tests = match group {
            Group::File => "A1, A3, A5",
            Group::Start => {
                "B1 and B4 without a window, C1 to C3, D1 to D5, E8, E9, F3, G1, G2, H1 to H3"
            }
            Group::NoWindow => "K8: five starts without a window",
            Group::Window => "B1 in a window, D7's first size, F1 ended from outside, F2, G3, G4",
            Group::Machine => {
                "B2, B3 with made-up versions, B4 as user 0, B5, B6, B7, D9, E1 to E5"
            }
            Group::Record => "S19: the last start's record can't be renamed",
            Group::Long => "D6",
            Group::Timer => {
                "the timer (TASKS item 267): QEMU held back from three moments, report 5's rows"
            }
            Group::FullScreen => {
                "a start that fills a Mac's screen (owner item 473), with QEMU's window replaced by none"
            }
            Group::Typing => {
                "J9's second Esc, and J10 after the two ways out that the package has itself"
            }
            Group::Faults => {
                "D9's two built files and K12's, page 1's last mark, E6, E7, E11, and the last page's other cases, on a package built with a plant"
            }
            Group::Compare => "A4: two files built from one commit",
        };
        writeln!(out, "  {name:8} {tests}")?;
    }
    writeln!(out, "For a person:")?;
    for (test, why) in FOR_A_PERSON {
        writeln!(out, "  {test:8} {why}")?;
    }
    writeln!(out, "Plants:")?;
    for plant in PLANTS {
        writeln!(out, "  {:15} {:4} {}", plant.name, plant.test, plant.what)?;
    }
    Ok(())
}

fn load_letters(path: Option<&Path>) -> Result<Letters> {
    match path {
        Some(path) => Letters::parse(&std::fs::read_to_string(path)?),
        None => Letters::parse(LETTERS),
    }
}

/// Writes to the terminal and to `results.txt` at once.
struct Both<'a> {
    terminal: &'a mut dyn Write,
    file: std::fs::File,
}

impl Write for Both<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.file.write_all(bytes)?;
        self.terminal.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()?;
        self.terminal.flush()
    }
}

/// A row of a group in which a start's record wasn't whole, as `hole` says. A line that isn't there may be one of those
/// that were lost. So from that start on nothing in the group passes, and a failure stays one.
fn resting_on(hole: Option<&str>, outcome: Outcome, seen: String) -> (Outcome, String) {
    match (hole, outcome) {
        (Some(hole), Outcome::Passed | Outcome::ForAPerson) => {
            (Outcome::NotRun, format!("{hole}. Without that: {seen}"))
        }
        _ => (outcome, seen),
    }
}

/// What every group shares.
struct Context<'a> {
    run: &'a Run,
    letters: Letters,
    screens: Screens,
    real: PathBuf,
    personal: Personal,
    report: Report,
    out: Both<'a>,
    hash: String,
    /// The result of an ordinary start without a window in this run, to hold others against.
    baseline: Option<String>,
    /// Whether Control+C's signal reaches the starts of this run, checked once before them (T15).
    control_c: Reach,
    /// Each start's status, held against the rule (TASKS item 428).
    statuses: Statuses,
    /// What each start printed, byte by byte (H4).
    terminals: Terminals,
    /// The first start of this group whose record isn't whole, with the reason (TASKS item 444).
    hole: Option<String>,
    /// Page 1's marks in every start (D4).
    marks: Asked,
    /// What each start without a window is asked in place of its last page.
    without_a_window: WithoutAWindow,
}

impl Context<'_> {
    fn add(&mut self, test: &str, outcome: Outcome, seen: impl Into<String>) -> Result<()> {
        let (outcome, seen) = resting_on(self.hole.as_deref(), outcome, seen.into());
        self.report.add(&mut self.out, test, outcome, seen)
    }

    fn check(&mut self, test: &str, passed: bool, seen: impl Into<String>) -> Result<()> {
        let outcome = if passed {
            Outcome::Passed
        } else {
            Outcome::Failed
        };
        self.add(test, outcome, seen)
    }

    /// [`Context::check`] for a test whose start may have been given Control+C (`interrupted`),
    /// decided by [`control_c_row`] (T15).
    fn check_control_c(
        &mut self,
        test: &str,
        interrupted: bool,
        passed: bool,
        seen: impl Into<String>,
    ) -> Result<()> {
        let (outcome, seen) =
            control_c_row(&self.control_c, test, interrupted, passed, seen.into());
        self.add(test, outcome, seen)
    }

    /// Whether the start of `test`, which always gives it Control+C, is not made, because its
    /// result could not count in this run: it is then given as not run, with the reason (T15).
    fn control_c_skips(&mut self, test: &str) -> Result<bool> {
        let (outcome, why) = control_c_row(&self.control_c, test, true, false, String::new());
        if outcome == Outcome::NotRun {
            self.add(test, outcome, why)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn note(&mut self, words: &str) -> Result<()> {
        writeln!(self.out, "-- {words}")?;
        Ok(())
    }

    /// A new folder in the results' folder.
    fn folder(&self, name: &str) -> Result<PathBuf> {
        for n in 1..1000 {
            let path = self.run.out.join(if n == 1 {
                name.to_owned()
            } else {
                format!("{name}-{n}")
            });
            if !path.exists() {
                return Ok(path);
            }
        }
        error("no new folder for the results")
    }

    /// The package unpacked into a new folder named `name`.
    fn unpacked(&self, name: &str) -> Result<Unpacked> {
        start::unpack(&self.run.package, &self.folder(name)?)
    }

    /// A start, with what its terminal said and its record kept beside the package's folder.
    fn start(&mut self, at: &Unpacked, plan: &Plan, label: &str) -> Result<Seen> {
        let terminal = at.top.join(format!("terminal-{label}.txt"));
        self.note(&format!("start {label}: {}", describe_plan(plan)))?;
        let seen = start::start(
            &at.folder,
            plan,
            &self.real,
            &self.letters,
            &terminal,
            &self.run.out,
        )?;
        keep_record(&seen, &at.top, label)?;
        for trouble in &seen.trouble {
            self.note(&format!("start {label}: {trouble}"))?;
        }
        self.note(&format!(
            "start {label} ended: {}; QEMU {}",
            match (seen.status, seen.timed_out) {
                (_, true) => "stopped at its time limit".to_owned(),
                (Some(s), _) => format!(
                    "status {}",
                    s.code().map_or("by a signal".to_owned(), |c| c.to_string())
                ),
                (None, _) => "no status".to_owned(),
            },
            if seen.qemu_left {
                "was still there"
            } else {
                "is gone"
            }
        ))?;
        self.hold(label, plan, &seen)?;
        Ok(seen)
    }

    /// Holds the start `label` against what is asked of every start, for the rows at the run's end:
    /// its status against the rule, which the results say at once (TASKS item 428), and every byte
    /// that it printed (H4). Every start comes here, so its note on how long its end took does too: a look,
    /// which no row judges (TASKS items 473 and 474).
    ///
    /// Before any row of the start is judged, the screens' page takes the machine that its start file
    /// asked for: which checks may have nothing to test goes by that (TASKS item 444).
    fn hold(&mut self, label: &str, plan: &Plan, seen: &Seen) -> Result<()> {
        self.screens.expect_machine(&seen.command_line);
        self.note(&format!("start {label}: {}", seen.end))?;
        let judged = status::judge(&Shown::of(plan, seen), End::of(seen, &self.control_c));
        self.note(&format!("start {label}: {}", judged.words))?;
        self.statuses.add(label, judged);
        let input_ended = seen.answered.is_some() && matches!(plan.answer, Some(Answer::End));
        self.terminals.add(label, &seen.printed, input_ended);
        ask_for_marks(&mut self.marks, &self.screens, label, seen);
        self.without_a_window.ask(label, plan, seen);
        if let Some(why) = program_lines::holes(&seen.record) {
            self.add(&format!("The record, {label}"), Outcome::Failed, &*why)?;
            self.hole
                .get_or_insert_with(|| format!("start {label}: {why}"));
        }
        if let Some((outcome, words)) = program_lines::memory_row(&seen.record) {
            self.add(&format!("K22, {label}"), outcome, words)?;
        }
        Ok(())
    }

    /// Keeps the pictures of the two pages that D1 and D3 name, and their text.
    fn keep(&mut self, seen: &Seen, label: &str) -> Result<()> {
        let pages = [
            ("page-1", &seen.first, &seen.first_image),
            ("page-2", &seen.last, &seen.last_image),
        ];
        for (page, screen, image) in pages {
            if let (Some(screen), Some(image)) = (screen, image) {
                let stem = self.run.out.join(format!("{label}-{page}"));
                std::fs::write(stem.with_extension("ppm"), image.to_ppm())?;
                std::fs::write(stem.with_extension("txt"), screen.text())?;
            }
        }
        Ok(())
    }

    /// Keeps the last picture that was read before the start's end, and its text, whatever it showed (TASKS item 476).
    /// A look, which no row judges.
    fn keep_the_end(&mut self, seen: &Seen, label: &str) -> Result<()> {
        let (Some(screen), Some(image)) = (&seen.final_screen, &seen.final_image) else {
            return self.note(&format!("start {label}: no picture of its screen was read"));
        };
        let stem = self.run.out.join(format!("{label}-end"));
        std::fs::write(stem.with_extension("ppm"), image.to_ppm())?;
        std::fs::write(stem.with_extension("txt"), screen.text())?;
        Ok(())
    }
}

fn describe_plan(plan: &Plan) -> String {
    let options = if plan.options.is_empty() {
        "in a window".to_owned()
    } else {
        plan.options.join(" ")
    };
    let mut words = match &plan.change {
        Change::Nothing => format!("sh start.sh {options}"),
        change => format!("sh start.sh {options}, with QEMU's {}", change.to_line()),
    };
    if let Some(hold) = plan.hold {
        words += &format!(
            ", QEMU held back {} ms of every {} from {}",
            hold.stopped.as_millis(),
            (hold.stopped + hold.running).as_millis(),
            hold.from.words()
        );
    }
    if let Some(answer) = &plan.answer {
        words += &format!(", in a terminal of its own, answering {answer:?}");
    }
    if let Some(typed) = &plan.typed {
        words += &format!(", with {} key(s) for its typing program", typed.keys());
    }
    words
}

fn run_groups(run: &Run, terminal: &mut dyn Write) -> Result<u8> {
    // Before anything else: the starts that a run cut short left running, as its notes in these
    // results say (T11).
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut left = leftover::end_left(&run.out)?;
    // And the locks that it left on.
    #[cfg(target_os = "macos")]
    left.extend(crate::locked::end_left(&run.out)?);
    std::fs::create_dir_all(&run.out)?;
    let results = run.out.join("results.txt");
    let file = std::fs::File::create(&results)?;
    let mut out = Both { terminal, file };
    for words in &left {
        writeln!(out, "-- {words}")?;
    }
    let screens = match &run.screens {
        Some(path) => Screens::parse(&std::fs::read_to_string(path)?)?,
        None => Screens::parse(&std::fs::read_to_string(screens::DOCUMENT).map_err(|e| {
            Error(format!(
                "{}: {e}: run the tool from the repository's root, or give --screens",
                screens::DOCUMENT
            ))
        })?)?,
    };
    let mut cx = Context {
        run,
        letters: load_letters(run.letters.as_deref())?,
        screens,
        real: system::real_qemu(run.qemu.as_deref())?,
        personal: Personal::read().outside(host_checks::public_addresses(
            &std::fs::read_to_string(host_checks::PUBLIC_ADDRESS_SOURCE).unwrap_or_default(),
        )),
        report: Report::default(),
        out,
        hash: String::new(),
        baseline: None,
        control_c: system::control_c(),
        statuses: Statuses::default(),
        terminals: Terminals::default(),
        hole: None,
        marks: Asked::default(),
        without_a_window: WithoutAWindow::default(),
    };
    let version = system::run(
        std::process::Command::new(&cx.real).arg("--version"),
        Duration::from_secs(20),
    )?;
    cx.hash = system::sha256(&run.package)?;
    let name = run
        .package
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    writeln!(
        cx.out,
        "alpha-qa (TASKS item 302): {PRODUCT}'s alpha package, tested by this tool."
    )?;
    writeln!(cx.out, "File: {name}, SHA-256 {}", cx.hash)?;
    writeln!(
        cx.out,
        "QEMU: {}",
        version.out.lines().next().unwrap_or("unknown").trim()
    )?;
    writeln!(cx.out, "Host: {}", host_line())?;
    writeln!(
        cx.out,
        "One AI session wrote this tool and ran it; no person has reviewed these results."
    )?;
    writeln!(cx.out, "Control+C: {}", control_c_words(&cx.control_c))?;
    // Which first row both pages must have depends on the package's version, which its own
    // MANIFEST.txt gives (TASKS item 403). The results name both, so that a package of the wrong
    // version is seen there even where every page is right for it.
    let at = cx.unpacked("version")?;
    let manifest = std::fs::read_to_string(at.folder.join("MANIFEST.txt")).unwrap_or_default();
    let named = manifest_version(&manifest).unwrap_or_default();
    cx.screens.expect_version(named);
    let words = version_words(named, cx.screens.title());
    writeln!(cx.out, "Version: {words}")?;
    // And which line ends the checks: the one that the package's own start file looks for (TASKS item 444).
    let start_sh = std::fs::read_to_string(at.folder.join("start.sh"))?;
    let last = record::Last::of(&start_sh)?.line();
    writeln!(cx.out, "The checks end, by its start.sh, with: \"{last}\"")?;
    let before = host_checks::snapshot(&host_checks::places());
    for &group in &run.groups {
        cx.hole = None;
        writeln!(cx.out, "== group {}", group.name())?;
        match group {
            Group::File => file_group(&mut cx)?,
            Group::Start => start_group(&mut cx, &before)?,
            Group::NoWindow => no_window_group(&mut cx)?,
            Group::Window => window_group(&mut cx)?,
            Group::Machine => machine_group(&mut cx)?,
            Group::Record => record_group(&mut cx)?,
            Group::Long => long_group(&mut cx)?,
            Group::Timer => timer_group(&mut cx)?,
            Group::FullScreen => full_screen_group(&mut cx)?,
            Group::Typing => typing_group(&mut cx)?,
            Group::Faults => faults_group(&mut cx)?,
            Group::Compare => compare_group(&mut cx)?,
        }
    }
    // The rows from here on rest on no line that a record lacks.
    cx.hole = None;
    for (test, outcome, seen) in cx.statuses.rows() {
        cx.add(&test, outcome, seen)?;
    }
    if let Some(words) = cx.statuses.unseen() {
        cx.note(&words)?;
    }
    if let Some((outcome, seen)) = cx
        .marks
        .row("page 1 had all its marks, as the record has them")
    {
        cx.add(&format!("{MARKS}, every start"), outcome, seen)?;
    }
    for (test, outcome, seen) in cx.without_a_window.rows() {
        cx.add(test, outcome, seen)?;
    }
    if let Some((outcome, seen)) = cx.terminals.row() {
        cx.add("H4", outcome, seen)?;
    }
    for (test, why) in FOR_A_PERSON {
        cx.add(test, Outcome::ForAPerson, *why)?;
    }
    let summary = cx.report.summary();
    writeln!(cx.out, "== {summary}")?;
    writeln!(cx.out, "Results: {}", results.display())?;
    Ok(cx.report.status())
}

/// The system and the processor, in words that name no person or computer.
fn host_line() -> String {
    let said = |program: &str, args: &[&str]| {
        system::run(
            std::process::Command::new(program).args(args),
            Duration::from_secs(20),
        )
        .ok()
        .filter(system::Said::ok)
        .map(|s| s.out.trim().to_owned())
        .unwrap_or_default()
    };
    if cfg!(target_os = "macos") {
        format!(
            "macOS {}, {}, {}",
            said("sw_vers", &["-productVersion"]),
            said("uname", &["-m"]),
            said("sysctl", &["-n", "machdep.cpu.brand_string"])
        )
    } else {
        format!(
            "Linux {}, {}",
            said("uname", &["-r"]),
            said("uname", &["-m"])
        )
    }
}

// The groups.

fn file_group(cx: &mut Context<'_>) -> Result<()> {
    // A1: the file's SHA-256, against the number the page's lines give.
    let lines = cx.run.package.with_extension("lines.txt");
    match std::fs::read_to_string(&lines) {
        Ok(text) => {
            let given = text
                .lines()
                .find_map(|l| l.strip_prefix("ZIP file:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("")
                .to_ascii_lowercase();
            let hash = cx.hash.clone();
            cx.check(
                "A1",
                given == hash,
                format!("shasum gives {hash}; the page's lines give {given}"),
            )?;
        }
        Err(_) => {
            let hash = cx.hash.clone();
            cx.add(
                "A1",
                Outcome::NotRun,
                format!("no lines file beside the package gives the published number; its SHA-256 is {hash}"),
            )?;
        }
    }
    // A3: every file's name, the text files, the notices and the checksums.
    let at = cx.unpacked("file-a3")?;
    let mut files = Vec::new();
    walk(&at.folder, &mut files)?;
    let mut problems = Vec::new();
    for needed in [
        "START-HERE.txt",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "THIRD-PARTY.txt",
        "MANIFEST.txt",
        "start.sh",
    ] {
        if !at.folder.join(needed).is_file() {
            problems.push(format!("no {needed}"));
        }
    }
    let start_here = std::fs::read_to_string(at.folder.join("START-HERE.txt")).unwrap_or_default();
    if !start_here.contains(PRODUCT) {
        problems.push("START-HERE.txt does not name the product in full".to_owned());
    }
    let mut texts = 0;
    let mut found: Vec<&'static str> = Vec::new();
    for file in &files {
        let bytes = std::fs::read(file)?;
        let head = &bytes[..bytes.len().min(8192)];
        if head.contains(&0) || std::str::from_utf8(&bytes).is_err() {
            continue;
        }
        texts += 1;
        for kind in cx.personal.found_in(&String::from_utf8_lossy(&bytes)) {
            if !found.contains(&kind) {
                found.push(kind);
            }
        }
    }
    let (checked, bad) = checksums(&at.folder)?;
    if bad > 0 || checked == 0 {
        problems.push(format!("{bad} of {checked} checksums do not match"));
    }
    if !found.is_empty() {
        problems.push(format!(
            "the person's own values in a text file: {}",
            found.join(", ")
        ));
    }
    let kinds = cx.personal.kinds().join(", ");
    cx.check(
        "A3",
        problems.is_empty(),
        if problems.is_empty() {
            format!(
                "{} files, {texts} of them text; {checked} checksums that match; the licences and notices there; none of the kinds of value looked for ({kinds}), outside the project's public address",
                files.len()
            )
        } else {
            problems.join("; ")
        },
    )?;
    // A5: a folder named with a space and Telugu letters.
    let at = start::unpack(&cx.run.package, &cx.folder("పరీక్ష, కొత్త")?)?;
    let seen = cx.start(&at, &Plan::headless(), "a5")?;
    let record_there = at.folder.join("intuence-log.txt").is_file();
    let ended = seen.status.is_some_and(|s| s.success()) && gone(&seen);
    let passed = seen.record.finished() && ended && record_there;
    cx.check(
        "A5",
        passed,
        format!(
            "from a folder named {:?}: {}",
            at.top
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            ended_words(&seen)
        ),
    )?;
    Ok(())
}

fn start_group(
    cx: &mut Context<'_>,
    before: &std::collections::BTreeMap<PathBuf, Option<std::time::SystemTime>>,
) -> Result<()> {
    let at = cx.unpacked("start")?;
    // A headless start ends QEMU within a second of its last page, so its pages are read only if
    // a reading falls in that second. Of a package that goes on into the typing program it has no
    // last page at all, and is asked three things in its place (`comes_behind_the_program`). The
    // three starts timed and read are in a window, as `sh start.sh` makes them, with QEMU's window
    // kept off the screen: their last page stays until the tool ends them.
    let headless = cx.start(&at, &Plan::headless(), "headless")?;
    let mut seens = Vec::new();
    for n in 1..=3 {
        let seen = cx.start(&at, &Plan::off_screen(), &format!("start-{n}"))?;
        if n == 1 {
            cx.keep(&seen, "start-1")?;
        }
        // What C2 names between page 1 and the last page, in each start.
        for (k, image) in seen.between_images.iter().enumerate() {
            let name = format!("start-{n}-between-{}.ppm", k + 1);
            std::fs::write(cx.run.out.join(name), image.to_ppm())?;
        }
        seens.push(seen);
    }
    let first = &headless;
    cx.baseline = first.record.result().map(str::to_owned);
    // B1 and B4, without a window.
    cx.check(
        "B1, without a window",
        first.first_page.is_some() && first.record.finished() && gone(first),
        format!(
            "one command, sh start.sh --headless: {}",
            ended_words(first)
        ),
    )?;
    let asked = ["password", "sudo", "administrator"].iter().any(|w| {
        start::says(&first.terminal.to_ascii_lowercase(), w)
            && !start::says(&first.terminal, "without sudo")
    });
    let listening =
        matches!(&first.sockets, Some(Ok(s)) if s.iter().any(|k| k.ends_with("LISTEN")));
    cx.check(
        "B4",
        !asked && !listening && first.status.is_some_and(|s| s.success()) && gone(first),
        format!(
            "no question was asked on its terminal, which had no input; QEMU {}; {}",
            if listening {
                "listened on a port"
            } else {
                "listened on no port"
            },
            left_words(first)
        ),
    )?;
    timing(cx, &seens)?;
    pages(
        cx,
        &headless,
        ", without a window",
        true,
        Examples::AS_BUILT,
    )?;
    for (n, seen) in seens.iter().enumerate() {
        pages(
            cx,
            seen,
            &format!(", start {}", n + 1),
            false,
            Examples::AS_BUILT,
        )?;
    }
    record_checks(cx, first)?;
    host_safety(cx, first)?;
    // G1: the same pages and results the second time; G2: the record before kept.
    let (one, two) = (&seens[0], &seens[1]);
    let same_pages = one.last.as_ref().map(Screen::text) == two.last.as_ref().map(Screen::text);
    cx.check(
        "G1",
        same_pages
            && one.record.result() == two.record.result()
            && two.record.result() == headless.record.result()
            && two.record.finished(),
        format!(
            "the second start's last page is {} the first's, and its result, the headless start's too, {:?}",
            if same_pages {
                "the same as"
            } else {
                "not the same as"
            },
            two.record.result().unwrap_or("none")
        ),
    )?;
    let before_log = at.folder.join("intuence-log-before.txt");
    let kept = std::fs::read(&before_log)
        .map(|bytes| Record::of(&bytes, two.record.last))
        .ok();
    cx.check(
        "G2",
        kept.as_ref().is_some_and(|r| r.finished()) && start_here_names(&at.folder, "intuence-log-before.txt"),
        match kept {
            Some(r) => format!(
                "the start before's record is kept whole as intuence-log-before.txt ({} lines), which START-HERE.txt names",
                r.lines.len()
            ),
            None => "no intuence-log-before.txt after a second start".to_owned(),
        },
    )?;
    // F3: the person's folders before and after.
    let after = host_checks::snapshot(&host_checks::places());
    let (ours, others) = host_checks::changed(before, &after, std::slice::from_ref(&cx.run.out));
    cx.check(
        "F3",
        ours.is_empty(),
        if ours.is_empty() {
            format!("nothing of ours or of QEMU's outside the results' folder; {others} other entries changed meanwhile, whose names say neither")
        } else {
            format!("outside the package's folder: {}", ours.join(", "))
        },
    )?;
    Ok(())
}

fn window_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("window")?;
    // B1 in a window, D7's first size, and F1's end from outside, at page 2.
    let mut plan = Plan::in_window();
    plan.stay = Duration::from_secs(3);
    let seen = cx.start(&at, &plan, "window-1")?;
    cx.keep(&seen, "window-1")?;
    open_files(cx, &seen, "in a window")?;
    let said_window = start::says(&seen.terminal, "It is running in its own window");
    cx.check(
        "B1, in a window",
        said_window && seen.first_page.is_some() && seen.last_page.is_some(),
        format!(
            "sh start.sh: the terminal {} that it runs in its own window; page 1 after {}, the last page {}",
            if said_window { "says" } else { "does not say" },
            secs(seen.first_page),
            page_time(seen.last_page, seen.record.finished())
        ),
    )?;
    let (outcome, words) = window::first_size(&seen.windows);
    cx.add("D7, at its first size", outcome, words)?;
    // The program in front gets the keys. How a tester's own start does there, no start of this tool shows.
    if let Some(words) = window::fronts(&seen.windows) {
        cx.note(&format!(
            "QEMU in front of the other programs, a look and not judged: {words}"
        ))?;
    }
    cx.check(
        "F1, ended from outside",
        seen.last_page.is_some() && gone(&seen) && seen.status.is_some(),
        format!(
            "asked to quit through QEMU's monitor at the last page, as closing its window does: it ended, and {}",
            left_words(&seen)
        ),
    )?;
    pages(cx, &seen, ", in a window", false, Examples::AS_BUILT)?;
    // F2: ended while it starts, by its window and by Control+C.
    let mut broken_off = 0;
    for (label, how, words) in [
        (
            "F2, its window closed",
            Ending::Quit,
            "asked to quit through QEMU's monitor",
        ),
        (
            "F2, Control+C",
            Ending::Interrupt,
            "SIGINT to the start's process group, as Control+C sends",
        ),
    ] {
        if cx.control_c_skips(label)? {
            continue;
        }
        let mut plan = Plan::in_window();
        plan.end_on_page_one = Some((10, how));
        let seen = cx.start(
            &at,
            &plan,
            &label.replace([' ', ',', '+'], "-").to_ascii_lowercase(),
        )?;
        broken_off += 1;
        let readable = seen.record.kernel().count() > 0;
        cx.check_control_c(
            label,
            seen.interrupted,
            seen.first_page.is_some() && gone(&seen) && readable,
            format!(
                "{words} while page 1 was up: {}; the record has {} lines and is readable up to there",
                left_words(&seen),
                seen.record.lines.len()
            ),
        )?;
    }
    // G3: a start after those that were broken off.
    let seen = cx.start(&at, &Plan::headless(), "g3")?;
    let result = seen.record.result().map(str::to_owned);
    let baseline = cx.baseline.clone().or_else(|| result.clone());
    cx.check(
        "G3",
        seen.record.finished() && result == baseline && gone(&seen),
        format!(
            "after {} broken off: {}",
            // F2's two starts, less one not made because Control+C reaches no start (T15).
            match broken_off {
                0 => "no start",
                1 => "one start",
                _ => "two starts",
            },
            ended_words(&seen)
        ),
    )?;
    // G4: the folder moved, started, then deleted. What this group's starts said, and their records,
    // stay where they are: they are not in the package's folder.
    let moved = cx.folder("moved")?;
    std::fs::create_dir(&moved)?;
    let folder = moved.join(
        at.folder
            .file_name()
            .ok_or_else(|| Error("no folder name".into()))?,
    );
    std::fs::rename(&at.folder, &folder)?;
    let moved_at = Unpacked {
        top: at.top.clone(),
        folder,
    };
    let seen = cx.start(&moved_at, &Plan::headless(), "g4")?;
    let started = seen.record.finished();
    std::fs::remove_dir_all(&moved)?;
    cx.check(
        "G4",
        started && !moved.exists() && gone(&seen),
        format!(
            "from the moved folder: {}; then the folder was deleted, and nothing of it is left",
            ended_words(&seen)
        ),
    )?;
    Ok(())
}

fn machine_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("machine")?;
    if cx.baseline.is_none() {
        let seen = cx.start(&at, &Plan::headless(), "baseline")?;
        cx.baseline = seen.record.result().map(str::to_owned);
    }
    let baseline = cx.baseline.clone().unwrap_or_default();
    b2(cx, &at)?;
    // B3: made-up versions, older than the page allows and newer.
    for (version, goes_on) in [("8.2.2", false), ("9.0.4", true), ("10.2.1", true)] {
        let mut plan = Plan::headless();
        plan.change = Change::Version(version.to_owned());
        plan.end_on_page_one = Some((0, Ending::Quit));
        plan.limit = Duration::from_secs(90);
        let seen = cx.start(&at, &plan, &format!("b3-{version}"))?;
        let refused = seen.command_line.is_empty() && start::says(&seen.terminal, "newer QEMU");
        let passed = if goes_on {
            seen.first_page.is_some()
        } else {
            refused && start::says(&seen.terminal, version)
        };
        cx.check(
            &format!("B3, a QEMU that says it is {version}"),
            passed,
            if seen.first_page.is_some() {
                "it went on to page 1".to_owned()
            } else {
                format!("it stopped: {}", last_words(&seen.terminal))
            },
        )?;
    }
    cx.add(
        "B3",
        Outcome::NotRun,
        "no real QEMU of the oldest version the page allows, nor today's newest, was run",
    )?;
    // B4 as user 0.
    let fake = system::temporary("id")?;
    crate::shim::install_root_id(&fake)?;
    let mut plan = Plan::headless();
    plan.path = Some(format!(
        "{}:{}",
        fake.display(),
        std::env::var("PATH").unwrap_or_default()
    ));
    plan.limit = Duration::from_secs(30);
    let seen = cx.start(&at, &plan, "b4-root")?;
    let _ = std::fs::remove_dir_all(&fake);
    cx.check(
        "B4, as user 0",
        seen.command_line.is_empty() && start::says(&seen.terminal, "ordinary user"),
        format!(
            "with a made-up user number of 0: {}",
            last_words(&seen.terminal)
        ),
    )?;
    b5(cx, &at)?;
    b6(cx, &baseline)?;
    b7(cx, &at, &baseline)?;
    d9(cx, &at)?;
    e1_e2(cx, &at)?;
    e3_e5(cx, &at)?;
    Ok(())
}

/// A part of S19, and what it showed.
type Part = (Outcome, String);

/// S19: the last start's record can't be renamed (TASKS items 425 and 454). On a Mac it is locked, then the one before it
/// is, and then a folder stands in the way. On Linux the folder alone, since a lock needs an administrator there. No
/// machine may start, and the last result may not be told as a new one. The control is Alpha 1's own start file beside the
/// same record. What the words, the judgement and the control are is in [`renamed`].
fn record_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("s19")?;
    let first = cx.start(&at, &Plan::headless(), "s19-first")?;
    let sentence = status::whole_result(&first.record);
    let last = match Finished::of(first.record_bytes(), sentence, &first.terminal) {
        Ok(last) => last,
        Err(why) => {
            let words = format!("the first start can't stand for one that finished: {why}");
            return cx.add("S19", Outcome::NotRun, words);
        }
    };
    let mut parts = Vec::new();
    #[cfg(target_os = "macos")]
    let last = s19_locks(cx, &at, last, &mut parts)?;
    if !parts.iter().any(|(it, _)| *it == Outcome::Failed) {
        s19_in_the_way(cx, &at, &last, &mut parts)?;
    }
    let (outcome, mut words) = renamed::whole(&parts);
    if cfg!(target_os = "linux") && outcome == Outcome::Passed {
        words += ". The refusal was shown by a folder in the way, and not by a lock.";
    }
    cx.add("S19", outcome, words)
}

/// (a) and (b), and that the package starts again once each lock is off. Gives the last start that finished by then. The
/// first failure ends it, and the lock that is on then takes itself off.
#[cfg(target_os = "macos")]
fn s19_locks(
    cx: &mut Context<'_>,
    at: &Unpacked,
    last: Finished,
    parts: &mut Vec<Part>,
) -> Result<Finished> {
    use crate::locked::{Lock, RowFolder, Which};
    let folder = RowFolder::of(at, &cx.run.out)?;
    for (case, which) in [
        (Case::RecordLocked, Which::Record),
        (Case::BeforeLocked, Which::Before),
    ] {
        if which == Which::Before {
            std::fs::write(
                at.folder.join(BEFORE),
                "alpha-qa put this file here, for S19.\n",
            )?;
        }
        let lock = match Lock::on(&folder, which, &cx.run.out) {
            Ok(lock) => lock,
            Err(why) => {
                parts.push((
                    Outcome::NotRun,
                    format!("{} can't be tried: {why}", case.words()),
                ));
                continue;
            }
        };
        let part = s19_refused(cx, at, case, Some(&|| lock.is_on()), &last)?;
        let failed = part.0 == Outcome::Failed;
        parts.push(part);
        if failed {
            return Ok(last);
        }
        if case == Case::RecordLocked {
            parts.push(s19_control(cx, at, case, &last)?);
        }
        if let Err(why) = lock.take_off() {
            parts.push((Outcome::Failed, why.0));
            return Ok(last);
        }
    }
    match s19_runs_again(cx, at, "s19-unlocked")? {
        Ok(now) => {
            parts.push((
                Outcome::Passed,
                "with the locks off it ran and renamed the record".into(),
            ));
            Ok(now)
        }
        Err(why) => {
            parts.push((Outcome::Failed, format!("with the locks off, {why}")));
            Ok(last)
        }
    }
}

/// (c), and that the package starts again once the folder is out of the way.
fn s19_in_the_way(
    cx: &mut Context<'_>,
    at: &Unpacked,
    last: &Finished,
    parts: &mut Vec<Part>,
) -> Result<()> {
    let (before, case) = (at.folder.join(BEFORE), Case::FolderInTheWay);
    if std::fs::symlink_metadata(&before).is_ok() {
        std::fs::rename(&before, at.top.join("s19-moved-aside.txt"))?;
    }
    let inner = before.join(RECORD);
    std::fs::create_dir_all(&inner)?;
    std::fs::write(
        inner.join("alpha-qa.txt"),
        "alpha-qa put this folder here, for S19.\n",
    )?;
    let mut part = s19_refused(cx, at, case, None, last)?;
    if part.0 == Outcome::NotRun && cfg!(target_os = "linux") {
        part.1 += ". Linux has no other answer to this row: it goes to the Founder session";
    }
    let failed = part.0 == Outcome::Failed;
    parts.push(part);
    if failed {
        return Ok(());
    }
    // Once for each computer, and on a Mac that was in (a).
    if cfg!(target_os = "linux") {
        parts.push(s19_control(cx, at, case, last)?);
    }
    std::fs::rename(&before, at.top.join("s19-folder"))?;
    parts.push(match s19_runs_again(cx, at, "s19-folder-gone")? {
        Ok(_) => (
            Outcome::Passed,
            "with the folder gone it ran and renamed the record".into(),
        ),
        Err(why) => (Outcome::Failed, format!("with the folder gone, {why}")),
    });
    Ok(())
}

/// One start that must be refused, once the tool's own rename has failed too.
fn s19_refused(
    cx: &mut Context<'_>,
    at: &Unpacked,
    case: Case,
    locked: Option<&dyn Fn() -> Result<bool>>,
    last: &Finished,
) -> Result<Part> {
    if !renamed::rename_fails(&at.folder)? {
        let words = format!("{}: the tool's own rename worked", case.words());
        return Ok((Outcome::NotRun, words));
    }
    let before = Stands::read(&at.folder)?;
    let label = match case {
        Case::RecordLocked => "s19-a",
        Case::BeforeLocked => "s19-b",
        Case::FolderInTheWay => "s19-c",
    };
    let seen = cx.start(at, &Plan::headless(), label)?;
    let (outcome, words) = renamed::judge(
        &Refusal {
            case,
            terminal: &seen.terminal,
            status: seen.status.and_then(|status| status.code()),
            machine: !seen.command_line.is_empty(),
            ran: seen.record.finished(),
            same: Stands::read(&at.folder)? == before,
            locked: locked.map(|locked| locked()).transpose()?,
        },
        last,
    );
    Ok((outcome, format!("{}: {words}", case.words())))
}

/// The control: Alpha 1's own start file, beside the record that can't be renamed. It must go on. Where it can find the
/// end of the checks in that record and the record is locked, it is made again until it tells the old result.
fn s19_control(cx: &mut Context<'_>, at: &Unpacked, case: Case, last: &Finished) -> Result<Part> {
    let can_tell = last.alpha_1_can_tell() && case == Case::RecordLocked;
    let tries = if can_tell { renamed::TRIES } else { 1 };
    let file = renamed::put_alpha_1(&at.folder)?;
    let mut told = None;
    for n in 1..=tries {
        let label = format!("s19-control-{n}");
        cx.note(&format!(
            "start {label}: Alpha 1's own start.sh --headless, beside the record"
        ))?;
        let went = start::beside(
            &at.folder,
            renamed::ALPHA_1_NAME,
            &cx.real,
            &at.top.join(format!("terminal-{label}.txt")),
            &cx.run.out,
            start::Way {
                until_the_machine: !can_tell,
                limit: Duration::from_secs(240),
            },
        )?;
        let point = renamed::point(&went.terminal, went.machine, last);
        cx.note(&format!(
            "start {label} ended: status {:?}; {point:?}",
            went.status
        ))?;
        match point {
            // Where the record isn't locked, a new start's result can have the same sentence.
            Point::ToldTheOld if can_tell => {
                told = Some(n);
                break;
            }
            Point::ToldTheOld | Point::WentOn => {}
            Point::Nothing(why) => {
                std::fs::remove_file(file)?;
                return Ok((Outcome::NotRun, format!("the control: {why}")));
            }
        }
    }
    std::fs::remove_file(file)?;
    let words = match told {
        Some(n) => format!("the control, Alpha 1's start file, told the old result as its own in try {n}"),
        None if can_tell => format!("the control went on beside the record. The old result didn't come in {tries} tries"),
        None if case == Case::RecordLocked => "the control went on beside the record and began a machine. It can't find the old result here: this package's record ends its checks with another line".to_owned(),
        None => "the control went on beside the record and began a machine".to_owned(),
    };
    Ok((Outcome::Passed, words))
}

/// A whole start with nothing in its way: it must end with a result of its own, and the record that was there must be the
/// one before it now, byte for byte. Gives it as the last start that finished, or what was wrong.
fn s19_runs_again(
    cx: &mut Context<'_>,
    at: &Unpacked,
    label: &str,
) -> Result<std::result::Result<Finished, String>> {
    let record = std::fs::read(at.folder.join(RECORD))?;
    let seen = cx.start(at, &Plan::headless(), label)?;
    let sentence = status::whole_result(&seen.record);
    Ok(Finished::of(seen.record_bytes(), sentence, &seen.terminal)
        .map_err(|why| format!("the start didn't finish: {why}"))
        .and_then(|now| {
            if std::fs::read(at.folder.join(BEFORE)).is_ok_and(|kept| kept == record) {
                Ok(now)
            } else {
                Err("the record that was there isn't the one before now".to_owned())
            }
        }))
}

fn b2(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    let listed = ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"];
    if cfg!(target_os = "macos") {
        let prefix = cx
            .real
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let mut profile = format!(
            "(version 1)(allow default)(deny file-read* (subpath \"{}\"))",
            prefix.display()
        );
        for folder in listed {
            profile.push_str(&format!(
                "(deny file-read* (literal \"{folder}/qemu-system-x86_64\"))"
            ));
        }
        let mut plan = Plan::headless();
        plan.stand_in = false;
        plan.path = Some("/usr/bin:/bin:/usr/sbin:/sbin".to_owned());
        plan.sandbox = Some(profile);
        plan.limit = Duration::from_secs(30);
        let seen = cx.start(at, &plan, "b2-no-qemu")?;
        let plain = start::says(&seen.terminal, "no qemu-system-x86_64")
            && !seen.status.is_some_and(|s| s.success());
        cx.check(
            "B2, without QEMU",
            plain,
            format!("one message: {}", last_words(&seen.terminal)),
        )?;
    } else {
        cx.add(
            "B2, without QEMU",
            Outcome::NotRun,
            "QEMU is hidden from the start only on macOS, with sandbox-exec",
        )?;
    }
    let others = ["/usr/share/qemu/firmware", "/etc/qemu/firmware"];
    let home_firmware =
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/qemu/firmware"));
    if others.iter().any(|f| Path::new(f).exists()) || home_firmware.is_some_and(|f| f.exists()) {
        cx.add(
            "B2, without its firmware",
            Outcome::NotRun,
            "this computer has firmware lists where the start file also looks",
        )?;
    } else {
        let mut plan = Plan::headless();
        plan.firmware = false;
        plan.limit = Duration::from_secs(30);
        let seen = cx.start(at, &plan, "b2-no-firmware")?;
        let plain = start::says(&seen.terminal, "UEFI firmware") && seen.command_line.is_empty();
        cx.check(
            "B2, without its firmware",
            plain,
            format!("one message: {}", last_words(&seen.terminal)),
        )?;
    }
    Ok(())
}

fn b5(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    let manifest = at.folder.join("MANIFEST.txt");
    let original = std::fs::read_to_string(&manifest)?;
    let listed: Vec<String> = original
        .lines()
        .filter_map(|l| {
            let (hash, name) = l.split_once("  ")?;
            (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| name.to_owned())
        })
        .collect();
    let mut plan = Plan::headless();
    plan.limit = Duration::from_secs(60);
    let mut refused = 0;
    let mut problems = Vec::new();
    for name in listed.iter().map(String::as_str).chain(["MANIFEST.txt"]) {
        let file = at.folder.join(name);
        let bytes = std::fs::read(&file)?;
        let mut changed = bytes.clone();
        // One bit, in the middle of the file; in MANIFEST.txt, in its first checksum.
        let at_byte = if name == "MANIFEST.txt" {
            let Some(at) = manifest_flip(&original) else {
                problems.push("MANIFEST.txt: it has no checksum line to change".to_owned());
                continue;
            };
            at
        } else {
            bytes.len() / 2
        };
        if name == "MANIFEST.txt" {
            // Another hex digit, so the line still reads as a checksum.
            changed[at_byte] = if changed[at_byte] == b'0' { b'1' } else { b'0' };
        } else {
            changed[at_byte] ^= 1;
        }
        std::fs::write(&file, &changed)?;
        let seen = cx.start(at, &plan, &format!("b5-{}", name.replace('/', "-")))?;
        std::fs::write(&file, &bytes)?;
        let named = name == "MANIFEST.txt" || start::says(&seen.terminal, name);
        if seen.command_line.is_empty() && start::says(&seen.terminal, "damaged") && named {
            refused += 1;
        } else {
            problems.push(format!("{name}: {}", last_words(&seen.terminal)));
        }
    }
    // The kernel taken away.
    let kernel = at.folder.join("boot/EFI/INTUENCE/KERNEL.VNBF");
    let bytes = std::fs::read(&kernel)?;
    std::fs::remove_file(&kernel)?;
    let seen = cx.start(at, &plan, "b5-no-kernel")?;
    std::fs::write(&kernel, &bytes)?;
    if !(seen.command_line.is_empty() && start::says(&seen.terminal, "KERNEL.VNBF")) {
        problems.push(format!(
            "the kernel taken away: {}",
            last_words(&seen.terminal)
        ));
    }
    let total = listed.len() + 1;
    cx.check(
        "B5",
        problems.is_empty(),
        if problems.is_empty() {
            format!("one bit changed in each of the {total} files in turn, and the kernel taken away: each time the start stopped, named what was damaged or missing, and started nothing ({refused} of {total})")
        } else {
            problems.join("; ")
        },
    )?;
    // A changed kernel with its own number in the manifest: the loader must refuse it.
    let old_hash = system::sha256(&kernel)?;
    let mut changed = bytes.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 1;
    std::fs::write(&kernel, &changed)?;
    let new_hash = system::sha256(&kernel)?;
    std::fs::write(&manifest, original.replace(&old_hash, &new_hash))?;
    let mut plan = Plan::headless();
    plan.limit = Duration::from_secs(90);
    let seen = cx.start(at, &plan, "b5-kernel-in-manifest")?;
    std::fs::write(&kernel, &bytes)?;
    std::fs::write(&manifest, &original)?;
    let loader_said = seen
        .record
        .lines
        .iter()
        .any(|l| l.starts_with(record::LOADER));
    let kernel_ran = seen.record.kernel().next().is_some();
    cx.check(
        "B5, a changed kernel with its number in the manifest",
        loader_said && !kernel_ran && seen.first_page.is_none(),
        format!(
            "the loader {}; the last lines of the record: {}",
            if kernel_ran {
                "let the kernel run"
            } else {
                "did not let the kernel run"
            },
            last_words(&seen.record.text())
        ),
    )?;
    Ok(())
}

fn b6(cx: &mut Context<'_>, baseline: &str) -> Result<()> {
    let (one, two) = (cx.unpacked("b6-a")?, cx.unpacked("b6-b")?);
    let plan = Plan::headless();
    let out = cx.run.out.clone();
    let (real, letters) = (cx.real.clone(), &cx.letters);
    let (a, b) = std::thread::scope(|s| {
        let first = s.spawn(|| {
            start::start(
                &one.folder,
                &plan,
                &real,
                letters,
                &one.top.join("terminal-b6-a.txt"),
                &out,
            )
        });
        let second = start::start(
            &two.folder,
            &plan,
            &real,
            letters,
            &two.top.join("terminal-b6-b.txt"),
            &out,
        );
        (
            first
                .join()
                .unwrap_or_else(|_| error("the first start's thread failed")),
            second,
        )
    });
    let (a, b) = (a?, b?);
    cx.hold("b6-a", &plan, &a)?;
    cx.hold("b6-b", &plan, &b)?;
    let both = [&a, &b]
        .iter()
        .all(|s| s.record.finished() && s.record.result() == Some(baseline) && gone(s));
    cx.check(
        "B6, from two folders at once",
        both,
        format!("both ended: {}; {}", ended_words(&a), ended_words(&b)),
    )?;
    // A second start from one folder, while the first runs.
    let (real, letters) = (cx.real.clone(), &cx.letters);
    let process = one.folder.join("run/process");
    let _ = std::fs::remove_file(&process);
    let (a, b) = std::thread::scope(|s| {
        let first = s.spawn(|| {
            start::start(
                &one.folder,
                &plan,
                &real,
                letters,
                &one.top.join("terminal-b6-again.txt"),
                &out,
            )
        });
        let until = std::time::Instant::now() + Duration::from_secs(30);
        while !process.exists() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(Duration::from_secs(2));
        let mut second_plan = plan.clone();
        second_plan.limit = Duration::from_secs(30);
        let second = start::start(
            &one.folder,
            &second_plan,
            &real,
            letters,
            &one.top.join("terminal-b6-second.txt"),
            &out,
        );
        (
            first
                .join()
                .unwrap_or_else(|_| error("the first start's thread failed")),
            second,
        )
    });
    let (a, b) = (a?, b?);
    cx.hold("b6-again", &plan, &a)?;
    cx.hold("b6-second", &plan, &b)?;
    let (outcome, seen) = b6_row(
        &b.terminal,
        !b.command_line.is_empty(),
        a.start_sh,
        a.qemu,
        a.record.finished(),
    );
    let outcome = if gone(&a) { outcome } else { Outcome::Failed };
    cx.add(
        "B6, twice from one folder",
        outcome,
        format!("{seen}: {}", ended_words(&a)),
    )?;
    Ok(())
}

fn b7(cx: &mut Context<'_>, at: &Unpacked, baseline: &str) -> Result<()> {
    if !cfg!(target_os = "macos") {
        return cx.add(
            "B7",
            Outcome::NotRun,
            "the start's own network is taken away only on macOS, with sandbox-exec",
        );
    }
    let mut plan = Plan::headless();
    plan.sandbox = Some(
        "(version 1)(allow default)(deny network-outbound (remote ip))(deny network-inbound (local ip))(deny network-bind (local ip))"
            .to_owned(),
    );
    let seen = cx.start(at, &plan, "b7")?;
    cx.check(
        "B7",
        seen.record.finished() && seen.record.result() == Some(baseline) && gone(&seen),
        format!(
            "with no network allowed to the start's own processes (the computer's settings untouched): {}; the last page {}",
            ended_words(&seen),
            page_time(seen.last_page, seen.record.finished())
        ),
    )
}

fn d9(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    // Up to the start file's own 1280 by 800, the pages at the largest whole size that fits.
    // Smaller than 640 by 400, and larger than 1280 by 800, today's screen of lines: a published
    // limit (the screens' page and `QA.md`'s D9, as the Founder session decided on 2026-12-11).
    for (w, h) in [(640, 360), (640, 480), (800, 600), (1920, 1080)] {
        let larger = w > 1280 || h > 800;
        let small = w < 640 || h < 400 || larger;
        // A screen with no pages: its start ends by itself once the record is finished.
        let mut plan = if small {
            Plan::headless()
        } else {
            Plan::off_screen()
        };
        plan.change = Change::Screen(w, h);
        let seen = cx.start(at, &plan, &format!("d9-{w}x{h}"))?;
        let test = format!("D9, {w} by {h}");
        let size = seen.screen_size;
        if size.is_some_and(|(sw, sh)| (sw, sh) != (w as usize, h as usize)) {
            let (sw, sh) = size.unwrap_or_default();
            cx.add(
                &test,
                Outcome::NotRun,
                format!("the firmware gave a screen of {sw} by {sh}, not the one asked for"),
            )?;
            continue;
        }
        if small {
            let lines = seen
                .final_screen
                .as_ref()
                .map(|s| s.rows.iter().filter(|r| !r.is_empty()).count());
            let (outcome, words) =
                d9_small(lines, seen.first_page.is_some(), seen.record.lines.len());
            cx.add(&test, outcome, words)?;
            if larger {
                // TASKS item 264: there the kernel's lines are the screen, and the record's
                // failure rows under the result say why it is what it is. Read in the record.
                let reason = seen.record.reason();
                cx.check(
                    &format!("{test}, the result's reason"),
                    reason.is_ok(),
                    format!(
                        "in the record: {}",
                        match reason {
                            Ok(words) | Err(words) => words,
                        }
                    ),
                )?;
            }
        } else {
            let pages = seen.first.is_some() && seen.last.is_some();
            let scale = seen.last.as_ref().map_or(0, |s| s.scale);
            let fits = (w / 640).min(h / 400) as usize;
            let first_ok = seen
                .first
                .as_ref()
                .is_some_and(|s| cx.screens.check_first(&s.rows).is_ok());
            let last_ok = seen
                .last
                .as_ref()
                .is_some_and(|s| cx.screens.check_last(&s.rows).is_ok());
            cx.check(
                &test,
                pages && scale == fits && first_ok && last_ok,
                if pages {
                    format!("both pages from the top left at {scale} times the font's size (the largest that fits is {fits}); page 1 {}, the last page {}", ok_words(first_ok), ok_words(last_ok))
                } else {
                    format!("no pages: {}", describe_end(&seen))
                },
            )?;
        }
    }
    Ok(())
}

fn e1_e2(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    // E1: no disk, then a blank disk without our mark.
    let mut plan = Plan::off_screen();
    plan.change = Change::Without("nvme,".to_owned());
    let seen = cx.start(at, &plan, "e1-no-disk")?;
    status_row(
        cx,
        "E1, no disk",
        &seen,
        "Disk",
        "Not tested. No disk of a kind it knows was found.",
        "disk",
    )?;
    let disk = cx.folder("e1-blank-disk.img")?;
    let size = std::fs::metadata(at.folder.join("test-disk.img"))?.len();
    std::fs::File::create(&disk)?.set_len(size)?;
    let mut plan = Plan::off_screen();
    plan.change = Change::Disk(disk.clone());
    let seen = cx.start(at, &plan, "e1-blank-disk")?;
    status_row(
        cx,
        "E1, a blank disk",
        &seen,
        "Disk",
        "Read only. It is not a prepared test disk, so nothing was written.",
        "disk",
    )?;
    let blank = std::fs::read(&disk)?.iter().all(|&b| b == 0);
    cx.check(
        "E1, the blank disk afterwards",
        blank,
        if blank {
            "still blank, byte for byte"
        } else {
            "a byte was written to it"
        },
    )?;
    std::fs::remove_file(&disk)?;
    // E2: no network card.
    let mut plan = Plan::off_screen();
    plan.change = Change::Without("virtio-net-pci".to_owned());
    let seen = cx.start(at, &plan, "e2-no-card")?;
    status_row(
        cx,
        "E2",
        &seen,
        "Network",
        "Not tested. No network card of a kind it knows was found.",
        "network",
    )?;
    let (passed, words) = none_failed_for_it(&seen.record);
    cx.check("E2, no check failed for it", passed, words)?;
    Ok(())
}

/// E2's second row: no check failed for want of a network card. The verdict has to say so. Without one that
/// reads, there is no list of failures to be empty (TASKS item 474).
fn none_failed_for_it(record: &Record) -> (bool, String) {
    let Some(verdict) = record.verdict() else {
        return (
            false,
            "the record has no verdict that reads, so it says nothing of failures".to_owned(),
        );
    };
    let failed = verdict.failed;
    (
        failed.iter().all(|f| f.starts_with("speculation controls")),
        format!(
            "failed: {}",
            if failed.is_empty() {
                "none".to_owned()
            } else {
                failed.join(", ")
            }
        ),
    )
}

fn e3_e5(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    for (test, cpu) in [("E3", "Westmere"), ("E3, an older processor", "qemu64")] {
        let mut plan = Plan::headless();
        plan.change = Change::Cpu(cpu.to_owned());
        plan.limit = Duration::from_secs(60);
        // Since TASKS item 22 the loader refuses, and the start ends by itself. One that has not
        // ended at the limit is ended by Control+C, as a tester would (TASKS item 375).
        plan.at_limit = Some(Ending::Interrupt);
        let seen = cx.start(at, &plan, &format!("e3-{cpu}"))?;
        let banners = seen
            .record
            .lines
            .iter()
            .filter(|l| l.contains("UEFI loader (build"))
            .count();
        let says = seen
            .record
            .lines
            .iter()
            .any(|l| l.starts_with(record::LOADER) && l.contains("missing"));
        cx.check(
            test,
            banners == 1 && says && seen.record.kernel().next().is_none(),
            format!(
                "with -cpu {cpu}: {}{}",
                describe_end(&seen),
                if seen.timed_out {
                    format!(
                        "; ended by Control+C's signal, the terminal then said {:?}",
                        last_words(&seen.terminal)
                    )
                } else {
                    String::new()
                }
            ),
        )?;
    }
    let mut plan = Plan::headless();
    plan.change = Change::Cpu("max,smap=off".to_owned());
    plan.limit = E4_LIMIT;
    let seen = cx.start(at, &plan, "e4")?;
    let on_screen = seen
        .final_screen
        .as_ref()
        .is_some_and(|s| s.text().contains("SMAP"));
    let calm = seen
        .final_screen
        .as_ref()
        .is_some_and(|s| screens::kind(&s.rows) == screens::Kind::First);
    cx.check(
        "E4",
        on_screen && !calm && seen.record.kernel().any(|l| l.contains("SMAP")),
        format!(
            "without SMAP: {}; {}; the terminal's last words, quoted and not judged: {:?}",
            describe_end(&seen),
            if seen.timed_out {
                format!(
                    "it was still running at its limit of {} s",
                    E4_LIMIT.as_secs()
                )
            } else {
                format!(
                    "it ended by itself, with status {}",
                    seen.status
                        .and_then(|s| s.code())
                        .map_or("unknown".to_owned(), |c| c.to_string())
                )
            },
            last_words(&seen.terminal)
        ),
    )?;
    e5(cx, at)
}

/// E5: too little memory. Each size is started with the memory changed behind the start file's back, and with the number
/// changed in the start file itself. Each start is judged by the place where it ended ([`memory`]), and each of the four
/// places has a row of its own (TASKS item 476).
fn e5(cx: &mut Context<'_>, at: &Unpacked) -> Result<()> {
    let mut reached = Vec::new();
    for mib in memory::SIZES {
        for (way, plan) in e5_plans(mib) {
            let short = if plan.options.is_empty() {
                "window"
            } else {
                "headless"
            };
            let label = format!("e5-{mib}-{short}");
            let seen = cx.start(at, &plan, &label)?;
            cx.keep_the_end(&seen, &label)?;
            let test = format!("E5, {mib} MiB, {way}");
            e5_row(cx, &test, &plan, None, &seen, &mut reached)?;
        }
        // In a folder of its own, since the file is no longer the package's.
        let label = format!("e5-{mib}-in-file");
        let own = cx.unpacked(&label)?;
        memory::give_less(&own.folder, mib)?;
        cx.note(&format!(
            "start {label}: start.sh gives {mib} MiB there, and the manifest has its new checksum"
        ))?;
        let plan = e5_headless();
        let seen = cx.start(&own, &plan, &label)?;
        cx.keep_the_end(&seen, &label)?;
        let test = format!("E5, {mib} MiB, in the start file");
        e5_row(cx, &test, &plan, Some(mib), &seen, &mut reached)?;
    }
    for place in Place::ALL {
        let test = format!("E5, a start that ends {}", place.words());
        let so: Vec<&str> = reached
            .iter()
            .filter(|(ended, _)| *ended == place)
            .map(|(_, start)| start.as_str())
            .collect();
        if so.is_empty() {
            let why = format!("none of the sizes {:?} ended there", memory::SIZES);
            cx.add(&test, Outcome::NotRun, why)?;
        } else {
            cx.check(&test, true, format!("so ended: {}", so.join("; ")))?;
        }
    }
    Ok(())
}

/// The row of one start of E5's. `changed` is the number in the start file, if that was changed. The place goes into
/// `reached`, whatever the terminal said, since the record alone decides it.
fn e5_row(
    cx: &mut Context<'_>,
    test: &str,
    plan: &Plan,
    changed: Option<u32>,
    seen: &Seen,
    reached: &mut Vec<(Place, String)>,
) -> Result<()> {
    let (place, mut wrong) = match memory::ended_at(&seen.record) {
        Ok(ended) => {
            reached.push((ended.place, test.to_owned()));
            (ended.place.words(), ended.wrong(&seen.terminal, changed))
        }
        Err(why) => ("at no place that counts", vec![why]),
    };
    // Without a window the start file ends each of them itself. A window stays until somebody closes it.
    if seen.timed_out && !plan.options.is_empty() {
        wrong.push("it was still running at its limit".to_owned());
    }
    let screen = seen.final_screen.as_ref().map(|s| s.text());
    // Judged in every run, also in one where Control+C reaches no start: none of them may need it.
    cx.check(
        test,
        wrong.is_empty(),
        format!(
            "it ended {place}{}; {}; the screen at the end {}; its last words {:?}",
            if seen.timed_out {
                ", and at its limit it was ended as a person ends it"
            } else {
                ""
            },
            if wrong.is_empty() {
                "the terminal has that place's words, and what to do next".to_owned()
            } else {
                wrong.join("; ")
            },
            match screen {
                None => "was never read",
                Some(text) if text.to_ascii_lowercase().contains("too little memory") =>
                    "names the memory",
                Some(_) => "does not name the memory",
            },
            last_words(&seen.terminal)
        ),
    )
}

/// K8 (TASKS item 444). This tool ends none of the five before its limit, so that each shows whether it ends by itself.
fn no_window_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("no-window")?;
    let mut plan = Plan::headless();
    plan.stay = plan.limit;
    let mut starts = Vec::new();
    for number in 1..=no_window::STARTS {
        let seen = cx.start(&at, &plan, &format!("k8-{number}"))?;
        starts.push(no_window::One {
            by_itself: !(seen.timed_out || seen.asked_to_end || seen.ended_by_tool),
            status: seen.status.and_then(|status| status.code()),
            record: seen.record,
            terminal: seen.terminal,
        });
    }
    let (outcome, words) = no_window::judge(&starts);
    cx.add("K8, five starts without a window", outcome, words)?;
    for (part, why) in [
        (
            "written records",
            "no start of this tool gives the start file a written record yet",
        ),
        (
            "without the program's file",
            "it needs a package built without that file",
        ),
    ] {
        cx.add(&format!("K8, {part}"), Outcome::NotRun, why)?;
    }
    Ok(())
}

fn long_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("long")?;
    let mut plan = Plan::off_screen();
    plan.stay = Duration::from_secs(600);
    plan.limit = Duration::from_secs(900);
    let seen = cx.start(&at, &plan, "d6")?;
    cx.check(
        "D6",
        seen.watched >= Duration::from_secs(600) && seen.changed.is_none() && !seen.timed_out,
        format!(
            "the last page watched for {:.0} s, QEMU with no window on this screen: {}",
            seen.watched.as_secs_f64(),
            seen.changed
                .clone()
                .unwrap_or_else(|| "it did not change, and the record did not grow".to_owned())
        ),
    )
}

/// The row of J9 that this tool times.
const J9: &str = "J9, a second Esc right after the first";
/// J9's start among J10's rows.
const J9_START: &str = "J9's three Esc";

/// J9 and J10 (TASKS item 425). First comes a start in which nobody types. If the program can't be reached
/// there, no other start is made, and every row is not run with the reason.
fn typing_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("typing-nobody")?;
    let (mut words, there) = Words::of(Look::at(&at.folder));
    if !there.is_empty() {
        cx.note(&format!(
            "not typed, since the package has a part of them: words {there:?} of the list"
        ))?;
    }
    let quiet = typed_plan(Some(Typed::quiet(LINES)));
    let (nobody, seen) = start_and_type(cx, &at, quiet, "typing-nobody")?;
    words.after(seen.record_bytes().to_vec());
    if let Some(stop) = &nobody.stop {
        let why = format!("a start in which nobody types came no further: {stop}");
        cx.add(J9, Outcome::NotRun, why.clone())?;
        for way_out in WayOut::ALL {
            let test = format!("J10, {}", way_out.name());
            cx.add(&test, Outcome::NotRun, why.clone())?;
        }
        return cx.add("J10", Outcome::NotRun, why);
    }

    let mut rows = Vec::new();
    for way_out in WayOut::ALL {
        let (outcome, seen) = if way_out.is_the_packages_own() {
            let label = format!("typing-{}", way_out.name().replace(' ', "-"));
            let typed = |word: &Word| Typed::word(LINES, word, way_out);
            // In one way out the word is made up for the start, as QA's list says.
            let made_up = way_out == WayOut::Window;
            let first = word_start(cx, &mut words, &label, way_out, made_up, typed)?;
            typed_start::j10(first.one, || {
                let label = format!("{label}-again");
                Ok(word_start(cx, &mut words, &label, way_out, false, typed)?.one)
            })?
        } else {
            let why = "it needs a file built for it (K4, K5)";
            (Outcome::NotRun, why.to_owned())
        };
        cx.add(&format!("J10, {}", way_out.name()), outcome, seen)?;
        rows.push((way_out.name(), outcome));
    }

    let typed = |word: &Word| Typed::second_esc(LINES, word);
    let mut j9 = |cx: &mut Context<'_>, label: &str| {
        word_start(cx, &mut words, label, WayOut::Esc, false, typed)
    };
    let first = j9(cx, "typing-second-esc")?;
    let (outcome, seen) = typed_start::second_esc(&first.sent, first.stop.as_ref());
    cx.add(J9, outcome, seen)?;
    let (outcome, seen) =
        typed_start::j10(first.one, || Ok(j9(cx, "typing-second-esc-again")?.one))?;
    cx.add(&format!("J10, {J9_START}"), outcome, seen)?;
    rows.push((J9_START, outcome));

    let (outcome, seen) = typed_start::whole(&rows);
    cx.add("J10", outcome, seen)
}

/// What the results need of one start in which a word was typed.
struct WordStart {
    sent: Vec<Sent>,
    stop: Option<Stop>,
    one: std::result::Result<One, String>,
}

/// Unpacks the package into a new folder, starts it, and types a word there as `typed` says: the next one of
/// the list, or one that is `made_up`.
fn word_start(
    cx: &mut Context<'_>,
    words: &mut Words,
    label: &str,
    way_out: WayOut,
    made_up: bool,
    typed: impl FnOnce(&Word) -> Result<Typed>,
) -> Result<WordStart> {
    let at = cx.unpacked(label)?;
    let package = Look::at(&at.folder);
    let word = if made_up {
        words.made_up(&mut std::fs::File::open("/dev/urandom")?)?
    } else {
        words.of_the_list()?
    };
    let (gave, seen) = start_and_type(cx, &at, typed_plan(Some(typed(&word)?)), label)?;
    words.after(seen.record_bytes().to_vec());
    let page = match gave.page_with_the_word() {
        None => None,
        Some(_) => {
            let file = page_file(&at, label, 2);
            Some(if made_up {
                Page::ToRead(file.file_name().unwrap_or_default().display().to_string())
            } else {
                Page::Hash(system::sha256(&file)?)
            })
        }
    };
    let made = Made {
        package,
        options: typed_plan(None).options,
        way_out,
    };
    Ok(WordStart {
        sent: gave.typist.sent().to_vec(),
        stop: gave.stop.clone(),
        one: gave.judged(word, page, KEPT, made, seen.printed),
    })
}

/// A start in which this tool types: with QEMU's window kept off the screen, since a start without a window
/// ends at its last page.
fn typed_plan(typed: Option<Typed>) -> Plan {
    Plan {
        limit: Duration::from_secs(360),
        typed,
        ..Plan::off_screen()
    }
}

/// Starts the package in `at` and types there what `plan` says. The key log and each page that stood are kept beside the
/// package's folder. **Both show what was typed,** so nothing of them goes into the results.
fn start_and_type(
    cx: &mut Context<'_>,
    at: &Unpacked,
    plan: Plan,
    label: &str,
) -> Result<(Gave, Seen)> {
    let mut seen = cx.start(at, &plan, label)?;
    let gave = seen
        .typed
        .take()
        .ok_or_else(|| Error("a typed start gave no steps".into()))?;
    let log = at.top.join(format!("keys-{label}.txt"));
    gave.typist.write_log(&log, &at.folder)?;
    for (number, page) in (1..).zip(&gave.pages) {
        std::fs::write(page_file(at, label, number), page.to_ppm())?;
    }
    Ok((gave, seen))
}

/// Where the page of this number is kept, counted from 1 in the order in which they stood.
fn page_file(at: &Unpacked, label: &str, number: usize) -> PathBuf {
    at.top.join(format!("page-{label}-{number}.ppm"))
}

fn faults_group(cx: &mut Context<'_>) -> Result<()> {
    let names: Vec<String> = cx
        .run
        .plant
        .as_deref()
        .unwrap_or("")
        .split(',')
        .map(str::to_owned)
        .collect();
    for name in &names {
        plant::find(name)?;
    }
    let at = cx.unpacked("faults")?;
    let label = names.join("+");
    let has = |n: &str| names.iter().any(|m| m == n);
    if has("never-ending") {
        let mut plan = Plan::headless();
        plan.stall = Some((Duration::from_secs(60), Ending::Interrupt));
        plan.limit = Duration::from_secs(300);
        let seen = cx.start(&at, &plan, &label)?;
        let leave = seen.first.as_ref().is_some_and(|s| {
            s.text()
                .contains("To leave at any time, close this window.")
        });
        cx.check_control_c(
            "E11",
            seen.interrupted,
            seen.first.is_some() && leave && gone(&seen) && seen.last_page.is_none(),
            format!(
                "the dots stopped for 60 s; page 1 still says how to leave; Control+C ended it, and {}",
                left_words(&seen)
            ),
        )?;
        // TASKS item 264's begin line: the rasterizer's check begins alone, so its line names it
        // alone, and a check that never ends is the last the record names.
        let begun = seen.record.last_begun();
        cx.check(
            "E11, the record",
            begun.as_deref() == Some(&["rasterizer"][..]),
            match begun {
                Some(names) => format!(
                    "the record's last begin line, of {}, names {:?}",
                    seen.record.begin_lines(),
                    names.join(crate::record::BEGINS_BETWEEN)
                ),
                None => "the record has no begin line".to_owned(),
            },
        )?;
        return Ok(());
    }
    if has(SCREEN) && !k12_file(cx, &at)? {
        return cx.add(
            K12,
            Outcome::NotRun,
            "its file isn't shown to be the tested one but for the loader, so nothing was started",
        );
    }
    // A screen with no pages: its start ends by itself once the record is finished.
    let mut plan = if has("small-screen") {
        Plan::headless()
    } else {
        Plan::off_screen()
    };
    plan.limit = Duration::from_secs(180);
    plan.part = has("small-screen") || has("page-screen") || has(SCREEN);
    let seen = cx.start(&at, &plan, &label)?;
    cx.keep(&seen, &format!("faults-{label}"))?;
    if has("small-screen") {
        cx.keep_the_end(&seen, &format!("faults-{label}"))?;
        let page = seen.first_page.is_some() || seen.last_page.is_some();
        let shown = lines_shown(seen.final_screen.as_ref(), page, &seen.record);
        let (outcome, words) = d9_built((640, 360), seen.screen_size, &seen.record, shown);
        return cx.add("D9, a built file, 640 by 360", outcome, words);
    }
    if has("panic-starting") || has("panic-page-two") {
        let panic = seen.record.panic().len();
        let shown = seen
            .final_screen
            .as_ref()
            .is_some_and(|s| s.text().contains("panic"));
        let page = seen.final_screen.as_ref().map(|s| screens::kind(&s.rows));
        let when_ok = if has("panic-page-two") {
            panicked_on_page_two(seen.last_page.is_some(), &seen.record)
        } else {
            seen.last_page.is_none()
        };
        cx.check(
            &format!("E7, {label}"),
            panic > 0 && shown && page == Some(screens::Kind::Other) && when_ok,
            format!(
                "the record has {panic} lines from the panic's first; the screen at the end: {}",
                describe_end(&seen)
            ),
        )?;
        return Ok(());
    }
    pages(
        cx,
        &seen,
        &format!(", {label}"),
        false,
        Examples::planted(&names),
    )?;
    if has("page-screen") {
        let at_own_size = |page: &Option<Screen>, reads: &dyn Fn(&[String]) -> bool| {
            page.as_ref()
                .is_some_and(|s| s.scale == 1 && reads(&s.rows))
        };
        let first = at_own_size(&seen.first, &|rows| cx.screens.check_first(rows).is_ok());
        let last = at_own_size(&seen.last, &|rows| cx.screens.check_last(rows).is_ok());
        let shown = (
            if first && last {
                Outcome::Passed
            } else {
                Outcome::Failed
            },
            format!(
                "from the top left corner, at the font's own size: page 1 {}, the last page {}",
                ok_words(first),
                ok_words(last)
            ),
        );
        let (outcome, words) = d9_built((640, 400), seen.screen_size, &seen.record, shown);
        return cx.add("D9, a built file, 640 by 400, the control", outcome, words);
    }
    if has(SCREEN) {
        let (outcome, words) = k12_start(cx)?;
        return cx.add(K12, outcome, words);
    }
    for (name, mark) in [("last-mark-fails", 'X'), ("last-mark-open", '?')] {
        if has(name) {
            let rows = seen.first.as_ref().map(|s| s.rows.as_slice());
            let (outcome, mut words) = last_mark(rows, seen.full, seen.slowest, &seen.record, mark);
            if seen.full.is_some() {
                let times = seen.page_one_went;
                words += &format!(
                    "; page 1 was seen to go {times} time(s), and the time is the last one's"
                );
            }
            return cx.add(&format!("D4, page 1's last mark, {name}"), outcome, words);
        }
    }
    let Some(last) = seen
        .last
        .as_ref()
        .and_then(|s| cx.screens.check_last(&s.rows).ok())
    else {
        return cx.add(
            &format!("E6, {label}"),
            Outcome::Failed,
            "no last page that reads",
        );
    };
    let failed = seen.record.verdict().map(|v| v.failed).unwrap_or_default();
    let row = |name: &str| {
        last.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
            .unwrap_or_default()
    };
    let (test, passed, words) = if has("fail-seven") {
        let sixth = last
            .failures
            .get(5)
            .map(|f| f.0.clone())
            .unwrap_or_default();
        (
            "E6, seven failures",
            last.failures.len() == 6
                && sixth.starts_with("And ")
                && row("Isolation").starts_with("FAILED.")
                && row("Messages").starts_with("FAILED."),
            format!(
                "{} failure rows, the sixth {sixth:?}; Isolation {:?}; Messages {:?}",
                last.failures.len(),
                row("Isolation"),
                row("Messages")
            ),
        )
    } else if has("fail-isolation") || has("fail-messages") {
        let name = if has("fail-isolation") {
            "Isolation"
        } else {
            "Messages"
        };
        (
            "E6, an example's check",
            row(name).starts_with("FAILED."),
            format!("{name}: {:?}", row(name)),
        )
    } else if has("fail-one") {
        let xs = seen
            .first
            .as_ref()
            .and_then(|s| cx.screens.check_first(&s.rows).ok())
            .map_or(0, |m| m.xs);
        (
            "E6, one failure",
            last.failures
                .iter()
                .any(|f| f.0.starts_with("FAILED: rasterizer"))
                && xs >= 1,
            format!(
                "{} X on page 1; the failure rows: {:?}",
                xs,
                last.failures
                    .iter()
                    .map(|f| f.0.as_str())
                    .collect::<Vec<_>>()
            ),
        )
    } else {
        (
            "D3, another case",
            true,
            format!(
                "the result {:?}; failed in the record: {}",
                last.result,
                failed.join(", ")
            ),
        )
    };
    cx.check(&format!("{test}, {label}"), passed, words)
}

/// The row on the typing program's page at 640 by 400 (owner item 663).
const K12: &str = "K12, a built file, 640 by 400";
/// The SHA-256 of the patch whose lines the plant `loader-screen` has.
const K12_PATCH: &str = "6c46cb0b21d9a6b5339b864978e44f8d5151c665d912839d95ddd8d17492fc9e";

/// Row K12's file: whether the package in `at` is the tested one in all but the loader. Without that no start of it
/// says anything of the tested file, so the row is "not run", and this gives `false`.
fn k12_file(cx: &mut Context<'_>, at: &Unpacked) -> Result<bool> {
    let (tested, unchanged) = cx
        .run
        .beside
        .clone()
        .ok_or_else(|| Error(format!("{SCREEN} needs --tested and --unchanged")))?;
    let mut others = Vec::new();
    for (zip, name) in [(&tested, "tested"), (&unchanged, "unchanged")] {
        let there = start::unpack(zip, &cx.folder(name)?)?;
        others.push((same_files::files(&there.folder)?, system::sha256(zip)?));
    }
    let judged = same_files::judge(&others[0].0, &same_files::files(&at.folder)?, &others[1].0);
    let (outcome, words) = k12_compared(judged, &others[0].1, &others[1].1);
    cx.add("K12, its file", outcome, words)?;
    Ok(outcome == Outcome::Passed)
}

/// What the row on K12's file says of the comparison, with the SHA-256 of the two packages beside the built one.
fn k12_compared(
    judged: std::result::Result<String, String>,
    tested: &str,
    unchanged: &str,
) -> (Outcome, String) {
    let packages = format!(
        "The tested package's SHA-256 is {tested}, and that of the copy with nothing planted {unchanged}"
    );
    match judged {
        Ok(words) => (
            Outcome::Passed,
            format!(
                "{words}. {packages}. The plant {SCREEN} has the lines of the patch with the SHA-256 {K12_PATCH}"
            ),
        ),
        Err(why) => (Outcome::NotRun, format!("{why}. {packages}")),
    }
}

/// Row K12 on its file: a start of its own, in which numbered lines are typed until the page says that there is more
/// above ([`typed_field`]).
fn k12_start(cx: &mut Context<'_>) -> Result<(Outcome, String)> {
    let label = "k12-typed";
    let at = cx.unpacked(label)?;
    let typed = Typed::numbered(LINES, typed_field::MOST)?;
    let plan = Plan {
        part: true,
        ..typed_plan(Some(typed))
    };
    let (gave, seen) = start_and_type(cx, &at, plan, label)?;
    if let Some(no_page) = k12_without_a_page(seen.screen_size, &seen.record, gave.stop.as_ref()) {
        return Ok(no_page);
    }
    let pages = gave.pages.len().min(typed_field::MOST + 1);
    let lines = match typed_field::lines(&gave.pages[..pages]) {
        Ok(lines) => lines,
        Err(why) => return Ok((Outcome::Failed, why)),
    };
    let files = typed_field::to_read(lines).map(|page| page_file(&at, label, page + 1));
    let names = files
        .each_ref()
        .map(|file| file.file_name().unwrap_or_default().display().to_string());
    let [first, last, with_the_words] = &files;
    let hashes = [
        system::sha256(first)?,
        system::sha256(last)?,
        system::sha256(with_the_words)?,
    ];
    let (outcome, words) = typed_field::judge(lines, &names, &hashes, typed_field::KEPT);
    Ok((
        outcome,
        format!(
            "{words}. The kernel drew on the top left 640 by 400 of QEMU's picture, and lent as much to another program, by its own lines in the record. What stands outside is the firmware's, and no fault. Not seen: the firmware with a really small screen, and the tested file's own loader at this size"
        ),
    ))
}

/// What row K12 says where the program's page was not reached, or `None` where it was: the planted size isn't there,
/// the program isn't started, or the typed start came no further than `stop`.
fn k12_without_a_page(
    read: Option<part::Size>,
    record: &Record,
    stop: Option<&Stop>,
) -> Option<(Outcome, String)> {
    if let Some(words) = elsewhere((640, 400), read, record) {
        return Some((Outcome::NotRun, words));
    }
    let why_not = record
        .around_last()
        .and_then(|(before, _)| program_lines::why_not(before));
    if let Some(why) = why_not {
        // The program has to start on this very size. Any other reason isn't the screen's.
        let outcome = if why.starts_with(program_lines::NOT_ON_THIS_SCREEN) {
            Outcome::Failed
        } else {
            Outcome::NotRun
        };
        let words = format!("the record says of the typing program: \"{why}\"");
        return Some((outcome, words));
    }
    let stop = stop?;
    Some((
        Outcome::NotRun,
        format!("the start with the numbered lines came no further: {stop}"),
    ))
}

fn compare_group(cx: &mut Context<'_>) -> Result<()> {
    let other = cx
        .run
        .other
        .clone()
        .ok_or_else(|| Error("compare needs --other".into()))?;
    let theirs = system::sha256(&other)?;
    let ours = cx.hash.clone();
    cx.check(
        "A4, the two files given",
        theirs == ours,
        format!("{ours} and {theirs}: which systems built them is the operator's to say"),
    )
}

// What several groups hold a start against.

/// C1 to C3 over every start of the group: the slowest counts, and all are given.
fn timing(cx: &mut Context<'_>, seens: &[Seen]) -> Result<()> {
    let all = |f: fn(&Seen) -> Option<Duration>| -> Vec<Duration> {
        seens.iter().filter_map(f).collect()
    };
    let range = |v: &[Duration]| match (v.iter().min(), v.iter().max()) {
        (Some(a), Some(b)) => format!("{:.1} to {:.1} s", a.as_secs_f64(), b.as_secs_f64()),
        _ => "not seen".to_owned(),
    };
    let first = all(|s| s.first_page);
    let before = seens[0].before.join("; then ");
    let slowest = seens.iter().map(|s| s.slowest).max().unwrap_or_default();
    cx.check(
        "C1",
        first.len() == seens.len(),
        format!(
            "page 1 after {} in {} starts, the screen read at least every {:.2} s; before it: {before}",
            range(&first),
            seens.len(),
            slowest.as_secs_f64()
        ),
    )?;
    let stretch = all(|s| s.stretch);
    let picture = all(|s| s.picture);
    let between: Vec<String> = seens
        .iter()
        .enumerate()
        .map(|(i, s)| format!("start {}: {}", i + 1, s.between.join(", ")))
        .collect();
    let picture_ok = picture.len() == seens.len()
        && picture
            .iter()
            .all(|p| (6.0..=12.0).contains(&p.as_secs_f64()));
    cx.check(
        "C2",
        stretch.len() == seens.len() && picture_ok,
        format!(
            "at most {} without a new mark; the picture stood {} unchanged, from its first reading to the first that differed; after page 1 left, {}",
            range(&stretch),
            range(&picture),
            between.join("; ")
        ),
    )?;
    let last = all(|s| s.last_page);
    cx.check(
        "C3",
        last.len() == seens.len() && last.iter().all(|d| d.as_secs() <= 120),
        format!("the last page after {}; the limit is 120 s", range(&last)),
    )
}

/// D2 for one start: page 1, just before the picture, has its six rows, and a last page came
/// after it. `raced` is the case in which D3 to D5 are not run: a headless start that ended by
/// itself, its record finished, with no reading standing still on its last page. There, a last
/// page that no reading caught says nothing of page 1, and D2 is not run either (report 7,
/// TASKS item 258).
fn d2(rows_there: bool, last_page_seen: bool, raced: bool) -> (Outcome, &'static str) {
    if !rows_there {
        (
            Outcome::Failed,
            "page 1 just before the picture lacks a row",
        )
    } else if last_page_seen {
        (
            Outcome::Passed,
            "page 1 stayed until the picture, with its six rows; the marks came one by one (C2)",
        )
    } else if raced {
        (
            Outcome::NotRun,
            "page 1 had its six rows; the start itself ended QEMU within a second of its last page, and no reading fell on that page (D3 to D5)",
        )
    } else {
        (
            Outcome::Failed,
            "page 1 had its six rows, and no last page came after it",
        )
    }
}

/// Whether the last page of this start comes only behind the typing program: the screens' page puts it there since TASKS
/// item 444, and until the program draws, page 1 is back on the screen. The start file ends a start without a window
/// before that, so such a one has no last page. The record's own last line tells which package it is, and never its
/// version. Where the program doesn't start, that page comes at once.
fn comes_behind_the_program(record: &Record) -> bool {
    record.last == record::Last::ChecksEnded && !program_lines::stays_away(record)
}

/// What a start without a window is asked in place of D2, where its last page comes behind the typing program.
const UNTIL_THE_PICTURE: &str = "Page 1 until the picture, in place of D2";
/// And in place of D3, D4's first half and D5.
const NO_LAST_PAGE: &str = "No last page, in place of D3 to D5";
/// How long at most may lie between the last reading of page 1 and the first one of the picture. In the starts that were
/// looked at, with a reading every quarter of a second, no other screen was read between the two.
const AT_ONCE: Duration = Duration::from_secs(2);

/// The first of the two: page 1 stood with its six rows until the picture.
fn until_the_picture(seen: &Seen) -> (Outcome, String) {
    let (Some(page), Some(picture)) = (seen.first_read, seen.picture_read) else {
        let words = match (seen.first_read, seen.behind_the_picture) {
            (None, _) => "no reading had page 1 on it".to_owned(),
            (_, 0) => "no reading was taken once the record spoke of the picture".to_owned(),
            (_, n) => {
                format!("page 1 was there, and none of {n} readings behind it had the picture")
            }
        };
        return (Outcome::Failed, words);
    };
    let apart = picture.saturating_sub(page);
    let words = format!(
        "page 1 was last read {:.2} s before the picture",
        apart.as_secs_f64()
    );
    if !has_its_six_rows(seen) {
        (
            Outcome::Failed,
            format!("{words}, and lacked a row of its six"),
        )
    } else if apart > AT_ONCE {
        let limit = AT_ONCE.as_secs();
        (
            Outcome::Failed,
            format!("{words}, and {limit} s are the most: it did not stand until then"),
        )
    } else {
        (Outcome::Passed, format!("{words}, with its six rows"))
    }
}

/// The second: no reading had the last page on it. Without a reading behind the picture that says nothing, and fails.
fn no_last_page(seen: &Seen) -> (Outcome, String) {
    let readings = seen.behind_the_picture;
    match seen.last_page {
        _ if readings == 0 => (
            Outcome::Failed,
            "no reading was taken once the record spoke of the picture, so nothing shows that no last page came".to_owned(),
        ),
        Some(at) => (
            Outcome::Failed,
            format!(
                "a reading had the last page on it, {:.1} s after the start began, and this package shows it only behind the typing program",
                at.as_secs_f64()
            ),
        ),
        None => (
            Outcome::Passed,
            format!("{readings} readings from the picture on, and none had the last page on it"),
        ),
    }
}

/// What each example program's row on the last page should read (TASKS item 375). The package
/// as it is shows both working. A file built with `fail-seven`, `fail-isolation` or
/// `fail-messages` shows the example that its plant makes fail as failed, and D5 holds it to that
/// (report 8: D5 said FAILED there, where E6, the test for those files, passed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Examples {
    /// The isolation example's check is planted to fail.
    isolation_fails: bool,
    /// The messages example's check is planted to fail.
    messages_fails: bool,
}

impl Examples {
    /// The package as it is: neither example is planted to fail.
    const AS_BUILT: Self = Self {
        isolation_fails: false,
        messages_fails: false,
    };

    /// What the plants named make the examples show.
    fn planted(names: &[String]) -> Self {
        let has = |n: &str| names.iter().any(|m| m == n);
        Self {
            isolation_fails: has("fail-seven") || has("fail-isolation"),
            messages_fails: has("fail-seven") || has("fail-messages"),
        }
    }
}

/// An example's row on the last page when its check failed, in the screens' page's words.
const EXAMPLE_FAILED: &str = "FAILED. It did not show what it should. The system went on.";
/// The isolation example's row when it worked.
const ISOLATION_WORKED: &str = "Worked. One example program could not change another's memory.";
/// The messages example's row when it worked.
const MESSAGES_WORKED: &str = "Worked. Two example programs talked, and every answer was right.";

/// D5 for one start: the two example programs' results, each whole and once in the record and
/// saying "works", and their rows on the last page as the file was built to show. A plant changes
/// only the tally, not the programs, so the record says "works" either way (report 8's
/// `fail-isolation` record). Gives whether D5 passed, and its words.
fn d5(log: &Record, rows: &[(String, String)], want: Examples) -> (bool, String) {
    let isolation = log.count(record::ISOLATION);
    let messages = log.count(record::MESSAGES);
    let works = |prefix: &str| {
        log.last_after(prefix)
            .is_some_and(|w| w.starts_with("works"))
    };
    let row = |name: &str| {
        rows.iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str())
            .unwrap_or("")
    };
    let expected = |fails: bool, worked: &'static str| if fails { EXAMPLE_FAILED } else { worked };
    let passed = isolation == 1
        && messages == 1
        && works(record::ISOLATION)
        && works(record::MESSAGES)
        && row("Isolation") == expected(want.isolation_fails, ISOLATION_WORKED)
        && row("Messages") == expected(want.messages_fails, MESSAGES_WORKED);
    let planted: Vec<&str> = [
        (want.isolation_fails, "Isolation"),
        (want.messages_fails, "Messages"),
    ]
    .iter()
    .filter(|(fails, _)| *fails)
    .map(|(_, name)| *name)
    .collect();
    let words = format!(
        "in the record {isolation} isolation result and {messages} messages result; on the last page Isolation {:?}, Messages {:?}{}",
        row("Isolation"),
        row("Messages"),
        if planted.is_empty() {
            String::new()
        } else {
            format!(
                "; as this file was built to show: {} planted to fail",
                planted.join(" and ")
            )
        }
    );
    (passed, words)
}

/// A row on a start's pages: the test's name without the start's, how it came out, and what was seen.
type PageRow = (&'static str, Outcome, String);

/// D1 to D5 for one start, each with the start's name behind it.
fn pages(
    cx: &mut Context<'_>,
    seen: &Seen,
    label: &str,
    ends_by_itself: bool,
    want: Examples,
) -> Result<()> {
    for (test, outcome, words) in page_rows(&cx.screens, seen, ends_by_itself, want) {
        cx.add(&format!("{test}{label}"), outcome, words)?;
    }
    Ok(())
}

/// The rows of D1 to D5 for one start. `ends_by_itself` says it is a headless start, whose last page
/// stands less than a second before the start file ends QEMU. `want` says what the examples'
/// rows should read (D5).
fn page_rows(screens: &Screens, seen: &Seen, ends_by_itself: bool, want: Examples) -> Vec<PageRow> {
    let passed = |yes: bool| {
        if yes {
            Outcome::Passed
        } else {
            Outcome::Failed
        }
    };
    let first = seen.first.as_ref().map(|s| screens.check_first(&s.rows));
    let last = seen.last.as_ref().map(|s| screens.check_last(&s.rows));
    let mut rows: Vec<PageRow> = Vec::new();
    // The record alone, so also for a start whose last page no reading fell on.
    let software = !seen.command_line.iter().any(|a| a.contains("accel=kvm"));
    let (good, words) = nothing_to_test(screens, &seen.record, software);
    rows.push(("D4, nothing to test", passed(good), words));
    rows.push(match &first {
        Some(Ok(marks)) => (
            "D1",
            Outcome::Passed,
            format!(
                "page 1, letter by letter: the same words; {} dots, {} X, {} ?, {} -",
                marks.dots, marks.xs, marks.queries, marks.dashes
            ),
        ),
        Some(Err(p)) => ("D1", Outcome::Failed, p.join("; ")),
        None => ("D1", Outcome::Failed, "page 1 was never read".to_owned()),
    });
    // By page 1 and the record alone, so for every start that came to the end of its checks (the Founder session's word
    // of 2027-01-01).
    let (outcome, words) = marks_of(screens, seen);
    let marks = (MARKS, outcome, words);
    if ends_by_itself && seen.record.finished() && comes_behind_the_program(&seen.record) {
        // Such a start has no last page. What it is asked in place of D2 to D5 is the Founder session's decision of the
        // same day, and the marks are the third thing of it.
        let (outcome, words) = until_the_picture(seen);
        rows.push((UNTIL_THE_PICTURE, outcome, words));
        rows.push(marks);
        let (outcome, words) = no_last_page(seen);
        rows.push((NO_LAST_PAGE, outcome, words));
        return rows;
    }
    let raced = !seen.last_settled && ends_by_itself && seen.record.finished();
    let (outcome, why) = d2(has_its_six_rows(seen), seen.last_page.is_some(), raced);
    rows.push(("D2", outcome, why.to_owned()));
    rows.push(marks);
    if raced {
        let why = format!(
            "the start itself ended QEMU within a second of its last page, and no reading (at least every {:.2} s) stood still on it: none after the record's last line, and no two in a row the same{}",
            seen.slowest.as_secs_f64(),
            if seen.last.is_some() {
                "; one fell on it"
            } else {
                ""
            }
        );
        rows.extend(["D3", "D4", "D5"].map(|test| (test, Outcome::NotRun, why.clone())));
        return rows;
    }
    rows.push(match &last {
        Some(Ok(page)) => (
            "D3",
            Outcome::Passed,
            format!(
                "the last page, letter by letter: the same words; RESULT: {}",
                page.result
            ),
        ),
        Some(Err(p)) => ("D3", Outcome::Failed, p.join("; ")),
        None => (
            "D3",
            Outcome::Failed,
            "the last page was never read".to_owned(),
        ),
    });
    if let (Some(Ok(_)), Some(Ok(page))) = (&first, &last) {
        let problems = against_record(&seen.record, page, screens.package());
        rows.push((
            "D4",
            passed(problems.is_empty()),
            if problems.is_empty() {
                format!(
                    "each statement of the last page has its line in the record, RESULT {:?} among them",
                    page.result
                )
            } else {
                problems.join("; ")
            },
        ));
        let (good, words) = d5(&seen.record, &page.rows, want);
        rows.push(("D5", passed(good), words));
    } else {
        rows.push((
            "D4",
            Outcome::NotRun,
            "a page did not read, so it was not held against the record".to_owned(),
        ));
        rows.push(("D5", Outcome::NotRun, "a page did not read".to_owned()));
    }
    rows
}

/// Whether page 1, as it was read last before the picture, has each of its six rows.
fn has_its_six_rows(seen: &Seen) -> bool {
    seen.first.as_ref().is_some_and(|s| {
        [
            "1 Memory",
            "2 Clocks",
            "3 Processors",
            "4 Programs",
            "5 Disk and network",
            "6 Other parts",
        ]
        .iter()
        .all(|r| s.rows.iter().any(|row| row.trim_start().starts_with(r)))
    })
}

/// D4's other half, by its name in the results.
const MARKS: &str = "D4, page 1's marks";
/// How long page 1 stands with its last marks (TASKS item 426).
const PAGE_ONE_STANDS: Duration = Duration::from_secs(1);

/// D4's other half for one start: page 1's marks against its record ([`page_one_marks`]). It needs no last page.
fn marks_of(screens: &Screens, seen: &Seen) -> (Outcome, String) {
    let held = "so its marks were not held against the record";
    let Some(first) = &seen.first else {
        return (
            Outcome::NotRun,
            format!("no reading of this start had page 1 on it, {held}"),
        );
    };
    let Ok(marks) = screens.check_first(&first.rows) else {
        return (Outcome::NotRun, format!("page 1 did not read, {held}"));
    };
    // Why a mark could have come and gone unseen, where it could.
    let unseen = if !screens.page_one_stands() {
        Some("since the next reading no longer had page 1".to_owned())
    } else if seen.slowest >= PAGE_ONE_STANDS {
        Some(format!(
            "since two readings of this start lay {:.1} s apart, and page 1 stands with all its marks for {} s",
            seen.slowest.as_secs_f64(),
            PAGE_ONE_STANDS.as_secs()
        ))
    } else {
        None
    };
    page_one_marks(
        &seen.record,
        &first.rows,
        &marks,
        screens.package(),
        unseen.as_deref(),
    )
}

/// Asks the start `label` for page 1's marks, or keeps why it isn't asked. Every start comes here, in whatever group.
fn ask_for_marks(marks: &mut Asked, screens: &Screens, label: &str, seen: &Seen) {
    if !seen.record.finished() {
        marks.leave_out(label, each_start::EARLY);
    } else if !shows_pages(seen.screen_size) {
        marks.leave_out(label, each_start::NO_PAGES);
    } else {
        marks.add(label, marks_of(screens, seen));
    }
}

/// What every start without a window is asked in place of its last page, for two rows at the run's end.
#[derive(Debug, Default)]
struct WithoutAWindow {
    until: Asked,
    no_page: Asked,
}

impl WithoutAWindow {
    /// Asks the start `label`, or keeps why it isn't asked. A start with a window has D2 to D5, and so has one of a
    /// package from before the typing program.
    fn ask(&mut self, label: &str, plan: &Plan, seen: &Seen) {
        if plan.has_a_window() {
            return;
        }
        let left_out = if !seen.record.finished() {
            each_start::EARLY
        } else if seen.record.last != record::Last::ChecksEnded {
            return;
        } else if !shows_pages(seen.screen_size) {
            each_start::NO_PAGES
        } else if !comes_behind_the_program(&seen.record) {
            each_start::NO_PROGRAM
        } else {
            self.until.add(label, until_the_picture(seen));
            self.no_page.add(label, no_last_page(seen));
            return;
        };
        self.until.leave_out(label, left_out);
        self.no_page.leave_out(label, left_out);
    }

    /// The two rows, or none in a run without such a start.
    fn rows(&self) -> Vec<PageRow> {
        [
            (
                "Without a window, page 1 until the picture",
                self.until
                    .row("page 1 stood with its six rows until the picture"),
            ),
            (
                "Without a window, no last page",
                self.no_page
                    .row("no reading from the picture on had the last page on it"),
            ),
        ]
        .into_iter()
        .filter_map(|(test, row)| row.map(|(outcome, words)| (test, outcome, words)))
        .collect()
    }
}

/// Whether a screen of this size shows the pages: from 640 by 400 to 1280 by 800 (D9). One whose size no reading gave
/// counts as one that does, so that somebody is told of it.
fn shows_pages(size: Option<(usize, usize)>) -> bool {
    size.is_none_or(|(w, h)| (640..=1280).contains(&w) && (400..=800).contains(&h))
}

/// D4 for the checks that had nothing to test (TASKS item 430): the record of an ordinary start
/// must name exactly those of this tool's own list, and count none of them as passed. `software`
/// says that the start had QEMU's software processor.
///
/// Whether its system knows such checks at all is asked of the screens' page that the tool was
/// given. With today's, a record without any list is refused. With the page of Alpha 1's day,
/// which has no word for them, a record that names one is, and so is one without a verdict that
/// reads: it names none, whatever its checks had (TASKS item 474).
fn nothing_to_test(screens: &Screens, record: &Record, software: bool) -> (bool, String) {
    let problems = if screens.tells_nothing_apart() {
        empty::problems(record, screens.package(), software)
    } else {
        let Some(verdict) = record.verdict() else {
            return (
                false,
                "the record has no verdict that reads, so it says nothing of such checks".into(),
            );
        };
        let mut names: Vec<&str> = record.empty_rows().iter().map(|row| row.name).collect();
        names.extend(verdict.empty.iter().map(String::as_str));
        if names.is_empty() {
            return (
                true,
                "the screens' page has no word for such checks, and the record names none".into(),
            );
        }
        vec![format!(
            "the screens' page has no word for checks that had nothing to test, and the record names {names:?}"
        )]
    };
    if !problems.is_empty() {
        return (false, problems.join("; "));
    }
    let rows = record.empty_rows();
    let each: Vec<String> = rows
        .iter()
        .map(|row| format!("{} ({})", row.name, row.why.unwrap_or_default()))
        .collect();
    let guard = if software {
        ""
    } else {
        ". With the computer's own processor, whether IBPB's check had anything to test is taken from the record"
    };
    (
        true,
        format!(
            "the record names {}, each once with its reason, and counts none as passed: {}; {}{guard}",
            each.len(),
            each.join(", "),
            screens.package().keyboard.words()
        ),
    )
}

/// The order in which the last page lists the failed checks: the verdict's, which is the boot's,
/// with "speculation controls" last, as the screens' page has it ("Each failure").
fn page_order(failed: &[String]) -> Vec<&str> {
    let (last, rest): (Vec<&str>, Vec<&str>) = failed
        .iter()
        .map(String::as_str)
        .partition(|name| name.split(" (").next() == Some("speculation controls"));
    rest.into_iter().chain(last).collect()
}

/// D4: the last page's rows on checks that had nothing to test, against the record (TASKS item
/// 430). Each check that a row names is one of the verdict's, and it is called expected exactly
/// where it is ([`empty::expected`]). One that no row names has given way, which only an expected
/// one may do, only on a page that is full, and only where no row for a time stands.
fn nothing_against_record(record: &Record, page: &Last, package: empty::Package) -> Vec<String> {
    let mut problems = empty::unfit(record);
    let named = record.verdict().map(|v| v.empty).unwrap_or_default();
    let mut shown: Vec<&str> = Vec::new();
    for row in &page.nothing {
        for name in &row.names {
            if shown.contains(&name.as_str()) {
                problems.push(format!("the page names {name:?} twice"));
            }
            shown.push(name);
            if !named.contains(name) {
                problems.push(format!(
                    "the page says that {name:?} had nothing to test, and the record's verdict doesn't"
                ));
            } else if row.why.is_some() != empty::expected(record, name, package) {
                let (page, record) = if row.why.is_some() {
                    ("expected", "not expected")
                } else {
                    ("not expected", "expected")
                };
                problems.push(format!(
                    "{name:?} had nothing to test: the page has that as {page}, and by the record and QA's list it is {record}"
                ));
            }
        }
    }
    // Those that should have had something are named, or counted under the ones that are.
    let more: usize = page.nothing.iter().map(|row| row.more).sum();
    let mut folded = 0;
    let for_a_time = page
        .nothing
        .iter()
        .any(|row| row.form == screens::Form::ForATime);
    for name in &named {
        if shown.contains(&name.as_str()) {
            continue;
        }
        let here = empty::expected(record, name, package);
        let why = match (page.full, here) {
            (false, _) => "the page is not full",
            // The row of those that are expected for a time goes whole, and before the one for
            // good. So where it stands, every expected one is named.
            (true, true) if for_a_time => {
                "the rows of those that are expected for a time give way before it"
            }
            (true, true) => continue,
            (true, false) if more > 0 => {
                folded += 1;
                continue;
            }
            (true, false) => "only an expected one may give way whole",
        };
        problems.push(format!(
            "{name:?} had nothing to test by the record, and no row of the page names it, though {why}"
        ));
    }
    if folded != more {
        problems.push(format!(
            "the page counts {more} more that should have had something to test, and by the record they are {folded}"
        ));
    }
    // Names that need no more than two rows never fold: the row that counts them would take what
    // the page wins by it.
    let unexpected: Vec<&str> = named
        .iter()
        .map(String::as_str)
        .filter(|name| !empty::expected(record, name, package))
        .collect();
    if more > 0 && screens::rows_for(&unexpected) < 3 {
        problems.push("the page folds names that need no more than two rows".to_owned());
    }
    problems
}

/// The last page of a start that has no row of its own for D3 and D4 (E1, E2 and the timer's), if
/// it reads and says of the checks that had nothing to test what the record says (TASKS item 430),
/// or what is wrong with it. The screens' page of a time before has no word for them, and its
/// starts are held to nothing here.
fn last_page(
    screens: &Screens,
    rows: Option<&[String]>,
    record: &Record,
) -> std::result::Result<Last, Vec<String>> {
    let Some(rows) = rows else {
        return Err(vec!["no last page was read".to_owned()]);
    };
    let page = screens.check_last(rows)?;
    let problems = if screens.tells_nothing_apart() {
        nothing_against_record(record, &page, screens.package())
    } else {
        Vec::new()
    };
    if problems.is_empty() {
        Ok(page)
    } else {
        Err(problems)
    }
}

/// D4: the last page against the record of a start of `package`.
fn against_record(record: &Record, page: &Last, package: empty::Package) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(verdict) = record.verdict() else {
        return vec!["the record has no verdict that reads".to_owned()];
    };
    if record.result() != Some(page.result.as_str()) {
        problems.push(format!("the record's result is {:?}", record.result()));
    }
    let shown: Vec<&str> = page
        .failures
        .iter()
        .filter_map(|(head, _)| head.strip_prefix("FAILED: "))
        .map(|name| name.strip_suffix(" (expected here)").unwrap_or(name))
        .collect();
    let named: Vec<&str> = page_order(&verdict.failed)
        .into_iter()
        .take(shown.len())
        .collect();
    if shown != named {
        problems.push(format!(
            "the FAILED rows are {shown:?}, the record's failed checks in the page's order {:?} (its verdict: {:?})",
            page_order(&verdict.failed),
            verdict.failed
        ));
    }
    problems.extend(nothing_against_record(record, page, package));
    // Checks that had nothing to test, as expected, don't make a boot "degraded", so where they
    // are all that didn't pass, the page has no row with that word.
    if !verdict.degraded && page.closing.iter().any(|row| row.contains("\"degraded\"")) {
        problems.push("the page calls the result \"degraded\", and the record doesn't".to_owned());
    }
    let failed = verdict.failed_names();
    let row = |name: &str| {
        page.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str())
    };
    for (name, check) in [
        ("Programs", "a Rust program in ring 3"),
        ("Isolation", "the isolation example"),
        ("Messages", "the messages example"),
        ("Disk", "NVMe"),
        ("Network", "network card"),
    ] {
        let worked = row(name).is_some_and(|t| t.starts_with("Worked."));
        let passed = !failed.contains(&check)
            && !verdict.not_checked.iter().any(|c| c == check)
            && !verdict.empty.iter().any(|c| c == check);
        if worked && !passed {
            problems.push(format!(
                "{name} says Worked, but the record has {check:?} as failed, not checked or with nothing to test"
            ));
        }
    }
    let picture = row("Picture");
    if picture.is_some_and(|t| t.starts_with("Worked.")) != (record.picture() == Some("worked")) {
        problems.push(format!(
            "Picture says {picture:?}, the record {:?}",
            record.picture()
        ));
    }
    problems
}

/// D4's other half: page 1's marks against the record. Page 1 gives the number of checks; its
/// dots are those that passed, its Xs those that failed, its ? those not measured or not checked,
/// and with those that did not run they make that number. A check that had nothing to test is a
/// dash if that is expected in `package`, and a ? if not (TASKS item 430).
///
/// A mark that no reading had is a failure, since page 1 stands for a second with all of them (TASKS item 426).
/// `unseen` says why one could have been missed all the same, where it could: then what was read is held against the
/// record as far as it goes, and the clause that they add up is "not run", never passed.
fn page_one_marks(
    record: &Record,
    rows: &[String],
    marks: &screens::Marks,
    package: empty::Package,
    unseen: Option<&str>,
) -> (Outcome, String) {
    let Some(verdict) = record.verdict() else {
        return (
            Outcome::Failed,
            "the record has no verdict that reads".to_owned(),
        );
    };
    let given = rows.iter().find_map(|row| {
        row.trim_start()
            .strip_prefix("Running ")?
            .split(' ')
            .next()?
            .parse::<u32>()
            .ok()
    });
    let dashes = verdict
        .empty
        .iter()
        .filter(|name| empty::expected(record, name, package))
        .count();
    let unexpected = verdict.empty.len() - dashes;
    let queries = verdict.not_measured.len() + verdict.not_checked.len() + unexpected;
    let read = format!(
        "page 1 read last with {} dots, {} X, {} ? and {} -; the record has {} passed, {} failed, {} not measured or checked, {dashes} with nothing to test as expected, {unexpected} with nothing to test that should have had something, {} that did not run, of {}; page 1 gives {}",
        marks.dots,
        marks.xs,
        marks.queries,
        marks.dashes,
        verdict.passed,
        verdict.failed.len(),
        queries - unexpected,
        verdict.did_not_run,
        verdict.total(),
        given.map_or("no number".to_owned(), |n| n.to_string())
    );
    if given != Some(verdict.total()) {
        return (Outcome::Failed, read);
    }
    let exact = (marks.dots, marks.xs, marks.queries, marks.dashes)
        == (
            verdict.passed as usize,
            verdict.failed.len(),
            queries,
            dashes,
        );
    let within = marks.dots <= verdict.passed as usize
        && marks.xs <= verdict.failed.len()
        && marks.queries <= queries
        && marks.dashes <= dashes;
    if exact {
        (Outcome::Passed, read)
    } else if within && marks.total() <= verdict.ran as usize {
        let missing = verdict.ran as usize - marks.total();
        match unseen {
            Some(why) => (
                Outcome::NotRun,
                format!("{read}: its other {missing} marks were not seen, {why}"),
            ),
            None => (
                Outcome::Failed,
                format!(
                    "{read}: its other {missing} marks were never seen, though page 1 stands for a second with all of them"
                ),
            ),
        }
    } else {
        (Outcome::Failed, read)
    }
}

/// E8 and E9 for one start's record.
fn record_checks(cx: &mut Context<'_>, seen: &Seen) -> Result<()> {
    let raw = seen.record_bytes();
    let plain = std::str::from_utf8(raw).is_ok() && !raw.contains(&0);
    let identity = seen.record.identity().map(str::to_owned);
    cx.check(
        "E8",
        plain && seen.record.finished() && identity.is_some() && start_here_names(&seen.folder, "intuence-log.txt"),
        format!(
            "intuence-log.txt in the unpacked folder: {} lines of plain text to its last line, with {:?}; START-HERE.txt names it",
            seen.record.lines.len(),
            identity.unwrap_or_default()
        ),
    )?;
    let found = cx.personal.found_in(&seen.record.text());
    let (passed, words) = no_value_in(&seen.record, &found, &cx.personal.kinds());
    cx.check("E9", passed, words)
}

/// E9 for a record in which values of the kinds `found` stand, of all the `kinds` looked for. A record without
/// its last line isn't whole, so what isn't found in it says nothing (TASKS item 474).
fn no_value_in(record: &Record, found: &[&str], kinds: &[&str]) -> (bool, String) {
    if !found.is_empty() {
        return (false, format!("the record holds: {}", found.join(", ")));
    }
    let kinds = kinds.join(", ");
    if record.finished() {
        (
            true,
            format!("none of the kinds of value looked for ({kinds})"),
        )
    } else {
        (
            false,
            format!(
                "the record has no last line, so that none of the kinds looked for ({kinds}) is in it says nothing"
            ),
        )
    }
}

/// H2's second half, a look that is not judged yet: what QEMU itself had open while page 1 was up.
fn open_files(cx: &mut Context<'_>, seen: &Seen, how: &str) -> Result<()> {
    // QEMU's own folder is the one above the folder of its program. On Linux that is /usr.
    let program = cx.real.canonicalize()?;
    let Some(program) = program.parent().and_then(Path::parent) else {
        return error("QEMU's program lies in no folder of its own");
    };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let words = match &seen.open_files {
        Some(Ok(files)) => {
            host_checks::where_they_lie(files, &seen.folder, program, home.as_deref())
        }
        Some(Err(why)) => why.clone(),
        None => "QEMU's process was never seen with page 1 up".to_owned(),
    };
    // A file's name can have a value of the person's in it, and then nothing of it is written.
    let kinds = cx.personal.found_in(&words);
    let words = if kinds.is_empty() {
        words
    } else {
        format!("a name there has a {} in it", kinds.join(" and a "))
    };
    cx.note(&format!("H2, a look and not judged, {how}: {words}"))
}

/// H1 to H3 for one start.
fn host_safety(cx: &mut Context<'_>, seen: &Seen) -> Result<()> {
    match &seen.sockets {
        Some(Ok(sockets)) => cx.check(
            "H1",
            sockets.is_empty(),
            if sockets.is_empty() {
                "QEMU had no internet socket while page 1 was up".to_owned()
            } else {
                format!("QEMU's sockets: {}", sockets.join(", "))
            },
        )?,
        Some(Err(why)) => cx.add("H1", Outcome::NotRun, why.clone())?,
        None => cx.add(
            "H1",
            Outcome::NotRun,
            "QEMU's process was never seen with page 1 up",
        )?,
    }
    let outside = host_checks::elsewhere(&seen.command_line, &seen.folder);
    let count = seen.command_line.len();
    let (outcome, words) = if !outside.is_empty() {
        let words = format!(
            "{count} arguments; outside the package's folder: {}",
            outside.join(", ")
        );
        (Outcome::Failed, words)
    } else if count == 0 || seen.first_page.is_none() {
        let why = "QEMU's arguments were not read, or page 1 never came";
        (Outcome::NotRun, why.to_owned())
    } else {
        let words = format!("{count} arguments; every file is in the package's folder");
        (Outcome::Passed, words)
    };
    cx.add("H2", outcome, words)?;
    open_files(cx, seen, "without a window")?;
    let netdevs: Vec<&String> = seen
        .command_line
        .iter()
        .zip(seen.command_line.iter().skip(1))
        .filter(|(flag, _)| *flag == "-netdev")
        .map(|(_, v)| v)
        .collect();
    let only_own = netdevs
        .iter()
        .all(|v| v.starts_with("user,") && v.contains("restrict=on"));
    let no_sockets = matches!(&seen.sockets, Some(Ok(s)) if s.is_empty());
    cx.check(
        "H3",
        only_own && no_sockets,
        format!(
            "{} network back end(s), each QEMU's own user network with restrict=on: {}; QEMU {}",
            netdevs.len(),
            only_own,
            if no_sockets {
                "had no internet socket, so it sent nothing"
            } else {
                "had an internet socket, or none was listed"
            }
        ),
    )
}

/// One status row of the last page against what it must say, and the record and the terminal
/// naming `word` (E1, E2).
fn status_row(
    cx: &mut Context<'_>,
    test: &str,
    seen: &Seen,
    name: &str,
    words: &str,
    word: &str,
) -> Result<()> {
    let rows = seen.last.as_ref().map(|s| s.rows.as_slice());
    let (last, wrong) = match last_page(&cx.screens, rows, &seen.record) {
        Ok(last) => (Some(last), String::new()),
        Err(problems) => (None, format!("; {}", problems.join("; "))),
    };
    let row = last.as_ref().and_then(|l| {
        l.rows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.clone())
    });
    let report = last
        .as_ref()
        .is_some_and(|l| l.result.contains("Please report it."));
    let named = start::says(&seen.terminal, word) && seen.record.kernel().any(|l| l.contains(word));
    cx.check(
        test,
        row.as_deref() == Some(words) && report && named,
        format!(
            "{name}: {:?}; the result {:?}; the record and the terminal {} {word:?}{wrong}",
            row.unwrap_or_default(),
            last.map(|l| l.result).unwrap_or_default(),
            if named { "name" } else { "do not both name" }
        ),
    )
}

// Small helpers.

fn walk(folder: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            walk(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// Checks MANIFEST.txt's checksums with the system's own tool: how many, and how many did not
/// match.
fn checksums(folder: &Path) -> Result<(usize, usize)> {
    let mut command = if cfg!(target_os = "macos") {
        let mut c = std::process::Command::new("shasum");
        c.args(["-a", "256", "-c", "MANIFEST.txt"]);
        c
    } else {
        let mut c = std::process::Command::new("sha256sum");
        c.args(["-c", "MANIFEST.txt"]);
        c
    };
    let said = system::run(command.current_dir(folder), Duration::from_secs(120))?;
    let lines: Vec<&str> = said.out.lines().collect();
    let good = lines.iter().filter(|l| l.ends_with(": OK")).count();
    Ok((lines.len(), lines.len() - good))
}

/// The timer (TASKS item 267): QEMU held back again and again, as a computer with too much
/// else to do holds it, from three moments: report 5's rows. The two rows of 55 ms in every
/// 60 are far slower than anything the texts promise, so they are written as notes and not
/// counted, as report 5 did.
fn timer_group(cx: &mut Context<'_>) -> Result<()> {
    let at = cx.unpacked("timer")?;
    let rows = [
        (15, 5, HoldFrom::Rate, 3, true),
        (15, 5, HoldFrom::Qemu, 5, true),
        (55, 5, HoldFrom::Rate, 1, false),
        (55, 5, HoldFrom::FirstLine, 1, false),
    ];
    let mut timers = Vec::new();
    for (stopped, running, from, starts, counted) in rows {
        for n in 1..=starts {
            // The last of several starts has no test disk, as in report 5.
            let without_disk = starts > 1 && n == starts;
            let mut plan = Plan::off_screen();
            plan.limit = Duration::from_secs(360);
            plan.stall = Some((Duration::from_secs(120), Ending::Quit));
            plan.hold = Some(Hold {
                stopped: Duration::from_millis(stopped),
                running: Duration::from_millis(running),
                from,
            });
            if without_disk {
                plan.change = Change::Without("nvme,".to_owned());
            }
            let moment = match from {
                HoldFrom::Qemu => "qemu",
                HoldFrom::FirstLine => "first-line",
                HoldFrom::Rate => "rate",
            };
            let label = format!("timer-{stopped}-{moment}-{n}");
            let seen = cx.start(&at, &plan, &label)?;
            timers.push(LateTimer::of(label, &seen.record, &seen.terminal));
            let test = format!(
                "timer, {stopped} ms held of every {}, from {}, start {n} of {starts}{}",
                stopped + running,
                from.words(),
                if without_disk {
                    ", without the test disk"
                } else {
                    ""
                }
            );
            let rows = seen.last.as_ref().map(|s| s.rows.as_slice());
            let reads = last_page(&cx.screens, rows, &seen.record).is_ok();
            // As unheld, only the speculation controls may fail on QEMU's software processor
            // (as E2 holds): the last page alone does not tell "1 FAILED" from "2 FAILED" where
            // the result asks for a report.
            // A check that couldn't be measured beside a processor that is held back is no failure
            // of this row, and its words name it.
            let verdict = seen.record.verdict().unwrap_or_default();
            let only_expected = verdict
                .failed
                .iter()
                .all(|f| f.starts_with("speculation controls"));
            let named = |names: &[String]| {
                if names.is_empty() {
                    "none".to_owned()
                } else {
                    names.join(", ")
                }
            };
            let words = format!(
                "{}; failed: {}; not measured: {}",
                timer_words(&seen, reads),
                named(&verdict.failed),
                named(&verdict.not_measured)
            );
            let held = seen
                .held
                .as_deref()
                .is_some_and(|h| h.starts_with("held back"));
            if !counted {
                cx.note(&format!(
                    "{test}: not counted, far slower than anything the texts promise: {words}"
                ))?;
            } else if !held {
                cx.add(&test, Outcome::NotRun, words)?;
            } else {
                cx.check(
                    &test,
                    seen.record.finished() && reads && only_expected && gone(&seen),
                    words,
                )?;
            }
        }
    }
    let (outcome, words) = late_timer(&timers);
    cx.add("timer, late and nothing else", outcome, words)
}

/// What a start showed of its timer and of what its terminal told of that.
struct LateTimer {
    start: String,
    /// The kernel's timer came late, and its rate was right all the same ([`record::LATE_TIMER`]).
    late: bool,
    /// Its result asks for nothing.
    good: bool,
    /// The terminal says that the computer was probably busy or slow.
    told: bool,
}

impl LateTimer {
    fn of(start: String, record: &Record, terminal: &str) -> Self {
        Self {
            start,
            late: record
                .kernel()
                .any(|line| line.starts_with("APIC timer: ") && line.contains(record::LATE_TIMER)),
            good: status::is_good(record),
            told: start::says(terminal, "busy or slow"),
        }
    }
}

/// A timer that came late is no fault: beside a result that asks for nothing, the terminal says that the computer was
/// probably busy or slow, and gives the result as it is. Anywhere else it doesn't say so. That the start file's
/// status is 0 there is held by the rows on the status.
fn late_timer(starts: &[LateTimer]) -> (Outcome, String) {
    let names = |which: &dyn Fn(&LateTimer) -> bool| -> Vec<&str> {
        starts
            .iter()
            .filter(|start| which(start))
            .map(|start| start.start.as_str())
            .collect()
    };
    let wrong = names(&|s| s.told != (s.late && s.good));
    if !wrong.is_empty() {
        return (
            Outcome::Failed,
            format!(
                "the terminal and the record disagree on a late timer beside a good result: {}",
                wrong.join(", ")
            ),
        );
    }
    let shown = names(&|s| s.late && s.good);
    let silent = names(&|s| s.late && !s.good);
    if shown.is_empty() {
        return (
            Outcome::NotRun,
            "no start had a late timer beside a good result".to_owned(),
        );
    }
    (
        Outcome::Passed,
        format!(
            "beside a good result the terminal says that the computer was probably busy or slow: {}; beside another result it doesn't: {}",
            shown.join(", "),
            if silent.is_empty() {
                "no start showed that".to_owned()
            } else {
                silent.join(", ")
            }
        ),
    )
}

/// How many times the kernel ran its timer's check: its lines `APIC timer: run N: ...`, which it
/// writes once for each run. A line `APIC timer: run N of M ...` says what became of a run that
/// has such a line already, so it is not counted (TASKS item 403).
fn timer_runs(record: &Record) -> usize {
    record
        .kernel()
        .filter_map(|l| l.strip_prefix("APIC timer: run ")?.split_once(':'))
        .filter(|(number, _)| number.parse::<u32>().is_ok())
        .count()
}

/// What a held-back start showed: how it was held, the rate the kernel measured, its first
/// calibration line, the last page and the result.
fn timer_words(seen: &Seen, reads: bool) -> String {
    let kernel: Vec<&str> = seen.record.kernel().collect();
    let rate = kernel
        .iter()
        .find_map(|l| l.strip_prefix("APIC timer calibrated against the PIT: "))
        .and_then(|r| r.split_whitespace().next())
        .map_or("no rate in the record".to_owned(), |k| {
            format!("the rate measured {k} kHz")
        });
    let calibration = kernel
        .iter()
        .find(|l| l.starts_with("calibration:"))
        .map_or(String::new(), |l| {
            format!("; {:?}", l.chars().take(110).collect::<String>())
        });
    let runs = timer_runs(&seen.record);
    format!(
        "{}; {rate}{calibration}; {runs} runs of the timer's check; the last page {}{}; {}{}",
        seen.held.as_deref().unwrap_or("not held back"),
        page_time(seen.last_page, seen.record.finished()),
        if seen.last.is_some() {
            format!(", which {}", ok_words(reads))
        } else {
            String::new()
        },
        ended_words(seen),
        if start::says(&seen.terminal, "busy or slow") {
            "; the terminal says the computer was probably busy or slow"
        } else {
            ""
        }
    )
}

/// What `start.sh` says where it may not fill the screen: beside `--headless`, and without a terminal
/// to ask in.
const NOT_BOTH: &str =
    "Please leave one out: --full-screen fills the screen, and --headless has no window.";
const NO_TERMINAL: &str =
    "Please start this in Terminal: --full-screen waits until you press Enter there.";

/// The row that ends each refusal of `start.sh`'s, and the one where a start was stopped before its
/// machine ran.
const NOT_STARTED: &str = "Intuence Operating System was not started.";
const STOPPED_NOT_STARTED: &str = "Stopped. Intuence Operating System was not started.";

/// The tests of the full-screen group.
const FULL_SCREEN_TESTS: [&str; 10] = [
    "full screen, with --headless",
    "full screen, without a terminal",
    "full screen, \"no\" before Enter",
    "full screen, the input ended before Enter",
    "full screen, Control+C before Enter",
    "full screen, Enter, then Control+C on page 1",
    "full screen, Enter, to the last page, then Control+C",
    START_FILE_TEST,
    "full screen, in another window than the Mac's",
    "full screen, as a person sees it",
];

/// The test that sends SIGINT to start.sh's own process alone once the last page is up (TASKS
/// item 340): it shows start.sh's own trap, which the last page's Control+C test cannot.
const START_FILE_TEST: &str = "full screen, Enter, to the last page, then SIGINT to start.sh alone";

/// What the last page's Control+C test shows, and what it does not (TASKS item 340, option (b)).
const LAST_PAGE_SHOWS: &str = "This shows QEMU's ending on Control+C and the result line, not start.sh's own trap, which leaves no mark at the last page (TASKS item 340).";

/// The tests whose result rests on how their start answers Control+C's signal, whether it is
/// typed in its terminal (byte 3), sent to its group, or sent to start.sh's own process alone
/// (TASKS item 340): in a run where Control+C reaches no start, each is not run, with
/// [`CONTROL_C_IGNORED`] (T15, as the Founder ruled). Which tests count is decided here alone.
/// E3's two are not among them: their result reads only the record from before Control+C. Nor are
/// E5's: each without a window has to end by itself, and one that is given Control+C at its limit
/// has failed, whether the signal reaches it or not (TASKS item 476).
const CONTROL_C_TESTS: &[&str] = &[
    FULL_SCREEN_TESTS[4],
    FULL_SCREEN_TESTS[5],
    FULL_SCREEN_TESTS[6],
    START_FILE_TEST,
    "F2, Control+C",
    "E11",
];

/// Why a test of [`CONTROL_C_TESTS`] is not run when Control+C reaches no start (T15).
const CONTROL_C_IGNORED: &str = "Control+C's signal is ignored in this run. alpha-qa was started with it ignored, as a script's background job (started with &) is, and every start inherits that, so none could stop on Control+C. Start alpha-qa in the foreground of a terminal to run this test.";

/// The result of `test`: as `passed` and `seen` say, unless its start was given Control+C
/// (`interrupted`) in a run where Control+C reaches no start and `test` is one of
/// [`CONTROL_C_TESTS`]. It is then not run, with [`CONTROL_C_IGNORED`], whether it passed or not.
/// Only the check's own shell decides whether Control+C reaches a start, never what a start file
/// does: a start file whose trap is broken is judged, and FAILED. A check that could not tell
/// leaves every test judged.
fn control_c_row(
    reach: &Reach,
    test: &str,
    interrupted: bool,
    passed: bool,
    seen: String,
) -> (Outcome, String) {
    if *reach == Reach::Ignored && interrupted && CONTROL_C_TESTS.contains(&test) {
        (Outcome::NotRun, CONTROL_C_IGNORED.to_owned())
    } else if passed {
        (Outcome::Passed, seen)
    } else {
        (Outcome::Failed, seen)
    }
}

/// What the start of [`START_FILE_TEST`] showed, for its verdict (TASKS item 340).
#[derive(Debug, Clone, Copy)]
struct StartFileEnd<'a> {
    /// QEMU was asked for full-screen=on and zoom-to-fit=on.
    asked: bool,
    /// Page 1 read as the screens' page has it.
    first_ok: bool,
    /// The last page read as the screens' page has it.
    last_ok: bool,
    /// start.sh's own process, to which SIGINT went alone, or why no signal went; `None` if the
    /// start never came to that ending.
    signalled: Option<&'a std::result::Result<u32, Unsure>>,
    /// The start did not end when asked, so the tool ended its group.
    ended_by_tool: bool,
    /// The start's exit status: start.sh's, which `script` passes on.
    status: Option<i32>,
    /// The terminal gave the record's result.
    result: bool,
    /// QEMU was still there once the start had ended, or did not end when start.sh asked it to.
    qemu_left: bool,
}

/// The result of [`START_FILE_TEST`] (TASKS item 340). It is not run where start.sh's own process
/// could not be found for sure, so no signal went: for this test alone, as the Founder ruled, with
/// the check that failed and what was seen. Otherwise it passes only where start.sh, given the
/// signal, ended QEMU itself and gave the result: the start ended by itself, with status 0, the
/// terminal gave the result, and nothing runs on. A run where Control+C reaches no start never
/// makes this start ([`Context::control_c_skips`]); its verdict is then [`control_c_row`]'s.
fn start_file_row(reach: &Reach, end: &StartFileEnd<'_>, seen: String) -> (Outcome, String) {
    if let Some(Err(unsure)) = end.signalled {
        return (
            Outcome::NotRun,
            format!(
                "start.sh's own process could not be identified for sure, so no signal was sent. {}. What was seen: {seen}",
                unsure.words()
            ),
        );
    }
    let sent = matches!(end.signalled, Some(Ok(_)));
    let passed = end.asked
        && end.first_ok
        && end.last_ok
        && sent
        && !end.ended_by_tool
        && end.status == Some(0)
        && end.result
        && !end.qemu_left;
    control_c_row(reach, START_FILE_TEST, sent, passed, seen)
}

/// The results' heading line on Control+C, after its check (T15).
fn control_c_words(reach: &Reach) -> String {
    match reach {
        Reach::Reaches => "reaches the starts this tool makes".to_owned(),
        Reach::Ignored => {
            "ignored in this run, so the tests whose result rests on it are not run".to_owned()
        }
        Reach::Unknown(why) => {
            format!("could not be checked ({why}); the tests that use it are judged as they come")
        }
    }
}

/// A start that fills a Mac's screen (owner item 473; `ALPHA_SCREENS.md`, "A start that fills a
/// Mac's screen"). This tool never fills the screen: the stand-in gives QEMU `-display none`
/// whenever the start file asks for `full-screen=on`, so what is tested is the start file's
/// words, its question, its refusals and how it ends, and that it asks QEMU for the full
/// screen. The start runs in a terminal of its own, made by the system's `script`, where the
/// answers and Control+C are typed.
fn full_screen_group(cx: &mut Context<'_>) -> Result<()> {
    if !cfg!(target_os = "macos") {
        for test in FULL_SCREEN_TESTS {
            cx.add(
                test,
                Outcome::NotRun,
                "a start that fills the screen is a Mac's alone, and this is not a Mac",
            )?;
        }
        return Ok(());
    }
    let at = cx.unpacked("fullscreen")?;
    let label = |test: &str| {
        test.replace([' ', ',', '+', '"', '-'], "")
            .to_ascii_lowercase()
            .chars()
            .take(40)
            .collect::<String>()
    };
    let qemu_words = |seen: &Seen| {
        if seen.qemu.is_none() {
            "QEMU never started"
        } else {
            "QEMU started"
        }
    };
    // Where no screen can be filled: one sentence each, then that it was not started.
    for (test, options, sentence) in [
        (
            FULL_SCREEN_TESTS[0],
            &["--full-screen", "--headless"][..],
            NOT_BOTH,
        ),
        (FULL_SCREEN_TESTS[1], &["--full-screen"][..], NO_TERMINAL),
    ] {
        let mut plan = Plan::off_screen();
        plan.options = options.iter().map(|o| (*o).to_owned()).collect();
        let seen = cx.start(&at, &plan, &label(test))?;
        let said =
            start::says(&seen.terminal, sentence) && start::says(&seen.terminal, NOT_STARTED);
        cx.check(
            test,
            said && seen.qemu.is_none(),
            format!(
                "the terminal {} {sentence:?} and \"{NOT_STARTED}\"; {}",
                if said { "says" } else { "does not say" },
                qemu_words(&seen)
            ),
        )?;
    }
    // Before Enter, in its terminal: a "no", the end of the input, and Control+C.
    for (test, answer) in [
        (FULL_SCREEN_TESTS[2], Answer::Word("no".to_owned())),
        (FULL_SCREEN_TESTS[3], Answer::End),
        (FULL_SCREEN_TESTS[4], Answer::Interrupt),
    ] {
        if cx.control_c_skips(test)? {
            continue;
        }
        let mut plan = Plan::off_screen();
        plan.options = vec!["--full-screen".to_owned()];
        plan.answer = Some(answer);
        let seen = cx.start(&at, &plan, &label(test))?;
        let lines = start::BEFORE_ENTER
            .iter()
            .all(|l| start::says(&seen.terminal, l));
        let stopped = start::says(&seen.terminal, STOPPED_NOT_STARTED);
        cx.check_control_c(
            test,
            seen.interrupted,
            seen.answered.is_some() && lines && stopped && seen.qemu.is_none(),
            format!(
                "{}; the three lines before it {}; then {}; {}",
                if seen.answered.is_some() {
                    "it asked for Enter, and was answered"
                } else {
                    "it never asked for Enter"
                },
                if lines {
                    "were there"
                } else {
                    "were not all there"
                },
                if stopped {
                    format!("\"{STOPPED_NOT_STARTED}\"")
                } else {
                    format!(
                        "not \"{STOPPED_NOT_STARTED}\" but {:?}",
                        last_words(&seen.terminal)
                    )
                },
                qemu_words(&seen)
            ),
        )?;
    }
    // Enter, then Control+C while page 1 is up, and then on the last page.
    for (test, on_page_one) in [(FULL_SCREEN_TESTS[5], true), (FULL_SCREEN_TESTS[6], false)] {
        if cx.control_c_skips(test)? {
            continue;
        }
        let mut plan = Plan::off_screen();
        plan.options = vec!["--full-screen".to_owned()];
        plan.answer = Some(Answer::Enter);
        plan.leave = Ending::Interrupt;
        plan.stay = Duration::from_secs(3);
        if on_page_one {
            plan.end_on_page_one = Some((5, Ending::Interrupt));
        }
        let name = label(test);
        let seen = cx.start(&at, &plan, &name)?;
        cx.keep(&seen, &name)?;
        let PastEnter {
            asked,
            first_ok,
            last_ok,
            result,
        } = past_enter(&cx.screens, &seen);
        let asked_words = asked_words(asked);
        let left = left_words(&seen);
        if on_page_one {
            let stopped = told_of_leaving(&seen.terminal);
            cx.check_control_c(
                test,
                seen.interrupted,
                asked && first_ok && stopped && gone(&seen),
                format!(
                    "{asked_words}; page 1 {}; Control+C typed in its terminal: {}; {left}",
                    if seen.first.is_some() { ok_words(first_ok) } else { "never came" },
                    if stopped {
                        "\"Stopped.\", that there is no result, that leaving is no fault, and what to keep; and not that it was not started"
                            .to_owned()
                    } else {
                        format!("{:?}", last_words(&seen.terminal))
                    }
                ),
            )?;
        } else {
            cx.check_control_c(
                test,
                seen.interrupted,
                asked && first_ok && last_ok && result && gone(&seen),
                format!(
                    "{asked_words}; page 1 {}; the last page {}, {}; Control+C typed in its terminal: the terminal {} the result; {left}. {LAST_PAGE_SHOWS}",
                    if seen.first.is_some() { ok_words(first_ok) } else { "never came" },
                    page_time(seen.last_page, seen.record.finished()),
                    if seen.last.is_some() { ok_words(last_ok) } else { "never came" },
                    if result { "then gave" } else { "did not give" }
                ),
            )?;
        }
    }
    // Enter, to the last page, then SIGINT to start.sh's own process alone (TASKS item 340).
    if !cx.control_c_skips(START_FILE_TEST)? {
        let mut plan = Plan::off_screen();
        plan.options = vec!["--full-screen".to_owned()];
        plan.answer = Some(Answer::Enter);
        plan.leave = Ending::StartFileOnly;
        plan.stay = Duration::from_secs(3);
        let name = label(START_FILE_TEST);
        let seen = cx.start(&at, &plan, &name)?;
        cx.keep(&seen, &name)?;
        let PastEnter {
            asked,
            first_ok,
            last_ok,
            result,
        } = past_enter(&cx.screens, &seen);
        let end = StartFileEnd {
            asked,
            first_ok,
            last_ok,
            signalled: seen.start_file.as_ref(),
            ended_by_tool: seen.ended_by_tool,
            status: seen.status.and_then(|s| s.code()),
            result,
            qemu_left: !gone(&seen),
        };
        let words = format!(
            "{}; page 1 {}; the last page {}, {}; {}; the terminal {} the result; QEMU's own error output, quoted and not judged: {}; {}",
            asked_words(asked),
            if seen.first.is_some() {
                ok_words(first_ok)
            } else {
                "never came"
            },
            page_time(seen.last_page, seen.record.finished()),
            if seen.last.is_some() {
                ok_words(last_ok)
            } else {
                "never came"
            },
            start_file_words(&seen),
            if result { "gave" } else { "did not give" },
            qemu_said(&seen.folder),
            left_words(&seen)
        );
        let (outcome, words) = start_file_row(&cx.control_c, &end, words);
        cx.add(START_FILE_TEST, outcome, words)?;
    }
    cx.add(
        FULL_SCREEN_TESTS[8],
        Outcome::NotRun,
        "on this Mac QEMU has its own window, which the start file takes; CI's package jobs on Linux and Windows refuse --full-screen (report 5)",
    )?;
    cx.add(
        FULL_SCREEN_TESTS[9],
        Outcome::ForAPerson,
        "this tool never fills the screen. Whether the page fills a Mac's screen, and Command+Tab and then Control+C, are a person's to see",
    )?;
    Ok(())
}

/// What a full-screen start that went past Enter showed (owner item 473).
#[derive(Debug, Clone, Copy)]
struct PastEnter {
    /// QEMU was asked for full-screen=on and zoom-to-fit=on.
    asked: bool,
    /// Page 1 read as the screens' page has it.
    first_ok: bool,
    /// The last page read as the screens' page has it.
    last_ok: bool,
    /// The terminal gave the record's result.
    result: bool,
}

fn past_enter(screens: &Screens, seen: &Seen) -> PastEnter {
    PastEnter {
        asked: shim::full_screen(&seen.command_line)
            && seen
                .command_line
                .iter()
                .any(|a| a.split(',').any(|p| p == "zoom-to-fit=on")),
        first_ok: seen
            .first
            .as_ref()
            .is_some_and(|s| screens.check_first(&s.rows).is_ok()),
        last_ok: seen
            .last
            .as_ref()
            .is_some_and(|s| screens.check_last(&s.rows).is_ok()),
        result: seen
            .record
            .result()
            .is_some_and(|r| start::says(&seen.terminal, r)),
    }
}

fn asked_words(asked: bool) -> &'static str {
    if asked {
        "QEMU was asked for full-screen=on and zoom-to-fit=on, and the stand-in gave it no window"
    } else {
        "QEMU was not asked for full-screen=on and zoom-to-fit=on"
    }
}

/// Whether nothing of a start ran on: QEMU is gone, and it went when it was asked to. One that the
/// start file made quit, or gave up on, counts as one that this tool had to end (TASKS item 443).
/// Each test asks for this whose words are [`left_words`] or [`ended_words`]. In every other start the
/// rule on its status looks for the same sentence ([`status::judge`]).
fn gone(seen: &Seen) -> bool {
    !seen.qemu_left && start::stayed(&seen.terminal).is_none()
}

/// What [`gone`] saw, in words.
fn left_words(seen: &Seen) -> String {
    match (seen.qemu_left, start::stayed(&seen.terminal)) {
        (false, None) => "nothing runs on".to_owned(),
        (true, None) => "QEMU was still there".to_owned(),
        (false, Some(said)) => said,
        (true, Some(said)) => format!("QEMU was still there, and {said}"),
    }
}

/// What [`START_FILE_TEST`]'s start was given, and how it ended, in words (TASKS item 340).
fn start_file_words(seen: &Seen) -> String {
    let given = match &seen.start_file {
        Some(Ok(pid)) => format!(
            "SIGINT went to start.sh's own process {pid} alone. It stands in for a Control+C that QEMU does not act on, which is not what a person's keypress sends: a person's Control+C goes to start.sh and QEMU together"
        ),
        Some(Err(_)) => "no signal was sent".to_owned(),
        None => "the start never came to the signal, so none was sent".to_owned(),
    };
    let ended = if seen.ended_by_tool {
        format!(
            "the start did not end within {} s, so this tool ended its group",
            start::GRACE.as_secs()
        )
    } else {
        match seen.status.map(|s| s.code()) {
            Some(Some(code)) => format!("the start then ended by itself, with status {code}"),
            Some(None) => "the start then ended by a signal".to_owned(),
            None => "the start gave no status".to_owned(),
        }
    };
    format!("{given}; {ended}")
}

/// The last line of QEMU's error output that is not empty, which start.sh keeps in
/// `run/qemu-said.txt`, cut to 100 characters: QEMU's own words, quoted and never judged (TASKS
/// item 340). Its last line is the one that says how it ended, such as "terminating on signal 15
/// from pid …"; its first can be anything it said while it ran. The same last line can come from
/// a start file that ended QEMU only once this tool had ended its group, so it is never judged.
fn qemu_said(folder: &Path) -> String {
    match std::fs::read_to_string(folder.join("run").join("qemu-said.txt")) {
        Ok(text) => match text.lines().rev().find(|l| !l.trim().is_empty()) {
            Some(line) => format!("{:?}", line.trim().chars().take(100).collect::<String>()),
            None => "none".to_owned(),
        },
        Err(e) => format!("not read ({e})"),
    }
}

fn start_here_names(folder: &Path, name: &str) -> bool {
    std::fs::read_to_string(folder.join("START-HERE.txt")).is_ok_and(|t| t.contains(name))
}

fn secs(d: Option<Duration>) -> String {
    d.map_or("never".to_owned(), |d| format!("{:.1} s", d.as_secs_f64()))
}

/// E4's time limit (TASKS item 375), an upper bound. Since TASKS item 374 the kernel's SMAP stop
/// has a stop line of its own, and a headless start ends QEMU about 3 s after it (TASKS item 338):
/// that ending comes first, with the stop on the screen for a dozen readings. The limit stays longer
/// than the start file's own 2 minutes without a new line in the record, so a start file without
/// that stop line still ends by itself first, as report 8's start by script did after 124.9 s.
/// The start file's words are quoted, not judged.
const E4_LIMIT: Duration = Duration::from_secs(180);

/// When the last page came, for the words "the last page …" (TASKS item 375). Without a time, a
/// start whose record has its last line had a last page that no reading of the screen fell on,
/// such as a headless start that ends QEMU within a second of it: its time is not measured. Only
/// a start whose record never finished had no last page (report 8: B7 said "after never").
fn page_time(at: Option<Duration>, finished: bool) -> String {
    match at {
        Some(d) => format!("after {:.1} s", d.as_secs_f64()),
        None if finished => {
            "came, with its time not measured: no reading of the screen fell on it".to_owned()
        }
        None => "never came".to_owned(),
    }
}

fn ok_words(ok: bool) -> &'static str {
    if ok {
        "reads as the screens' page has it"
    } else {
        "differs from the screens' page"
    }
}

/// How a start ended, in words, and that something of it ran on, if it did.
fn ended_words(seen: &Seen) -> String {
    let ended = match seen.record.result() {
        Some(result) => format!("RESULT: {result}"),
        None if seen.timed_out => "it was stopped at its time limit, with no result".to_owned(),
        None => format!("no result; {}", last_words(&seen.terminal)),
    };
    if gone(seen) {
        ended
    } else {
        format!("{ended}; {}", left_words(seen))
    }
}

/// What `start.sh` says under "Stopped." where somebody left a window or a full screen before the
/// result, once the record had begun (TASKS item 428).
const LEFT_BEFORE_THE_RESULT: [&str; 3] = [
    "There is no result, because you left before it came.",
    "If you only wanted to leave, nothing is wrong.",
    "Then please keep intuence-log.txt, which says how far it came",
];

/// Whether a start's terminal says all that `start.sh` must say to somebody who left it so, and not
/// that nothing was started: a machine ran.
fn told_of_leaving(terminal: &str) -> bool {
    start::has_row(terminal, "Stopped.")
        && LEFT_BEFORE_THE_RESULT
            .iter()
            .all(|phrase| start::says(terminal, phrase))
        && !start::says(terminal, NOT_STARTED)
}

/// The two sentences with which `start.sh` refuses a second start from one folder, each up to the
/// number of the process that it names: the first start's `start.sh`, or its QEMU. Which one comes
/// depends on how far the first start is (TASKS item 424). The second goes on in another row, with
/// the number there (TASKS item 443).
const ALREADY_RUNNING: &str = "It is already running from this folder, as process";
const EARLIER_START: &str =
    "An earlier start still runs, from this folder or from a copy of it: QEMU, as process";

/// B6's result for a second start from one folder, while the first runs there. `start.sh` must
/// refuse it before QEMU runs, in one of its two rows, and name the process that the first start
/// really has: `start_sh` or `qemu`, which this tool knows without `start.sh`'s word. `ran` says
/// whether the second ran QEMU, and `finished` whether the first came to its end all the same.
fn b6_row(
    terminal: &str,
    ran: bool,
    start_sh: Option<u32>,
    qemu: Option<u32>,
    finished: bool,
) -> (Outcome, String) {
    let rows = [
        (ALREADY_RUNNING, "start.sh", start_sh),
        (EARLIER_START, "QEMU", qemu),
    ];
    let said: Vec<_> = rows
        .into_iter()
        .filter(|(row, ..)| start::says(terminal, row))
        .collect();
    let (outcome, second) = match said.as_slice() {
        [] => (
            Outcome::Failed,
            format!(
                "the second did not say that a start runs here, but \"{}\"",
                last_words(terminal)
            ),
        ),
        [(row, whose, real)] => match (start::number_after(terminal, row), *real) {
            (None, _) => (
                Outcome::Failed,
                format!("the second said \"{row}\", and no number"),
            ),
            (Some(named), Some(real)) if named == real => (
                Outcome::Passed,
                format!("the second said \"{row} {named}\", the first's {whose}"),
            ),
            (Some(named), Some(real)) => (
                Outcome::Failed,
                format!(
                    "the second said \"{row} {named}\", and the first's {whose} is process {real}"
                ),
            ),
            (Some(named), None) => (
                Outcome::NotRun,
                format!(
                    "the second said \"{row} {named}\", and this tool did not see the number of the first's {whose}"
                ),
            ),
        },
        _ => (
            Outcome::Failed,
            "the second gave both of its refusals".to_owned(),
        ),
    };
    let beside = if ran {
        "it ran QEMU beside the first"
    } else {
        "it ran no QEMU"
    };
    let first = if finished {
        "the first finished"
    } else {
        "the first did not finish"
    };
    let outcome = if ran || !finished {
        Outcome::Failed
    } else {
        outcome
    };
    (outcome, format!("{second}; {beside}; {first}"))
}

/// The last two lines a text has that are not empty.
fn last_words(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines[lines.len().saturating_sub(2)..].join(" / ")
}

/// What the screen held at the end, in a few words.
fn describe_end(seen: &Seen) -> String {
    match &seen.final_screen {
        None => format!(
            "the screen was never read; {}",
            last_words(&seen.record.text())
        ),
        Some(screen) => {
            let rows: Vec<&str> = screen
                .rows
                .iter()
                .map(|r| r.trim())
                .filter(|r| !r.is_empty())
                .collect();
            let tail = rows[rows.len().saturating_sub(2)..].join(" / ");
            format!(
                "{:?}, {} rows of text, ending {tail:?}{}",
                screens::kind(&screen.rows),
                rows.len(),
                if seen.timed_out {
                    "; stopped at its time limit"
                } else {
                    ""
                }
            )
        }
    }
}

/// The version that a `MANIFEST.txt` gives in its first line, between the product's name and the
/// build.
fn manifest_version(text: &str) -> Option<&str> {
    let named = text.lines().next()?.strip_prefix("# ")?;
    let version = named.strip_prefix(PRODUCT)?.strip_prefix(' ')?;
    Some(version.split_once(", build ")?.0)
}

/// What the results say of the version that the package names, and of the first row that both pages
/// must have for it.
fn version_words(version: &str, title: Option<&str>) -> String {
    let named = if version.is_empty() {
        "none in the first line of MANIFEST.txt".to_owned()
    } else {
        format!("{version}, from MANIFEST.txt")
    };
    match title {
        Some(row) => format!("{named}. First row of both pages: {row:?}"),
        None => format!("{named}. No first row is right, so every page fails"),
    }
}

/// Where B5 changes one byte of `MANIFEST.txt`: the first digit of its first checksum line, so
/// the line still reads as a checksum and the start file must name the file it is for. The lines
/// before it are comments, which the start file does not read: a letter changed there changes
/// nothing that it checks (report 6, TASKS item 258).
fn manifest_flip(text: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        if body.split_once("  ").is_some_and(|(hash, name)| {
            hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && !name.is_empty()
        }) {
            return Some(at);
        }
        at += line.len();
    }
    None
}

/// D9 on a screen with no pages: `lines` rows of text on the screen at the end, whether page 1
/// came, and how many lines the record has. A screen that stays black while the record stays
/// empty is QEMU's firmware giving nothing at that size, so the package was never reached: not
/// run, and no failure of the package (report 6, TASKS item 258: 640 by 360).
///
/// `lines` is `None` where no screen of QEMU's was read. Then nothing says that its firmware ran, so that
/// is a failure and not "not run": the start may have been refused before any machine (TASKS item 474).
fn d9_small(lines: Option<usize>, page: bool, record_lines: usize) -> (Outcome, String) {
    let Some(lines) = lines else {
        return (
            Outcome::Failed,
            format!(
                "no screen of QEMU's was read, and the record of this start has {record_lines} lines"
            ),
        );
    };
    if lines == 0 && !page && record_lines == 0 {
        return (
            Outcome::NotRun,
            "QEMU's firmware left the screen black and wrote no line, so the package was never reached at this size".to_owned(),
        );
    }
    (
        if !page && lines > 0 {
            Outcome::Passed
        } else {
            Outcome::Failed
        },
        format!("no page; {lines} rows of the log's lines on the screen at the end"),
    )
}

/// Keeps the record that the start `seen` left, beside its terminal's words in `top`, as
/// `record-<label>.txt`. Starts share a folder, and each moves the record before it aside, so
/// without this only the last two of a group are left (report 6, TASKS item 258). `top` lies in
/// the results' folder (C7). A start that wrote no record of its own keeps nothing, also where an
/// older start's stands in its folder (TASKS item 474).
fn keep_record(seen: &Seen, top: &Path, label: &str) -> Result<Option<PathBuf>> {
    let Some(bytes) = &seen.own_record else {
        return Ok(None);
    };
    let kept = top.join(format!("record-{label}.txt"));
    std::fs::write(&kept, bytes)?;
    Ok(Some(kept))
}

/// How long a start of E5's without a window may take. Where nothing of ours runs, the start file ends it after its own
/// 2 minutes without a new line in the record, so the limit has to be longer than those.
const E5_LIMIT: Duration = Duration::from_secs(180);

/// A start of E5's without a window. The start file ends it itself. At its limit, which none should reach, it is ended
/// as a person ends it, by Control+C's signal.
fn e5_headless() -> Plan {
    let mut plan = Plan::headless();
    plan.limit = E5_LIMIT;
    plan.at_limit = Some(Ending::Interrupt);
    plan
}

/// E5's starts with the memory changed to `mib` MiB behind the start file's back, each with how it is made. Two sizes
/// are started in a window, too, kept off the screen. That one never ends by itself, so it is ended at its limit as a
/// person ends it, by closing it through QEMU's monitor, and its terminal then shows what a tester reads.
fn e5_plans(mib: u32) -> Vec<(&'static str, Plan)> {
    let mut plans = vec![("with --headless", e5_headless())];
    if [64, 96].contains(&mib) {
        let mut plan = Plan::off_screen();
        plan.limit = Duration::from_secs(120);
        plan.at_limit = Some(Ending::Quit);
        plans.push(("in a window", plan));
    }
    for (_, plan) in &mut plans {
        plan.change = Change::Memory(mib);
    }
    plans
}

/// D9 on a built file whose kernel draws on a part of the screen, `want` in size (owner item 627). `shown` is
/// what that part showed. The change must have reached its place: the part that was read, and the screen that
/// the kernel lent to another program, are both `want`. Otherwise the start shows nothing for D9.
fn d9_built(
    want: part::Size,
    read: Option<part::Size>,
    record: &Record,
    shown: (Outcome, String),
) -> (Outcome, String) {
    if let Some(words) = elsewhere(want, read, record) {
        return (Outcome::NotRun, words);
    }
    let (outcome, words) = shown;
    let (outcome, result) = match record.result() {
        Some(result) if result.contains("Please report it.") => (Outcome::Failed, result),
        Some(result) => (outcome, result),
        None => (Outcome::Failed, "none in the record"),
    };
    (
        outcome,
        format!(
            "{words}; RESULT: {result} The kernel drew on the top left {} of QEMU's picture, by its own line in the record. What stands outside is the firmware's, and no fault. Not seen: the loader and the firmware with a really small screen",
            size(Some(want))
        ),
    )
}

/// A size in words.
fn size(size: Option<part::Size>) -> String {
    size.map_or("no size at all".to_owned(), |(w, h)| format!("{w} by {h}"))
}

/// What the record says instead, if the planted size `want` isn't both the one that the kernel drew on, `read`, and the
/// one that it lent to another program.
fn elsewhere(want: part::Size, read: Option<part::Size>, record: &Record) -> Option<String> {
    let lent = part::lent(record);
    (lent != Some(want) || read != Some(want)).then(|| {
        format!(
            "the planted {} didn't reach its place: the kernel drew on {}, and lent {} to another program",
            size(Some(want)),
            size(read),
            size(lent)
        )
    })
}

/// What a screen without pages showed at its end: the kernel's lines, each row whole.
fn lines_shown(screen: Option<&Screen>, page: bool, record: &Record) -> (Outcome, String) {
    if page {
        return (Outcome::Failed, "a page came".to_owned());
    }
    let Some(screen) = screen else {
        return (
            Outcome::Failed,
            "no picture of the part was read".to_owned(),
        );
    };
    match part::lines_of(&screen.rows, record, 80) {
        Ok((rows, 0)) => (
            Outcome::Passed,
            format!("no page; {rows} rows at the end, each whole and as the record has it"),
        ),
        Ok((rows, behind)) => (
            Outcome::NotRun,
            format!(
                "no page; {rows} whole rows, but the last picture is older than the record's last {behind} rows"
            ),
        ),
        Err(why) => (
            Outcome::Failed,
            format!("no page, and not each row is whole: {why}"),
        ),
    }
}

/// The check that has page 1's last mark, as the record names it.
const LAST_CHECK: &str = "console screen sections";

/// D4 where page 1's last mark is no dot but `want`: a picture has all the marks, that one last, and they
/// stood for the second that TASKS item 426 gives. A second that is kept after a dot alone passes every
/// other start.
///
/// `full` is how long they were seen to stand. It can be too short by the time between two readings, and never
/// too long by more than that.
fn last_mark(
    rows: Option<&[String]>,
    full: Option<Duration>,
    slowest: Duration,
    record: &Record,
    want: char,
) -> (Outcome, String) {
    let begun = record.last_begun().unwrap_or_default();
    let verdict = record.verdict().unwrap_or_default();
    let named = if want == 'X' {
        verdict.failed_names().contains(&LAST_CHECK)
    } else {
        verdict.not_measured.iter().any(|name| name == LAST_CHECK)
    };
    if begun != [LAST_CHECK] || !named {
        return (
            Outcome::NotRun,
            format!(
                "the fault isn't at page 1's last mark: the record's last begin line names {:?}, and its verdict {} {LAST_CHECK:?} so",
                begun.join(record::BEGINS_BETWEEN),
                if named { "names" } else { "doesn't name" }
            ),
        );
    }
    let (Some(rows), Some(full)) = (rows, full) else {
        return (
            Outcome::Failed,
            "page 1 was never read, or never seen to leave".to_owned(),
        );
    };
    if slowest > Duration::from_millis(500) {
        return (
            Outcome::NotRun,
            format!(
                "the screen was read only every {:.2} s, too seldom to see a second",
                slowest.as_secs_f64()
            ),
        );
    }
    let marks: Vec<char> = start::marks(rows).collect();
    let right = marks.len() == verdict.ran as usize
        && marks.last() == Some(&want)
        && full + slowest >= Duration::from_secs(1);
    (
        if right {
            Outcome::Passed
        } else {
            Outcome::Failed
        },
        format!(
            "page 1 read last with {} of {} marks, the last one {:?}; it stood for {:.2} s after that one, read at least every {:.2} s",
            marks.len(),
            verdict.ran,
            marks.last().map_or(String::new(), char::to_string),
            full.as_secs_f64(),
            slowest.as_secs_f64()
        ),
    )
}

/// E7 with a panic once the last page is up: whether the page was up when the kernel panicked.
/// A reading of the screen shows it, or else the record: the kernel draws the last page and then
/// writes its result (`framekernel/src/alpha.rs`, `finished`), so a result before the panic's first
/// line means the page had been drawn. The panic can follow at once, before any reading.
fn panicked_on_page_two(last_page_seen: bool, record: &Record) -> bool {
    last_page_seen || record.result_before_panic()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::start_sh;

    /// `start.sh`'s two refusals of a second start (TASKS item 424), with `n` as the number.
    fn refusals(n: u32) -> [String; 2] {
        [
            start_sh::rows(
                &[
                    "",
                    "It is already running from this folder, as process $other.",
                    "Close its window first.",
                    "If it is not running, delete the folder run and start this again.",
                    "",
                    "@NAME@ was not started.",
                ],
                &[("$other", &n.to_string())],
            ),
            start_sh::rows(
                &[
                    "",
                    "An earlier start still runs, from this folder or from a copy of it: QEMU, as",
                    "process $left.",
                    "If you see its window, close it. If you see none, type this line here,",
                    "and press Enter. It ends that QEMU and nothing else:",
                    "  kill $left",
                    "Then start this again.",
                    "",
                    "@NAME@ was not started.",
                ],
                &[("$left", &n.to_string())],
            ),
        ]
    }

    /// Every sentence of the start file's that this file looks for on a terminal. Where the start
    /// file changes its words, this fails at once, and not only at the next real start: TASKS item
    /// 428 moved one that the full screen's test looked for.
    #[test]
    fn the_start_file_has_each_phrase_that_this_file_looks_for() {
        // Each search that takes its words by a name, in the order of the code.
        let by_name: [(&str, &[&str]); 13] = [
            // B4: the words of a question, which nobody may be asked.
            ("w", &[]),
            // B3: the version that this tool made up for QEMU.
            ("version", &[]),
            // B5: a file of the package's.
            ("name", &[]),
            // E1 and E2: a word of the kernel's.
            ("word", &[]),
            ("sentence", &[NOT_BOTH, NO_TERMINAL]),
            ("NOT_STARTED", &[NOT_STARTED]),
            ("l", &start::BEFORE_ENTER),
            ("STOPPED_NOT_STARTED", &[STOPPED_NOT_STARTED]),
            // The full screen's: the result in the record.
            ("r", &[]),
            ("phrase", &LEFT_BEFORE_THE_RESULT),
            // This one must not be there, so no real start would show that it has other words now.
            ("NOT_STARTED", &[NOT_STARTED]),
            // B6: whether the row is there, and then its number.
            ("row", &[ALREADY_RUNNING, EARLIER_START]),
            ("row", &[ALREADY_RUNNING, EARLIER_START]),
        ];
        let mut phrases = start_sh::looked_for(include_str!("groups.rs"), &by_name).unwrap();
        // The checker of the package's files names this one, and not the start file.
        phrases.retain(|phrase| *phrase != "KERNEL.VNBF");
        for phrase in phrases {
            assert!(start_sh::has(phrase), "{phrase}");
        }
        // These are whole rows. As a part of another one, such a sentence says something else.
        for row in ["Stopped.", NOT_STARTED, STOPPED_NOT_STARTED] {
            assert!(start_sh::has_row(row), "{row}");
        }
    }

    #[test]
    fn whoever_leaves_page_1_is_told_all_of_it() {
        let started = [
            "It is running in its own window. To leave, close that window.",
            "If you do not see it, it may be behind other windows or on another desktop.",
        ];
        let all = [
            "",
            "Stopped.",
            "There is no result, because you left before it came.",
            "If you only wanted to leave, nothing is wrong.",
            "Had no new dot come for @QUIET_WORDS@, or had its page given way to small",
            "technical lines? Then please keep @LOG@, which says how far it",
            "came, and try again: each start is a new one.",
            "If that happens again, please report it. START-HERE.txt says how.",
        ];
        let of = |rows: &[&str]| {
            let all = [&started[..], rows].concat();
            told_of_leaving(&start_sh::rows(&all, &[]))
        };
        assert!(of(&all));
        // Without any one of the rows that it asks for.
        for missing in [1, 2, 3, 5] {
            let mut rows = all.to_vec();
            let row = rows.remove(missing);
            assert!(!of(&rows), "without {row:?}");
        }
        // The words that Alpha 1's file has there, which this one has only without a window.
        assert!(!of(&[
            "",
            "Stopped.",
            "Did it end by itself, had no new dot come for @QUIET_WORDS@, or had its page given",
            "way to small technical lines? Then please keep @LOG@, which says how",
            "far it came, and try again: each start is a new one.",
        ]));
        // Beside the words for a start whose machine never ran.
        let not_started = ["", "@NAME@ was not started."];
        assert!(!of(&[&all[..], &not_started].concat()));
    }

    #[test]
    fn a_start_whose_qemu_did_not_end_when_asked_is_not_gone() {
        // An otherwise good start, with `before` in front of its result on the terminal.
        let result = "all 87 checks passed.";
        let lines = [
            format!("{}{}{result}", record::KERNEL, record::RESULT),
            record::LAST.to_owned(),
        ];
        let gives = start_sh::rows(
            &[
                "",
                "@NAME@ started, checked itself and finished. Its result:",
                "  $shown",
            ],
            &[("$shown", result)],
        );
        let start = |before: &str, qemu_left| Seen {
            record: Record::parse(lines.join("\r\n").as_bytes()),
            terminal: format!("{before}{gives}"),
            qemu_left,
            ..Seen::default()
        };
        let ended = format!("RESULT: {result}");
        let words = |seen: &Seen| (gone(seen), left_words(seen), ended_words(seen));
        assert_eq!(
            words(&start("", false)),
            (true, "nothing runs on".to_owned(), ended.clone())
        );
        let there = "QEMU was still there";
        assert_eq!(
            words(&start("", true)),
            (false, there.to_owned(), format!("{ended}; {there}"))
        );
        for stayed in start_sh::qemu_stayed() {
            let said = start::stayed(&stayed).unwrap();
            assert_eq!(
                words(&start(&stayed, false)),
                (false, said.clone(), format!("{ended}; {said}"))
            );
            let both = format!("{there}, and {said}");
            assert_eq!(
                words(&start(&stayed, true)),
                (false, both.clone(), format!("{ended}; {both}"))
            );
        }
    }

    const START_SH: Option<u32> = Some(4711);
    const QEMU: Option<u32> = Some(4722);

    #[test]
    fn b6_takes_either_refusal_with_the_running_ones_number() {
        let (outcome, seen) = b6_row(&refusals(4711)[0], false, START_SH, QEMU, true);
        assert_eq!(outcome, Outcome::Passed, "{seen}");
        assert_eq!(
            seen,
            "the second said \"It is already running from this folder, as process 4711\", \
             the first's start.sh; it ran no QEMU; the first finished"
        );
        let (outcome, seen) = b6_row(&refusals(4722)[1], false, START_SH, QEMU, true);
        assert_eq!(outcome, Outcome::Passed, "{seen}");
        assert_eq!(
            seen,
            "the second said \"An earlier start still runs, from this folder or from a copy of it: \
             QEMU, as process 4722\", the first's QEMU; it ran no QEMU; the first finished"
        );
    }

    /// The second sentence goes on in another row since TASKS item 443. So each of the two is broken
    /// once at each of its spaces, the one right before the number among them.
    #[test]
    fn b6_reads_the_number_wherever_the_sentence_is_broken() {
        let [one, two] = [&refusals(4711)[0], &refusals(4722)[1]];
        assert!(two.contains(" QEMU, as\nprocess 4722.\n"), "{two}");
        for (right, begins, number) in [(one, "It is", "4711."), (two, "An earlier", "4722.")] {
            let sentence = right.find(begins).unwrap()..right.find(number).unwrap();
            for (at, _) in right[sentence.clone()].match_indices([' ', '\n']) {
                let (before, rest) = right.split_at(sentence.start + at);
                let broken = format!("{before}\r\n  {}", &rest[1..]);
                let (outcome, seen) = b6_row(&broken, false, START_SH, QEMU, true);
                assert_eq!(outcome, Outcome::Passed, "{broken:?}: {seen}");
            }
        }
    }

    #[test]
    fn b6_fails_for_another_number_and_says_both() {
        // Each row with the number that would be right in the other one, and with a third.
        for (row, named, real) in [
            (0, 4722, 4711),
            (0, 99, 4711),
            (1, 4711, 4722),
            (1, 99, 4722),
        ] {
            let (outcome, seen) = b6_row(&refusals(named)[row], false, START_SH, QEMU, true);
            assert_eq!(outcome, Outcome::Failed, "{seen}");
            assert!(seen.contains(&format!("as process {named}\"")), "{seen}");
            assert!(seen.contains(&format!("is process {real};")), "{seen}");
        }
    }

    #[test]
    fn b6_fails_without_one_refusal_that_names_a_process() {
        let [one, two] = refusals(4722);
        // `start.sh`'s third refusal: it could not tell what the process is.
        let unsure = start_sh::rows(
            &[
                "An earlier start may still run, from this folder or from a copy of it, as",
                "process $left.",
            ],
            &[("$left", "4722")],
        );
        let none = two.replace("process 4722.", "process.");
        for terminal in ["", &unsure, &none, &format!("{one}{two}")] {
            let (outcome, seen) = b6_row(terminal, false, START_SH, QEMU, true);
            assert_eq!(outcome, Outcome::Failed, "{seen}");
        }
    }

    #[test]
    fn b6_fails_where_the_second_ran_qemu_or_the_first_did_not_finish() {
        for right in [&refusals(4711)[0], &refusals(4722)[1]] {
            for (ran, finished) in [(true, true), (false, false), (true, false)] {
                let (outcome, seen) = b6_row(right, ran, START_SH, QEMU, finished);
                assert_eq!(outcome, Outcome::Failed, "{seen}");
                assert_eq!(seen.contains("it ran QEMU beside the first"), ran, "{seen}");
                assert_eq!(seen.contains("the first finished"), finished, "{seen}");
            }
        }
    }

    #[test]
    fn b6_is_not_run_where_the_running_ones_number_is_not_known() {
        let right = &refusals(4722)[1];
        let outcome =
            |ran, start_sh, qemu, finished| b6_row(right, ran, start_sh, qemu, finished).0;
        assert_eq!(outcome(false, START_SH, None, true), Outcome::NotRun);
        // A fault that is seen all the same is still one.
        assert_eq!(outcome(false, START_SH, None, false), Outcome::Failed);
        assert_eq!(outcome(true, START_SH, None, true), Outcome::Failed);
        // The other row's number is not needed.
        assert_eq!(outcome(false, None, QEMU, true), Outcome::Passed);
    }

    #[test]
    fn nothing_passes_that_rests_on_a_record_with_a_hole() {
        let hole = Some("start x: the record isn't whole");
        let on = |hole, outcome| resting_on(hole, outcome, "as it must be".to_owned());
        for outcome in [Outcome::Passed, Outcome::ForAPerson] {
            let (now, words) = on(hole, outcome);
            assert_eq!(now, Outcome::NotRun);
            assert!(
                words.starts_with("start x:") && words.ends_with("as it must be"),
                "{words}"
            );
        }
        // A failure stays one, and so does a test that didn't run.
        for outcome in [Outcome::Failed, Outcome::NotRun] {
            assert_eq!(on(hole, outcome), (outcome, "as it must be".to_owned()));
        }
        for outcome in [Outcome::Passed, Outcome::ForAPerson, Outcome::Failed] {
            assert_eq!(on(None, outcome).0, outcome);
        }
    }

    #[test]
    fn control_c_rows_are_not_run_only_where_it_cannot_reach() {
        // The real run of TASKS item 302's T12 to T14: alpha-qa, started as a script's background
        // job, had SIGINT ignored, and two full-screen rows said FAILED for that cause, not the
        // package's.
        let test = FULL_SCREEN_TESTS[4];
        let seen = || "the start did not stop".to_owned();
        let failed = (Outcome::Failed, seen());
        let not_run = (Outcome::NotRun, CONTROL_C_IGNORED.to_owned());
        // Control+C reaches the start: a start file whose trap is broken is FAILED.
        assert_eq!(
            control_c_row(&Reach::Reaches, test, true, false, seen()),
            failed
        );
        // It is ignored in this run: not run, whether the start passed or not.
        assert_eq!(
            control_c_row(&Reach::Ignored, test, true, false, seen()),
            not_run
        );
        assert_eq!(
            control_c_row(&Reach::Ignored, test, true, true, seen()),
            not_run
        );
        // A start of the list that was never given Control+C, since it ended by itself before its
        // limit: judged, as the Founder's ruling on T15 says.
        assert_eq!(
            control_c_row(&Reach::Ignored, "E11", false, false, seen()),
            failed
        );
        assert_eq!(
            control_c_row(&Reach::Ignored, "E11", false, true, seen()),
            (Outcome::Passed, seen())
        );
        // A check that could not tell leaves the test judged.
        let unknown = Reach::Unknown("its shell could not be started".to_owned());
        assert_eq!(control_c_row(&unknown, test, true, false, seen()), failed);
        // E3's two, whose result reads only the record from before Control+C: judged.
        for e3 in ["E3", "E3, an older processor"] {
            assert_eq!(
                control_c_row(&Reach::Ignored, e3, true, false, seen()),
                failed
            );
        }
        // Five of the seven of the Founder's ruling: the full-screen tests that type Control+C, and
        // F2's and E11's starts, which are given its signal. TASKS item 340 adds the sixth, whose
        // start sends SIGINT to start.sh alone. The Founder took E5's two off the list (TASKS item
        // 476), since those starts have to end by themselves.
        assert_eq!(
            CONTROL_C_TESTS.to_vec(),
            [
                FULL_SCREEN_TESTS[4],
                FULL_SCREEN_TESTS[5],
                FULL_SCREEN_TESTS[6],
                "full screen, Enter, to the last page, then SIGINT to start.sh alone",
                "F2, Control+C",
                "E11",
            ]
        );
        // No name of E5's is on the list, so a start of it that was given Control+C at its limit
        // is judged there too.
        for mib in memory::SIZES {
            let ways = e5_plans(mib).into_iter().map(|(way, _)| way);
            for way in ways.chain(["in the start file"]) {
                let e5 = format!("E5, {mib} MiB, {way}");
                assert!(!CONTROL_C_TESTS.contains(&e5.as_str()), "{e5}");
                assert_eq!(
                    control_c_row(&Reach::Ignored, &e5, true, false, seen()),
                    failed
                );
            }
        }
    }

    /// A start file planted as the tool starts one: `commands` run by `/bin/sh` through
    /// `wrapper`, which first sets SIGINT's disposition as a parent does, in a process group of
    /// its own. The commands make the file given to them as `$1` once their trap is set, which
    /// this waits for up to 5 s. Gives the start, whether its trap was set, and its folder.
    fn planted_start_file(wrapper: &[&str], commands: &str) -> (system::Started, bool, PathBuf) {
        let folder = system::temporary("control-c").unwrap();
        let ready = folder.join("ready");
        let start = system::Started::spawn(
            std::process::Command::new(wrapper[0])
                .args(&wrapper[1..])
                .args(["/bin/sh", "-c", commands, "start"])
                .arg(&ready),
        )
        .unwrap();
        let since = std::time::Instant::now();
        while !ready.exists() && since.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        (start, ready.exists(), folder)
    }

    /// Control+C's signal to `start`'s group, as F2's, E11's and E5's starts are given it; then
    /// the start ended as `start.rs` ends one that did not end when asked (`Started::end`).
    /// Gives whether the signal was sent, whether the start stopped on it within 2 s, and whether
    /// its group was gone within 5 s of being ended.
    fn given_control_c(start: &mut system::Started) -> (Result<()>, bool, bool) {
        let sent = start.signal("INT");
        let stopped = start
            .wait(Duration::from_secs(2))
            .is_ok_and(|s| s.is_some());
        let _ = start.end();
        let since = std::time::Instant::now();
        while system::group_alive(start.group) && since.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        (sent, stopped, !system::group_alive(start.group))
    }

    #[test]
    fn a_start_file_that_ignores_control_c_itself_stays_failed() {
        // The Founder's control (TASKS item 302, T15): Control+C's signal reaches what the tool
        // starts, and a start file ignores it itself, as one whose trap is broken does. From
        // inside, that looks as a run with SIGINT ignored does. The check reads no start file and
        // says that Control+C reaches, so the row is judged, and FAILED.
        let wrapper = system::with_sigint("DEFAULT");
        let reach = system::control_c_through(&wrapper);
        assert_eq!(reach, Reach::Reaches);
        let (mut start, trapped, folder) =
            planted_start_file(&wrapper, r#"trap '' INT; : > "$1"; sleep 30"#);
        let (sent, stopped, gone) = given_control_c(&mut start);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(trapped, "the start file never set its trap");
        assert_eq!(sent, Ok(()));
        assert!(
            !stopped,
            "the start file that ignores Control+C stopped on it"
        );
        assert!(gone, "its group was not ended");
        let (outcome, _) = control_c_row(
            &reach,
            FULL_SCREEN_TESTS[5],
            true,
            stopped,
            "it did not stop on Control+C".to_owned(),
        );
        assert_eq!(outcome, Outcome::Failed);
    }

    #[test]
    fn an_ignored_control_c_changes_the_verdict_and_not_the_ending() {
        // The Founder's ruling on T15: in a run where Control+C reaches no start, E11's start is
        // still given its signal and ended as before, and only its verdict is "not run". E5's are
        // ended so too, and are judged (TASKS item 476). A start file whose trap is right, which stops on Control+C where it reaches it:
        let commands = r#"trap "exit 130" INT; : > "$1"; sleep 30"#;
        let reaching = system::with_sigint("DEFAULT");
        let (mut start, trapped, folder) = planted_start_file(&reaching, commands);
        let (_, stopped_where_it_reaches, _) = given_control_c(&mut start);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(trapped, "the start file never made its file");
        assert!(
            stopped_where_it_reaches,
            "the start file did not stop on Control+C where it reaches it"
        );
        // Under a run that ignores it, the same start file never stops, and is ended as before.
        let ignoring = system::with_sigint("IGNORE");
        let reach = system::control_c_through(&ignoring);
        let (mut start, trapped, folder) = planted_start_file(&ignoring, commands);
        let (sent, stopped, gone) = given_control_c(&mut start);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(reach, Reach::Ignored);
        assert!(trapped, "the start file never made its file");
        assert_eq!(sent, Ok(()));
        assert!(!stopped, "the start stopped on an ignored Control+C");
        assert!(gone, "its group was not ended: the ending changed");
        for (test, outcome) in [
            ("E11", Outcome::NotRun),
            ("E5, 64 MiB, with --headless", Outcome::Failed),
        ] {
            assert_eq!(
                control_c_row(&reach, test, true, false, "did not stop".to_owned()).0,
                outcome,
                "{test}"
            );
        }
    }

    #[test]
    fn the_start_file_test_passes_only_where_start_sh_ended_qemu_itself() {
        // TASKS item 340: the last page's Control+C test passes whether start.sh's trap works or
        // not. This test sends SIGINT to start.sh alone, and passes only where start.sh then
        // ended QEMU itself and gave the result.
        let signalled: std::result::Result<u32, Unsure> = Ok(412);
        let all = StartFileEnd {
            asked: true,
            first_ok: true,
            last_ok: true,
            signalled: Some(&signalled),
            ended_by_tool: false,
            status: Some(0),
            result: true,
            qemu_left: false,
        };
        let seen = || "what was seen".to_owned();
        let row = |reach: &Reach, end: StartFileEnd<'_>| start_file_row(reach, &end, seen());
        assert_eq!(row(&Reach::Reaches, all), (Outcome::Passed, seen()));
        // FAILED: T15's control copy, whose start.sh ignores the signal, so the tool ended its
        // group; a status that is not 0; no result; QEMU left; a page that is wrong; no full
        // screen asked for; the start never came to the signal.
        let failures = [
            StartFileEnd {
                ended_by_tool: true,
                ..all
            },
            StartFileEnd {
                status: Some(130),
                ..all
            },
            StartFileEnd {
                status: None,
                ..all
            },
            StartFileEnd {
                result: false,
                ..all
            },
            StartFileEnd {
                qemu_left: true,
                ..all
            },
            StartFileEnd {
                last_ok: false,
                ..all
            },
            StartFileEnd {
                first_ok: false,
                ..all
            },
            StartFileEnd {
                asked: false,
                ..all
            },
            StartFileEnd {
                signalled: None,
                ..all
            },
        ];
        for end in failures {
            assert_eq!(row(&Reach::Reaches, end).0, Outcome::Failed, "{end:?}");
            assert_eq!(
                row(&Reach::Unknown("x".to_owned()), end).0,
                Outcome::Failed,
                "{end:?}"
            );
        }
        // Not run: in a run where Control+C reaches no start, as T15's seven.
        assert_eq!(
            row(&Reach::Ignored, all),
            (Outcome::NotRun, CONTROL_C_IGNORED.to_owned())
        );
        // Not run, with no signal sent, where start.sh could not be found for sure (the
        // Founder's choice 1): the words name the check and what was seen, and point at the
        // start file where the check reads what it does.
        let unsure = |check, package| -> std::result::Result<u32, Unsure> {
            Err(Unsure {
                check,
                seen: "process 412 runs \"/bin/sh other.sh\"".to_owned(),
                package,
            })
        };
        for (check, package) in [
            (crate::start_file::LINE, true),
            (crate::start_file::UNCHANGED, false),
        ] {
            let not_found = unsure(check, package);
            let end = StartFileEnd {
                signalled: Some(&not_found),
                // Whatever else the start showed: no signal went, so the test was not made.
                ended_by_tool: true,
                ..all
            };
            let (outcome, words) = row(&Reach::Reaches, end);
            assert_eq!(outcome, Outcome::NotRun);
            assert!(words.contains("no signal was sent"), "{words}");
            assert!(words.contains(check), "{words}");
            assert!(words.contains("other.sh"), "{words}");
            assert_eq!(
                words.contains("change in the start file"),
                package,
                "{words}"
            );
        }
        // The last page's Control+C test says what it shows, and what it does not.
        assert!(LAST_PAGE_SHOWS.contains("not start.sh's own trap"));
    }

    #[test]
    fn qemu_said_quotes_its_last_line() {
        // TASKS item 340's real run: QEMU's first line was a message it gave while it ran, and
        // its last said how it ended, which the plan meant to quote. A trailing newline and an
        // empty line after it do not make the quote empty.
        let folder = system::temporary("qemu-said").unwrap();
        std::fs::create_dir(folder.join("run")).unwrap();
        let said = |text: &str| {
            std::fs::write(folder.join("run").join("qemu-said.txt"), text).unwrap();
            qemu_said(&folder)
        };
        let ending =
            "qemu-system-x86_64: terminating on signal 15 from pid 412 (<unknown process>)";
        let quoted = said(&format!(
            "qemu-system-x86_64: a message while it ran\n{ending}\n\n"
        ));
        let empty = said("");
        let blank = said("\n  \n");
        let long = said(&"x".repeat(150));
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(
            quoted,
            format!("{:?}", ending.chars().take(100).collect::<String>())
        );
        assert_eq!(empty, "none");
        assert_eq!(blank, "none");
        assert_eq!(long, format!("{:?}", "x".repeat(100)));
    }

    #[test]
    fn d9_is_not_run_where_the_firmware_gives_nothing() {
        // Report 6 (TASKS item 258): at 640 by 360, QEMU's firmware left the screen black and
        // wrote no line in 150 s, so the package was never reached; the tool counted a failure.
        assert_eq!(d9_small(Some(0), false, 0).0, Outcome::NotRun);
        assert_eq!(d9_small(Some(8), false, 520).0, Outcome::Passed);
        assert_eq!(d9_small(Some(0), false, 520).0, Outcome::Failed);
        assert_eq!(d9_small(Some(25), true, 520).0, Outcome::Failed);
    }

    /// A record of a kernel that draws on 640 by 360, with `result`.
    fn small_record(result: &str) -> Record {
        let text = format!(
            "intuence-kernel: console: framebuffer 640x360 at 0x80000000, stride 5120\n\
             intuence-kernel: display: lent as 450 pages; display_info told its holder 640 by 360 pixels, 5120 bytes\n\
             intuence-kernel: alpha: RESULT: {result}\n\
             intuence-kernel: M1 entry complete; halting\n"
        );
        Record::parse(text.as_bytes())
    }

    const GOOD_RESULT: &str = "85 of 89 checks passed. 1 FAILED, as expected here.";

    #[test]
    fn a_built_file_shows_something_for_d9_only_where_its_change_took_place() {
        let shown = || (Outcome::Passed, "what it showed".to_owned());
        let small = Some((640, 360));
        let record = small_record(GOOD_RESULT);
        let (outcome, words) = d9_built((640, 360), small, &record, shown());
        assert_eq!(outcome, Outcome::Passed, "{words}");
        assert!(
            words.starts_with("what it showed; RESULT: 85 of 89"),
            "{words}"
        );
        assert!(words.contains("the firmware's, and no fault"), "{words}");
        // The whole picture was read, or nothing, or the loan names another size, or no loan was made.
        let other = Record::parse(
            record
                .lines
                .join("\n")
                .replace("640 by 360", "1280 by 800")
                .as_bytes(),
        );
        let none = Record::parse(
            record
                .lines
                .join("\n")
                .replace("lent as", "kept as")
                .as_bytes(),
        );
        for (read, record) in [
            (Some((1280, 800)), &record),
            (None, &record),
            (small, &other),
            (small, &none),
        ] {
            let (outcome, words) = d9_built((640, 360), read, record, shown());
            let lent = part::lent(record);
            assert_eq!(
                outcome,
                Outcome::NotRun,
                "read {read:?}, lent {lent:?}: {words}"
            );
            assert!(words.contains("didn't reach its place"), "{words}");
        }
        // What was shown decides, and a result that asks for a report, or none, fails it.
        let bad = (Outcome::Failed, "a cut row".to_owned());
        let asks = small_record("84 of 89 checks passed. 2 FAILED. Please report it.");
        let silent = Record::parse(
            record
                .lines
                .join("\n")
                .replace("RESULT", "result")
                .as_bytes(),
        );
        for (record, shown, what) in [
            (&record, bad, "a cut row"),
            (&asks, shown(), "a request for a report"),
            (&silent, shown(), "no result"),
        ] {
            let (outcome, words) = d9_built((640, 360), small, record, shown);
            assert_eq!(outcome, Outcome::Failed, "{what}: {words}");
        }
    }

    /// A file that isn't shown to be the tested one is no failure of the system, and nothing is said of its plant.
    #[test]
    fn k12_s_file_counts_only_when_it_is_the_tested_one_but_for_the_loader() {
        for (judged, outcome, begins, patch) in [
            (
                Ok("all but one"),
                Outcome::Passed,
                "all but one. The tested package's SHA-256 is aa, and that of the copy with nothing planted bb",
                true,
            ),
            (
                Err("the kernel differs"),
                Outcome::NotRun,
                "the kernel differs. The tested package's SHA-256 is aa, and that of the copy with nothing planted bb",
                false,
            ),
        ] {
            let judged = judged.map(str::to_owned).map_err(str::to_owned);
            let (said, words) = k12_compared(judged, "aa", "bb");
            assert_eq!(said, outcome, "{words}");
            assert!(words.starts_with(begins), "{words}");
            assert_eq!(words.contains(K12_PATCH), patch, "{words}");
        }
    }

    #[test]
    fn k12_says_why_the_program_s_page_was_not_reached() {
        let text = small_record(GOOD_RESULT).lines.join("\n");
        let right = text
            .replace("640x360", "640x400")
            .replace("640 by 360", "640 by 400");
        let of = |text: &str| Record::of(text.as_bytes(), record::Last::ChecksEnded);
        let size = Some((640, 400));
        // Both sizes are the loader's, and nothing stopped the start: the page is there to be read.
        assert_eq!(k12_without_a_page(size, &of(&right), None), None);
        for (read, record) in [
            (Some((1280, 800)), of(&right)),
            (None, of(&right)),
            (size, of(&text)),
        ] {
            let (outcome, words) = k12_without_a_page(read, &record, None).unwrap();
            assert_eq!(outcome, Outcome::NotRun);
            assert!(
                words.starts_with("the planted 640 by 400 didn't reach its place"),
                "{words}"
            );
        }
        // A program that refuses this size has failed. One that rests on a check that didn't pass has not.
        for (why, judged) in [
            ("not on this screen: 640x400", Outcome::Failed),
            (
                "not started, because its check did not pass",
                Outcome::NotRun,
            ),
        ] {
            let record = of(&format!(
                "{right}\n{}{why}\n{}\n",
                program_lines::PROGRAM,
                record::CHECKS_ENDED
            ));
            let stop = Stop::NoLine(LINES.started);
            let (outcome, words) = k12_without_a_page(size, &record, Some(&stop)).unwrap();
            assert_eq!(outcome, judged, "{words}");
            assert!(words.contains(why), "{words}");
        }
        let (outcome, words) =
            k12_without_a_page(size, &of(&right), Some(&Stop::NoNewPage)).unwrap();
        assert_eq!(outcome, Outcome::NotRun);
        assert!(words.contains("no other page stood still"), "{words}");
    }

    #[test]
    fn a_small_screen_shows_no_page_and_whole_rows_to_the_record_s_end() {
        let record = small_record(GOOD_RESULT);
        let bar = crate::letters::UNKNOWN.to_string().repeat(80);
        let screen = |rows: &[&str]| Screen {
            scale: 1,
            rows: rows.iter().map(|r| (*r).to_owned()).collect(),
            unknown: Vec::new(),
        };
        // The result's line is longer than the screen is wide.
        let line = format!("intuence-kernel: alpha: RESULT: {GOOD_RESULT}");
        let (one, two) = line.split_at(80);
        let last = "intuence-kernel: M1 entry complete; halting";
        let whole = screen(&[one, two, last, &bar, "", ""]);
        // One whose last row is not there yet came too early to say anything.
        let early = screen(&[one, two, &bar, "", "", ""]);
        for (screen, page, outcome, what) in [
            (Some(&whole), false, Outcome::Passed, "whole rows"),
            (Some(&whole), true, Outcome::Failed, "a page came too"),
            (None, false, Outcome::Failed, "no picture"),
            (Some(&early), false, Outcome::NotRun, "an early picture"),
        ] {
            let (seen, words) = lines_shown(screen, page, &record);
            assert_eq!(seen, outcome, "{what}: {words}");
        }
        // The line's rest is missing.
        let cut = screen(&[one, last, &bar, "", "", ""]);
        let (outcome, words) = lines_shown(Some(&cut), false, &record);
        assert_eq!(outcome, Outcome::Failed);
        assert!(words.contains("not each row is whole"), "{words}");
    }

    #[test]
    fn page_ones_last_mark_is_seen_only_where_it_stands_and_only_if_it_stood() {
        let second = Duration::from_millis(1100);
        let often = Duration::from_millis(260);
        let record = |last: &str, verdict: &str| {
            Record::parse(
                format!(
                    "intuence-kernel: begins: rasterizer\n\
                     intuence-kernel: begins: {last}\n\
                     intuence-kernel: boot verdict: degraded: {verdict}\n"
                )
                .as_bytes(),
            )
        };
        let failed = record(
            LAST_CHECK,
            "5 of 6 proofs passed; failed: console screen sections",
        );
        let open = record(
            LAST_CHECK,
            "5 of 6 proofs passed; not measured: console screen sections",
        );
        let page = |last: &str| {
            vec![
                "  1 Memory             ...".to_owned(),
                format!("  6 Other parts        {last}"),
            ]
        };
        let behind = record(
            "a newer check",
            "5 of 6 proofs passed; failed: console screen sections",
        );
        // What two readings can miss is taken into account, and no more.
        let (short, nearly) = (Duration::from_millis(700), Duration::from_millis(760));
        let seldom = Duration::from_millis(501);
        let (passed, bad, not_run) = (Outcome::Passed, Outcome::Failed, Outcome::NotRun);
        for (what, marks, full, slowest, record, want, outcome) in [
            (
                "an X at the end",
                "..X",
                second,
                often,
                &failed,
                'X',
                passed,
            ),
            ("a ? at the end", "..?", second, often, &open, '?', passed),
            ("another mark", "...", second, often, &failed, 'X', bad),
            ("one mark too few", ".X", second, often, &failed, 'X', bad),
            (
                "the X before the last",
                ".X.",
                second,
                often,
                &failed,
                'X',
                bad,
            ),
            ("too short a time", "..X", short, often, &failed, 'X', bad),
            (
                "nearly a second",
                "..X",
                nearly,
                often,
                &failed,
                'X',
                passed,
            ),
            // Nothing is shown.
            (
                "read too seldom",
                "..X",
                second,
                seldom,
                &failed,
                'X',
                not_run,
            ),
            (
                "failed, not open",
                "..?",
                second,
                often,
                &failed,
                '?',
                not_run,
            ),
            (
                "open, not failed",
                "..X",
                second,
                often,
                &open,
                'X',
                not_run,
            ),
            (
                "a check behind it",
                "..X",
                second,
                often,
                &behind,
                'X',
                not_run,
            ),
        ] {
            let (seen, words) = last_mark(Some(&page(marks)), Some(full), slowest, record, want);
            assert_eq!(seen, outcome, "{what}: {words}");
        }
        assert_eq!(
            last_mark(None, Some(second), often, &failed, 'X').0,
            Outcome::Failed
        );
        assert_eq!(
            last_mark(Some(&page("..X")), None, often, &failed, 'X').0,
            Outcome::Failed
        );
    }

    /// TASKS item 474: since an older start's record counts as none, each row that a record without a line
    /// would satisfy asks for more. Each passes with a right record, as before.
    #[test]
    fn a_row_says_nothing_good_of_a_record_that_is_not_there() {
        let none = Record::default();
        let verdict = |words: &str| {
            Record::parse(format!("{}{}{words}\n", record::KERNEL, record::VERDICT).as_bytes())
        };

        // E9. Values were looked for in a whole record alone.
        let kinds = ["user name", "home folder"];
        let whole = Record::parse(record::LAST.as_bytes());
        let (passed, words) = no_value_in(&none, &[], &kinds);
        assert!(!passed && words.contains("no last line"), "{words}");
        let (passed, words) = no_value_in(&whole, &[], &kinds);
        assert!(
            passed && words.contains("(user name, home folder)"),
            "{words}"
        );
        for record in [&none, &whole] {
            let (passed, words) = no_value_in(record, &["user name"], &kinds);
            assert_eq!(
                (passed, words.as_str()),
                (false, "the record holds: user name")
            );
        }

        // E2. The verdict says what failed, and no verdict says nothing.
        let (passed, words) = none_failed_for_it(&none);
        assert!(
            !passed && words.contains("no verdict that reads"),
            "{words}"
        );
        for (record, passes, says) in [
            ("89 of 89 proofs passed", true, "failed: none"),
            (
                "degraded: 88 of 89 proofs passed; failed: speculation controls",
                true,
                "failed: speculation controls",
            ),
            (
                "degraded: 88 of 89 proofs passed; failed: network card",
                false,
                "failed: network card",
            ),
        ] {
            let said = none_failed_for_it(&verdict(record));
            assert_eq!(said, (passes, says.to_owned()));
        }

        // D4 on the checks that had nothing to test, with the screens' page of Alpha 1's day.
        let page = include_str!("../tests/fixtures/alpha-1-screens.txt");
        let before = Screens::parse(page).unwrap();
        let (passed, words) = nothing_to_test(&before, &none, true);
        assert!(
            !passed && words.contains("no verdict that reads"),
            "{words}"
        );
        let (passed, words) = nothing_to_test(&before, &verdict("87 of 87 proofs passed"), true);
        assert!(passed && words.contains("the record names none"), "{words}");

        // D9. Without a screen of QEMU's, nothing says that its firmware ran.
        let (outcome, words) = d9_small(None, false, 0);
        assert_eq!(outcome, Outcome::Failed, "{words}");
        assert!(!words.contains("firmware"), "{words}");
        assert_eq!(d9_small(None, false, 520).0, Outcome::Failed);
    }

    #[test]
    fn d2_is_not_run_where_the_last_page_fell_between_readings() {
        // Report 7 (TASKS item 258): the headless start ended within a second of its last page,
        // and no reading fell on that page. D3 to D5 were not run, and D2 said FAILED.
        assert_eq!(d2(true, false, true).0, Outcome::NotRun);
        assert_eq!(d2(true, false, false).0, Outcome::Failed);
        assert_eq!(d2(true, true, true).0, Outcome::Passed);
        assert_eq!(d2(true, true, false).0, Outcome::Passed);
        assert_eq!(d2(false, false, true).0, Outcome::Failed);
        assert_eq!(d2(false, true, false).0, Outcome::Failed);
    }

    #[test]
    fn the_last_page_comes_behind_the_program_only_where_one_starts() {
        use record::Last::{ChecksEnded, Halting};
        // (the package's last line, what stands behind it, whether the last page comes behind the program)
        for (last, behind, comes) in [
            (ChecksEnded, "started", true),
            (ChecksEnded, "", true),
            (ChecksEnded, "did not start", false),
            (Halting, "", false),
        ] {
            let mut log = format!("intuence-kernel: a\n{}\n", last.line());
            if !behind.is_empty() {
                log += &format!("{}{behind}\n", program_lines::PROGRAM);
            }
            let record = Record::of(log.as_bytes(), last);
            let said = comes_behind_the_program(&record);
            assert_eq!(said, comes, "{last:?}, {behind:?}");
        }
    }

    #[test]
    fn d4_reads_the_failures_in_the_pages_order() {
        // TASKS item 302's run of the fail-one plant: the verdict is in boot order, and the
        // last page has "speculation controls" last (the screens' page, "Each failure").
        let result =
            "85 of 87 checks passed. 2 FAILED (1 of them expected here). Please report it.";
        let record = Record::parse(
            format!(
                "intuence-kernel: boot verdict: degraded: 85 of 87 proofs passed; failed: speculation controls, rasterizer\n\
                 intuence-kernel: alpha: RESULT: {result}\n"
            )
            .as_bytes(),
        );
        let page = |heads: &[&str]| Last {
            result: result.to_owned(),
            rows: Vec::new(),
            failures: heads
                .iter()
                .map(|h| ((*h).to_owned(), Vec::new()))
                .collect(),
            ..Last::default()
        };
        let as_the_page_has_it = page(&[
            "FAILED: rasterizer",
            "FAILED: speculation controls (expected here)",
        ]);
        assert_eq!(
            against_record(&record, &as_the_page_has_it, true),
            Vec::<String>::new()
        );
        // Controls: the boot's order on the page breaks the page's rule, and a row for a check
        // that did not fail is wrong in any order.
        let in_boot_order = page(&[
            "FAILED: speculation controls (expected here)",
            "FAILED: rasterizer",
        ]);
        assert_eq!(against_record(&record, &in_boot_order, true).len(), 1);
        let another = page(&[
            "FAILED: NVMe",
            "FAILED: speculation controls (expected here)",
        ]);
        assert_eq!(against_record(&record, &another, true).len(), 1);
    }

    /// A package from before TASKS item 444, for testers or not. The two functions below ask for
    /// such a one. The tests of a machine that has the keyboard's controller call the module's own.
    fn before_444(testers: bool) -> empty::Package {
        empty::Package {
            testers,
            ..empty::Package::BEFORE_444
        }
    }

    fn against_record(record: &Record, page: &Last, testers: bool) -> Vec<String> {
        super::against_record(record, page, before_444(testers))
    }

    fn page_one_marks(
        record: &Record,
        rows: &[String],
        marks: &screens::Marks,
        testers: bool,
    ) -> (Outcome, String) {
        super::page_one_marks(record, rows, marks, before_444(testers), Some(MISSED))
    }

    /// Why a mark could come and go unseen in the package of these tests, as in one from before TASKS item 426.
    const MISSED: &str = "since the next reading no longer had page 1";

    const GUARD: (&str, &str) = ("IBPB at each change of process", "no such guard here");
    const KEYBOARD: (&str, &str) = ("keyboard", "not in this package yet");
    const NUMA: (&str, &str) = ("NUMA affinities", "something it needs is missing");

    /// A record of 88 checks of which `empty` had nothing to test, each with its line, and the
    /// others passed. It is called degraded where one of them should have had something, and its
    /// result says then how many are expected here.
    fn nothing_for(empty: &[(&str, &str)]) -> Record {
        let names: Vec<&str> = empty.iter().map(|(name, _)| *name).collect();
        let passed = 88 - empty.len();
        let fault = |why: &str| empty::UNEXPECTED.contains(&why);
        let here = empty.iter().filter(|(_, why)| !fault(why)).count();
        let (degraded, end) = match here {
            0 => ("degraded: ", ". Please report it.".to_owned()),
            here if here < empty.len() => (
                "degraded: ",
                format!(" ({here} of them expected here). Please report it."),
            ),
            _ => ("", ", as expected here.".to_owned()),
        };
        let mut text = format!(
            "intuence-kernel: boot verdict: {degraded}{passed} of 88 proofs passed; nothing to test: {}\n\
             intuence-kernel: alpha: the picture: worked\n\
             intuence-kernel: alpha: RESULT: {passed} of 88 checks passed. {} had nothing to test{end}\n",
            names.join(", "),
            empty.len()
        );
        for (name, why) in empty {
            text.push_str(&format!(
                "intuence-kernel: alpha: nothing to test: {name} ({why})\n"
            ));
        }
        Record::parse(text.as_bytes())
    }

    /// The last page of that record with a row for each of `rows`: the check, and whether the row
    /// calls it expected.
    fn page_of(record: &Record, rows: &[(&str, bool)]) -> Last {
        Last {
            result: record.result().unwrap().to_owned(),
            rows: vec![("Picture".to_owned(), "Worked. A picture.".to_owned())],
            nothing: rows
                .iter()
                .map(|(name, expected)| screens::Nothing {
                    form: match (*name, *expected) {
                        (_, false) => screens::Form::Unexpected,
                        (name, true) if name == GUARD.0 => screens::Form::ForGood,
                        (_, true) => screens::Form::ForATime,
                    },
                    names: vec![(*name).to_owned()],
                    why: expected.then(|| "a reason".to_owned()),
                    ..screens::Nothing::default()
                })
                .collect(),
            ..Last::default()
        }
    }

    /// TASKS item 430: each row on a check that had nothing to test is held against the record, and
    /// so is a row that isn't there.
    #[test]
    fn d4_holds_the_checks_with_nothing_to_test_against_the_record() {
        let record = nothing_for(&[GUARD, KEYBOARD, NUMA]);
        let right = [(GUARD.0, true), (KEYBOARD.0, true), (NUMA.0, false)];
        assert_eq!(
            against_record(&record, &page_of(&record, &right), false),
            Vec::<String>::new()
        );
        // In a package for testers nobody may expect the keyboard to have nothing.
        let problems = against_record(&record, &page_of(&record, &right), true);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0]
                .starts_with("\"keyboard\" had nothing to test: the page has that as expected")
        );
        // Each called the other way, one named twice, and one that the record doesn't have.
        for at in 0..3 {
            let mut rows = right;
            rows[at].1 = !rows[at].1;
            let problems = against_record(&record, &page_of(&record, &rows), false);
            assert_eq!(problems.len(), 1, "{at}: {problems:?}");
            assert!(problems[0].starts_with(&format!("{:?} had nothing to test: ", rows[at].0)));
        }
        for (more, why) in [
            ((GUARD.0, true), "twice"),
            (("NVMe", false), "and the record's verdict doesn't"),
        ] {
            let rows = [&right[..], &[more]].concat();
            let problems = against_record(&record, &page_of(&record, &rows), false);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(problems[0].contains(why), "{problems:?}");
        }
        // A row that isn't there may only have given way: on a full page, and an expected one.
        // The one for good goes after those for a time.
        for (left, full, why) in [
            (&[1, 2][..], false, Some("the page is not full")),
            (
                &[1, 2],
                true,
                Some("the rows of those that are expected for a time give way before it"),
            ),
            (&[0, 2], true, None),
            (&[2], true, None),
            (
                &[0, 1],
                true,
                Some("only an expected one may give way whole"),
            ),
        ] {
            let rows: Vec<_> = left.iter().map(|at| right[*at]).collect();
            let mut page = page_of(&record, &rows);
            page.full = full;
            let problems = against_record(&record, &page, false);
            assert_eq!(problems.len(), usize::from(why.is_some()), "{problems:?}");
            assert!(
                why.is_none_or(|why| problems[0].ends_with(why)),
                "{problems:?}"
            );
        }
    }

    /// The row of those that are expected for a time goes whole (the screens' page, "What gives
    /// way on a full last page"). So a full page has all of them or none.
    #[test]
    fn d4_refuses_a_row_for_a_time_that_names_only_some() {
        let both = ["i8042", "keyboard"];
        let mut empty = vec![GUARD];
        empty.extend(both.map(|name| (name, KEYBOARD.1)));
        let record = nothing_for(&empty);
        let with = |names: &[&str]| {
            let mut page = page_of(&record, &[(GUARD.0, true)]);
            page.full = true;
            if !names.is_empty() {
                page.nothing.push(screens::Nothing {
                    form: screens::Form::ForATime,
                    names: names.iter().map(|name| (*name).to_owned()).collect(),
                    why: Some(KEYBOARD.1.to_owned()),
                    ..screens::Nothing::default()
                });
            }
            against_record(&record, &page, false)
        };
        assert_eq!(with(&both), Vec::<String>::new());
        assert_eq!(with(&[]), Vec::<String>::new());
        for (named, left_out) in [(both[0], both[1]), (both[1], both[0])] {
            let problems = with(&[named]);
            assert_eq!(problems.len(), 1, "{problems:?}");
            assert!(
                problems[0].starts_with(&format!(
                    "{left_out:?} had nothing to test by the record, and no row of the page names it"
                )),
                "{problems:?}"
            );
        }
    }

    /// TASKS item 275: the package has a program's file, so its two checks have something to test.
    /// Where one had nothing all the same, neither page may call that expected: page 1 has a ? for
    /// it and no dash, and the last page names it in capitals.
    #[test]
    fn d4_has_no_check_of_a_programs_file_as_expected() {
        for name in ["sealed image", "program from its file"] {
            for why in [KEYBOARD.1, empty::UNEXPECTED[0], empty::UNEXPECTED[1]] {
                let record = nothing_for(&[GUARD, (name, why)]);
                for testers in [false, true] {
                    let page = page_of(&record, &[(GUARD.0, true), (name, true)]);
                    let problems = against_record(&record, &page, testers);
                    assert!(
                        problems.iter().any(|p| p.starts_with(&format!(
                            "{name:?} had nothing to test: the page has that as expected"
                        ))),
                        "{name}, {why}: {problems:?}"
                    );
                    let marks = |dashes, queries| {
                        let marks = screens::Marks {
                            dots: 86,
                            dashes,
                            queries,
                            ..screens::Marks::default()
                        };
                        page_one_marks(
                            &record,
                            &["  Running 88 checks.".to_owned()],
                            &marks,
                            testers,
                        )
                        .0
                    };
                    assert_eq!(marks(2, 0), Outcome::Failed);
                    assert_eq!(marks(1, 1), Outcome::Passed);
                }
            }
            // In capitals, and with a reason that is for such a check, the page is right.
            let record = nothing_for(&[GUARD, (name, empty::UNEXPECTED[1])]);
            let page = page_of(&record, &[(GUARD.0, true), (name, false)]);
            assert_eq!(against_record(&record, &page, true), Vec::<String>::new());
        }
    }

    /// TASKS item 430: on a full page the names of the checks that should have had something fold
    /// into a number, and it is the record's.
    #[test]
    fn d4_counts_the_names_that_are_folded_away() {
        let more = [
            NUMA,
            ("NVMe", "something it needs is missing"),
            (
                "IOMMU proofs through NVMe",
                "something it needs did not work",
            ),
            ("remapped I/O APIC", "something it needs is missing"),
            ("speculation controls", "something it needs is missing"),
            ("network card", "something it needs is missing"),
            ("block device", "something it needs is missing"),
            ("clock source", "something it needs is missing"),
        ];
        let record = nothing_for(&more);
        for (counted, full, right) in [
            (7, true, true),
            (6, true, false),
            (8, true, false),
            (0, true, false),
            (7, false, false),
        ] {
            let mut page = page_of(&record, &[(NUMA.0, false)]);
            page.nothing[0].more = counted;
            page.full = full;
            let problems = against_record(&record, &page, true);
            assert_eq!(problems.is_empty(), right, "{counted} {full}: {problems:?}");
        }
        // Every name is there, and the page counts more all the same.
        let mut page = page_of(&record, &more.map(|(name, _)| (name, false)));
        assert_eq!(against_record(&record, &page, true), Vec::<String>::new());
        page.nothing[0].more = 1;
        assert_eq!(against_record(&record, &page, true).len(), 1);
    }

    /// TASKS item 430: names that need no more than two rows never fold. The first four here fill
    /// both rows to the last column. With one letter more in either row they need a third.
    #[test]
    fn d4_refuses_a_fold_that_wins_no_row() {
        for (second, fourth, rows) in [(29, 37, 2), (29, 38, 3), (30, 37, 3)] {
            let names = [("a", 29), ("b", second), ("c", 37), ("d", fourth)]
                .map(|(letter, length)| letter.repeat(length));
            let names = names.each_ref().map(String::as_str);
            assert_eq!(screens::rows_for(&names), rows, "{second} and {fourth}");
            let record = nothing_for(&names.map(|name| (name, empty::UNEXPECTED[0])));
            let mut page = page_of(&record, &[(names[0], false)]);
            page.nothing[0].more = 3;
            page.full = true;
            let refused: &[&str] = match rows {
                2 => &["the page folds names that need no more than two rows"],
                _ => &[],
            };
            let problems = against_record(&record, &page, true);
            assert_eq!(problems, refused, "folded out of {rows} rows");
            // With every name there, the same page passes.
            let page = page_of(&record, &names.map(|name| (name, false)));
            assert_eq!(against_record(&record, &page, true), Vec::<String>::new());
        }
    }

    /// TASKS item 430: the last page of a start on a machine without a disk, as E1's, is read by
    /// the screens' page and held against the record.
    #[test]
    fn a_last_page_of_another_machine_is_held_against_its_record() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let document = std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap();
        let mut screens = Screens::parse(&document).unwrap();
        screens.expect_version("0.1.0-alpha.1");
        let empty = [
            GUARD,
            ("NVMe", "something it needs is missing"),
            (
                "IOMMU proofs through NVMe",
                "something it needs did not work",
            ),
        ];
        let page = |record: &Record| -> Vec<String> {
            let block = document.split("### In case (a)").nth(1).unwrap();
            let block = block.split("```text\n").nth(1).unwrap();
            let block = block.split("\n```").next().unwrap();
            let result = format!("  RESULT: {}", record.result().unwrap());
            let (first, second) = result.split_at(result[..80].rfind(' ').unwrap());
            let mut rows = vec![
                block.lines().next().unwrap().to_owned(),
                String::new(),
                first.to_owned(),
                format!("          {}", second.trim_start()),
            ];
            let mut others = block.lines().skip(4).map(str::to_owned).collect::<Vec<_>>();
            others.retain(|row| !row.starts_with("  Nothing to test: "));
            let failed = others.iter().position(|r| r.starts_with("  FAILED: "));
            let failed = failed.expect("case (a) has a failure");
            let end = failed + others[failed..].iter().position(String::is_empty).unwrap();
            others.splice(
                failed..end,
                [
                    "  NOTHING TO TEST: NVMe, IOMMU proofs through NVMe".to_owned(),
                    "    What this needs is missing or did not work. This machine should have it."
                        .to_owned(),
                    "  Nothing to test: IBPB at each change of process (no such guard here)"
                        .to_owned(),
                ],
            );
            others.retain(|row| !row.starts_with("  Disk "));
            let network = others.iter().position(|r| r.starts_with("  Network "));
            others.insert(
                network.unwrap(),
                "  Disk       Not tested. No disk of a kind it knows was found.".to_owned(),
            );
            rows.extend(others);
            rows
        };
        let right = nothing_for(&empty);
        let rows = page(&right);
        let read = last_page(&screens, Some(&rows), &right);
        assert_eq!(read.map(|page| page.nothing.len()), Ok(2), "{rows:#?}");
        // The same page with a record that calls another check empty, or the boot a clean one.
        for (old, new) in [
            ("nothing to test: NVMe (", "nothing to test: NVM ("),
            ("degraded: ", ""),
        ] {
            let text = right.text();
            assert!(text.contains(old));
            let other = Record::parse(text.replace(old, new).as_bytes());
            assert!(last_page(&screens, Some(&rows), &other).is_err(), "{old}");
        }
        assert!(last_page(&screens, None, &right).is_err());
    }

    /// TASKS item 430: a disk whose check had nothing to test can't have worked, and a result that
    /// the record doesn't call degraded isn't called so on the page.
    #[test]
    fn d4_knows_that_nothing_to_test_is_no_pass_and_no_fault() {
        let record = nothing_for(&[GUARD, ("NVMe", "something it needs is missing")]);
        let mut page = page_of(&record, &[(GUARD.0, true), ("NVMe", false)]);
        for (disk, wrong) in [("Not tested. No disk.", 0), ("Worked. A disk.", 1)] {
            page.rows.truncate(1);
            page.rows.push(("Disk".to_owned(), disk.to_owned()));
            let problems = against_record(&record, &page, true);
            assert_eq!(problems.len(), wrong, "{problems:?}");
            assert!(problems.iter().all(|p| p.starts_with("Disk says Worked")));
        }
        let record = nothing_for(&[GUARD]);
        let mut page = page_of(&record, &[(GUARD.0, true)]);
        assert_eq!(against_record(&record, &page, true), Vec::<String>::new());
        page.closing = vec!["  It calls this result \"degraded\".".to_owned()];
        assert_eq!(against_record(&record, &page, true).len(), 1);
    }

    /// TASKS item 430: a check that had nothing to test is a dash where that is expected in this
    /// package, a ? where not, and never a dot.
    #[test]
    fn d4_counts_a_dash_for_each_expected_check_with_nothing_to_test() {
        let record = nothing_for(&[GUARD, KEYBOARD, NUMA]);
        let rows = ["  Running 88 checks.".to_owned()];
        let of = |dots, dashes, queries, testers| {
            let marks = screens::Marks {
                dots,
                dashes,
                queries,
                ..screens::Marks::default()
            };
            page_one_marks(&record, &rows, &marks, testers).0
        };
        assert_eq!(of(85, 2, 1, false), Outcome::Passed);
        assert_eq!(of(85, 1, 2, true), Outcome::Passed);
        for (dots, dashes, queries) in [(86, 1, 1), (85, 3, 0), (85, 1, 2), (88, 0, 0)] {
            assert_eq!(of(dots, dashes, queries, false), Outcome::Failed);
        }
        // Read before the last marks came, a dash among them. One dash too many is no such thing.
        assert_eq!(of(80, 2, 1, false), Outcome::NotRun);
        assert_eq!(of(85, 1, 1, false), Outcome::NotRun);
        assert_eq!(of(85, 3, 1, false), Outcome::Failed);
    }

    /// Today's screens' page, for the version that the tests of these rows have.
    fn today() -> (String, Screens) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let page = std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap();
        let mut screens = Screens::parse(&page).unwrap();
        screens.expect_version("0.1.0-alpha.1");
        (page, screens)
    }

    /// That page's own page 1 with 88 checks: so many dots and dashes in its first row of marks, and none in the others.
    fn page_one(dots: usize, dashes: usize) -> Screen {
        let (page, screens) = today();
        let (_, block) = page.split_once("## Page 1:").unwrap();
        let (_, block) = block.split_once("```text\n").unwrap();
        let (block, _) = block.split_once("\n```").unwrap();
        let marks = format!("{}{}", ".".repeat(dots), "-".repeat(dashes));
        let rows = block.lines().enumerate().map(|(n, row)| {
            let name = row.trim_start().split("  ").next().unwrap_or("");
            match name.split(' ').next() {
                _ if n == 0 => screens.title().unwrap().to_owned(),
                Some("Running") => row.replace("Running 84", "Running 88"),
                Some("1") => format!("{:23}{marks}", format!("  {name}")),
                Some("2" | "3" | "4" | "5" | "6") => format!("  {name}"),
                _ => row.to_owned(),
            }
        });
        Screen {
            scale: 1,
            rows: rows.collect(),
            unknown: Vec::new(),
        }
    }

    /// A start of a package that goes on into the typing program, which came to the end of its checks and has page 1
    /// so. 87 of 88 checks passed, and one had nothing to test, as expected.
    fn a_start(first: Option<Screen>) -> Seen {
        let mut record = nothing_for(&[GUARD]);
        record.last = record::Last::ChecksEnded;
        record.lines.push(record.last.line().to_owned());
        record.lines.push(program_lines::STARTED_LINE.to_owned());
        Seen {
            record,
            first,
            slowest: Duration::from_millis(260),
            screen_size: Some((1280, 800)),
            first_read: Some(Duration::from_millis(30_000)),
            picture_read: Some(Duration::from_millis(30_260)),
            behind_the_picture: 33,
            ..Seen::default()
        }
    }

    /// The Founder session's decision of 2027-01-01: a start without a window has no last page where the typing program
    /// comes first. In place of D2 to D5 it is asked three things, and each of them can fail.
    #[test]
    fn a_start_without_a_window_is_asked_three_things_in_place_of_its_last_page() {
        let (_, screens) = today();
        let whole = || a_start(Some(page_one(87, 1)));
        let rows = |seen: &Seen, ends_by_itself| {
            page_rows(&screens, seen, ends_by_itself, Examples::AS_BUILT)
        };
        let names = |rows: &[PageRow]| rows.iter().map(|(test, ..)| *test).collect::<Vec<_>>();
        let three = [UNTIL_THE_PICTURE, MARKS, NO_LAST_PAGE];
        let all = rows(&whole(), true);
        assert_eq!(names(&all)[..2], ["D4, nothing to test", "D1"]);
        assert_eq!(names(&all)[2..], three);
        for (test, outcome, words) in &all {
            assert_eq!(*outcome, Outcome::Passed, "{test}: {words}");
        }

        let mut a_row_less = page_one(87, 1);
        a_row_less.rows.retain(|row| row != "  3 Processors");
        let of = |change: &dyn Fn(&mut Seen)| {
            let mut seen = whole();
            change(&mut seen);
            seen
        };
        let seconds = |n| Some(Duration::from_secs(n));
        for (what, seen, fails, says) in [
            (
                "a row less",
                of(&|seen| seen.first = Some(a_row_less.clone())),
                UNTIL_THE_PICTURE,
                "lacked a row of its six",
            ),
            (
                "no picture",
                of(&|seen| seen.picture_read = None),
                UNTIL_THE_PICTURE,
                "none of 33 readings behind it had the picture",
            ),
            (
                "gone too early",
                of(&|seen| seen.picture_read = seconds(33)),
                UNTIL_THE_PICTURE,
                "it did not stand until then",
            ),
            (
                "a mark less",
                of(&|seen| seen.first = Some(page_one(86, 1))),
                MARKS,
                "its other 1 marks were never seen",
            ),
            (
                "a last page",
                of(&|seen| seen.last_page = seconds(42)),
                NO_LAST_PAGE,
                "a reading had the last page on it, 42.0 s after",
            ),
        ] {
            let of_three = rows(&seen, true).split_off(2);
            for (test, outcome, words) in &of_three {
                // A page without one of its rows doesn't read, so its marks can't be told.
                let wanted = match (*test == fails, what, *test) {
                    (true, ..) => Outcome::Failed,
                    (_, "a row less", MARKS) => Outcome::NotRun,
                    _ => Outcome::Passed,
                };
                assert_eq!(*outcome, wanted, "{what}, {test}: {words}");
                assert!(*test != fails || words.contains(says), "{what}: {words}");
            }
        }
        // A start in which no reading was taken at all shows nothing, and that is a failure.
        let blind = of(&|seen| {
            (seen.first, seen.first_read) = (None, None);
            (seen.picture_read, seen.behind_the_picture) = (None, 0);
        });
        let of_three = rows(&blind, true).split_off(2);
        let outcomes: Vec<Outcome> = of_three.iter().map(|(_, outcome, _)| *outcome).collect();
        assert_eq!(
            outcomes,
            [Outcome::Failed, Outcome::NotRun, Outcome::Failed]
        );

        // With a window, and in a package from before the program, D2 to D5 stay as they were.
        let before = of(&|seen| {
            let old = record::Last::Halting;
            seen.record.lines.truncate(seen.record.lines.len() - 2);
            seen.record.lines.push(old.line().to_owned());
            seen.record.last = old;
        });
        for (seen, ends_by_itself) in [(&whole(), false), (&before, true)] {
            let as_before = ["D2", MARKS, "D3", "D4", "D5"];
            assert_eq!(names(&rows(seen, ends_by_itself))[2..], as_before);
        }
    }

    #[test]
    fn every_start_without_a_window_is_asked_or_named() {
        let (headless, window) = (Plan::headless(), Plan::off_screen());
        let asked = |starts: &[(&str, &Plan, &Seen)]| {
            let mut asked = WithoutAWindow::default();
            for (label, plan, seen) in starts {
                asked.ask(label, plan, seen);
            }
            asked.rows()
        };
        let whole = || a_start(Some(page_one(87, 1)));
        let (right, mut page, mut early, mut stays) = (whole(), whole(), whole(), whole());
        page.last_page = Some(Duration::from_secs(42));
        early.record.lines.clear();
        let started = stays.record.lines.pop().unwrap();
        stays
            .record
            .lines
            .push(started.replace("started", "did not start"));
        let rows = asked(&[
            ("headless", &headless, &right),
            ("start-1", &window, &page),
            ("closed", &headless, &early),
            ("stays", &headless, &stays),
            ("k8-1", &headless, &right),
        ]);
        assert_eq!(rows.len(), 2);
        for (test, outcome, words) in &rows {
            assert!(test.starts_with("Without a window, "), "{test}");
            assert_eq!(*outcome, Outcome::Passed, "{words}");
            assert!(words.contains("in each of 2 start(s)"), "{words}");
            assert!(words.contains("not asked of closed, since"), "{words}");
            assert!(words.contains("not asked of stays, since"), "{words}");
            assert!(!words.contains("start-1"), "{words}");
        }
        // One of K8's five with a last page, and no row of its own.
        let rows = asked(&[("k8-1", &headless, &right), ("k8-2", &headless, &page)]);
        assert_eq!(rows[0].1, Outcome::Passed, "{}", rows[0].2);
        assert_eq!(rows[1].1, Outcome::Failed, "{}", rows[1].2);
        assert!(
            rows[1]
                .2
                .contains("k8-2: a reading had the last page on it"),
            "{}",
            rows[1].2
        );
        // A run without such a start has no row on them.
        assert!(asked(&[("start-1", &window, &right)]).is_empty());
    }

    /// The Founder session's word of 2027-01-01: page 1's marks are asked for in every start, by page 1 and the record
    /// alone, and a mark that was never seen is a failure.
    #[test]
    fn d4_asks_a_start_without_a_last_page_for_its_marks() {
        let (_, screens) = today();
        let mut torn = page_one(87, 1);
        torn.rows[1] = "  x".to_owned();
        let slow = Duration::from_millis(1200);
        let quick = Duration::from_millis(260);
        for (what, first, slowest, wanted, says) in [
            (
                "all seen",
                Some(page_one(87, 1)),
                quick,
                Outcome::Passed,
                "87 dots, 0 X, 0 ? and 1 -",
            ),
            (
                "one never seen",
                Some(page_one(86, 1)),
                quick,
                Outcome::Failed,
                "its other 1 marks were never seen",
            ),
            (
                "the dash never seen",
                Some(page_one(87, 0)),
                quick,
                Outcome::Failed,
                "its other 1 marks were never seen",
            ),
            (
                "one never seen, and slow readings",
                Some(page_one(86, 1)),
                slow,
                Outcome::NotRun,
                "lay 1.2 s apart",
            ),
            (
                "a page that does not read",
                Some(torn),
                quick,
                Outcome::NotRun,
                "page 1 did not read, so",
            ),
            (
                "no page 1",
                None,
                quick,
                Outcome::NotRun,
                "no reading of this start had page 1 on it",
            ),
        ] {
            let mut seen = a_start(first);
            seen.slowest = slowest;
            let rows = page_rows(&screens, &seen, true, Examples::AS_BUILT);
            let marks: Vec<&PageRow> = rows.iter().filter(|(test, ..)| *test == MARKS).collect();
            assert_eq!(marks.len(), 1, "{what}: its row is there once");
            assert_eq!(marks[0].1, wanted, "{what}: {}", marks[0].2);
            assert!(marks[0].2.contains(says), "{what}: {}", marks[0].2);
        }
    }

    #[test]
    fn every_start_is_asked_for_its_marks_or_named() {
        let (_, screens) = today();
        let row = |starts: &[(&str, &Seen)]| {
            let mut marks = Asked::default();
            for (label, seen) in starts {
                ask_for_marks(&mut marks, &screens, label, seen);
            }
            marks.row("all there").unwrap()
        };
        let (whole, short) = (
            a_start(Some(page_one(87, 1))),
            a_start(Some(page_one(86, 1))),
        );
        let (mut early, mut small) = (a_start(None), a_start(None));
        early.record.lines.clear();
        small.screen_size = Some((640, 360));
        let starts = [
            ("k8-1", &whole),
            ("closed", &early),
            ("d9", &small),
            ("k8-2", &whole),
        ];
        let (outcome, words) = row(&starts);
        assert_eq!(outcome, Outcome::Passed, "{words}");
        assert!(
            words.starts_with("all there, in each of 2 start(s); not asked of closed,"),
            "{words}"
        );
        assert!(
            words.contains("not asked of d9, since its screen shows no pages"),
            "{words}"
        );
        // One of K8's five with a mark too few, and no row of its own.
        let (outcome, words) = row(&[("k8-1", &whole), ("k8-2", &short), ("k8-3", &whole)]);
        assert_eq!(outcome, Outcome::Failed, "{words}");
        assert!(
            words.starts_with("not so in 1 of 3 start(s): k8-2: page 1 read last with 86 dots"),
            "{words}"
        );
        for (size, pages) in [
            ((640, 400), true),
            ((1280, 800), true),
            ((1920, 1080), false),
        ] {
            assert_eq!(shows_pages(Some(size)), pages, "{size:?}");
        }
        assert!(shows_pages(None));
    }

    /// TASKS item 430: the record of each ordinary start is held against this tool's own list. A
    /// record without any list is refused where the screens' page has a word for such checks, and
    /// one with a list where it has none, as the page of Alpha 1's day.
    #[test]
    fn d4_holds_the_record_against_the_list_for_its_day() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let page = std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap();
        let mut today = Screens::parse(&page).unwrap();
        today.expect_version("0.1.0-alpha.1");
        let before = Screens::parse(include_str!("../tests/fixtures/alpha-1-screens.txt")).unwrap();
        let old = Record::parse(include_bytes!("../tests/fixtures/record.txt"));
        let new = nothing_for(&[GUARD]);
        for (screens, record, passes, says) in [
            (&today, &new, true, "names 1, each once with its reason"),
            (
                &today,
                &old,
                false,
                "\"IBPB at each change of process\" isn't named",
            ),
            (&before, &old, true, "has no word for such checks"),
            (&before, &new, false, "and the record names [\"IBPB"),
        ] {
            let (passed, words) = nothing_to_test(screens, record, true);
            assert_eq!(passed, passes, "{words}");
            assert!(words.contains(says), "{words}");
        }
        // The keyboard may have nothing to test in a package that is not for testers, as long as the
        // start file leaves its controller out.
        today.expect_machine(&["-machine", "q35,i8042=off"].map(str::to_owned));
        let dev = nothing_for(&[GUARD, KEYBOARD, ("i8042", KEYBOARD.1)]);
        assert!(!nothing_to_test(&today, &dev, true).0);
        today.expect_version("0.1.0-alpha.1.dev");
        let (passed, words) = nothing_to_test(&today, &dev, true);
        assert!(passed, "{words}");
        // Not so the two that test a program's file, which the package has since TASKS item 275.
        for name in ["sealed image", "program from its file"] {
            let other = [GUARD, KEYBOARD, ("i8042", KEYBOARD.1), (name, KEYBOARD.1)];
            let (passed, words) = nothing_to_test(&today, &nothing_for(&other), true);
            assert!(!passed && words.contains(name), "{words}");
        }
        // With the computer's own processor the guard may be there, and the words say so.
        let (passed, words) = nothing_to_test(&today, &dev, false);
        assert!(
            passed && words.contains("the computer's own processor"),
            "{words}"
        );
    }

    #[test]
    fn each_starts_record_is_kept() {
        // Report 6 (TASKS item 258): starts share a folder, and each moves the record before it
        // aside, so only the last two of a group were left to read.
        let top =
            std::env::temp_dir().join(format!("alpha-qa-groups-{}-record", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        let folder = top.join("package");
        std::fs::create_dir_all(&folder).unwrap();
        let of = |own: Option<&str>| Seen {
            folder: folder.clone(),
            own_record: own.map(|text| text.as_bytes().to_vec()),
            ..Seen::default()
        };
        let label = "e5-64-headless";
        let file = top.join("record-e5-64-headless.txt");
        assert_eq!(keep_record(&of(None), &top, label).unwrap(), None);
        // An older start's record in the folder is not saved a second time, as this one's (TASKS item 474).
        std::fs::write(
            folder.join("intuence-log.txt"),
            "intuence-kernel: an older start's\n",
        )
        .unwrap();
        assert_eq!(keep_record(&of(None), &top, label).unwrap(), None);
        assert!(!file.exists());
        for own in ["intuence-kernel: one line\n", ""] {
            let kept = keep_record(&of(Some(own)), &top, label).unwrap();
            assert_eq!(kept.as_deref(), Some(file.as_path()));
            assert_eq!(std::fs::read_to_string(&file).unwrap(), own);
        }
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn e5_ends_each_start_as_a_person_does() {
        // Report 6 (TASKS item 258): a start that never ended was ended at its limit by SIGTERM,
        // so the terminal never showed what Control+C or closing the window gives a tester.
        let plans = e5_plans(64);
        let ways: Vec<(&str, Option<Ending>, bool)> = plans
            .iter()
            .map(|(way, plan)| (*way, plan.at_limit, plan.options.is_empty()))
            .collect();
        assert_eq!(
            ways,
            [
                ("with --headless", Some(Ending::Interrupt), false),
                ("in a window", Some(Ending::Quit), true)
            ]
        );
        assert!(
            plans
                .iter()
                .all(|(_, plan)| matches!(plan.change, Change::Memory(64)))
        );
        // Every size is started without a window, and the start file's own 2 minutes end before the limit does.
        for mib in memory::SIZES {
            let plans = e5_plans(mib);
            assert_eq!(
                (plans[0].0, plans[0].1.limit),
                ("with --headless", E5_LIMIT)
            );
            assert_eq!(plans.len(), if mib == 64 || mib == 96 { 2 } else { 1 });
        }
        assert!(E5_LIMIT > Duration::from_secs(120 + 30));
    }

    #[test]
    fn a_panic_after_the_last_page_is_known_from_the_record() {
        // Report 6 (TASKS item 258): the panic came at once after the page was drawn, so no
        // reading fell on the page, and the tool counted E7 as failed.
        let record = Record::parse(
            b"intuence-kernel: alpha: RESULT: 86 of 87 checks passed. 1 FAILED, as expected here.\n\
              intuence-kernel: panic: panicked at framekernel/src/alpha.rs:231:5:\n\
              QA plant panic-page-two\n",
        );
        assert!(panicked_on_page_two(false, &record));
        let while_starting =
            Record::parse(b"intuence-kernel: panic: panicked at framekernel/src/x.rs:1:1:\n");
        assert!(!panicked_on_page_two(false, &while_starting));
        assert!(panicked_on_page_two(true, &Record::default()));
    }

    /// A manifest as `cargo xtask package` writes it: comment lines, then a checksum a line.
    const MANIFEST: &str = concat!(
        "# Intuence Operating System 0.1.0-dev, build 0, a development snapshot that is not for publication\n",
        "# Source: commit 85eac19d9eedb08fe6c834b274a599897cdd84e4\n",
        "# Below, the SHA-256 of every other file. A checksum shows a damaged file, not a forged one.\n",
        "a3da613e0b9124f04d3b8bc1355a807f922533ef5e3bdcedd2e8ebe55476c33d  START-HERE.txt\n",
        "759f11aa50722703c3b90d194bfdb6a95af91bb0ecaade81c561add8f153f022  start.cmd\n",
    );

    #[test]
    fn b5_changes_a_digit_of_the_manifests_first_checksum() {
        // Report 6 (TASKS item 258): the first hexadecimal letter of the file was a letter of the
        // product's name in a comment, which the start file rightly does not read.
        let at = manifest_flip(MANIFEST).unwrap();
        let line = MANIFEST[..at].rsplit('\n').next().unwrap();
        assert!(
            line.is_empty(),
            "the change is inside a line, after {line:?}"
        );
        assert!(MANIFEST[at..].starts_with("a3da613e"));
        assert_eq!(manifest_flip("# comments only\n"), None);
    }

    #[test]
    fn the_version_is_the_manifests_own() {
        assert_eq!(manifest_version(MANIFEST), Some("0.1.0-dev"));
        let after = MANIFEST.replace("0.1.0-dev", "0.1.0-alpha.1.dev");
        assert_eq!(manifest_version(&after), Some("0.1.0-alpha.1.dev"));
        assert_eq!(manifest_version(""), None);
        assert_eq!(manifest_version("# Another System 0.1.0, build 0\n"), None);
    }

    /// TASKS item 444: which checks may have nothing to test goes by the machine that a start's file
    /// gave QEMU, and so do D4's rows. One development version stands in all of these, so it's never
    /// the version that decides.
    #[test]
    fn a_start_s_own_machine_says_whether_the_keyboard_may_lack_a_test() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let page = std::fs::read_to_string(root.join(screens::DOCUMENT)).unwrap();
        let without = nothing_for(&[GUARD]);
        let both = nothing_for(&[GUARD, KEYBOARD, ("i8042", KEYBOARD.1)]);
        let shown = [(GUARD.0, true), (KEYBOARD.0, true), ("i8042", true)];
        let marks = screens::Marks {
            dots: 85,
            dashes: 3,
            ..screens::Marks::default()
        };
        // What the start file gave QEMU, what the row says of it, and whether the record that names
        // the two passes, and the one that doesn't.
        for (given, said, named, not_named) in [
            (
                "-machine q35,i8042=off",
                "a machine without the keyboard's controller",
                true,
                false,
            ),
            (
                "-machine q35",
                "a machine with the keyboard's controller",
                false,
                true,
            ),
            (
                "-machine q35,i8042=off -device i8042",
                "a machine with the keyboard's controller",
                false,
                true,
            ),
            (
                "-machine q35 -device i8042",
                "don't say whether the machine has",
                false,
                false,
            ),
        ] {
            let mut screens = Screens::parse(&page).unwrap();
            screens.expect_version("0.1.0-alpha.1.dev");
            let words: Vec<String> = given.split(' ').map(str::to_owned).collect();
            screens.expect_machine(&words);
            let (passed, words) = nothing_to_test(&screens, &both, true);
            assert_eq!(passed, named, "{given}: {words}");
            assert!(words.contains(said), "{given}: {words}");
            let (passed, words) = nothing_to_test(&screens, &without, true);
            assert_eq!(passed, not_named, "{given}: {words}");
            // The last page's rows and page 1's marks for them.
            let package = screens.package();
            let rows = super::against_record(&both, &page_of(&both, &shown), package);
            assert_eq!(rows.len(), if named { 0 } else { 2 }, "{given}: {rows:?}");
            let running = ["  Running 88 checks.".to_owned()];
            let (outcome, words) = super::page_one_marks(&both, &running, &marks, package, None);
            assert_eq!(outcome == Outcome::Passed, named, "{given}: {words}");
        }
    }

    /// TASKS item 403: the results name the version and the first row that is right for it, or say
    /// that none is.
    #[test]
    fn the_results_say_which_first_row_is_right() {
        assert_eq!(
            version_words("0.1.0-alpha.1", Some("  A row")),
            "0.1.0-alpha.1, from MANIFEST.txt. First row of both pages: \"  A row\""
        );
        assert_eq!(
            version_words("0.1.0-alpha.2", None),
            "0.1.0-alpha.2, from MANIFEST.txt. No first row is right, so every page fails"
        );
        assert_eq!(
            version_words("", None),
            "none in the first line of MANIFEST.txt. No first row is right, so every page fails"
        );
    }

    /// The rows of a last page's two examples, as `screens::Last` holds them.
    fn example_rows(isolation: &str, messages: &str) -> Vec<(String, String)> {
        vec![
            ("Isolation".to_owned(), isolation.to_owned()),
            ("Messages".to_owned(), messages.to_owned()),
        ]
    }

    #[test]
    fn d5_holds_each_example_to_what_the_file_was_built_to_show() {
        // Report 8 (TASKS item 375): a file built with `fail-isolation` keeps the programs' own
        // "works" lines in its record, as its record showed, and its last page shows the planted
        // example as failed. D5 said FAILED there, where E6, the test for that file, passed.
        let record = Record::parse(
            concat!(
                "intuence-kernel: user mode: write: isolation: result: works. B could not change A's number, and A went on.\n",
                "intuence-kernel: user mode: write: messages: result: works. 3 messages went out, and 3 right answers came back.\n",
            )
            .as_bytes(),
        );
        let planted = example_rows(EXAMPLE_FAILED, MESSAGES_WORKED);
        let isolation = Examples::planted(&["fail-isolation".to_owned()]);
        let (passed, words) = d5(&record, &planted, isolation);
        assert!(passed, "{words}");
        assert!(words.contains("Isolation planted to fail"), "{words}");
        // A control: the package as it is never passes with a FAILED row.
        assert!(!d5(&record, &planted, Examples::AS_BUILT).0);
        // A control: a plant that did not take, both rows "Worked", fails.
        let as_built = example_rows(ISOLATION_WORKED, MESSAGES_WORKED);
        assert!(!d5(&record, &as_built, isolation).0);
        assert!(d5(&record, &as_built, Examples::AS_BUILT).0);
        // `fail-seven` plants both, `fail-messages` the other, and no other plant either.
        let both = Examples::planted(&["fail-seven".to_owned()]);
        assert!(d5(&record, &example_rows(EXAMPLE_FAILED, EXAMPLE_FAILED), both).0);
        assert!(!d5(&record, &planted, both).0);
        let messages = Examples::planted(&["fail-messages".to_owned()]);
        assert!(
            d5(
                &record,
                &example_rows(ISOLATION_WORKED, EXAMPLE_FAILED),
                messages
            )
            .0
        );
        assert_eq!(
            Examples::planted(&["fail-one".to_owned()]),
            Examples::AS_BUILT
        );
        // The record must still say "works", whole and once, either way.
        let missing = Record::parse(
            b"intuence-kernel: user mode: write: messages: result: works. 3 messages went out.\n",
        );
        assert!(!d5(&missing, &planted, isolation).0);
    }

    #[test]
    fn a_last_page_no_reading_fell_on_is_not_measured_not_never() {
        // Report 8 (TASKS item 375): B7's headless start finished, its record had its result, and
        // no reading of the screen fell on its last page; the tool wrote "after never".
        let missed = page_time(None, true);
        assert!(missed.contains("not measured"), "{missed}");
        assert!(!missed.contains("never"), "{missed}");
        // A start whose record never finished had no last page: report 8's timer start held back
        // 55 ms of every 60, which stopped at its limit.
        assert_eq!(page_time(None, false), "never came");
        assert_eq!(
            page_time(Some(Duration::from_millis(36_100)), true),
            "after 36.1 s"
        );
    }

    /// The timer's lines of two real records, word for word, from the turn `faults2-1` of TASKS
    /// item 394 (2026-12-22, QEMU's software processor), whose kernels had faults planted in the
    /// timer's runs. The first (P1) has one run that was measured again, and the second (C2b) ends
    /// after four runs, on the third.
    const ONE_REPEATED: &str = "\
intuence-kernel: APIC timer calibrated against the PIT: 62541 kHz (divide by 16), TSC 1000 MHz
intuence-kernel: APIC timer: run 1: brackets from 0 ns, steps to 132 us; spoilt: 1 gap, 0 short, 0 wide, 0 flat, 0 aside; best +/-249 ppm
intuence-kernel: APIC timer: run 1 of 4 disturbed (50 ticks in 1099 ms, longest gap 609 ms, period 1000199 ppm from 1 pairs), measured again
intuence-kernel: APIC timer: run 2: brackets from 0 ns, steps to 44 us; spoilt: 0 gap, 0 short, 0 wide, 0 flat, 0 aside; best +/-0 ppm
intuence-kernel: APIC timer: 50 interrupts at 100 Hz in 501 ms (initial count 625418, period 1000445 ppm from 1 pairs), run 2 of 4
";
    const FOUR_RUNS: &str = "\
intuence-kernel: APIC timer calibrated against the PIT: 62560 kHz (divide by 16), TSC 1000 MHz
intuence-kernel: APIC timer: run 1: brackets from 0 ns, steps to 168 us; spoilt: 2 gap, 0 short, 0 wide, 0 flat, 0 aside; best +/-499 ppm
intuence-kernel: APIC timer: run 1 of 4 disturbed (50 ticks in 1099 ms, longest gap 609 ms, period 1000598 ppm from 1 pairs), measured again
intuence-kernel: APIC timer: run 2: brackets from 0 ns, steps to 31 us; spoilt: 0 gap, 0 short, 0 wide, 0 flat, 0 aside; best +/-0 ppm
intuence-kernel: APIC timer: run 2 of 4 disturbed (50 ticks in 1099 ms, longest gap 609 ms, period 1000602 ppm from 1 pairs), measured again
intuence-kernel: APIC timer: run 3: brackets from 0 ns, steps to 12 us; spoilt: 0 gap, 0 short, 0 wide, 0 flat, 0 aside; best +/-249 ppm
intuence-kernel: APIC timer: run 3 of 4 disturbed (50 ticks in 1099 ms, longest gap 609 ms, period 1000852 ppm from 1 pairs), measured again
intuence-kernel: APIC timer: run 4: brackets from 0 ns, steps to 28 us; spoilt: 0 gap, 0 short, 0 wide, 0 flat, 0 aside; best +/-419 ppm
intuence-kernel: APIC timer: run 4 of 4 took 30 interrupts at 100 Hz in 2000 ms (period 1001018 ppm), late under a hypervisor: passed on run 3, with all 50
intuence-kernel: APIC timer: 50 interrupts at 100 Hz in 1099 ms, late under a hypervisor, rate right (median gap 9999 us, longest 609 ms, period 1000852 ppm)
";

    #[test]
    fn each_run_of_the_timer_s_check_is_counted_once() {
        // TASKS item 403: a run that was measured again has two lines, and so has the last run
        // where the proof passes on an earlier one (TASKS item 394). The tool counted every line.
        // That count is the control, on the same lines: 3 for two runs, and 8 for four.
        for (lines, runs, before) in [(ONE_REPEATED, 2, 3), (FOUR_RUNS, 4, 8)] {
            let record = Record::parse(lines.as_bytes());
            assert_eq!(timer_runs(&record), runs, "{lines}");
            let every_line = |l: &&str| l.starts_with("APIC timer: run ");
            assert_eq!(record.kernel().filter(every_line).count(), before);
        }
        // A record from before the timer's check has none.
        assert_eq!(timer_runs(&Record::default()), 0);
    }

    /// Looked for by other words, a late timer was in none of ten real starts, and by these it was in eight (TASKS
    /// item 425). So the words are the kernel's constant in this very checkout, and a change there is red here.
    #[test]
    fn a_late_timer_is_known_by_the_kernel_s_own_words() {
        let file =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../framekernel/frame/src/apic.rs");
        let source = std::fs::read_to_string(file).unwrap();
        let constant = format!("pub const LATE_WORDS: &str = \"{}\";", record::LATE_TIMER);
        assert_eq!(source.matches(&constant).count(), 1);
    }

    #[test]
    fn a_late_timer_is_told_of_beside_a_good_result_and_nowhere_else() {
        let good = "85 of 87 checks passed. 1 FAILED and 1 had nothing to test, as expected here.";
        let report =
            "84 of 87 checks passed. 1 FAILED (expected here), 1 not measured. Please report it.";
        let late =
            "APIC timer: 50 interrupts at 100 Hz in 878 ms, late under a hypervisor, rate right";
        let in_time = "APIC timer: 50 interrupts at 100 Hz in 501 ms (initial count 625418)";
        let busy = start_sh::rows(
            &[
                "  Your computer was probably busy or slow, so some checks took longer.",
                "  That is no fault.",
            ],
            &[],
        );
        let start = |name: &str, timer: &str, result: &str, terminal: &str| {
            let text = format!(
                "intuence-kernel: {timer}\nintuence-kernel: alpha: RESULT: {result}\nintuence-kernel: M1 entry complete; halting\n"
            );
            LateTimer::of(name.to_owned(), &Record::parse(text.as_bytes()), terminal)
        };
        // As the ten starts of 2026-12-31 had it.
        let real = [
            start("a", late, good, &busy),
            start("b", late, report, ""),
            start("c", in_time, good, ""),
        ];
        let (outcome, words) = late_timer(&real);
        assert_eq!(outcome, Outcome::Passed, "{words}");
        assert!(
            words.contains("slow: a; ") && words.ends_with("doesn't: b"),
            "{words}"
        );
        // Told of beside a result that asks for a report, or without a late timer; and not told of.
        for wrong in [
            start("w", late, report, &busy),
            start("w", in_time, good, &busy),
            start("w", late, good, ""),
        ] {
            let (outcome, words) = late_timer(&[start("a", late, good, &busy), wrong]);
            assert_eq!(outcome, Outcome::Failed, "{words}");
            assert!(words.ends_with(": w"), "{words}");
        }
        // A program's line that looks so is not the kernel's timer.
        let programs = format!("{}{late}", record::WRITTEN);
        let none = [
            start("p", &programs, good, ""),
            start("c", in_time, good, ""),
        ];
        assert_eq!(late_timer(&none).0, Outcome::NotRun);
    }

    #[test]
    fn e4_is_given_longer_than_the_start_files_own_two_minutes() {
        // Report 8 (TASKS item 375): at 90 s the tool, not the start file, ended E4's start. The
        // start file ends a headless start after 120 s without a new record line (TASKS item
        // 338), counted from the kernel's refusal a few seconds in.
        assert!(E4_LIMIT > Duration::from_secs(120 + 30));
    }
}
