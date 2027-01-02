//! `cargo xtask package-test`: the package is built, unpacked as a tester's system unpacks it, and
//! started by its own start file, with nothing else of this repository (TASKS item 253, P3).
//!
//! **What must hold of a start.** The start file says that the system finished, with the result
//! the kernel's log has. The log is the one the boot tests ask of the alpha's kernel on this
//! machine ([`crate::alpha::scenario`], which `boot-alpha` boots), and the test disk was written
//! where the boot tests allow it alone. The five results of the network are in it, so they hold
//! with the guest cut off from this computer and the internet (owner item 460, its first
//! condition). While it runs, neither the start file nor QEMU has a network port of this computer
//! open. Afterwards every file of the package is as it was, and beside them are only the folder
//! `run` and the records.
//!
//! **And of the program in it,** before any start: it is the ordinary build's of this run, and not the twin that our own
//! tests type into, by the SHA-256 of whole files ([`its_program`]; TASKS item 425).
//!
//! **And of the starts that must not work:** one beside another, one that a signal ends, one with
//! another build's list of files, one with a changed file, and one whose changed kernel has its
//! number in the manifest too, which the loader refuses.
//!
//! **And of one whose machine lacks parts:** it has no test disk, no IOMMU and one processor. No other
//! check fails there than with them, and the result must ask for a report and name all three all the
//! same, with nothing said beside it of a busy computer.
//!
//! **And of the firmware's variables (TASKS item 389):** a start from the package's one store, QEMU 11.1.3's own template,
//! as a QEMU without a template has it (QEMU 11.2 has none), comes to the same checks with the same results as a start
//! from QEMU's own template, twice, each from a fresh copy, but for a check not measured in one start and passed in the
//! other ([`alike`]), and the package's store is never written to; on another
//! firmware than QEMU's own build, as Ubuntu's, those starts are reporting only. A firmware code of a length the package
//! carries no store for is refused, with its length.
//!
//! **Another QEMU than the package is tested with** may show the kernel another machine. There the
//! log is held to less ([`needed`]): the kernel's own verdict, the network, the program's picture
//! and the last line.
//!
//! The start file is this repository's product and this is its test, as `boot-test` is the
//! kernel's: no tool of the build does its work through another one (ADR-0011 Amendment 4).
//!
//! **It shows no window.** A person does that, and the package's own look at the screen is
//! `boot-alpha`'s.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};
use std::{env, thread};

use alpha_package::contents::{
    self, EMPTY_STORES, FIRMWARE_VARIABLES, FIRMWARE_VARIABLES_FROM, LOG, LOG_BEFORE, RUN_FOLDER,
};
#[cfg(unix)]
use alpha_package::launcher::QEMU_FOLDERS;
use alpha_package::launcher::{
    self, FAULT_WIDTH, FIRMWARE_LAYOUT, QUIET_MINUTES, TESTED, X2APIC_SINCE,
};
use alpha_package::machine::MEMORY_MIB;
use alpha_package::manifest;
use framekernel::alpha_page::{
    self, Disk, Found, Others, RECORDED_EMPTY, RECORDED_PARTS, RECORDED_UNCHECKED,
    RECORDED_UNMEASURED, UNMEASURED_TEXT,
};
use framekernel::bootproof::{self, Consequence, EXPECTED_EMPTY_IN_THE_ALPHA, Proof};
use framekernel::report::CHECKS_ENDED_LINE;

use crate::empty_checks::{self, Accepted, Machine};
use crate::package::{self, Package};
use crate::process_tree::{self, Running};
use crate::ring3::Medium;
use crate::screen::Image;
#[cfg(windows)]
use crate::screen::parse_ppm;
#[cfg(unix)]
use crate::second_monitor::SecondMonitor;
use crate::settings::Settings;
use crate::thrown_windows;
use crate::{
    Accel, BOOT_VERDICT, Completed, IOAPIC_FAILED, LATE_TIMER, NOT_MEASURED, RTC_BASE_MARKER,
    Result, STOP_LOADER_BASELINE, STOP_REJECTED, Scenario, alpha, check_kernel_lines, disk,
    first_program, is_pin_limit, package_lines, read_file, serial, serial_line, slow_host_shown,
    stack_window_lines, swap_marker, system, target_dir, turns, typed_start, verdict_failed_beyond,
    verdict_so_far,
};

/// Where the package is unpacked: a name with what a careless script stumbles over.
const FOLDER: &str = "Für Tester, neu";

/// Another, whose letters are in no code page that a console of CI's Windows has (TASKS item 443).
const OTHER_LETTERS: &str = "తెలుగు";

/// What the start file says where the record has [`LATE_TIMER`] and the result is a good one ([`alpha_page::is_good`]).
const SLOW: &str =
    "  Your computer was probably busy or slow, so some checks took longer.\n  That is no fault.\n";

/// Words that tell a person that nothing is wrong. A start whose result is no good one says none of them, on neither
/// screen (the Founder session, 2026-12-04): a person who reads one of them reports nothing.
const CALMING: [&str; 14] = [
    "busy", "expected", "fault", "fine", "harmless", "ignore", "normal", "normally", "okay",
    "problem", "usual", "usually", "worry", "wrong",
];

/// What `start.sh` says first to a full screen without a window.
const NOT_BOTH: &str =
    "\nPlease leave one out: --full-screen fills the screen,\nand --headless has no window.\n";
/// What `start.cmd` says first to any full screen.
const NOT_HERE: &str =
    "Please start this without --full-screen, which has been tried only on a Mac.\n";

/// How the lines of QEMU's firmware begin. The start files say none of them (TASKS item 424).
const FIRMWARE_LINE: &str = "BdsDxe: ";

/// How `start.sh` begins where an earlier start's QEMU still runs from its folder, before that QEMU's number (TASKS item
/// 424).
const STILL_RUNS: &str =
    "An earlier start still runs, from this folder or from a copy of it: QEMU, as\nprocess ";

/// How the kernel's line about the time begins.
const WALL_CLOCK: &str = "intuence-kernel: wall clock: ";

/// How the lines of the network's five results begin, in their order.
const NETWORK: [&str; 5] = [
    "intuence-kernel: virtio-net: 52:54:00:aa:bb:cc, ",
    "intuence-kernel: virtio-net TX: ",
    "intuence-kernel: virtio-net ping: ",
    "intuence-kernel: virtio-net TFTP: ",
    "intuence-kernel: virtio-net initramfs: ",
];

/// How the lines begin that the timer's proof writes: what each of its runs read, and what came of that run.
const TIMER_LINE: &str = "intuence-kernel: APIC timer: ";

/// How the lines begin that the start with one processor shows of its preemption window, whether it passed or not
/// (TASKS item 402): how late the timer's ticks came, what the two workers counted, and the window's ticks and the
/// turns by the scheduler's account. A slow computer's good start left none of them in a job's log before. And how
/// uneven the workers were in each window that was thrown away (TASKS item 461).
const WINDOW_FIGURES: [&str; 4] = [
    TIMER_LINE,
    thrown_windows::LINE,
    "intuence-kernel: scheduler: CPU 0: workers ",
    "intuence-kernel: scheduler: CPU 0's window: ",
];

/// The parts that [`with_less`] takes away, by their names in the record.
const MISSING: &str = "disk, device protection, second processor";

/// The check that fails on every machine of QEMU's (decision item 154).
const QEMU_LACKS: &str = "speculation controls";

/// The check that fails at every start under KVM too, by two lines of its own (ADR-0013's table;
/// [`is_pin_limit`]).
const KVM_LACKS: &str = "remapped I/O APIC";

/// The looks at a start's network ports there must be at least, with QEMU running.
const LOOKS: usize = 3;

/// A processor of QEMU's that lacks what the system needs: x86-64-v2, without AVX2, FMA, BMI1, BMI2 or MOVBE (QA's
/// E3; TASKS item 338).
const BELOW_THE_BASELINE: &str = "Nehalem";

/// The start file that the package's own way to start runs on this computer: `start.cmd` on Windows, `start.sh`
/// elsewhere ([`system::opened`]).
const START_FILE: &str = if cfg!(windows) {
    "start.cmd"
} else {
    "start.sh"
};

/// The changes that give the machine 64 MiB in place of its [`MEMORY_MIB`] (QA's E5), as the start file `name` writes
/// the options: its line of `-m`, in that file's own form, and the size of each of the machine's two nodes.
fn less_memory(name: &str) -> Vec<(String, String)> {
    let line = |mib: u32| {
        if name == "start.cmd" {
            format!(" -m {mib}M ^\r\n")
        } else {
            format!("    -m {mib}M \\\n")
        }
    };
    let mut less = vec![(line(MEMORY_MIB), line(64))];
    for node in ["onuma0", "onuma1"] {
        less.push((
            format!("id={node},size={}M", MEMORY_MIB / 2),
            format!("id={node},size=32M"),
        ));
    }
    less
}

/// The change that gives the machine `amount` in the line of `-m` alone, as a person would make it in the start file
/// `name`, where the machine's two nodes keep their sizes (TASKS item 443).
fn memory_alone(name: &str, amount: &str) -> Vec<(String, String)> {
    let (line, less) = less_memory(name).swap_remove(0);
    vec![(line, less.replace("64M", amount))]
}

/// The loader's line in `log`, without its first word, that says it could not get memory, where that is how the start
/// ended (TASKS item 476): the loader's last line, and none of the kernel's beside it.
fn loader_without_memory(log: &str) -> Option<&str> {
    let stops = package::STOPS;
    if log
        .lines()
        .any(|line| line.starts_with(stops.kernel_prefix))
    {
        return None;
    }
    let last = log
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix(stops.loader_prefix))?;
    let lacks = last.starts_with(launcher::NOT_ALLOCATED)
        || (last.starts_with(launcher::NOT_READ) && last.contains(launcher::NO_MEMORY));
    lacks.then_some(last)
}

/// Which ending a start with too little memory had, by the system's last word on it in `log` (TASKS item 424), or by the
/// loader's (TASKS item 476). Another QEMU hands over another memory map, and so can move a start from one ending to
/// another: `docs/toolchain/QEMU_BUILD.md` has the two compared before the pinned QEMU moves.
fn memory_ending(log: &str) -> &'static str {
    let texts = package::texts();
    let word = log
        .lines()
        .find_map(|line| line.strip_prefix(texts.too_little.as_str()));
    match word {
        Some(said) if said.contains(&texts.too_little_at_most) => {
            "early, before the system knew what it had for its checks"
        }
        Some(said) if said.contains(&texts.too_little_free) => "later, as its checks began",
        _ if loader_without_memory(log).is_some() => {
            "in the loader, which could not get the memory it needs"
        }
        _ => "another, without the system's last word on its memory",
    }
}

/// Whether `words`, of a start with too little memory, have the start file's own row for how it ended by `log`: the one for
/// the system's last word on its memory (TASKS item 443), or the loader's sentence with its line below it, whole (TASKS
/// item 476). An ending that is none of these fails, whatever the start file said: nobody knows then that memory was the
/// reason. Nearly every ending of a changed file says how much it was started with, so that row alone shows no reason.
fn says_its_reason(log: &str, words: &str) -> Result {
    let ending = memory_ending(log);
    let parts: Vec<String> = if ending.starts_with("early") {
        vec![
            "says it had too little memory: it could use ".into(),
            " MiB at most,\nwhere its checks need ".into(),
        ]
    } else if ending.starts_with("later") {
        vec![
            "says it had too little memory: ".into(),
            " MiB free as its checks\nbegan, where they need ".into(),
        ]
    } else if let Some(line) = loader_without_memory(log) {
        vec![format!(
            "It ended before {} had started: its loader could not\nget the memory it needs. Its record, {LOG}, says:\n  {}\n",
            package::texts().name,
            fault_cut(line)
        )]
    } else {
        let last: Vec<&str> = log.lines().rev().take(3).collect();
        return Err(format!(
            "its ending was {ending}, so nobody knows that memory was the reason. Its record's last lines, the last one first: {last:?}. It said:\n{words}"
        ));
    };
    match parts.iter().find(|part| !words.contains(part.as_str())) {
        Some(part) => Err(format!(
            "its ending was {ending}, and it did not say {part:?}:\n{words}"
        )),
        None => Ok(()),
    }
}

/// The changes that give the machine [`BELOW_THE_BASELINE`] in place of each processor that the start file `name` can
/// give it (QA's E3).
fn below_the_baseline(name: &str) -> Vec<(String, String)> {
    each_processor(name, |_| BELOW_THE_BASELINE.into())
}

/// The changes that give the machine `to` of each processor that the start file `name` can give it, in place of that
/// processor, each line in that file's own form: QEMU's software one, and in `start.sh` also KVM's (TASKS items 338
/// and 374).
fn each_processor(name: &str, to: impl Fn(&str) -> String) -> Vec<(String, String)> {
    let line = |cpu: &str| {
        if name == "start.cmd" {
            format!(" -cpu {cpu} ^\r\n")
        } else {
            format!("        -cpu {cpu}\n")
        }
    };
    let mut changes = vec![(line("max"), line(&to("max")))];
    if name == "start.sh" {
        changes.push((line("host"), line(&to("host"))));
    }
    changes
}

/// After the system's first word, the line whose special characters, to `sh` and to `cmd.exe`, the start file must
/// say as text where it quotes the record's last line (TASKS item 374, the Founder session's condition).
const SPECIAL: &str = "a & b | c < d > e ^ f % g ! h";

/// Another, longer than the start file says whole, with quotes, and special characters on each side of its cut; and one
/// of [`UNPRINTABLE`]'s on each side of it too, so that each start file is seen to say the line in printable characters
/// on both (role 16's S7 on TASKS item 392, for SF-47's HT3).
const SPECIAL_CUT: &str = "a & b | c < d > e ^ f % g ! h, and \"on\": i \u{a7} & j | k < l > m ^ n % o ! p, past the cut: \"q\"\t& r | s < t > u ^ v % w ! x";

/// TASKS item 385's characters outside printable ASCII: ESC with a screen's erase after it, TAB, a section sign, which
/// UTF-8 writes in two bytes, and DEL; and role 16's two more on SF-47: ESC with a window's title after it, which a BEL
/// ends, and the one character, U+009B, that does what ESC and "[" do.
const UNPRINTABLE: &str = "\u{1b}[2J \u{1b}]0;t\u{7} \u{9b}2J \t \u{a7} \u{7f}";

/// What the tests plant before the special characters, with a space after it: an escape with CSI; one with OSC, which a
/// BEL ends; the one character, U+009B, that does what ESC and "[" do; and a section sign, whose bytes are above 0x7F
/// (TASKS item 390, for SF-47).
const AT_THE_FRONT: &str = "\u{1b}[m\u{1b}]0;\u{7}\u{9b}\u{a7} ";

/// [`SPECIAL_EVERY`] with [`UNPRINTABLE`] after it, as a line of the record has it, and with `front` before it, which is
/// [`AT_THE_FRONT`] or nothing (TASKS items 385, 390 and 392). A row that says the whole of it says both. One that
/// `start.cmd` ends at the first backquote, or that either start file cuts, says only what is in front, so it shows the
/// filter on its beginning alone.
fn special_every(front: &str) -> String {
    format!("{front}{SPECIAL_EVERY} {UNPRINTABLE}")
}

/// The bytes of `said` that are neither printable ASCII nor a line's end, LF or CR LF: a terminal could act on one, so a
/// start file says none that the machine or QEMU wrote (SF-47).
fn unprintable(said: &[u8]) -> Vec<u8> {
    said.split(|&byte| byte == b'\n')
        .flat_map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .copied()
        .filter(|byte| !matches!(byte, b' '..=b'~'))
        .collect()
}

/// The changes that take its filter out of the start file `name`, for the controls of [`unprintable`] (SF-47):
/// `start.sh`'s has neither of the two steps that put a "?" for a byte, and `start.cmd`'s returns at once.
fn without_filter(name: &str) -> Vec<(String, String)> {
    if name == "start.cmd" {
        vec![(
            "\r\n:printable\r\nif not defined %1 exit /b\r\n".into(),
            "\r\n:printable\r\nexit /b\r\n".into(),
        )]
    } else {
        vec![
            (
                " | LC_ALL=C tr -c '\\012\\015\\040-\\176' '?' |\n".into(),
                " |\n".into(),
            ),
            (" | LC_ALL=C tr '\\015' '?'\n".into(), "\n".into()),
        ]
    }
}

/// The change that has `start.cmd` say QEMU's words whatever the record has, for the control of role 16's rule on them
/// (SF-47). `start.sh` says them through its filter and asks nothing.
fn without_question() -> Vec<(String, String)> {
    vec![(
        " >nul 2>nul && goto said_in_its_file\r\n".into(),
        " >nul 2>nul\r\n".into(),
    )]
}

/// The change to the start file `name` that gives QEMU `code` for its firmware's code, in place of the copy in `run`
/// (TASKS item 390). QEMU fails at once where `code` is not there, and its error has that name.
fn firmware_at(name: &str, code: &str) -> (String, String) {
    let code = code.replace(',', ",,");
    let given = if name == "start.cmd" {
        code
    } else {
        format!("'{}'", code.replace('\'', "'\\''"))
    };
    (
        format!("file={RUN_FOLDER}/{}", launcher::FIRMWARE_CODE),
        format!("file={given}"),
    )
}

/// The code page that `cmd.exe` reads the record in on this computer, as `chcp` says it (TASKS item 385), or `None`
/// where it cannot be read, and on every computer but Windows.
fn code_page() -> Option<u32> {
    if !cfg!(windows) {
        return None;
    }
    let root = env::var_os("SystemRoot")?;
    let said = Command::new(Path::new(&root).join("System32").join("chcp.com"))
        .stdin(Stdio::null())
        .output()
        .ok()?;
    String::from_utf8_lossy(&said.stdout)
        .split(|c: char| !c.is_ascii_digit())
        .rfind(|digits| !digits.is_empty())?
        .parse()
        .ok()
}

/// `text` as the start files say it in printable characters (TASKS item 385): each character outside printable ASCII
/// made a question mark for each byte that UTF-8 writes it in, as `start.sh` does under `LC_ALL=C` and `start.cmd` on a
/// code page of one byte a character; or one for each character, as `start.cmd` does on UTF-8's, 65001.
fn as_said(text: &str, per_character: bool) -> String {
    let mut said = String::new();
    for c in text.chars() {
        if (' '..='~').contains(&c) {
            said.push(c);
        } else {
            let marks = if per_character { 1 } else { c.len_utf8() };
            said.extend(std::iter::repeat_n('?', marks));
        }
    }
    said
}

/// `bytes` in hex, two digits a byte, for a failure's words (TASKS item 399).
fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The QEMU that `start.cmd` takes: the first `qemu-system-x86_64.exe` in `PATH`, or else the one in QEMU's own folder
/// under `%ProgramFiles%` (TASKS item 399, for the decoy beside the W1 case).
fn qemu_the_start_file_takes() -> Result<PathBuf> {
    let name = "qemu-system-x86_64.exe";
    let path = env::var_os("PATH").unwrap_or_default();
    let in_path = env::split_paths(&path)
        .map(|folder| folder.join(name))
        .find(|file| file.is_file());
    let own = env::var_os("ProgramFiles")
        .map(|folder| PathBuf::from(folder).join("qemu").join(name))
        .filter(|file| file.is_file());
    in_path
        .or(own)
        .ok_or_else(|| format!("there is no {name} in PATH or in QEMU's own folder"))
}

/// What must come of a planted number file (TASKS item 399).
#[derive(Clone, Copy)]
enum Wanted {
    /// Taken as exactly `12345`.
    Taken,
    /// Refused: nothing ended, its reason left in `run\refused`, its row said and `run\ended-nothing` left.
    Refused,
    /// Refused, or taken as exactly `12345`, which is then a named limit, as the Founder session ruled: `for /f`
    /// dropping a CR inside a line.
    Limit,
}

/// The number files planted for [`Tester::takes_the_number_file_as_data`], each by name (role 16's segment A,
/// 29618ede…): `12345` with each line end and with none, taken; and each that the start file must refuse.
const NUMBER_FILES: [(&str, &[u8], Wanted); 16] = [
    ("12345 with LF", b"12345\n", Wanted::Taken),
    ("12345 with CR LF", b"12345\r\n", Wanted::Taken),
    ("12345 with no line end", b"12345", Wanted::Taken),
    ("a second line", b"12345\r\n67\r\n", Wanted::Refused),
    (
        "a superscript two",
        "\u{b2}\r\n".as_bytes(),
        Wanted::Refused,
    ),
    ("0", b"0\r\n", Wanted::Refused),
    ("a leading 0", b"012345\r\n", Wanted::Refused),
    ("a leading space", b" 12345\r\n", Wanted::Refused),
    ("a trailing space", b"12345 \r\n", Wanted::Refused),
    ("eleven digits", b"12345678901\n", Wanted::Refused),
    ("a non-digit", b"12a45\r\n", Wanted::Refused),
    ("an empty file", b"", Wanted::Refused),
    ("a line of ; before it", b";\r\n12345\r\n", Wanted::Refused),
    ("a line of ; after it", b"12345\r\n;\r\n", Wanted::Refused),
    ("13 bytes", b"123\r\n\r\n\r\n\r\n\r\n", Wanted::Refused),
    ("123, CR, 45 and LF", b"123\r45\n", Wanted::Limit),
];

/// The number's check, its take, and the start file's end where they refuse, cut from the packaged `start.cmd` at their
/// marks (TASKS item 399): each as the file has it, its lines ended with CR LF. The end that runs `taskkill`, between
/// the take and the refusal, is in none of them.
fn number_lines(file: &str) -> Result<[&str; 3]> {
    let at = |mark: &str| {
        file.find(mark)
            .ok_or_else(|| format!("{START_FILE} has no {mark:?}"))
    };
    let check = at("rem The number's check (TASKS item 399).\r\n")?;
    let take = at("rem The number, taken (TASKS item 399).\r\n")?;
    let end = at("rem The number, ended (TASKS item 399).\r\n")?;
    let refused = at(":end_refused\r\n")?;
    if !(check < take && take < end && end < refused) {
        return Err(format!(
            "{START_FILE}'s marks of its number's lines are out of order"
        ));
    }
    Ok([&file[check..take], &file[take..end], &file[refused..]])
}

/// The step that runs the packaged `start.cmd`'s own lines on a number file (TASKS item 399): what the start file has
/// set by then, its system folder and that this start may end its QEMU; its check and its take; the number taken,
/// written to `taken.txt` between brackets; and its end where they refuse. Its lines end with CR LF, as the file's do.
fn number_step(file: &str) -> Result<String> {
    let [check, take, refused] = number_lines(file)?;
    Ok(format!(
        "@echo off\r\nsetlocal EnableExtensions DisableDelayedExpansion\r\nset \"system=%SystemRoot%\\System32\"\r\nset \"may_end=yes\"\r\n{check}{take}(echo taken [!pid!])>taken.txt\r\nexit /b\r\n{refused}"
    ))
}

/// Fails unless `step` holds the start file `file`'s own lines for the number ([`number_lines`]), byte for byte and in
/// their order, and nothing that ends a process.
fn shipping_lines_in(step: &str, file: &str) -> Result {
    let mut rest = step;
    for part in number_lines(file)? {
        rest = rest
            .split_once(part)
            .ok_or("the step does not run the start file's own lines")?
            .1;
    }
    if step.contains("taskkill.exe\" /f") {
        return Err("the step would end a process".into());
    }
    Ok(())
}

/// What came of one number file through the start file's own lines (TASKS item 399).
struct NumberTaken {
    /// The number taken, as the step wrote it between its brackets.
    taken: Option<String>,
    /// The reason the start file left in `run\refused`.
    refused: Option<String>,
    /// Whether it left `run\ended-nothing`.
    nothing: bool,
    /// Whether it said its row for a QEMU that it could not make quit.
    said: bool,
    /// Whether it left `run\made-quit`, which it never may here.
    made_quit: bool,
}

/// Runs `step` ([`number_step`]) by `cmd.exe` in `folder`, with `bytes` as its `run\qemu.pid`, and says what came of it.
fn number_taken(folder: &Path, step: &str, bytes: &[u8]) -> Result<NumberTaken> {
    let run = folder.join(RUN_FOLDER);
    fs::create_dir_all(&run).map_err(|e| format!("{}: {e}", run.display()))?;
    fs::write(run.join("qemu.pid"), bytes).map_err(|e| format!("{}: {e}", run.display()))?;
    fs::write(folder.join("step.cmd"), step).map_err(|e| format!("{}: {e}", folder.display()))?;
    let root = env::var_os("SystemRoot").ok_or("SystemRoot is not set")?;
    let output = Command::new(Path::new(&root).join("System32").join("cmd.exe"))
        .args(["/d", "/c", "step.cmd"])
        .current_dir(folder)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cmd.exe: {e}"))?;
    let taken = fs::read(folder.join("taken.txt")).ok().map(|bytes| {
        let line = String::from_utf8_lossy(&bytes);
        let line = line.strip_suffix("\r\n").unwrap_or(&line);
        line.strip_prefix("taken [")
            .and_then(|rest| rest.strip_suffix(']'))
            .unwrap_or(line)
            .to_owned()
    });
    let refused = fs::read_to_string(run.join("refused"))
        .ok()
        .map(|reason| reason.trim_end().to_owned());
    Ok(NumberTaken {
        taken,
        refused,
        nothing: run.join("ended-nothing").exists(),
        said: String::from_utf8_lossy(&output.stderr).contains(
            "QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.",
        ),
        made_quit: run.join("made-quit").exists(),
    })
}

/// Every special character of `sh` and of `cmd.exe` (TASKS item 392, SF-48), with `&` before and after a lone quotation
/// mark, so that it acts where a line is quoted as well as where it is not. `%PATH%` and `!PATH!` must come out as they
/// are: a second expansion of either would show. Each letter is a program of [`letters`].
const SPECIAL_EVERY: &str =
    "a & b | c < d > e ^ f % g ! h \" i & j ; k $(l) m `n` o * p ' q \\ r %PATH% s !PATH! t";

/// How long each start of [`Tester::quotes_its_last_line_as_text`] may take (TASKS item 392). A start still
/// running then is a failure, never tolerated.
const REPEAT_BOUND: Duration = Duration::from_secs(120);

/// How many starts of the quiet ending with [`SPECIAL`] whole this computer makes: ten on Windows (12 and 12a, the
/// Founder session's acceptance of TASKS item 392, item 441), and one elsewhere.
const QUIET_REPEATS: usize = if cfg!(windows) { 10 } else { 1 };

/// One start of [`Tester::quotes_its_last_line_as_text`] (TASKS item 392): the record planted for it, the rows the start
/// file must say of it, the status it must end with, and the record's quiet in seconds after which the start file
/// ends a start that has no line of its own.
#[derive(Clone)]
struct PlantedRecord {
    number: String,
    what: String,
    record: String,
    rows: Vec<String>,
    status: i32,
    quiet: u64,
    /// Whether QEMU acts on `quit` in this start. Where it does not, its monitor is taken from it, which makes W1
    /// certain, and the start file must end it itself (TASKS item 399).
    quits: bool,
    /// A number given the start as `pid` in its environment, which the start file must never take for its QEMU's
    /// (role 16's R1 on TASKS item 399).
    pid: Option<u32>,
}

/// `line` as the start files say a stop's line: whole up to [`FAULT_WIDTH`] characters, and longer ones cut to 3 fewer,
/// with "...". A host test also cuts a text that no filter has seen, so the cut is never inside a character.
fn fault_cut(line: &str) -> String {
    if line.len() > FAULT_WIDTH {
        format!("{}...", &line[..line.floor_char_boundary(FAULT_WIDTH - 3)])
    } else {
        line.into()
    }
}

/// Each kind of line of the record that the start file says, with [`SPECIAL_EVERY`] in it ([`special_every`]), 374's
/// two quiet endings, and a quiet ending with [`UNPRINTABLE`] (TASKS items 374, 385 and 392; the table of 392's plan
/// r3, §3). Then the system's line on too little memory in each form and in neither, the loader's lines on it, a record of
/// the firmware's alone, and one with nothing in it (TASKS item 424). Last, a stop after the checks had finished, a second
/// result after their last line, each way round, and two refusals of the loader's with its closing line (TASKS item 428).
/// And a result that asks for a new start, with the keyboard's check and another one not checked (TASKS item 429).
/// Each row is as this computer's start file says it: `start.cmd` on Windows, and `start.sh` elsewhere; in printable
/// characters ([`as_said`]) on the code page this computer has ([`code_page`]).
fn planted_records() -> Vec<PlantedRecord> {
    let per_character = code_page() == Some(65001);
    let shown = |text: &str| as_said(text, per_character);
    planted_for(cfg!(windows), &shown, AT_THE_FRONT)
}

/// The starts of [`records_with`] whose row is cut before the characters outside printable ASCII at the end of the text.
/// Others in front would take the place of special ones there. So each is made as it is, and once more with
/// [`AT_THE_FRONT`], with "a" behind its number (TASKS item 390).
const CUT_SHORT: &[&str] = &["8", "9", "10", "11", "19", "20", "26"];

/// The starts of [`planted_records`], as one start file says their rows: `start.cmd` if `windows`, and `start.sh` if not.
/// `shown` is what becomes of a text of the record's in a row. `front` stands before the special characters in every start
/// but [`CUT_SHORT`]'s own seven, which have nothing there. So a host test can judge the rows of both start files, and
/// compare them with those that no filter has seen: `each_row_that_says_the_record_s_text_shows_the_filter` holds which
/// starts show a broken filter, and names each that does not, with its reason (TASKS item 390).
fn planted_for(windows: bool, shown: &dyn Fn(&str) -> String, front: &str) -> Vec<PlantedRecord> {
    let as_they_are = records_with(windows, shown, "");
    let in_front = records_with(windows, shown, front);
    let mut starts = Vec::new();
    for (start, mut again) in as_they_are.into_iter().zip(in_front) {
        if CUT_SHORT.contains(&start.number.as_str()) {
            again.number.push('a');
            again.what += ", with others in front that are no printable ASCII";
            starts.push(start);
        }
        starts.push(again);
    }
    starts
}

/// The table behind [`planted_for`], each start once. On `start.cmd`, `:strip_end` keeps what comes before the first
/// backquote.
fn records_with(windows: bool, shown: &dyn Fn(&str) -> String, front: &str) -> Vec<PlantedRecord> {
    let texts = package::texts();
    let stops = package::STOPS;
    let every = special_every(front);
    let s = every.as_str();
    let record = |lines: &[String]| -> String {
        std::iter::once(format!("{}firmware", stops.loader_prefix))
            .chain(lines.iter().cloned())
            .map(|line| format!("{line}\r\n"))
            .collect()
    };
    let planted = |number: &str, what: &str, lines: &[String], rows: Vec<String>, status: i32| {
        PlantedRecord {
            number: number.into(),
            what: format!("a record whose {what} has the special characters of sh and cmd.exe"),
            record: record(lines),
            rows,
            status,
            quiet: 3,
            quits: true,
            pid: None,
        }
    };
    // What comes before `suffix` in `value`, as the start file takes it (TASKS item 392).
    let before = |value: &str, suffix: &str| -> String {
        let marked = if windows {
            value.replace(suffix, "`")
        } else {
            value.to_owned()
        };
        let end = if windows {
            marked.find('`')
        } else {
            marked.find(suffix)
        };
        marked[..end.unwrap_or(marked.len())].to_owned()
    };
    let lacks = |line: &str, suffix: &str| {
        let after = line.split_once("missing:").map_or("", |(_, after)| after);
        vec![format!("needs:{}.\n", shown(&before(after, suffix)))]
    };
    let checks = |value: &str, suffix: &str| {
        vec![format!(
            "without:\n{}.\nSo it stopped. ",
            shown(&before(value, suffix))
        )]
    };
    // A fault's row: its words, then its place. `start.sh` names it by the word that follows the line's first word, as
    // Rust writes it; `start.cmd` says "panic".
    let place = "src/lib.rs:12:5";
    let fault = |stop: &str| {
        let rest = stop.split_once(": ").map_or(stop, |(_, rest)| rest);
        let word = if windows {
            "panic"
        } else {
            rest.split(':').next().unwrap_or(rest)
        };
        vec![format!(
            "\n  {}\n",
            fault_cut(&shown(&format!("{word}: {s} (at {place})")))
        )]
    };
    let row = |line: &str| {
        let said = line.split_once(": ").map_or(line, |(_, rest)| rest);
        vec![format!("\n  {}\n", fault_cut(&shown(said)))]
    };
    let quiet = |number: &str, how: &str, line: &str| {
        let written = format!("{}{line}", stops.kernel_prefix);
        PlantedRecord {
            number: number.into(),
            what: format!(
                "a record whose last line has the special characters of sh and cmd.exe, {how}"
            ),
            record: record(std::slice::from_ref(&written)),
            rows: vec![format!(
                "The last line it wrote there was:\n  {}\nPlease keep ",
                fault_cut(&shown(&written))
            )],
            status: 1,
            quiet: 3,
            quits: true,
            pid: None,
        }
    };
    let [first, second] = [stops.isolation_features[0], stops.isolation_features[1]];
    let unusable = stops
        .unusable
        .iter()
        .min_by_key(|line| line.len())
        .copied()
        .unwrap_or_default();
    let loader_refused = format!(
        "{}the processor is missing: {s}{}",
        stops.loader_prefix, stops.loader_baseline
    );
    let refused = format!(
        "{}the processor is missing: {s}{}",
        stops.kernel_prefix, stops.baseline
    );
    let named = format!("{}{s}", stops.exception_named);
    let map = format!("{unusable} {s}");
    let name = texts.name.as_str();
    // What to do after too little memory, where the start file gave what it came with, up to this QEMU's version.
    let enough = format!(
        "The start file gave it {MEMORY_MIB} MiB, which should be enough. Please keep\n{LOG} and report it, with your QEMU's version, "
    );
    let little = |said: &str| {
        vec![format!(
            "It ended before {name} had finished. Its record,\n{LOG}, says it had too little memory{said}\n{enough}"
        )]
    };
    let short = |rest: &str| format!("{}{rest}. {s}", texts.too_little);
    let no_memory = |said: &str| {
        vec![format!(
            "It ended before {name} had started: its loader could not\nget the memory it needs. Its record, {LOG}, says:\n  {}\n{enough}",
            fault_cut(&shown(said))
        )]
    };
    let not_allocated = format!("{}12 pages for {s}", launcher::NOT_ALLOCATED);
    let not_read = format!(
        "{}\\EFI\\K.VNBF: {} {s}",
        launcher::NOT_READ,
        launcher::NO_MEMORY
    );
    // A good result and one that asks for a report, each as the record has it, and what the start file says of either.
    let reports = format!("1 of 2 checks passed. 1 FAILED. {}", alpha_page::REPORT);
    let good = format!("{}{}", texts.result, texts.passed);
    let bad = format!("{}{reports}", texts.result);
    let its_result = |result: &str| {
        format!(
            "\n{name} started, checked itself and finished. Its result:\n  {result}\nThe full record is in {LOG}, in this folder.\n"
        )
    };
    // Another check that could not check what it is for. As in the record, its reason stands beside its name.
    let other = "network card (another network)";
    let not_placed = format!("cannot place the kernel: {s}");
    let closed = |record: PlantedRecord| PlantedRecord {
        quiet: 2 * REPEAT_BOUND.as_secs(),
        ..record
    };
    // A record as it is given, with no line of the system's.
    let nothing_ours = |number: &str, what: &str, record: String, rows: String| PlantedRecord {
        number: number.into(),
        what: what.into(),
        record,
        rows: vec![rows],
        status: 1,
        quiet: 3,
        quits: true,
        pid: None,
    };
    vec![
        planted(
            "1",
            "result, failures, two checks with nothing to test, parts, checks not measured and check not checked",
            &[
                format!("{}{s}", texts.result),
                format!("{}1 of 2 proofs passed; failed: {s}", texts.verdict),
                format!("{}{s}", texts.empty),
                format!("{}b {s}", texts.empty),
                format!("{}{s}", texts.parts),
                format!("{}{s}", texts.unmeasured),
                format!("{}{s}", texts.unchecked),
                texts.last_line.clone(),
            ],
            vec![
                format!("\n  {}\n", shown(s)),
                format!("\n  FAILED: {}\n", shown(s)),
                format!("\n  Nothing to test: {}\n", shown(s)),
                format!("\n  Nothing to test: b {}\n", shown(s)),
                format!("\n  Did not work, or was not tested: {}\n", shown(s)),
                format!("\n  NOT MEASURED: {}\n", shown(s)),
                format!("\n  Not checked: {}\n", shown(s)),
            ],
            1,
        ),
        planted(
            "2",
            "verdict, without a result,",
            &[
                format!("{}1 of 2 proofs passed; {s}", texts.verdict),
                texts.last_line.clone(),
            ],
            vec![format!("\n  1 of 2 checks passed; {}\n", shown(s))],
            1,
        ),
        planted(
            "3",
            "loader's processor refusal",
            std::slice::from_ref(&loader_refused),
            lacks(&loader_refused, stops.loader_baseline),
            1,
        ),
        planted(
            "4",
            "processor refusal",
            std::slice::from_ref(&refused),
            lacks(&refused, stops.baseline),
            1,
        ),
        planted(
            "5",
            "line that names a feature of the processor as false",
            &[
                format!(
                    "{}{first} false {second} true {s}{}",
                    stops.kernel_prefix, stops.isolation_incomplete
                ),
                format!("{}: {first} failed", stops.isolation),
            ],
            vec![format!("needs: {first}.\n")],
            1,
        ),
        planted(
            "6",
            "isolation check that failed",
            &[format!("{}: {s} failed", stops.isolation)],
            checks(&format!("{s} failed"), " failed"),
            1,
        ),
        planted(
            "7",
            "refused check",
            &[format!("{}: {s} failed; 2 of 3", stops.refused)],
            checks(&format!("{s} failed; 2 of 3"), " failed; "),
            1,
        ),
        planted(
            "8",
            "panic's words",
            &[
                format!("{} panicked at {place}:", stops.panic),
                s.to_owned(),
            ],
            fault(stops.panic),
            1,
        ),
        planted(
            "9",
            "named exception",
            &[
                named.clone(),
                format!("{}0000000000001000", stops.exception),
            ],
            row(&named),
            1,
        ),
        planted(
            "10",
            "memory map it could not use",
            std::slice::from_ref(&map),
            [
                vec!["it could not use\nwhat its loader handed it. ".to_owned()],
                row(&map),
            ]
            .concat(),
            1,
        ),
        planted(
            "11",
            "loader's panic's words",
            &[
                format!("{} panicked at {place}:", stops.loader_panic),
                s.to_owned(),
            ],
            fault(stops.loader_panic),
            1,
        ),
        quiet("12", "whole", SPECIAL),
        quiet("13", "cut", SPECIAL_CUT),
        quiet(
            "15",
            "and characters outside printable ASCII (TASKS item 385)",
            &format!("a {UNPRINTABLE} e"),
        ),
        planted(
            "14",
            "too little memory as the checks began",
            &[short(&format!("12{}34 MiB", texts.too_little_free))],
            little(": 12 MiB free as its checks\nbegan, where they need 34 MiB."),
            1,
        ),
        planted(
            "16",
            "too little memory at most, behind a memory map it could not use,",
            &[
                map.clone(),
                short(&format!("12{}34 MiB", texts.too_little_at_most)),
            ],
            little(": it could use 12 MiB at most,\nwhere its checks need 34 MiB."),
            1,
        ),
        planted(
            "17",
            "too little memory in another form",
            &[short("12 MiB here, 34 MiB there")],
            little("."),
            1,
        ),
        planted(
            "18",
            "too little memory with a figure of 5 digits",
            &[short(&format!("12345{}34 MiB", texts.too_little_at_most))],
            little("."),
            1,
        ),
        planted(
            "19",
            "loader's line on memory it did not get",
            &[format!("{}{not_allocated}", stops.loader_prefix)],
            no_memory(&not_allocated),
            1,
        ),
        planted(
            "20",
            "loader's line on a file it had no memory for",
            &[format!("{}{not_read}", stops.loader_prefix)],
            no_memory(&not_read),
            1,
        ),
        nothing_ours(
            "21",
            "a record of the firmware's alone, with the special characters of sh and cmd.exe",
            format!("{FIRMWARE_LINE}{s}\r\n"),
            format!(
                "It ended before {name} had started: QEMU's firmware never\nstarted it. Nothing new came for {QUIET_MINUTES} minutes, so the start file ended it.\nPlease try again: each start is a new one.\nIf it happens again, please keep {LOG} and report it, with your\nQEMU's version, "
            ),
        ),
        nothing_ours(
            "22",
            "a record with nothing in it",
            String::new(),
            format!(
                "It ended before {name} had finished: it wrote no record in\n{QUIET_MINUTES} minutes, so the start file ended it.\nPlease try again: each start is a new one.\nIf it happens again, please report it, with your QEMU's version, "
            ),
        ),
        // The system went on after its checks, and then a fault stopped it: nobody may take its result for the outcome.
        planted(
            "23",
            "stop after its checks' last line",
            &[
                good.clone(),
                texts.last_line.clone(),
                format!("{} panicked at {place}:", stops.panic),
                s.to_owned(),
            ],
            vec![format!(
                "\n{name} {STOPPED_AFTER}.\nThat is a fault, even if every check passed.\nWhat it said last is at the end of its record, {LOG}.\nPlease keep that file and report it. START-HERE.txt says how.\n"
            )],
            1,
        ),
        // What comes after the checks' last line can be a program's in the machine, which could write any result.
        planted(
            "24",
            "second result, which asks for a report after a good one,",
            &[good.clone(), texts.last_line.clone(), bad.clone()],
            vec![its_result(&texts.passed)],
            0,
        ),
        planted(
            "25",
            "second result, which is good after one that asks for a report,",
            &[bad, texts.last_line.clone(), good, s.to_owned()],
            vec![its_result(&reports)],
            1,
        ),
        // The record's quiet could not end these two before the bound: the loader's closing line does.
        closed(planted(
            "26",
            "refusal by the loader that has no rows of its own",
            &[
                format!("{}{not_placed}", stops.loader_prefix),
                alpha::LOADER_CLOSING[0].into(),
                alpha::LOADER_CLOSING[1].into(),
            ],
            vec![format!(
                "\nIt ended before {name} had started: its loader could not go\non. Its record, {LOG}, says:\n  {}\nPlease keep {LOG} and report it, with your QEMU's version, ",
                fault_cut(&shown(&not_placed))
            )],
            1,
        )),
        closed(planted(
            "27",
            "refusal by the loader that found no kernel",
            &[
                format!("{}{}{s}", stops.loader_prefix, launcher::NO_KERNEL_FILE),
                alpha::LOADER_CLOSING[0].into(),
                alpha::LOADER_CLOSING[1].into(),
            ],
            vec![format!(
                "\nIt ended before {name} had started: its loader found no\nkernel that it can use. Unpack the ZIP file again.\nIf it ends so again, please report it. START-HERE.txt says how.\n"
            )],
            1,
        )),
        // The loader ran, so nobody may say that the firmware never started it (TASKS item 443).
        nothing_ours(
            "28",
            "a record of the loader's lines alone, with the special characters of sh and cmd.exe",
            format!(
                "{0}firmware\r\n{0}{front}{SPECIAL}\r\n",
                stops.loader_prefix
            ),
            format!(
                "\nIt ended before {name} had finished: nothing new came in its\nrecord, {LOG}, for {QUIET_MINUTES} minutes, so the start file ended it.\nThe last line it wrote there was:\n  {}\nPlease keep ",
                fault_cut(&shown(&format!("{}{front}{SPECIAL}", stops.loader_prefix)))
            ),
        ),
        // Keys kept coming, and the start has no window: it asks for a report where the system asks for a new start
        // (TASKS item 429). The keyboard's rows stand under its own line, and not under the other check's.
        PlantedRecord {
            what: "a record whose result asks for a new start, with two checks not checked".into(),
            ..planted(
                "29",
                "",
                &[
                    format!(
                        "{}7 of 9 checks passed. 2 not checked. {}",
                        texts.result, texts.again
                    ),
                    format!("{}{}", texts.unchecked, texts.keys_came),
                    format!("{}{other}", texts.unchecked),
                    texts.last_line.clone(),
                ],
                vec![format!(
                    "\n  7 of 9 checks passed. 2 not checked. {}\n{}{}The full record is in ",
                    texts.report,
                    not_checked(&texts.keys_came),
                    not_checked(other)
                )],
                1,
            )
        },
    ]
}

/// How the start files' first row on a system that stopped after its checks goes on after its name (TASKS item 428).
const STOPPED_AFTER: &str = "finished its checks, and then it stopped by itself";

/// The image of `command`, by its file's name: all that is said of a command line in a public log.
fn image(command: &str) -> &str {
    let first = match command.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next().unwrap_or(quoted),
        None => command.split(' ').next().unwrap_or(command),
    };
    first.rsplit(['\\', '/']).next().unwrap_or(first)
}

/// The image of each of `found`'s commands, by its file's name, with how many ran (TASKS item 392, role 16's S1).
fn images(found: &[(u32, String)]) -> String {
    let mut counted: Vec<(&str, usize)> = Vec::new();
    for (_, command) in found {
        let name = image(command);
        match counted.iter_mut().find(|(one, _)| *one == name) {
            Some((_, many)) => *many += 1,
            None => counted.push((name, 1)),
        }
    }
    if counted.is_empty() {
        return "nothing".into();
    }
    counted
        .iter()
        .map(|(name, many)| format!("{name} ({many})"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The changes for [`Tester::quotes_its_last_line_as_text`] in the start file `name`, each in that file's own form: the
/// bound of the record's quiet becomes `seconds`, the record that is there is kept, and QEMU writes its own into `run`,
/// so the record the start reads is the one that case wrote.
fn quiet_record(name: &str, seconds: u64) -> Vec<(String, String)> {
    let quiet = QUIET_MINUTES * 60;
    if name == "start.cmd" {
        vec![
            (
                format!("if %quiet% geq {quiet} "),
                format!("if %quiet% geq {seconds} "),
            ),
            (
                format!("if exist {LOG} move /y {LOG} {LOG_BEFORE} >nul"),
                "rem package-test keeps the record.".into(),
            ),
            (
                format!("-monitor stdio -serial file:{LOG}"),
                format!("-monitor stdio -serial file:{RUN_FOLDER}\\serial.txt"),
            ),
        ]
    } else {
        vec![
            (
                format!("[ $quiet -lt {quiet} ]"),
                format!("[ $quiet -lt {seconds} ]"),
            ),
            (
                format!("[ ! -f {LOG} ] || mv -f {LOG} {LOG_BEFORE}"),
                ": package-test keeps the record.".into(),
            ),
            (
                format!("-serial file:{LOG}"),
                format!("-serial file:{RUN_FOLDER}/serial.txt"),
            ),
        ]
    }
}

/// Of [`quiet_record`]'s changes to the start file `name`, the two that keep the record that is there and have QEMU
/// write its own into `run`, and not the quiet bound's (TASKS item 378): a start that then ends early was ended by a
/// stop line in the record, and not by the record's quiet.
fn kept_record(name: &str) -> Vec<(String, String)> {
    // The first change, the quiet bound's, is left out, so its seconds count for nothing.
    quiet_record(name, 0).into_iter().skip(1).collect()
}

/// How long a start of [`Tester::ends_on_the_kernel_s_own_halts`] may take to end: its own checks, a stop line's few
/// settling seconds, and room to spare, well under the record's quiet bound (TASKS item 378).
const HALT_BOUND: Duration = Duration::from_secs(30);

/// The change that sets QEMU's template aside in the start file `name`, in that file's own form, so that it takes the
/// package's one store as it does for a QEMU that has no template (TASKS item 389).
fn without_template(name: &str) -> Vec<(String, String)> {
    if name == "start.cmd" {
        vec![(
            "if exist \"%variables%\" goto stored".into(),
            "rem package-test sets QEMU's template aside.".into(),
        )]
    } else {
        vec![(
            "if [ ! -r \"$variables\" ]; then".into(),
            "if :; then".into(),
        )]
    }
}

/// The changes that give the start file `name` the firmware code `planted` to measure in place of QEMU's, with QEMU's
/// template set aside ([`without_template`]), each in that file's own form (TASKS item 389).
fn other_code(name: &str, planted: &Path) -> Result<Vec<(String, String)>> {
    let path = planted
        .to_str()
        .ok_or_else(|| format!("{}: not UTF-8", planted.display()))?;
    let mut changes = without_template(name);
    if name == "start.cmd" {
        if !path.is_ascii() || path.contains(['"', '%', '!', '^', '&']) {
            return Err(format!(
                "{path}: a path that start.cmd would not take as it is"
            ));
        }
        changes.push((
            "for %%f in (\"%firmware%\\edk2-x86_64-code.fd\") do set \"length=%%~zf\"".into(),
            format!("for %%f in (\"{path}\") do set \"length=%%~zf\""),
        ));
    } else {
        if path.contains('\'') {
            return Err(format!("{path}: a path with a quotation mark"));
        }
        changes.push((
            "code=$(printf '%s\\n' \"$firmware\" | sed -n 1p)".into(),
            format!("code='{path}'"),
        ));
    }
    Ok(changes)
}

/// Whether the start file's line in [`FIRMWARE_VARIABLES_FROM`], `took`, names the package's one store, by its name in
/// the package (TASKS item 389).
fn from_an_empty_store(took: &str) -> bool {
    took == store_name()
}

/// The package's one store, by its name in the package (TASKS item 389).
fn store_name() -> String {
    format!(
        "{EMPTY_STORES}/{}",
        contents::empty_store(FIRMWARE_LAYOUT.1)
    )
}

/// Whether the start file's line in [`FIRMWARE_VARIABLES_FROM`], `took`, names the template of QEMU's own build of its
/// firmware, `edk2-i386-vars.fd`, and not another firmware's, as Ubuntu's `ovmf` has `OVMF_VARS_4M.fd`. QEMU 11.1's
/// builds have that file, Homebrew's among them. CI's pinned 11.2.0 has none (TASKS items 389 and 379).
fn qemus_own_template(took: &str) -> bool {
    took.strip_prefix(QEMUS_TEMPLATE) == Some(launcher::QEMUS_FIRMWARE[1])
}

/// How the start file names QEMU's own template in [`FIRMWARE_VARIABLES_FROM`]: these words, then its file's name.
const QEMUS_TEMPLATE: &str = "QEMU's own template, ";

/// Fails unless `took`, the start file's line in [`FIRMWARE_VARIABLES_FROM`], is a name and never a path, which could
/// hold the person's own name in a report (TASKS item 389, the coordinating session's condition): the package's one
/// store by its name in the package, or [`QEMUS_TEMPLATE`] and a file's name, with no folder.
fn named_not_a_path(took: &str) -> Result {
    let template = took
        .strip_prefix(QEMUS_TEMPLATE)
        .is_some_and(|name| !name.is_empty() && !name.contains(['/', '\\', ':']));
    if !(from_an_empty_store(took) || template)
        || ["/Users", "/home", "C:\\"]
            .iter()
            .any(|path| took.contains(path))
    {
        return Err(format!(
            "{FIRMWARE_VARIABLES_FROM} says {took:?}, which is not a name of the two it may say"
        ));
    }
    Ok(())
}

/// What would put this computer's own places, or its person's name, in a file of a start that a report could carry
/// (TASKS item 389, the Founder session's addition): the folders that hold people's homes on a Mac, on Linux and on
/// Windows; `folder`, where the package is; this computer's home folder; and its person's name, where it is long
/// enough to mean something.
/// Each mark is said by its kind alone, never its value, which would put this computer's places in a job's public log.
fn host_marks(folder: &Path) -> Vec<(&'static str, String)> {
    let mut marks: Vec<(&'static str, String)> = ["/Users/", "/home/", "C:\\Users\\"]
        .map(|place| (HOMES, place.to_string()))
        .to_vec();
    marks.push(("the package's own folder", folder.display().to_string()));
    for name in ["HOME", "USERPROFILE"] {
        if let Some(home) = env::var_os(name) {
            marks.push((
                "this computer's home folder",
                home.to_string_lossy().into_owned(),
            ));
        }
    }
    for name in ["USER", "USERNAME", "LOGNAME"] {
        if let Ok(person) = env::var(name)
            && person.len() >= 4
        {
            marks.push(("this computer's person's name", person));
        }
    }
    marks.retain(|(_, mark)| !mark.is_empty());
    marks.sort();
    marks.dedup();
    marks
}

/// The kind of [`host_marks`]'s three places that hold people's homes on any computer.
const HOMES: &str = "a folder of people's homes";

/// Those of `marks` that the file `name`, as the package's folder has it, may not hold: all of them, but for the copy of
/// QEMU's firmware ([`launcher::FIRMWARE_CODE`]), which is QEMU's file byte for byte. Whoever built it can have left a
/// folder of their own in it, and QEMU 11.2.0's has one. So [`HOMES`] are not looked for there; this computer's own
/// folders and its person's name are (TASKS item 390).
fn marks_for(name: &Path, marks: &[(&'static str, String)]) -> Vec<(&'static str, String)> {
    let firmware = name == Path::new(RUN_FOLDER).join(launcher::FIRMWARE_CODE);
    marks
        .iter()
        .filter(|(kind, _)| !(firmware && *kind == HOMES))
        .cloned()
        .collect()
}

/// The kind of the first of `marks` that `bytes` hold, as UTF-8 or as UTF-16 with its low byte first, in which UEFI's
/// variables are written.
fn holds_a_mark(bytes: &[u8], marks: &[(&'static str, String)]) -> Option<&'static str> {
    let has =
        |needle: &[u8]| !needle.is_empty() && bytes.windows(needle.len()).any(|w| w == needle);
    marks
        .iter()
        .find(|(_, mark)| {
            let wide: Vec<u8> = mark.encode_utf16().flat_map(u16::to_le_bytes).collect();
            has(mark.as_bytes()) || has(&wide)
        })
        .map(|(kind, _)| *kind)
}

/// The units after which a number in a line of the record is a time, or the rate of one: such a number differs from
/// one start of the same package on the same computer to the next (TASKS item 389, the Founder session's rule).
const TIME_UNITS: [&str; 15] = [
    "ns", "us", "µs", "ms", "s", "sec", "second", "seconds", "minute", "minutes", "ticks", "Hz",
    "kHz", "MHz", "GHz",
];

/// Whether `line` of a record carries a time, by the rule this states: a decimal number, not part of a word, followed
/// after at most one space by one of [`TIME_UNITS`] as a word of its own; or the kernel's reading of the wall clock.
/// Such a line is set aside where two starts' records are compared ([`behaves_alike`]).
fn carries_a_time(line: &str) -> bool {
    if line.starts_with(WALL_CLOCK) {
        return true;
    }
    let chars: Vec<char> = line.chars().collect();
    let mut at = 0;
    while at < chars.len() {
        let begins = chars[at].is_ascii_digit() && (at == 0 || !chars[at - 1].is_alphanumeric());
        if !begins {
            at += 1;
            continue;
        }
        let mut end = at;
        while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '.') {
            end += 1;
        }
        let mut word = end;
        if word < chars.len() && chars[word] == ' ' {
            word += 1;
        }
        let mut after = word;
        while after < chars.len() && chars[after].is_alphabetic() {
            after += 1;
        }
        let unit: String = chars[word..after].iter().collect();
        if TIME_UNITS.contains(&unit.as_str()) {
            return true;
        }
        at = end;
    }
    false
}

/// The lines of the record `log` that say what its checks came to: the kernel's verdict, and the alpha page's result,
/// its failures, the checks with nothing to test (TASKS item 430), the parts that did not work and the checks not
/// measured and not checked, in their order.
fn verdict_lines(log: &str) -> Vec<&str> {
    let verdict = package::texts().verdict;
    let begins = [
        alpha_page::RECORDED,
        alpha_page::RECORDED_FAILED,
        RECORDED_EMPTY,
        RECORDED_PARTS,
        RECORDED_UNMEASURED,
        RECORDED_UNCHECKED,
        verdict.as_str(),
    ];
    log.lines()
        .filter(|line| begins.iter().any(|b| line.starts_with(b)))
        .collect()
}

/// The lines of the record `log` that begin as [`WINDOW_FIGURES`] has it, in the record's order.
fn window_figures(log: &str) -> Vec<&str> {
    log.lines()
        .filter(|line| WINDOW_FIGURES.iter().any(|b| line.starts_with(b)))
        .collect()
}

/// What is printed of the timer's proof before a start is judged: how many lines the proof wrote in the record `log`, and
/// each of them. Whether a run was measured again, and by which rule, shows in these lines alone, and of the good starts
/// only the one with one processor left them in a job's log before. Nothing is judged by them (TASKS item 435).
fn timer_said(log: &str) -> String {
    let lines: Vec<&str> = log
        .lines()
        .filter(|line| line.starts_with(TIMER_LINE))
        .collect();
    let mut said = format!(
        "xtask: package-test: its record has {} line(s) of the timer's proof",
        lines.len()
    );
    for line in lines {
        said.push_str("\n  | ");
        said.push_str(line);
    }
    said
}

/// How many lines of one record's that differ from the other's are printed, at most, for each.
const DIFFERENCES_SHOWN: usize = 40;

/// What one start's checks came to, as the lines of its record that say it have it ([`verdict_lines`]): the kernel's
/// verdict, and the alpha's failure rows and parts, which [`came_to`] has checked against the alpha's result and its
/// checks with nothing to test, not measured and not checked (TASKS item 389).
#[derive(Debug)]
struct CameTo<'a> {
    /// The checks the verdict counts: those that ran, and those that did not.
    total: usize,
    /// Those that did not run.
    not_run: usize,
    /// The checks that failed, by their names.
    failed: BTreeSet<&'static str>,
    /// The checks that could not be measured (TASKS item 278).
    unmeasured: BTreeSet<&'static str>,
    /// The checks that could not check what they are for (TASKS item 288).
    unchecked: BTreeSet<&'static str>,
    /// The checks that had nothing to test, each with its reason in the record's words (TASKS item 430).
    empty: BTreeMap<&'static str, &'static str>,
    /// The alpha's failure rows and its line of the parts that did not work, in their order.
    rows: Vec<&'a str>,
}

/// The name of this kernel's check that `item` of a verdict's list names: with what it withdraws where `failed` and
/// the check withdraws something, as the verdict names a failed check, and by its name alone otherwise.
fn check_named(item: &str, failed: bool) -> Option<&'static str> {
    for &proof in Proof::ALL {
        let Some(rest) = item.strip_prefix(proof.name()) else {
            continue;
        };
        let shown = rest.strip_prefix(" (").and_then(|r| r.strip_suffix(')'));
        let names_it = match proof.consequence() {
            Consequence::Withdraw(what) if failed => shown == Some(what),
            _ => rest.is_empty(),
        };
        if names_it {
            return Some(proof.name());
        }
    }
    None
}

/// The check that `row` of the record names as not checked, with its reason in brackets ([`RECORDED_UNCHECKED`]).
fn unchecked_named(row: &str) -> Option<&'static str> {
    Proof::ALL.iter().find_map(|&proof| {
        let why = alpha_page::why_unchecked(proof)?;
        (row == format!("{} ({why})", proof.name())).then_some(proof.name())
    })
}

/// The check that `row` of the record names as having had nothing to test, with its reason in brackets
/// ([`RECORDED_EMPTY`]): one that the kernel's own table has for that check, in the kernel's words (TASKS item 430).
fn empty_named(row: &str) -> Option<(&'static str, &'static str)> {
    empty_checks::recordable()
        .map(|(proof, _, words)| (proof.name(), words))
        .find(|(name, words)| row == format!("{name} ({words})"))
}

/// Whether the alpha's own list expects the check `name` to have nothing to test for the reason that the record gives in
/// `words`. With any other reason than the list's own the verdict must say "degraded", whatever the words are (TASKS item
/// 430; the Founder session's rule of 2026-12-30).
fn listed_for(name: &str, words: &str) -> bool {
    EXPECTED_EMPTY_IN_THE_ALPHA
        .iter()
        .any(|row| row.proof.name() == name && row.words == words)
}

/// The words before each of a verdict's lists, in the order [`came_to`] keeps them: the checks not measured, those not
/// checked, those that had nothing to test, and those that failed.
const KINDS: [&str; 4] = [
    bootproof::NOT_MEASURED,
    bootproof::NOT_CHECKED,
    bootproof::NOTHING_TO_TEST,
    FAILED_KIND,
];

/// The words before the verdict's list of the checks that failed, each with what it withdraws.
const FAILED_KIND: &str = "failed";

/// What a verdict begins with where anything did not pass, but for a check that is expected to have nothing to test.
const DEGRADED: &str = "degraded: ";

/// `text` as a number, if it is digits alone, as the kernel writes its counts.
fn number(text: &str) -> Option<usize> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// [`CameTo`] of the record `log`. A record without the kernel's verdict or the alpha's result, with any of their lines
/// twice, or whose lines do not parse or do not agree with each other, is an error, and so never like another.
fn came_to(log: &str) -> Result<CameTo<'_>> {
    let verdict = package::texts().verdict;
    let (mut kernel, mut result, mut unmeasured_row) = (None, None, None);
    let mut alpha_rows = Vec::new();
    let mut unchecked_rows = BTreeSet::new();
    let mut empty_rows = BTreeMap::new();
    for line in verdict_lines(log) {
        // A line for each check that had nothing to test, with its reason (TASKS item 430).
        if let Some(row) = line.strip_prefix(RECORDED_EMPTY) {
            let (name, words) = empty_named(row)
                .ok_or_else(|| format!("no such check with this reason: {line}"))?;
            if empty_rows.insert(name, words).is_some() {
                return Err(format!("the record has this line twice: {line}"));
            }
            continue;
        }
        // A line for each check that could not check what it is for, with its reason (TASKS item 429).
        if let Some(row) = line.strip_prefix(RECORDED_UNCHECKED) {
            let name = unchecked_named(row)
                .ok_or_else(|| format!("no such check with this reason: {line}"))?;
            if !unchecked_rows.insert(name) {
                return Err(format!("the record has this line twice: {line}"));
            }
            continue;
        }
        let once = if line.starts_with(verdict.as_str()) {
            &mut kernel
        } else if line.starts_with(alpha_page::RECORDED) {
            &mut result
        } else if line.starts_with(RECORDED_UNMEASURED) {
            &mut unmeasured_row
        } else {
            alpha_rows.push(line);
            continue;
        };
        if once.replace(line).is_some() {
            return Err(format!("the record has this line's kind twice: {line}"));
        }
    }
    let kernel = kernel.ok_or("the record has no verdict of the kernel's")?;
    let unparsed = || format!("the kernel's verdict does not parse: {kernel}");
    // As the kernel writes it (`Tally::write_verdict`): "degraded: " where anything did not pass, "P of R proofs
    // passed", and nothing else before it; then each of its lists after "; ".
    let said = kernel.strip_prefix(&verdict).ok_or_else(unparsed)?;
    let degraded = said.starts_with(DEGRADED);
    let said = said.strip_prefix(DEGRADED).unwrap_or(said);
    let (counts, lists_text) = said.split_once(" proofs passed").ok_or_else(unparsed)?;
    let (passed, ran) = counts.split_once(" of ").ok_or_else(unparsed)?;
    let (Some(passed), Some(ran)) = (number(passed), number(ran)) else {
        return Err(unparsed());
    };
    let mut not_run = None;
    let mut lists: [Option<BTreeSet<&'static str>>; KINDS.len()] = [None, None, None, None];
    if !lists_text.is_empty() {
        let lists_text = lists_text.strip_prefix("; ").ok_or_else(unparsed)?;
        for list in lists_text.split("; ") {
            if let Some(count) = list.strip_suffix(" did not run") {
                let count = number(count).ok_or_else(unparsed)?;
                if not_run.replace(count).is_some() {
                    return Err(unparsed());
                }
                continue;
            }
            let (kind, items) = list.split_once(": ").ok_or_else(unparsed)?;
            let at = KINDS.iter().position(|&k| k == kind).ok_or_else(unparsed)?;
            let mut names = BTreeSet::new();
            for item in items.split(", ") {
                let Some(name) = check_named(item, kind == FAILED_KIND) else {
                    return Err(format!("no such check in the verdict: {item:?}"));
                };
                if !names.insert(name) {
                    return Err(unparsed());
                }
            }
            if lists[at].replace(names).is_some() {
                return Err(unparsed());
            }
        }
    }
    let kinds = lists.map(Option::unwrap_or_default);
    // The four lists name each check once at most.
    let named: BTreeSet<&str> = kinds.iter().flatten().copied().collect();
    let counted: usize = kinds.iter().map(BTreeSet::len).sum();
    let [unmeasured, unchecked, empty, failed] = kinds;
    let not_run = not_run.unwrap_or(0);
    // A check that the alpha's own list expects to have nothing to test, for that very reason, makes no verdict a
    // degraded one. Every other one does.
    let clean = not_run == 0
        && failed.is_empty()
        && unmeasured.is_empty()
        && unchecked.is_empty()
        && empty_rows
            .iter()
            .all(|(name, words)| listed_for(name, words));
    if degraded == clean || passed + counted != ran || named.len() != counted {
        return Err(format!("the kernel's verdict does not add up: {kernel}"));
    }
    let total = ran + not_run;
    // The alpha's lines must count what the verdict counts.
    let result = result
        .ok_or("the record has no result of the alpha's")?
        .strip_prefix(alpha_page::RECORDED)
        .unwrap_or_default();
    let begins = if passed == total {
        format!("all {total} checks ")
    } else {
        format!("{passed} of {total} checks passed. ")
    };
    let counts = |checks: &BTreeSet<&str>, words: &str| {
        if checks.is_empty() {
            !result.contains(words)
        } else {
            result.contains(&format!(" {} {words}", checks.len()))
        }
    };
    if !result.starts_with(&begins)
        || !counts(&empty, &format!("had {}", bootproof::NOTHING_TO_TEST))
        || !counts(&unmeasured, bootproof::NOT_MEASURED)
        || !counts(&unchecked, bootproof::NOT_CHECKED)
    {
        return Err(format!(
            "the alpha's result does not count what the kernel's verdict does: {result}, against {kernel}"
        ));
    }
    let row_names: BTreeSet<&str> = unmeasured_row.map_or_else(BTreeSet::new, |row| {
        row.strip_prefix(RECORDED_UNMEASURED)
            .unwrap_or_default()
            .split(", ")
            .collect()
    });
    let failure_rows = alpha_rows
        .iter()
        .filter(|row| row.starts_with(alpha_page::RECORDED_FAILED))
        .count();
    if row_names != unmeasured
        || unchecked_rows != unchecked
        || !empty_rows.keys().eq(&empty)
        || failure_rows != failed.len()
    {
        return Err(format!(
            "the alpha's rows do not name what the kernel's verdict does: {alpha_rows:?}, nothing to test {empty_rows:?}, {unmeasured_row:?} and not checked {unchecked_rows:?}, against {kernel}"
        ));
    }
    Ok(CameTo {
        total,
        not_run,
        failed,
        unmeasured,
        unchecked,
        empty: empty_rows,
        rows: alpha_rows,
    })
}

/// A start as it is compared with another: its name, its record, and the list of its machine's by which the record was
/// judged. Without that list no start is compared (TASKS item 430).
type Judged<'a> = (&'a str, &'a str, &'a Accepted);

/// TASKS item 389, as the Founder session narrowed it (owner item 441, 2026-12-19, after the package's run on CI's
/// 3-processor macOS runner, where the start from QEMU's template could not measure CPU accounting): whether the start
/// `b` came to what the start `a` came to ([`came_to`]). It did if, and only if, their
/// verdicts count the same checks, the same that did not run, the same failed, the same not checked and the same with
/// nothing to test for the same reasons (TASKS item 430), the alpha's failure rows and parts are the same, and every
/// other difference is a check not measured in one and passed in the other: each such check is given back, with the
/// start that lost it. Where there is none, their lines that say what the checks came to must be the same, as before the
/// rule was narrowed. A check not measured in one and failed, not checked or empty in the other is a difference, and so
/// is a record that does not parse.
///
/// Before that, each record must be one that the list beside it was made for ([`Accepted::is_of`]). [`came_to`] takes a
/// check with nothing to test on any machine, so two starts with the same one too many would be alike.
fn alike(a: Judged<'_>, b: Judged<'_>) -> Result<Vec<String>> {
    for (name, log, empty) in [a, b] {
        empty.is_of(log).map_err(|e| format!("{name}: {e}"))?;
    }
    let ((a_name, a_log, _), (b_name, b_log, _)) = (a, b);
    let a_came = came_to(a_log).map_err(|e| format!("{a_name}: {e}"))?;
    let b_came = came_to(b_log).map_err(|e| format!("{b_name}: {e}"))?;
    if (a_came.total, a_came.not_run) != (b_came.total, b_came.not_run) {
        return Err(format!(
            "{a_name}'s verdict counts {} checks, {} of them not run, and {b_name}'s {}, {} of them not run",
            a_came.total, a_came.not_run, b_came.total, b_came.not_run
        ));
    }
    let mut lost = Vec::new();
    for ((name, came), (other_name, other)) in [
        ((a_name, &a_came), (b_name, &b_came)),
        ((b_name, &b_came), (a_name, &a_came)),
    ] {
        for check in came.unmeasured.difference(&other.unmeasured) {
            if other.failed.contains(check) {
                return Err(format!(
                    "{check} was not measured in {name}, and FAILED in {other_name}"
                ));
            }
            if other.unchecked.contains(check) {
                return Err(format!(
                    "{check} was not measured in {name}, and not checked in {other_name}"
                ));
            }
            if other.empty.contains_key(check) {
                return Err(format!(
                    "{check} was not measured in {name}, and had nothing to test in {other_name}"
                ));
            }
            if came.not_run != 0 {
                return Err(format!(
                    "{check} was not measured in {name}, and checks did not run in {other_name}"
                ));
            }
            lost.push(format!(
                "{check} was not measured in {name}, and passed in {other_name}"
            ));
        }
    }
    if a_came.failed != b_came.failed {
        return Err(format!(
            "{a_name} FAILED {:?}, and {b_name} {:?}",
            a_came.failed, b_came.failed
        ));
    }
    if a_came.unchecked != b_came.unchecked {
        return Err(format!(
            "{a_name} did not check {:?}, and {b_name} {:?}",
            a_came.unchecked, b_came.unchecked
        ));
    }
    if a_came.empty != b_came.empty {
        return Err(format!(
            "{a_name} had nothing to test for {:?}, and {b_name} for {:?}",
            a_came.empty, b_came.empty
        ));
    }
    if a_came.rows != b_came.rows {
        return Err(format!(
            "their failure rows or parts differ: {:?}, against {:?}",
            b_came.rows, a_came.rows
        ));
    }
    // Where no check was tolerated, the rule is the one before it was narrowed: the same lines.
    if lost.is_empty() && verdict_lines(a_log) != verdict_lines(b_log) {
        return Err("nothing was tolerated, and their lines differ".into());
    }
    Ok(lost)
}

/// TASKS item 389, the Founder session's rule: the start `b` behaves as the start `a` did, on the same QEMU and package.
/// What their checks came to must be alike ([`alike`]), or this fails: the same checks, with
/// the same results, but for a check not measured in one and passed in the other, which is printed, as information,
/// with the start that lost it. Their other lines are compared once each that carries a time ([`carries_a_time`]) is
/// set aside: as lists, so that each line that one record has more often than the other is printed, as information, and
/// fails nothing.
fn behaves_alike(a: Judged<'_>, b: Judged<'_>) -> Result {
    let ((a_name, a_log, _), (b_name, b_log, _)) = (a, b);
    let lost = alike(a, b).map_err(|e| {
        format!(
            "{b_name} did not come to what {a_name} came to: {e}: {:?}, against {:?}",
            verdict_lines(b_log),
            verdict_lines(a_log)
        )
    })?;
    let mut count: std::collections::BTreeMap<&str, (usize, usize)> =
        std::collections::BTreeMap::new();
    let mut aside = (0, 0);
    for (log, which) in [(a_log, 0), (b_log, 1)] {
        for line in log.lines() {
            if carries_a_time(line) {
                if which == 0 {
                    aside.0 += 1;
                } else {
                    aside.1 += 1;
                }
                continue;
            }
            let entry = count.entry(line).or_default();
            if which == 0 {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    let only = |pick: fn(&(usize, usize)) -> usize, other: fn(&(usize, usize)) -> usize| {
        count
            .iter()
            .filter(|(_, n)| pick(n) > other(n))
            .map(|(line, n)| (pick(n) - other(n), *line))
            .collect::<Vec<_>>()
    };
    let only_a = only(|n| n.0, |n| n.1);
    let only_b = only(|n| n.1, |n| n.0);
    println!(
        "xtask: package-test: {b_name} came to what {a_name} came to: {}",
        verdict_lines(a_log).join(" | ")
    );
    for check in &lost {
        println!(
            "xtask: package-test: {check}: alike by the Founder session's rule, as information (TASKS item 389)"
        );
    }
    println!(
        "xtask: package-test: their other lines, with those that carry a time set aside ({} and {}): {}",
        aside.0,
        aside.1,
        if only_a.is_empty() && only_b.is_empty() {
            "the same"
        } else {
            "these differ, as information (TASKS item 389)"
        }
    );
    for (name, lines) in [(a_name, &only_a), (b_name, &only_b)] {
        for (times, line) in lines.iter().take(DIFFERENCES_SHOWN) {
            println!("  | only in {name}, {times} time(s): {line}");
        }
        if lines.len() > DIFFERENCES_SHOWN {
            println!(
                "  | and {} more lines only in {name}",
                lines.len() - DIFFERENCES_SHOWN
            );
        }
    }
    Ok(())
}

/// Writes, in `folder`, a program for each letter that marks in `marks` that it ran, in the form this computer's
/// command interpreter runs: a file named the letter for `sh`, and the letter with `.cmd` for `cmd.exe`.
fn letters(folder: &Path, marks: &Path) -> Result {
    for place in [folder, marks] {
        if place.exists() {
            fs::remove_dir_all(place).map_err(|e| format!("{}: {e}", place.display()))?;
        }
        fs::create_dir_all(place).map_err(|e| format!("{}: {e}", place.display()))?;
    }
    for letter in 'a'..='z' {
        let mark = marks.join(letter.to_string());
        let mark = mark.to_str().ok_or("a folder whose name is not UTF-8")?;
        let (name, text) = if cfg!(windows) {
            (
                format!("{letter}.cmd"),
                format!("@echo off\r\n(echo ran)>\"{mark}\"\r\n"),
            )
        } else {
            (letter.to_string(), format!("#!/bin/sh\n: >'{mark}'\n"))
        };
        let path = folder.join(name);
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(())
}

/// Every file under `folder` but those in its `run`, by its path.
fn files_beside(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).map_err(|e| format!("{}: {e}", next.display()))? {
            let path = entry
                .map_err(|e| format!("{}: {e}", next.display()))?
                .path();
            if path.is_dir() {
                if path != folder.join(RUN_FOLDER) {
                    folders.push(path);
                }
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// How long after the loader's refusal the window case looks for the firmware's lines: past the 2 s after which the
/// firmware's shell took the screen in QA's report 8 (TASKS item 373).
#[cfg(unix)]
const HELD: Duration = Duration::from_secs(15);
/// How far apart its two pictures of the screen are.
#[cfg(unix)]
const APART: Duration = Duration::from_secs(10);
/// How long a start in a window must go on by itself before it is sent Ctrl+C's signal (TASKS item 424).
#[cfg(unix)]
const RUNS_ON: Duration = Duration::from_secs(5);
/// How soon the start file must end once QEMU has, as it does when a person closes the window, or once it was sent Ctrl+C's
/// signal.
const CLOSED: Duration = Duration::from_secs(30);
/// How long QEMU's pipe may take to be there on Windows, from the start file's beginning: `start.cmd` first looks at each of
/// the package's files and at QEMU (TASKS item 444).
#[cfg(windows)]
const OPENS: Duration = Duration::from_secs(120);
/// How long an answer of QEMU's over that pipe may take, as over the socket ([`SecondMonitor`](crate::second_monitor)).
#[cfg(windows)]
const ANSWERED: Duration = Duration::from_secs(15);
/// How long the screen is looked at for a page that has to come, as over the socket.
#[cfg(windows)]
const PATIENCE: Duration = Duration::from_secs(5);

/// TASKS item 373: writes a stand-in for QEMU in `folder`'s `bin`, as alpha-qa's is, and gives that folder:
/// - it answers `-display help` as the real QEMU does, with `sdl` added where that lists no window of its own, so
///   that the start file takes its window's path;
/// - it gives QEMU `-display none` in place of the window the start file chose, and `monitor` in place of
///   `-monitor none`;
/// - it becomes the real QEMU, whose number is then its own.
///
/// Beside it, `share/qemu/firmware` is the real QEMU's firmware lists, where the start file looks first. The real
/// QEMU is the one the start file would take: the first in `PATH`, or else in the folders it names.
#[cfg(unix)]
fn stand_in(folder: &Path, monitor: &[String; 2]) -> Result<PathBuf> {
    use std::os::unix::fs::PermissionsExt as _;
    const NAME: &str = "qemu-system-x86_64";
    let path = env::var_os("PATH").unwrap_or_default();
    let real = env::split_paths(&path)
        .chain(QEMU_FOLDERS.split(' ').map(PathBuf::from))
        .map(|dir| dir.join(NAME))
        .find(|qemu| qemu.is_file())
        .ok_or("no qemu-system-x86_64 in PATH or in the start file's folders")?
        .canonicalize()
        .map_err(|e| format!("QEMU: {e}"))?;
    if folder.exists() {
        fs::remove_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    let bin = folder.join("bin");
    fs::create_dir_all(&bin).map_err(|e| format!("{}: {e}", bin.display()))?;
    let quoted = |text: &str| format!("'{}'", text.replace('\'', "'\\''"));
    let real_text = real.to_str().ok_or("QEMU's path is not UTF-8")?;
    let [flag, socket] = monitor;
    if flag.as_str() != "-monitor" {
        return Err(format!(
            "the stand-in was given {flag:?} for QEMU's monitor"
        ));
    }
    let script = format!(
        r#"#!/bin/sh
# package-test's stand-in for QEMU (TASKS item 373), written by xtask: not part of the package.
real={real}
if [ $# -eq 2 ] && [ "$1" = -display ] && [ "$2" = help ]; then
    shown=$("$real" -display help) || exit
    printf '%s\n' "$shown"
    printf '%s\n' "$shown" | grep -q -E '^(cocoa|gtk|sdl)$' || echo sdl
    exit 0
fi
count=$#
before=
while [ $count -gt 0 ]; do
    word=$1
    shift
    count=$((count - 1))
    given=$word
    case $before in
    -display) word=none ;;
    -monitor) [ "$word" != none ] || word={socket} ;;
    esac
    set -- "$@" "$word"
    before=$given
done
exec "$real" "$@"
"#,
        real = quoted(real_text),
        socket = quoted(socket),
    );
    let stand_in = bin.join(NAME);
    fs::write(&stand_in, script).map_err(|e| format!("{}: {e}", stand_in.display()))?;
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755))
        .map_err(|e| format!("{}: {e}", stand_in.display()))?;
    if stand_in.canonicalize().ok().as_deref() == Some(real.as_path()) {
        return Err("the stand-in would run itself".into());
    }
    if let Some(lists) = real
        .parent()
        .map(|dir| dir.join("../share/qemu/firmware"))
        .filter(|lists| lists.is_dir())
    {
        let share = folder.join("share/qemu");
        fs::create_dir_all(&share).map_err(|e| format!("{}: {e}", share.display()))?;
        let lists = lists
            .canonicalize()
            .map_err(|e| format!("{}: {e}", lists.display()))?;
        std::os::unix::fs::symlink(&lists, share.join("firmware"))
            .map_err(|e| format!("{}: {e}", share.display()))?;
    }
    Ok(bin)
}

/// `text` with each of `changes` made in turn, each where the text has it once. One that the text has nowhere, or more
/// than once, is refused: a change that misses must never start a machine as it was (TASKS item 338, after its first
/// run on Windows).
fn rewritten(text: &str, changes: &[(String, String)]) -> Result<String> {
    let mut text = text.to_string();
    for (from, to) in changes {
        let found = text.matches(from.as_str()).count();
        if found != 1 {
            return Err(format!(
                "it has {from:?} {found} times, where one was to be changed"
            ));
        }
        text = text.replacen(from.as_str(), to, 1);
    }
    Ok(text)
}

/// How long what is left of a start may have its file open after that start was ended by force.
const FREE_WITHIN: Duration = Duration::from_secs(10);

/// `cargo xtask package-test`.
pub(crate) fn run(settings: &Settings) -> Result {
    settings.refuse_machine("package-test")?;
    let package = package::build()?;
    let work = target_dir().join("package").join(FOLDER);
    let tester = Tester::unpacked(&package, settings, &work)?;
    // Before any start: a package with the wrong program is refused by its numbers, whatever its starts would say.
    its_program::check(&tester.folder).map_err(|e| format!("package-test: {e}"))?;
    package_lines::run(&package, &work).map_err(|e| format!("package-test: {e}"))?;
    tester.run().map_err(|e| format!("package-test: {e}"))
}

/// `cargo xtask package-ctrl-c`: on Windows, a typed Ctrl+C ends a start of the package, whatever `cmd.exe` asks (TASKS
/// items 415 and 416). A command of its own, and never a part of `package-test`: it turns Ctrl+C on for its whole
/// process, which can't be undone.
pub(crate) fn ctrl_c(settings: &Settings) -> Result {
    settings.refuse_machine("package-ctrl-c")?;
    // On this control branch alone (TASKS item 425): the try in QEMU's own window, and no run of the Ctrl+C test.
    #[cfg(windows)]
    let done = own_window::run(settings);
    #[cfg(not(windows))]
    let done = Err(WINDOWS_ALONE.into());
    done
}

/// What `package-ctrl-c` says on any other system, where it starts nothing and fails: a run that tried nothing must
/// never look like one that passed.
#[cfg(not(windows))]
const WINDOWS_ALONE: &str = "package-ctrl-c runs on Windows alone: only cmd.exe asks \"Terminate batch job (Y/N)?\". Here package-test sends the signal itself";

/// The package as a tester has it, and what they do with it.
struct Tester<'a> {
    folder: PathBuf,
    /// Where the start file's own words go.
    said: PathBuf,
    package: &'a Package,
    settings: &'a Settings,
    /// The checks that could not be measured, by each start that had any (TASKS item 278).
    unmeasured: RefCell<Vec<String>>,
}

impl<'a> Tester<'a> {
    /// `package`, unpacked in the folder `work`, which is made anew.
    fn unpacked(package: &'a Package, settings: &'a Settings, work: &Path) -> Result<Self> {
        if work.exists() {
            fs::remove_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
        }
        fs::create_dir_all(work).map_err(|e| format!("{}: {e}", work.display()))?;
        system::unpack(&package.path, work)?;
        let tester = Self {
            folder: work.join(&package.name),
            said: work.join("said.txt"),
            package,
            settings,
            unmeasured: RefCell::new(Vec::new()),
        };
        tester.unchanged(&[])?;
        Ok(tester)
    }
}

impl Tester<'_> {
    fn run(&self) -> Result {
        let first = self.finishes(&[])?;
        if self.settings.accel == Accel::Kvm && first.accel != Accel::Kvm {
            return Err("KVM was asked for, and the start file took the software processor".into());
        }
        self.unchanged(&[LOG])?;
        self.leaves_no_host_path("the first start")?;
        let mut last = first.log.clone();
        if first.accel == Accel::Kvm {
            if first.version == TESTED {
                last = self.finishes(&["--software"])?.log;
                self.unchanged(&[LOG, LOG_BEFORE])?;
            } else if too_old(&first.version) {
                self.refuses_an_old_software_processor(&first.version)?;
            } else {
                println!(
                    "xtask: package-test: not run: QEMU {} with its software processor",
                    first.version
                );
            }
        }
        self.is_stopped(&last)?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.starts_from_an_empty_store(&first)?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_a_code_file_of_another_length(&first.version)?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.asks_for_a_report_where_parts_are_missing()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_a_full_screen()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_with_too_little_memory()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.says_a_changed_memory_after_an_error()?;
        self.says_it_in_a_folder_of_other_letters()?;
        self.ends_whole_with_a_memory_it_does_not_read()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_on_a_processor_below_the_baseline()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.holds_a_refusal_in_a_window()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_a_window_by_control_c()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.types_into_the_program()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_on_a_processor_without_smap()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_on_the_kernel_s_own_halts()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.quotes_its_last_line_as_text()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.tells_of_the_typing_program()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.says_a_failed_qemu_s_words_safely()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.ends_a_qemu_that_does_not_quit()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.takes_the_number_file_as_data()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_another_build_s_list()?;
        self.unchanged(&[LOG, LOG_BEFORE])?;
        self.refuses_a_changed_file()?;
        println!(
            "xtask: package-test passed: the package was unpacked and started by its own start file, with QEMU {}; it finished with the kernel's result; no network port was open on this computer; its files are as they were; a second start beside the first was refused; from the package's empty store of the firmware's layout it came twice to the same checks and results, each from a fresh copy, and a firmware code of a length no layout has was refused; without its test disk, its IOMMU and its second processor it asked for a report; with too little memory, with a processor below the baseline and with one without SMAP it ended by itself and said why; in a window, the loader's refusal of that processor stayed on the screen with its closing lines, the firmware did not come back, and closing the window gave the processor's rows; on macOS and Linux, Ctrl+C in a window ended QEMU and gave a finished start's result, and after that refusal \"Stopped.\" and the processor's rows; every line of the record that it says, with the special characters of sh and cmd.exe, was said as text, whole and cut, made no file and ran nothing, and each start ended by itself with its own status, the quiet ending ten times on Windows; no byte that a terminal could act on was said of the record or of a failed QEMU's words, and a QEMU that could not open its firmware's file named no folder of this computer's; on Windows, a QEMU that did not quit when asked was ended by the start file by its own number, with another QEMU beside it left running, and the start file's own lines took a number file as data or refused it; and a changed kernel was refused twice, by the start file and by the loader, which ended the start by itself",
            first.version
        );
        println!(
            "xtask: package-test: not tried here: a typed Ctrl+C on Windows, which has a command of its own, `cargo xtask package-ctrl-c` (TASKS item 416)"
        );
        // Last, and on the job's own page: a check that a start could not measure is never quietly passed
        // (TASKS item 278, the Founder session's amendment B).
        let unmeasured = self.unmeasured.borrow();
        if let Some(said) = unmeasured_line(&unmeasured) {
            step_summary(&said);
            println!("{said}");
        }
        Ok(())
    }

    /// Notes the checks that the start whose record is `log` could not measure, if it had any ([`unmeasured`]).
    fn note_unmeasured(&self, log: &str) -> Result {
        if let Some(names) = unmeasured(log)? {
            self.unmeasured.borrow_mut().push(names.into());
        }
        Ok(())
    }

    /// Starts the package, with no window.
    fn start(&self, options: &[&str]) -> Result<Start> {
        self.begin(options, false, None)
    }

    /// A start with `options`: without a window, as every start here but one is, or in a window (TASKS item 373);
    /// with `first`, where there is one, first in `PATH`: the folder of a stand-in for QEMU ([`stand_in`]), or of
    /// programs that must not run ([`Tester::quotes_its_last_line_as_text`]).
    fn begin(&self, options: &[&str], window: bool, first: Option<&Path>) -> Result<Start> {
        self.begin_with(options, window, first, &[])
    }

    /// As [`Tester::begin`], with each of `variables` in the start's environment (TASKS item 399: role 16's R1, whose
    /// control gives the start a `pid` that is not its QEMU's).
    fn begin_with(
        &self,
        options: &[&str],
        window: bool,
        first: Option<&Path>,
        variables: &[(String, String)],
    ) -> Result<Start> {
        // Never an earlier start's record.
        let record = self.folder.join(LOG);
        let words = File::create(&self.said).map_err(|e| format!("the start's words: {e}"))?;
        let errors = words
            .try_clone()
            .map_err(|e| format!("the start's words: {e}"))?;
        let (mut command, shown) = system::opened(&self.folder);
        if let Some(bin) = first {
            let path = env::var_os("PATH").unwrap_or_default();
            let paths = std::iter::once(bin.to_path_buf()).chain(env::split_paths(&path));
            command.env("PATH", env::join_paths(paths).map_err(|e| e.to_string())?);
        }
        command.envs(variables.iter().cloned());
        if !window {
            command.arg("--headless");
        }
        let child = command
            .args(options)
            .stdin(Stdio::null())
            .stdout(words)
            .stderr(errors)
            .spawn()
            .map_err(|e| format!("cannot start the package: {e}"))?;
        let began = Instant::now();
        Ok(Start {
            pid: child.id(),
            running: Some(Running::new(child, shown)),
            over: None,
            said: self.said.clone(),
            record,
            began,
            since: turns::now(),
            until: self.settings.boot_timeout(),
            qemus: Vec::new(),
            computer: this_computer::Watch::since(began),
        })
    }

    /// One start that must finish, judged as the file's description says.
    fn finishes(&self, options: &[&str]) -> Result<Finished> {
        println!(
            "xtask: package-test: starting the package{}{}",
            if options.is_empty() { "" } else { " with " },
            options.join(" ")
        );
        let mut start = self.start(options)?;
        let mut looks = 0;
        // How long the record went without growing, sampled once a second from the start file's word on its
        // processor, when the record is this start's (TASKS item 338): a start without a window is ended after
        // `QUIET_MINUTES` of that.
        let mut grew: Option<(u64, Instant)> = None;
        let mut quiet = Duration::ZERO;
        let ended = loop {
            if let Some(status) = start.ended()? {
                break status;
            }
            if chosen(&start.words()).is_some() {
                let size = fs::metadata(&start.record).map_or(0, |file| file.len());
                match grew {
                    Some((before, since)) if before == size => quiet = quiet.max(since.elapsed()),
                    _ => grew = Some((size, Instant::now())),
                }
            }
            let judged = start.look().and_then(|qemu| {
                looks += usize::from(qemu);
                match self.judge(&start)? {
                    Some((_, Some(Err(e)))) => Err(e),
                    _ => start.in_time(),
                }
            });
            if let Err(e) = judged {
                return Err(start.failed(e));
            }
            thread::sleep(Duration::from_secs(1));
        };
        if let Err(e) = start.left_nothing("it ended") {
            return Err(start.failed(e));
        }
        let whole = self.whole(&start, ended).and_then(|finished| {
            if looks < LOOKS {
                return Err(format!(
                    "QEMU's network ports were looked at {looks} times, and not {LOOKS}"
                ));
            }
            Ok(finished)
        });
        match whole {
            Ok(finished) => {
                println!(
                    "xtask: package-test: it finished in {:.1} s, with QEMU {} and {}; no network port of this computer was open at any of {looks} looks; the network's results:",
                    start.began.elapsed().as_secs_f64(),
                    finished.version,
                    match finished.accel {
                        Accel::Tcg => "its software processor",
                        Accel::Kvm => "this computer's processor, through KVM",
                    }
                );
                for line in NETWORK
                    .iter()
                    .filter_map(|begins| line(&finished.log, begins))
                {
                    println!("  | {line}");
                }
                println!(
                    "xtask: package-test: the record's longest time without growing, sampled once a second: {:.0} s, where a start without a window is ended after {} minutes of it (TASKS item 338)",
                    quiet.as_secs_f64(),
                    QUIET_MINUTES
                );
                Ok(finished)
            }
            Err(e) => Err(start.failed(e)),
        }
    }

    /// What `start` has come to, once the start file has said which QEMU and processor it took.
    fn judge(&self, start: &Start) -> Result<Option<(Chosen, Option<Result>)>> {
        let Some(chosen) = chosen(&start.words()) else {
            return Ok(None);
        };
        let text = start.log();
        let scenario = scenario(&self.machine(&chosen), &chosen.version);
        let complete = text
            .get(..text.rfind('\n').map_or(0, |i| i + 1))
            .unwrap_or("");
        let markers: Vec<&str> = scenario.markers.iter().map(String::as_str).collect();
        let judged = chosen.accel.judged(complete);
        let verdict = verdict_so_far(&judged, &text, &scenario.failures, &markers);
        Ok(Some((chosen, verdict)))
    }

    fn machine(&self, chosen: &Chosen) -> Settings {
        Settings {
            accel: chosen.accel,
            ..self.settings.clone()
        }
        .of_the_package()
    }

    /// What the package's machine has, with the QEMU and the processor that the start file took (TASKS item 430).
    fn has(&self, chosen: &Chosen) -> Machine {
        let (cpu, tested) = (self.machine(chosen).cpu, chosen.version == TESTED);
        Machine {
            guard: empty_checks::guard(chosen.accel, &cpu, tested),
            ..Machine::PACKAGE
        }
    }

    /// A start that has ended by itself, judged whole.
    fn whole(&self, start: &Start, status: ExitStatus) -> Result<Finished> {
        let (words, log) = (start.words(), start.log());
        println!("{}", timer_said(&log));
        ended_as_its_result(status, &log)?;
        has_no_stop(&log)?;
        let (chosen, verdict) = self
            .judge(start)?
            .ok_or("the start file did not say which QEMU and processor it took")?;
        let scenario = scenario(&self.machine(&chosen), &chosen.version);
        at_its_end(verdict, &log, &scenario)?;
        // Nobody types here, and the start file ends QEMU at the checks' last line, or somebody does at any moment
        // behind it. How far the program came by then is not fixed, but what the record may say of it is (TASKS item
        // 444).
        typed_start::check_so_far(&log)?;
        if let Some(line) = stack_window_lines(&log).first() {
            return Err(format!(
                "the log names an address of a kernel stack: {line:?}"
            ));
        }
        if let Some(line) = serial_line(&log) {
            return Err(format!(
                "a kernel line holds the disk's serial number: {line:?}"
            ));
        }
        let failed = failed_beyond(&log, chosen.accel)?;
        if !failed.is_empty() {
            return Err(format!("these checks failed: {}", failed.join(", ")));
        }
        // With every QEMU: what the package's machine lacks is the same under each (TASKS item 430).
        let empty = empty_checks::judge(&log, &self.has(&chosen))?;
        self.note_unmeasured(&log)?;
        if chosen.version == TESTED {
            let done = Completed {
                serial: log.clone(),
                screen: None,
                pictures: Vec::new(),
                com1: None,
                exited: false,
                quiet_before_exit: None,
                first_after_markers: None,
            };
            check_kernel_lines(&done, &self.machine(&chosen))?;
            // What the loader and the kernel say of the program's file, held to the file itself (TASKS item 275).
            first_program::check_listed(Medium::Package, &log, &log)?;
        } else {
            println!(
                "xtask: package-test: QEMU {} is not {TESTED}, so the kernel's log was held to its verdict, the network's results, the program's picture and the last line alone",
                chosen.version
            );
        }
        right_time(&log, start.since, turns::now())?;
        let after = read_file(&self.folder.join(RUN_FOLDER).join("test-disk.img"))?;
        disk::check_writes(disk::Variant::Marked, &after, true)?;
        tells(&words, &log, chosen.accel, alpha::WORKED, &empty)?;
        Ok(Finished {
            log,
            empty,
            accel: chosen.accel,
            version: chosen.version,
        })
    }

    /// A start that is running: another beside it is refused and leaves it alone, the record
    /// before it is kept, and a signal ends both the start file and QEMU.
    fn is_stopped(&self, before: &str) -> Result {
        let mut start = self.start(&[])?;
        let stopped = self.stops(&mut start, before);
        stopped.map_err(|e| start.failed(e))
    }

    fn stops(&self, start: &mut Start, before: &str) -> Result {
        start.says("intuence-boot: ")?;
        if serial::clean(&read_file(&self.folder.join(LOG_BEFORE))?) != before {
            return Err(format!(
                "{LOG_BEFORE} is not the record of the start before"
            ));
        }
        let (mut second, _) = system::typed(&self.folder);
        let second = second
            .arg("--headless")
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot start the package again: {e}"))?;
        let said = String::from_utf8_lossy(&second.stdout);
        // Where the start file is `start.sh`, it looks for the QEMU itself, and says its number and how to end it (TASKS
        // item 424). `look` has seen that QEMU by now, or sees it here.
        start.look()?;
        let refused = if cfg!(windows) {
            said.contains("It is already running")
        } else {
            start.qemus.iter().any(|(pid, _)| {
                said.contains(&format!("{STILL_RUNS}{pid}.\n"))
                    && said.contains(&format!("\n  kill {pid}\n"))
            })
        };
        if second.status.code() != Some(1) || !refused {
            return Err(format!(
                "a second start was not refused: {}: {said}",
                second.status
            ));
        }
        if start.ended()?.is_some() || !start.look()? {
            return Err("the second start ended the first".into());
        }
        if !start.stop()? {
            println!(
                "xtask: package-test: a second start beside a running one was refused; not run: ending a start, since this system sends a start file no signal"
            );
            return Ok(());
        }
        if !start.words().contains("\nStopped.\n") {
            return Err("the start file did not say that it was stopped".into());
        }
        println!(
            "xtask: package-test: a second start beside a running one was refused, and a signal ended both the start file and QEMU"
        );
        Ok(())
    }

    /// With `version`, whose software processor the kernel cannot use, the start file says so and
    /// starts nothing.
    fn refuses_an_old_software_processor(&self, version: &str) -> Result {
        let (mut start, shown) = system::typed(&self.folder);
        let output = start
            .args(["--headless", "--software"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("cannot run {shown}: {e}"))?;
        let said = String::from_utf8_lossy(&output.stdout);
        if output.status.code() != Some(1) || !said.contains("no x2APIC") || chosen(&said).is_some()
        {
            return Err(format!(
                "QEMU {version}'s software processor was not refused: {}: {said}",
                output.status
            ));
        }
        println!(
            "xtask: package-test: QEMU {version}'s software processor was refused, and the start file said why"
        );
        Ok(())
    }

    /// The machine without three of the parts that the package's always has. The start file is for this one start what
    /// [`with_less`] makes of it, with its number in the manifest.
    fn asks_for_a_report_where_parts_are_missing(&self) -> Result {
        let path = self.folder.join(if cfg!(windows) {
            "start.cmd"
        } else {
            "start.sh"
        });
        let write =
            |bytes: &[u8]| fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()));
        let whole = read_file(&path)?;
        let changed = with_less(&String::from_utf8_lossy(&whole))?.into_bytes();
        write(&changed)?;
        self.renumber(&whole, &changed)?;

        println!("xtask: package-test: starting the package: without {MISSING}");
        let mut start = self.start(&[])?;
        let judged = start.ends().and_then(|status| {
            let (words, log) = (start.words(), start.log());
            println!("{}", timer_said(&log));
            ended_as_its_result(status, &log)?;
            has_no_stop(&log)?;
            let chosen =
                chosen(&words).ok_or("the start file did not say which processor it took")?;
            let accel = chosen.accel;
            let failed = failed_beyond(&log, accel)?;
            if !failed.is_empty() {
                return Err(format!("these checks failed: {}", failed.join(", ")));
            }
            let machine = Machine {
                disk: false,
                iommu: false,
                second_processor: false,
                ..self.has(&chosen)
            };
            let empty = empty_checks::judge(&log, &machine)?;
            self.note_unmeasured(&log)?;
            let parts = line(&log, RECORDED_PARTS).and_then(|l| l.strip_prefix(RECORDED_PARTS));
            if parts != Some(MISSING) {
                return Err(format!("the parts that did not work are {parts:?}"));
            }
            let less = Found {
                disk: Disk::None,
                others: Others {
                    protection: false,
                    second_processor: false,
                    ..Others::ALL
                },
                ..alpha::WORKED
            };
            tells(&words, &log, accel, less, &empty)?;
            let result = alpha::recorded(&log)?;
            if !result.ends_with(alpha_page::REPORT) {
                return Err(format!("the result asks for no report: {result:?}"));
            }
            println!(
                "xtask: package-test: without {MISSING}: {result}; its preemption window on the one processor:"
            );
            for line in window_figures(&log) {
                println!("  | {line}");
            }
            Ok(())
        });
        judged.map_err(|e| start.failed(format!("without {MISSING}: {e}")))?;
        write(&whole)?;
        self.renumber(&changed, &whole)
    }

    /// Gives a file of the package that was `old` and is `new` its new number in the manifest.
    fn renumber(&self, old: &[u8], new: &[u8]) -> Result {
        let path = self.folder.join(manifest::NAME);
        let list = String::from_utf8(read_file(&path)?).map_err(|e| e.to_string())?;
        let number = manifest::sha256(old);
        if list.matches(&number).count() != 1 {
            return Err(format!(
                "{} does not have the file once: {number}",
                manifest::NAME
            ));
        }
        let list = list.replace(&number, &manifest::sha256(new));
        fs::write(&path, list).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// What the last start copied for the firmware's variables, as it says in [`FIRMWARE_VARIABLES_FROM`] (TASKS item
    /// 389): QEMU's template or the package's one store, each by its name and never a path
    /// ([`named_not_a_path`]).
    fn copied_from(&self) -> Result<String> {
        let path = self.folder.join(RUN_FOLDER).join(FIRMWARE_VARIABLES_FROM);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let took = text.trim_end().to_string();
        named_not_a_path(&took)?;
        Ok(took)
    }

    /// TASKS item 389, the Founder session's addition: no file that a start left and a report could carry names this
    /// computer's own places or its person ([`host_marks`]): the record, the record before it, and every file in `run/`,
    /// each read whole, as text and as UEFI's UTF-16. What is found is said by its kind alone.
    fn leaves_no_host_path(&self, after: &str) -> Result {
        let marks = host_marks(&self.folder);
        let run = self.folder.join(RUN_FOLDER);
        let mut files: Vec<PathBuf> = [LOG, LOG_BEFORE]
            .iter()
            .map(|name| self.folder.join(name))
            .filter(|path| path.is_file())
            .collect();
        for entry in fs::read_dir(&run).map_err(|e| format!("{}: {e}", run.display()))? {
            let path = entry.map_err(|e| format!("{}: {e}", run.display()))?.path();
            if path.is_file() {
                files.push(path);
            }
        }
        files.sort();
        let mut read = Vec::new();
        for path in &files {
            let bytes = read_file(path)?;
            let name = path.strip_prefix(&self.folder).unwrap_or(path);
            let marks = marks_for(name, &marks);
            let name = name.display();
            if let Some(kind) = holds_a_mark(&bytes, &marks) {
                return Err(format!(
                    "after {after}, {name} holds {kind}, in a file that a report could carry"
                ));
            }
            read.push(format!("{name} ({} bytes)", bytes.len()));
        }
        println!(
            "xtask: package-test: after {after}, no file that a report could carry names this computer's places or its person ({} marks looked for): {}",
            marks.len(),
            read.join(", ")
        );
        Ok(())
    }

    /// The package's one store, by its name and its SHA-256 as it is in the folder now.
    fn empty_stores(&self) -> Result<Vec<(String, String)>> {
        let name = store_name();
        let bytes = read_file(&self.folder.join(&name))?;
        Ok(vec![(name, manifest::sha256(&bytes))])
    }

    /// TASKS item 389: a QEMU without a template for the firmware's variables, as QEMU 11.2 is, starts from the
    /// package's one store, QEMU 11.1.3's own template. Where this QEMU has a template, the start file is changed to set
    /// it aside ([`without_template`]); where it has none, its own starts take the store already. Two starts from it
    /// must each finish as `first` did, judged whole, and come to the same checks with the same results
    /// ([`behaves_alike`]): as each other, and as `first`, from QEMU's template, where there is one. What the first of
    /// them wrote to its copy is left in `run/`, where the second must not find it: a start from it would not start at
    /// all.
    ///
    /// **Which firmware must start from it** (decided before any run, the Founder session's word): QEMU's own build of
    /// its firmware, whose template is `edk2-i386-vars.fd` (as in QEMU 11.1's builds), or a QEMU with no template at
    /// all, as CI's pinned 11.2.0, whose starts take the store already. Where `first` took another firmware's template,
    /// as on Ubuntu with its `ovmf`, the starts are **reporting only**: no tester's start pairs that firmware with the
    /// package's store, since its own template is there, so what they come to is said and fails nothing.
    ///
    /// Afterwards, and only then, the package's store must be as it was packaged, QEMU 11.1.3's own template by its
    /// SHA-256 ([`contents::STORE_SHA256`]): after the starts, so that a store changed on purpose is caught by a start
    /// that stops, and not by this check alone (the controls of the turn).
    fn starts_from_an_empty_store(&self, first: &Finished) -> Result {
        let stores = self.empty_stores()?;
        let took = self.copied_from()?;
        let has_template = !from_an_empty_store(&took);
        if !has_template || qemus_own_template(&took) {
            self.store_starts(first, has_template)?;
        } else {
            match self.store_starts(first, has_template) {
                Ok(()) => println!(
                    "xtask: package-test: reporting only (another firmware than QEMU's own build, whose template is {took}): the starts from the package's store came to what is above"
                ),
                Err(e) => println!(
                    "xtask: package-test: reporting only (another firmware than QEMU's own build, whose template is {took}): the starts from the package's store did not: {e}"
                ),
            }
        }
        let after = self.empty_stores()?;
        if after != stores {
            return Err(format!(
                "the package's store changed: {stores:?}, then {after:?}"
            ));
        }
        for (name, sum) in &after {
            if sum != contents::STORE_SHA256 {
                return Err(format!(
                    "{name} is not QEMU 11.1.3's template: its SHA-256 is {sum}, and not {}",
                    contents::STORE_SHA256
                ));
            }
            println!(
                "xtask: package-test: {name}: SHA-256 {sum}, as before the starts, QEMU 11.1.3's template"
            );
        }
        Ok(())
    }

    /// The two starts from the package's store, and their comparisons ([`Self::starts_from_an_empty_store`]).
    fn store_starts(&self, first: &Finished, has_template: bool) -> Result {
        let changes = if has_template {
            without_template(START_FILE)
        } else {
            Vec::new()
        };
        let mut starts = Vec::new();
        self.with_start_file(&changes, || {
            for which in ["first", "second"] {
                println!(
                    "xtask: package-test: the {which} start from the package's empty store (TASKS item 389)"
                );
                let finished = self.finishes(&[])?;
                let took = self.copied_from()?;
                if !from_an_empty_store(&took) {
                    return Err(format!(
                        "the start took {took:?}, and not the package's store"
                    ));
                }
                println!("xtask: package-test: it took {took}");
                starts.push(finished);
                // What the firmware wrote to its store, and every other file, before the copy is changed below.
                self.leaves_no_host_path(&format!("the {which} start from the empty store"))?;
                let copy = self.folder.join(RUN_FOLDER).join(FIRMWARE_VARIABLES);
                fs::write(&copy, b"left by the start before")
                    .map_err(|e| format!("{}: {e}", copy.display()))?;
            }
            Ok(())
        })?;
        let [one, two]: [Finished; 2] = starts
            .try_into()
            .map_err(|_| "two starts from the store, and not their two records")?;
        behaves_alike(
            ("the first start from the empty store", &one.log, &one.empty),
            ("the second, from a fresh copy", &two.log, &two.empty),
        )?;
        if has_template {
            behaves_alike(
                ("the start from QEMU's template", &first.log, &first.empty),
                ("the start from the empty store", &one.log, &one.empty),
            )?;
        } else {
            println!(
                "xtask: package-test: not run: the comparison with QEMU's template, since QEMU {} has none, and every start here took the package's store",
                first.version
            );
        }
        Ok(())
    }

    /// TASKS item 389: a firmware code of a length that the package carries no store for, one block over the 4 MB
    /// layout's, planted in place of QEMU's with its template set aside ([`other_code`]), is refused in the HCI
    /// Architect's words (`t389-2b-size-refusal-2.md`), with its length and QEMU's `version`, and nothing is started.
    fn refuses_a_code_file_of_another_length(&self, version: &str) -> Result {
        let (layout, _) = FIRMWARE_LAYOUT;
        let length = layout + 4096;
        let planted = target_dir()
            .join("package")
            .join("planted-firmware")
            .join("edk2-x86_64-code.fd");
        let folder = planted.parent().ok_or("the planted code's folder")?;
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let bytes = vec![0x5A; usize::try_from(length).map_err(|e| e.to_string())?];
        fs::write(&planted, bytes).map_err(|e| format!("{}: {e}", planted.display()))?;
        let records = || [LOG, LOG_BEFORE].map(|name| fs::read(self.folder.join(name)).ok());
        let before = records();
        let refused = self.with_start_file(&other_code(START_FILE, &planted)?, || {
            let (mut start, shown) = system::typed(&self.folder);
            let output = start
                .arg("--headless")
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("cannot run {shown}: {e}"))?;
            let said = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
            let rows = format!(
                "\nQEMU's UEFI firmware for x86-64 is here, but not the file for its settings.\nThis folder has one of its own, but only for firmware of {layout} bytes,\nand yours is {length} bytes. Please get QEMU the way START-HERE.txt says.\nIf yours came that way, please report it, with your QEMU's version, {version}.\nSTART-HERE.txt says how.\n\n{} was not started.\n",
                intuence_version::PUBLIC_NAME
            );
            if output.status.code() != Some(1)
                || !said.ends_with(&rows)
                || chosen(&said).is_some()
                || records() != before
            {
                return Err(format!(
                    "a firmware code of {length} bytes was not refused as it must be: {}: {said}",
                    output.status
                ));
            }
            Ok(())
        });
        fs::remove_file(&planted).map_err(|e| format!("{}: {e}", planted.display()))?;
        refused?;
        println!(
            "xtask: package-test: a firmware code of {length} bytes, a length this package carries no store for, was refused with its length and QEMU's version {version}, and nothing was started"
        );
        Ok(())
    }

    /// A full screen that this computer cannot have, or not together with `--headless`: refused before anything is
    /// started, with the records as they were. None of these is one that a Mac would fill its screen for.
    fn refuses_a_full_screen(&self) -> Result {
        let records = || [LOG, LOG_BEFORE].map(|name| fs::read(self.folder.join(name)).ok());
        let before = records();
        let mut tried = vec![
            vec!["--full-screen", "--headless"],
            vec!["--headless", "--full-screen"],
        ];
        if cfg!(windows) {
            tried.push(vec!["--full-screen"]);
        }
        for options in tried {
            let (mut start, shown) = system::typed(&self.folder);
            let output = start
                .args(&options)
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("cannot run {shown}: {e}"))?;
            let said = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
            if output.status.code() != Some(1)
                || !said.starts_with(if cfg!(windows) { NOT_HERE } else { NOT_BOTH })
                || said.contains("Usage:")
                || chosen(&said).is_some()
                || records() != before
            {
                return Err(format!(
                    "{options:?} was not refused as it must be: {}: {said}",
                    output.status
                ));
            }
        }
        println!(
            "xtask: package-test: a full screen was refused where there can be none, and nothing was started"
        );
        Ok(())
    }

    /// The files of this build under another build's list, as where two packages are mixed in one folder: the start
    /// file names each file that a build makes, and no other, and starts nothing (TASKS item 403). Its control, in every
    /// run: with its check of the files taken out, the start file names none and goes on past that place.
    fn refuses_another_build_s_list(&self) -> Result {
        let records = || [LOG, LOG_BEFORE].map(|name| fs::read(self.folder.join(name)).ok());
        let before = records();
        let (words, names) = self.starts_with_another_build_s_list()?;
        if names.len() < 2 || named_as_damaged(&words) != names || words.contains(UNCHECKED) {
            return Err(format!(
                "with another build's list, the start file must name {names:?}, and it said: {words}"
            ));
        }
        self.with_start_file(&without_its_check(START_FILE), || {
            let (words, _) = self.starts_with_another_build_s_list()?;
            if !named_as_damaged(&words).is_empty() || !words.contains(UNCHECKED) {
                return Err(format!(
                    "the start file without its check of the files must go on past it, and it said: {words}"
                ));
            }
            Ok(())
        })?;
        if records() != before {
            return Err("a start with another build's list changed the records".into());
        }
        println!(
            "xtask: package-test: with another build's list, the start file named the {} files that a build makes, and nothing was started; without its check of the files it named none",
            names.len()
        );
        Ok(())
    }

    /// One start with another build's list in the manifest's place ([`another_build_s`]): what the start file said, and
    /// the names of the files whose numbers are another build's. It must end by itself with status 1 and choose no
    /// processor. The manifest is put back, whatever came.
    fn starts_with_another_build_s_list(&self) -> Result<(String, Vec<String>)> {
        let path = self.folder.join(manifest::NAME);
        let good = read_file(&path)?;
        let list = String::from_utf8(good.clone()).map_err(|e| e.to_string())?;
        let (other, names) = another_build_s(&list);
        fs::write(&path, other).map_err(|e| format!("{}: {e}", path.display()))?;
        let said = self.start(&[]).and_then(|mut start| {
            let ended = start.ends().and_then(|status| {
                let words = start.words();
                if status.code() == Some(1) && chosen(&words).is_none() {
                    return Ok(words);
                }
                Err(format!(
                    "with another build's list the package was started: {status}"
                ))
            });
            ended.map_err(|e| start.failed(e))
        });
        fs::write(&path, &good).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok((said?, names))
    }

    /// The kernel with one byte changed: refused by the start file, and, once the manifest has the
    /// changed file's number, by the loader.
    fn refuses_a_changed_file(&self) -> Result {
        const KERNEL: &str = "boot/EFI/INTUENCE/KERNEL.VNBF";
        let path = self.folder.join(KERNEL);
        let whole = read_file(&path)?;
        let mut kernel = whole.clone();
        let middle = kernel.len() / 2;
        *kernel.get_mut(middle).ok_or("the kernel is empty")? ^= 1;
        fs::write(&path, &kernel).map_err(|e| format!("{}: {e}", path.display()))?;

        let mut start = self.start(&[])?;
        let refused = start.ends().and_then(|status| {
            let words = start.words();
            if status.code() == Some(1) && words.contains(KERNEL) && chosen(&words).is_none() {
                return Ok(());
            }
            Err(format!("a changed kernel was started: {status}"))
        });
        refused.map_err(|e| start.failed(e))?;

        self.renumber(&whole, &kernel)?;
        // The loader writes why, then its closing lines, and holds the machine: the start file ends it (TASKS items
        // 338 and 373).
        self.ends_early(
            "a kernel with one byte changed and its number in the manifest",
            &[],
            &[STOP_REJECTED],
            &alpha::LOADER_CLOSING,
            &["its loader found no\nkernel that it can use. Unpack the ZIP file again.\nIf it ends so again, please report it. START-HERE.txt says how.\n"],
        )?;
        println!(
            "xtask: package-test: a kernel with one byte changed was refused by the start file, and by the loader once the manifest had its number"
        );
        Ok(())
    }

    /// A start whose `-m` was changed alone (TASKS item 443): QEMU refuses it, since the machine's two nodes no longer add
    /// up to it, and the start file says after QEMU's words how much it was started with, in MiB.
    fn says_a_changed_memory_after_an_error(&self) -> Result {
        let what = "a start file that gives 1G in its line of -m alone";
        let (words, _) = self.ends_with_record(what, "", &memory_alone(START_FILE, "1G"))?;
        let rows = format!(
            "It was started with 1024 MiB. The start file gives it {MEMORY_MIB} MiB: start it again\nfrom the start file, unchanged.\n"
        );
        if !words.contains("QEMU stopped with an error. It said:\n") || !words.ends_with(&rows) {
            return Err(format!("{what}: it did not say so:\n{words}"));
        }
        Ok(())
    }

    /// The same start from a folder in [`OTHER_LETTERS`]: the start file knows its memory without its own path (TASKS item
    /// 443).
    fn says_it_in_a_folder_of_other_letters(&self) -> Result {
        let work = target_dir().join("package").join(OTHER_LETTERS);
        let tester = Tester::unpacked(self.package, self.settings, &work)?;
        tester.says_a_changed_memory_after_an_error()
    }

    /// A start whose `-m` alone gives `1T`, which QEMU knows and refuses here, and which the start file does not read
    /// (TASKS item 443). It reaches its last row all the same, and does not say how much it was started with. It is the
    /// one start here that leaves `start.cmd` with an empty amount, and `cmd.exe` ends a whole file at a line that it
    /// cannot read.
    fn ends_whole_with_a_memory_it_does_not_read(&self) -> Result {
        let what = "a start file that gives 1T in its line of -m alone";
        let (words, _) = self.ends_with_record(what, "", &memory_alone(START_FILE, "1T"))?;
        let last = words.lines().last().unwrap_or_default();
        if !words.contains("QEMU stopped with an error. It said:\n")
            || !last.contains(&format!(" was tested with QEMU {TESTED}. Yours is "))
            || words.contains("It was started with")
        {
            return Err(format!("{what}: it did not end as it should:\n{words}"));
        }
        Ok(())
    }

    /// A start with less memory than the system's checks need (QA's E5, at 64 MiB): it ends by itself, and says how
    /// much it was started with (TASKS items 264 and 338).
    fn ends_with_too_little_memory(&self) -> Result {
        self.with_start_file(&less_memory(START_FILE), || {
            self.ends_early(
                "a start file that gives 64 MiB",
                &[],
                // Whichever stops the system: a refused check, the memory map, or the loader.
                &package::STOPS.all(),
                &[],
                &[&format!("It was started with 64 MiB. The start file gives it {MEMORY_MIB} MiB: start it again\nfrom the start file, unchanged.\n")],
            )?;
            let log = serial::clean(&read_file(&self.folder.join(LOG))?);
            let words = String::from_utf8_lossy(&read_file(&self.said)?).replace("\r\n", "\n");
            says_its_reason(&log, &words).map_err(|e| format!("the start with 64 MiB: {e}"))?;
            println!(
                "xtask: package-test: the ending of the start with 64 MiB: {}{}",
                memory_ending(&log),
                loader_without_memory(&log)
                    .map_or_else(String::new, |line| format!(". Its line: {line:?}"))
            );
            Ok(())
        })
    }

    /// A start whose processor lacks what the system needs (QA's E3): it ends by itself, and names what is missing
    /// (TASKS item 338). The loader refuses the processor before it reads the kernel (TASKS item 22), so its line is
    /// the one the record must have, and the kernel's never comes. Its closing lines follow, and the firmware's never
    /// do (TASKS item 373).
    fn ends_on_a_processor_below_the_baseline(&self) -> Result {
        self.with_start_file(&below_the_baseline(START_FILE), || {
            self.ends_early(
                &format!("QEMU's processor {BELOW_THE_BASELINE}"),
                &[],
                &[STOP_LOADER_BASELINE],
                &alpha::LOADER_CLOSING,
                &["says the processor it was given lacks what\n"],
            )
        })
    }

    /// A start whose processor has no SMAP, which the system needs to keep itself from user pages (QA's report 8): it
    /// ends by itself a few seconds after the kernel's stop, and names SMAP as what the processor lacks (TASKS item
    /// 374). The loader's baseline does not hold SMAP, so the kernel starts and stops on it itself.
    fn ends_on_a_processor_without_smap(&self) -> Result {
        self.with_start_file(
            &each_processor(START_FILE, |cpu| format!("{cpu},smap=off")),
            || {
                self.ends_early(
                    "QEMU's processor without SMAP",
                    &[],
                    &[package::STOP_ISOLATION],
                    &[],
                    &[
                        "says the processor it was given lacks what\n",
                        " needs: SMAP.",
                    ],
                )
            },
        )
    }

    /// TASKS item 378: the kernel's two halts that named no stop line before end a start without a window by
    /// themselves, a few seconds after the line, with their rows. Relocations that the loader did not apply have the
    /// rows of what the loader handed the kernel; a kernel off its boot flow has a fault's rows, said as its line. No
    /// QEMU option reaches either, so each is planted in the record the start reads, which the start file keeps while
    /// QEMU writes its own into `run` ([`kept_record`]). The record's quiet bound stays as it is, so a start that ends
    /// within [`HALT_BOUND`] was ended by the stop line. Neither makes a file beside the package's.
    fn ends_on_the_kernel_s_own_halts(&self) -> Result {
        self.with_start_file(&kept_record(START_FILE), || {
            for (line, said, reason) in [
                (
                    framekernel::report::RELOCATIONS_NOT_APPLIED.trim_end(),
                    "invalid image: relocations not applied",
                    "it could not use\nwhat its loader handed it.",
                ),
                (
                    package::STOP_BOOT_FLOW,
                    "the kernel did not start on the boot flow",
                    "it stopped on an error\nin its own code.",
                ),
            ] {
                let record = self.folder.join(LOG);
                fs::write(
                    &record,
                    format!("{}firmware\r\n{line}\r\n", package::STOPS.loader_prefix),
                )
                .map_err(|e| format!("{}: {e}", record.display()))?;
                let before = files_beside(&self.folder)?;
                let what = format!("a record whose last line is the kernel's halt: {said}");
                println!("xtask: package-test: starting the package: {what}");
                let mut start = self.start(&[])?;
                let ended = start.ends().and_then(|status| {
                    if status.code() != Some(1) {
                        return Err(format!(
                            "it ended with {status}, and not as a start that stopped early"
                        ));
                    }
                    let took = start.began.elapsed();
                    if took > HALT_BOUND {
                        return Err(format!(
                            "it took {:.1} s, so the record's quiet ended it, and not the stop line",
                            took.as_secs_f64()
                        ));
                    }
                    let words = start.words();
                    let row = format!("says:\n  {said}\n");
                    for wanted in [reason, row.as_str()] {
                        if !words.contains(wanted) {
                            return Err(format!("it did not say {wanted:?}"));
                        }
                    }
                    let after = files_beside(&self.folder)?;
                    if let Some(made) = after.iter().find(|path| !before.contains(path)) {
                        return Err(format!("it made a file: {}", made.display()));
                    }
                    start.left_nothing("it ended by itself")
                });
                ended.map_err(|e| start.failed(e))?;
                println!(
                    "xtask: package-test: {what}: it ended by itself in {:.1} s and said its rows",
                    start.began.elapsed().as_secs_f64()
                );
            }
            Ok(())
        })
    }

    /// TASKS item 373: in a window, a processor that the loader refuses before the system starts keeps the loader's
    /// reason on the screen, and the firmware never comes back after it. [`HELD`] after the refusal, the record has
    /// the loader's two closing lines and none of the firmware's after-return lines, the terminal has none of the
    /// start file's rows yet (the plan's answer Q5 (a)), and two pictures of the screen [`APART`] apart are the same,
    /// with the letters' colour and the ground's alone and every row inside its band ([`refusal_picture`], TASKS item
    /// 386). So the firmware's own picture is gone, and no row runs on to the right. Closing the window, as `quit` on
    /// QEMU's monitor does, then gives the processor's rows and the status 1, with nothing left running, and never says
    /// that nothing is wrong (TASKS item 428). The window is QEMU's `-display none`, which a stand-in first in `PATH`
    /// gives QEMU in place of the one the start file chose ([`stand_in`]), so the case runs where no window can be shown.
    #[cfg(unix)]
    fn holds_a_refusal_in_a_window(&self) -> Result {
        // The first of the processor's rows.
        const LACKS: &str = "says the processor it was given lacks what\n";
        let monitor = SecondMonitor::new();
        let bin = stand_in(&self.said.with_file_name("stand-in"), &monitor.args()?)?;
        let what = format!("in a window, QEMU's processor {BELOW_THE_BASELINE}");
        self.with_start_file(&below_the_baseline(START_FILE), || {
            println!("xtask: package-test: starting the package: {what}");
            let mut start = self.begin(&[], true, Some(&bin))?;
            let held = (|| -> Result {
                start.says(STOP_LOADER_BASELINE)?;
                let refused = Instant::now();
                while refused.elapsed() < HELD {
                    if let Some(status) = start.ended()? {
                        return Err(format!("it ended with {status} before its window was closed"));
                    }
                    start.look()?;
                    thread::sleep(Duration::from_millis(200));
                }
                let log = start.log();
                if let Some(line) = alpha::LOADER_CLOSING.iter().find(|line| !log.contains(**line)) {
                    return Err(format!("{} s after the refusal, its record does not have {line:?}", HELD.as_secs()));
                }
                if let Some(line) = alpha::FIRMWARE_AFTER.iter().find(|line| log.contains(**line)) {
                    return Err(format!("the firmware came back after the refusal: its record has {line:?}"));
                }
                // TASKS item 373's answer Q5 (a): in a window, the terminal does not speak until the window is closed.
                if start.words().contains(LACKS) {
                    return Err("the start file gave the processor's rows before its window was closed".into());
                }
                let pictures = [self.said.with_file_name("held-1.ppm"), self.said.with_file_name("held-2.ppm")];
                monitor.look(&pictures[0], |_| Ok(()))?;
                thread::sleep(APART);
                monitor.look(&pictures[1], |_| Ok(()))?;
                let picture = read_file(&pictures[0])?;
                if picture != read_file(&pictures[1])? {
                    return Err(format!("the screen changed in the {} s after the refusal", APART.as_secs()));
                }
                refusal_picture::judged(&picture).map_err(|what| format!("the picture of the refusal: {what}"))
            })();
            let ended = held.and_then(|()| {
                // QEMU's own way to end, as a closed window is: `quit` waits until QEMU has ended.
                monitor.quit()?;
                // Then the start file must end, as it does for a person who closes the window, and soon.
                let status = start.ends_soon("QEMU ended on \"quit\"")?;
                if status.code() != Some(1) {
                    return Err(format!("it ended with {status} once its window was closed"));
                }
                let words = start.words();
                if !words.contains(LACKS) {
                    return Err("it did not give the processor's rows".into());
                }
                if words.contains("nothing is wrong") {
                    return Err("it said that nothing is wrong, where the loader refused the processor".into());
                }
                start.left_nothing("its window was closed")
            });
            if ended.is_err() && start.ended()?.is_none() {
                // QEMU must not outlive a case that failed: it is asked to end, and what is left of the start is
                // stopped when `start` is dropped.
                let _ = monitor.quit();
            }
            ended.map_err(|e| start.failed(e))?;
            println!(
                "xtask: package-test: {what}: the loader's reason and closing lines stayed on the screen for {} s, the firmware did not come back, and closing the window gave the processor's rows",
                HELD.as_secs() + APART.as_secs()
            );
            Ok(())
        })
    }

    /// The window case where the stand-in, a POSIX shell script, cannot run (TASKS item 373).
    #[cfg(not(unix))]
    fn holds_a_refusal_in_a_window(&self) -> Result {
        println!(
            "xtask: package-test: not run: a refusal held in a window, whose stand-in for QEMU is a POSIX shell script"
        );
        Ok(())
    }

    /// TASKS item 424: Ctrl+C in a window, with the real QEMU. Once the record has the checks' last line, it ends QEMU, and
    /// the start gives the record's own result with its status, without "Stopped." and without calling QEMU's end an error.
    /// Where the loader refused the processor, the start says "Stopped." and the processor's rows, with status 130. Each
    /// is the other's control. At a terminal, Ctrl+C reaches the start file and QEMU at once, and QEMU could then end by
    /// itself. Here the signal goes to the start file alone, so QEMU ends only because the start file ends it. The start-file
    /// tests type Ctrl+C at a terminal. The window is the stand-in's, as in [`Tester::holds_a_refusal_in_a_window`].
    #[cfg(unix)]
    fn ends_a_window_by_control_c(&self) -> Result {
        // Each start has a monitor of its own, which the stand-in gives QEMU, and which lives as long as the start.
        let window = |monitor: &SecondMonitor| -> Result<Start> {
            let bin = stand_in(&self.said.with_file_name("stand-in"), &monitor.args()?)?;
            self.begin(&[], true, Some(&bin))
        };
        println!("xtask: package-test: starting the package: in a window, with Ctrl+C at its end");
        let monitor = SecondMonitor::new();
        let mut start = window(&monitor)?;
        let finished = start
            .says(CHECKS_ENDED_LINE)
            .and_then(|()| start.interrupted())
            .and_then(|status| self.whole(&start, status))
            .and_then(|_| {
                let words = start.words();
                match ["\nStopped.\n", "QEMU stopped with an error"]
                    .iter()
                    .find(|said| words.contains(**said))
                {
                    Some(said) => Err(format!("it had a result, and it said {said:?}")),
                    None => Ok(()),
                }
            });
        finished.map_err(|e| start.failed(e))?;
        println!(
            "xtask: package-test: in a window, Ctrl+C at its end: QEMU ended with the start file, which gave the record's result"
        );
        let what = format!("in a window, QEMU's processor {BELOW_THE_BASELINE}, with Ctrl+C");
        self.with_start_file(&below_the_baseline(START_FILE), || {
            println!("xtask: package-test: starting the package: {what}");
            let monitor = SecondMonitor::new();
            let mut start = window(&monitor)?;
            let stopped = start
                .says(STOP_LOADER_BASELINE)
                .and_then(|()| start.interrupted())
                .and_then(|status| {
                    if status.code() != Some(130) {
                        return Err(format!(
                            "it ended with {status}, and not as one that was stopped"
                        ));
                    }
                    let words = start.words();
                    for wanted in [
                        "\nStopped.\n",
                        "says the processor it was given lacks what\n",
                    ] {
                        if !words.contains(wanted) {
                            return Err(format!("it did not say {wanted:?}"));
                        }
                    }
                    if words.contains("checked itself") {
                        return Err("a start that was stopped counted as one that finished".into());
                    }
                    Ok(())
                });
            stopped.map_err(|e| start.failed(e))?;
            println!(
                "xtask: package-test: {what}: QEMU ended with the start file, which said \"Stopped.\" and the processor's rows"
            );
            Ok(())
        })
    }

    /// Ctrl+C in a window where the stand-in, a POSIX shell script, cannot run (TASKS item 424).
    #[cfg(not(unix))]
    fn ends_a_window_by_control_c(&self) -> Result {
        println!(
            "xtask: package-test: not run: Ctrl+C in a window, whose stand-in for QEMU is a POSIX shell script"
        );
        Ok(())
    }

    /// TASKS item 444: somebody types into the program that starts behind the checks, in a start with a window, by the
    /// start file and the real QEMU. The steps are [`typed_start`]'s, as QA's row T1 has them: a line, Enter, a word and
    /// Backspace, then Esc, and Esc once more when the question has stood for a second, each once the screen is the page
    /// that the program has to show. Then the last page comes back, and the window is closed.
    /// The start gives the good result with its status, and says nothing about the program, which ended as it should. The
    /// record is held to the program's three lines, and what was typed stands nowhere in it. The window is the stand-in's,
    /// as in [`Tester::holds_a_refusal_in_a_window`], and on Windows, where that can't run, the start file's own QEMU has
    /// none ([`piped`]).
    fn types_into_the_program(&self) -> Result {
        println!(
            "xtask: package-test: starting the package: in a window, with its program typed into"
        );
        self.typed_start()?;
        println!(
            "xtask: package-test: in a window, typed into: the program showed the line and the word, the word without the letter that Backspace took back, and its question, and ended at the second Esc; the last page came back, and what was typed stands nowhere in the record"
        );
        Ok(())
    }

    /// The start of [`Tester::types_into_the_program`], whose QEMU is the stand-in's.
    #[cfg(unix)]
    fn typed_start(&self) -> Result {
        let mut monitor = SecondMonitor::new();
        let bin = stand_in(&self.said.with_file_name("stand-in"), &monitor.args()?)?;
        let mut start = self.begin(&[], true, Some(&bin))?;
        let ended = self.typed_into(&mut start, &mut monitor);
        if ended.is_err() && start.ended()?.is_none() {
            // QEMU must not outlive a case that failed.
            let _ = monitor.quit();
        }
        ended.map_err(|e| start.failed(e))
    }

    /// The start of [`Tester::types_into_the_program`] on Windows. QEMU waits for somebody at its pipe before it begins. One
    /// that nobody came to, or whose case failed, ends with the start, as everything beneath it does ([`Running`]).
    #[cfg(windows)]
    fn typed_start(&self) -> Result {
        let pipe = format!("intuence-typed-{}", std::process::id());
        self.with_start_file(&piped(&pipe), || {
            let mut start = self.begin(&[], true, None)?;
            control_line::open(&pipe, OPENS)
                .and_then(|line| self.typed_into(&mut start, &mut Pipe(Some(line))))
                .map_err(|e| start.failed(e))
        })
    }

    /// The steps of [`Tester::types_into_the_program`], in a start that has just begun.
    fn typed_into(&self, start: &mut Start, monitor: &mut impl Monitor) -> Result {
        start.says(typed_start::STARTED)?;
        if !start.look()? {
            return Err("no QEMU ran beneath it while the program ran".into());
        }
        let picture = typed_picture();
        let mut machine = Typed {
            monitor: &mut *monitor,
            picture: &picture,
            start: &mut *start,
            began: Instant::now(),
        };
        typed_start::type_into(&mut machine, typed_start::By::TESTER)?;
        let log = start.log();
        let last = monitor.picture(&picture, &|image| alpha::shows_last(image, &log))?;
        alpha::shows_last(&last, &log)?;
        monitor.end()?;
        let status = start.ends_soon("QEMU ended on \"quit\"")?;
        let finished = self.whole(start, status)?;
        typed_start::check(&finished.log, typed_start::By::TESTER)?;
        // Between the result and this row [`tells`] lets no other one stand.
        let words = start.words();
        if !ends_with_the_full_record(&words, cfg!(windows)) {
            let from = words.rfind("Its result:").unwrap_or(0);
            return Err(format!(
                "the program ended as it should, and the start file's last rows aren't those of a whole record: {:?}",
                words.get(from..).unwrap_or(&words)
            ));
        }
        start.left_nothing("its window was closed")
    }

    /// The Founder session's condition on TASKS item 374, and TASKS item 392 (SF-48): every line of the record that the
    /// start file says is only text to it ([`planted_records`]): a finished start's, each stop's, and the quiet
    /// ending's, whole ([`SPECIAL`]) and cut ([`SPECIAL_CUT`]), with the special characters of `sh` and of `cmd.exe`
    /// in it ([`SPECIAL_EVERY`]). None makes a file beside the package's, and none runs a program: one for each
    /// letter, first in `PATH` ([`letters`]), must not run. Each start ends by itself with its own status. On Windows
    /// the quiet ending with [`SPECIAL`] whole is made ten times (12 and 12a). Each start must end within
    /// [`REPEAT_BOUND`]. Every start is made, and the failures are reported together. The start file is changed for this alone
    /// ([`quiet_record`]). On Windows it is `start.cmd`, whose quoting nothing else shows.
    fn quotes_its_last_line_as_text(&self) -> Result {
        let programs = self.said.with_file_name("letters");
        let marks = self.said.with_file_name("letters-ran");
        let mut starts = Vec::new();
        for planted in planted_records() {
            let times = if planted.number == "12" {
                QUIET_REPEATS
            } else {
                1
            };
            for again in 0..times {
                let mut one = planted.clone();
                if again > 0 {
                    one.number = format!("12a.{again}");
                }
                starts.push(one);
            }
        }
        if cfg!(windows) {
            match code_page() {
                Some(page) => println!(
                    "xtask: package-test: cmd.exe reads the record in code page {page} here (TASKS item 385)"
                ),
                None => println!(
                    "xtask: package-test: cmd.exe's code page here is not known (TASKS item 385)"
                ),
            }
        }
        // The starts whose QEMU did not act on `quit`, and which the start file made quit, counted apart from those whose
        // QEMU left by itself, so that W1's rate shows in every run (role 16's QE7 on TASKS item 399). `start.cmd` leaves
        // a file for it, and `start.sh` says its row alone (TASKS item 443).
        let mut made_quit = 0;
        let made = self.folder.join(RUN_FOLDER).join("made-quit");
        let failed: Vec<String> = starts
            .iter()
            .filter_map(|planted| {
                let said = self.says_as_text(planted, &programs, &marks);
                let said_so = fs::read(&self.said).is_ok_and(|words| {
                    String::from_utf8_lossy(&words).contains("the start file made it quit.")
                });
                if made.exists() || said_so {
                    made_quit += 1;
                }
                said.err()
                    .map(|error| format!("{} ({}): {error}", planted.number, planted.what))
            })
            .collect();
        println!(
            "xtask: package-test: QEMU made to quit by the start file: {made_quit} of {} starts (TASKS item 399)",
            starts.len()
        );
        if failed.is_empty() {
            return Ok(());
        }
        Err(format!(
            "{} of {} starts failed:\n{}",
            failed.len(),
            starts.len(),
            failed.join("\n")
        ))
    }

    /// One start of [`Tester::quotes_its_last_line_as_text`] with `planted`'s record (TASKS item 392). It prints its
    /// time and how it ended, which of the start file's marks of its end `run` holds, and the size of what QEMU said;
    /// and, for a start stopped at its bound, what ran beneath it, by image (role 16's S1). So a stall is placed by
    /// what was there, never by what the start file had not yet said.
    fn says_as_text(&self, planted: &PlantedRecord, programs: &Path, marks: &Path) -> Result {
        // Where QEMU must not act on `quit`, its monitor is taken from it (TASKS item 399).
        let changes: Vec<(String, String)> = quiet_record(START_FILE, planted.quiet)
            .into_iter()
            .map(|(from, to)| {
                if planted.quits {
                    (from, to)
                } else {
                    (from, to.replace("-monitor stdio", "-monitor none"))
                }
            })
            .collect();
        self.with_start_file(&changes, || {
            letters(programs, marks)?;
            let record = self.folder.join(LOG);
            fs::write(&record, &planted.record)
                .map_err(|e| format!("{}: {e}", record.display()))?;
            let before = files_beside(&self.folder)?;
            println!(
                "xtask: package-test: starting the package: {} {}",
                planted.number, planted.what
            );
            let variables: Vec<(String, String)> = planted
                .pid
                .map(|pid| ("pid".to_owned(), pid.to_string()))
                .into_iter()
                .collect();
            let mut start = self.begin_with(&[], false, Some(programs), &variables)?;
            let ended = if planted.quits {
                start.ends_within(REPEAT_BOUND)
            } else {
                start.ends_within_looking(REPEAT_BOUND)
            };
            let seconds = start.began.elapsed().as_secs_f64();
            let mut faults = Vec::new();
            let how = match ended {
                Ok(status) => {
                    if status.code() != Some(planted.status) {
                        faults.push(format!(
                            "it ended with {status}, and not with {}",
                            planted.status
                        ));
                    }
                    // The rows, each beginning after the one before it begins: two rows may share the line's end
                    // between them.
                    let words = start.words();
                    let mut from = 0;
                    for row in &planted.rows {
                        match words[from..].find(row.as_str()) {
                            Some(at) => from += at + 1,
                            None => faults.push(format!(
                                "it did not say {row:?} after the rows before it"
                            )),
                        }
                    }
                    // TASKS item 424: too little memory is said for its own records alone, and never beside a memory map
                    // that could not be used; and nothing of the firmware's is said at all.
                    let memory = |text: &str| text.contains("too little memory");
                    if planted.rows.iter().any(|row| memory(row)) != memory(&words) {
                        faults.push(format!(
                            "it {} \"too little memory\"",
                            if memory(&words) { "said" } else { "did not say" }
                        ));
                    }
                    if memory(&words) && words.contains("what its loader") {
                        faults.push("it gave the memory map's rows beside those on memory".into());
                    }
                    if words.contains(FIRMWARE_LINE) {
                        faults.push("it said a line of the firmware's".into());
                    }
                    if words.contains(STOPPED_AFTER) && words.contains("Its result:") {
                        faults.push("it said the result of a system that stopped after its checks".into());
                    }
                    // SF-47: whatever the record has, and not in the rows alone.
                    let bytes = start.unprintable()?;
                    if !bytes.is_empty() {
                        faults.push(format!(
                            "the terminal got bytes that are no printable ASCII: {}",
                            hex(&bytes)
                        ));
                    }
                    if !planted.quits && words.contains("QEMU stopped with an error") {
                        faults.push(
                            "it said that QEMU stopped with an error, where the start file made it quit"
                                .into(),
                        );
                    }
                    if let Err(left) = start.left_nothing("it ended by itself") {
                        faults.push(left);
                    }
                    format!("it ended by itself with {status}")
                }
                Err(error) => {
                    let pid = start.pid;
                    let seen = process_tree::beneath(pid).and_then(|mut pids| {
                        pids.push(pid);
                        system::commands(&pids)
                    });
                    let running = match &seen {
                        Ok(found) => images(found),
                        Err(e) => format!("not known: {e}"),
                    };
                    let how = format!("it was stopped ({error}), with {running} running");
                    faults.push(start.failed(error));
                    // The start file and all beneath it end here, as package-test ends any start it gives up on, as
                    // it did in job 155732558716: when the start is dropped.
                    drop(start);
                    // Then nothing of it may be left (TASKS item 392): each process seen beneath it, by its
                    // number and its command line, since a number may be another process's by now.
                    match seen {
                        Ok(seen) => {
                            let pids: Vec<u32> = seen.iter().map(|(pid, _)| *pid).collect();
                            let mut left = Vec::new();
                            for _ in 0..50 {
                                match system::commands(&pids) {
                                    Ok(found) => left = found,
                                    Err(e) => {
                                        faults.push(format!("what was left of it is not known: {e}"));
                                        left.clear();
                                        break;
                                    }
                                }
                                left.retain(|one| seen.contains(one));
                                if left.is_empty() {
                                    break;
                                }
                                thread::sleep(Duration::from_millis(200));
                            }
                            if !left.is_empty() {
                                faults.push(format!(
                                    "it was stopped, and 10 s later this was still running: {}",
                                    images(&left)
                                ));
                            }
                        }
                        Err(_) => faults.push(
                            "what ran beneath it was not known, so nothing could be found left of it".into(),
                        ),
                    }
                    how
                }
            };
            let run = self.folder.join(RUN_FOLDER);
            let flags: Vec<&str> = [
                "quiet",
                "asked",
                "status",
                "ended",
                "made-quit",
                "ended-nothing",
                "refused",
            ]
            .into_iter()
            .filter(|name| run.join(name).exists())
            .collect();
            // Where QEMU did not act on `quit`, the start file ended it itself, and says so in run's flags; and where it
            // did not, which of its checks refused QEMU's number file, and what that file held (TASKS item 399).
            if !planted.quits {
                for (flag, wanted) in [("ended", true), ("made-quit", true), ("ended-nothing", false)] {
                    if flags.contains(&flag) != wanted {
                        faults.push(format!(
                            "{RUN_FOLDER} {} {flag}",
                            if wanted { "has no" } else { "has" }
                        ));
                    }
                }
                if !flags.contains(&"made-quit") {
                    let reason = fs::read_to_string(run.join("refused"))
                        .map_or_else(|_| "no reason was left".to_owned(), |reason| reason.trim_end().to_owned());
                    let number = fs::read(run.join("qemu.pid"))
                        .map_or_else(|e| format!("not read: {e}"), |bytes| hex(&bytes));
                    faults.push(format!(
                        "the start file did not end its QEMU: {reason}; {RUN_FOLDER}\\qemu.pid held {number}"
                    ));
                }
            }
            let said = fs::metadata(run.join("qemu-said.txt")).map_or(0, |file| file.len());
            let mut ran = Vec::new();
            for entry in fs::read_dir(marks).map_err(|e| format!("{}: {e}", marks.display()))? {
                let entry = entry.map_err(|e| format!("{}: {e}", marks.display()))?;
                ran.push(entry.file_name().to_string_lossy().into_owned());
            }
            if !ran.is_empty() {
                ran.sort();
                faults.push(format!("the line ran the programs {}", ran.join(", ")));
            }
            let after = files_beside(&self.folder)?;
            if let Some(made) = after.iter().find(|path| !before.contains(path)) {
                faults.push(format!("the line made a file: {}", made.display()));
            }
            let flags = if flags.is_empty() {
                "none of its flags".to_owned()
            } else {
                flags.join(", ")
            };
            println!(
                "xtask: package-test: {} {}: {seconds:.1} s; {how}; {RUN_FOLDER} has {flags}; qemu-said.txt has {said} bytes",
                planted.number, planted.what
            );
            if faults.is_empty() {
                Ok(())
            } else {
                Err(faults.join("; "))
            }
        })
    }

    /// One start without a window that must end by itself with 1, with the record that is there kept, which is `record`,
    /// and the start file changed as `changes` say. It gives the start's words, and the bytes among them that a
    /// terminal could act on.
    fn ends_with_record(
        &self,
        what: &str,
        record: &str,
        changes: &[(String, String)],
    ) -> Result<(String, Vec<u8>)> {
        let mut came = (String::new(), Vec::new());
        self.with_start_file(changes, || {
            let path = self.folder.join(LOG);
            fs::write(&path, record).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("xtask: package-test: starting the package: {what}");
            let mut start = self.start(&[])?;
            let ended = start.ends_within(REPEAT_BOUND).and_then(|status| {
                if status.code() != Some(1) {
                    return Err(format!("it ended with {status}, and not with 1"));
                }
                start.left_nothing("it ended by itself")?;
                Ok((start.words(), start.unprintable()?))
            });
            came = ended.map_err(|e| start.failed(e))?;
            Ok(())
        })?;
        Ok(came)
    }

    /// TASKS item 444: what `start.cmd` says of the program that a person types into, and of lines that the record lacks,
    /// by a start for each record of [`typing_records`]. Each must end by itself with its status, say its rows and no other
    /// behind them, and make no file. Every start is made, and the failures are reported together.
    #[cfg(windows)]
    fn tells_of_the_typing_program(&self) -> Result {
        let records = typing_records::records();
        let began = Instant::now();
        let mut failed = Vec::new();
        for one in &records {
            let changes = if one.window {
                typing_records::changes()
            } else {
                quiet_record(START_FILE, 3)
            };
            let told = self.with_start_file(&changes, || {
                let path = self.folder.join(LOG);
                let record: String = one.lines.iter().map(|line| format!("{line}\r\n")).collect();
                fs::write(&path, record).map_err(|e| format!("{}: {e}", path.display()))?;
                let before = files_beside(&self.folder)?;
                let mut start = self.begin(&[], one.window, None)?;
                let ended = start.ends_within(REPEAT_BOUND).and_then(|status| {
                    if status.code() != Some(one.status) {
                        return Err(format!(
                            "it ended with {status}, and not with {}",
                            one.status
                        ));
                    }
                    if let Some(wrong) = typing_records::wrong(one, &start.words()) {
                        return Err(wrong);
                    }
                    let bytes = start.unprintable()?;
                    if !bytes.is_empty() {
                        return Err(format!(
                            "the terminal got bytes that are no printable ASCII: {}",
                            hex(&bytes)
                        ));
                    }
                    start.left_nothing("it ended by itself")
                });
                ended.map_err(|e| start.failed(e))?;
                let after = files_beside(&self.folder)?;
                match after.iter().find(|path| !before.contains(path)) {
                    Some(made) => Err(format!("it made a file: {}", made.display())),
                    None => Ok(()),
                }
            });
            let how = if told.is_ok() {
                "as it has to be"
            } else {
                "WRONG"
            };
            println!(
                "xtask: package-test: the typing program, record {} ({}): {how}",
                one.number, one.what
            );
            if let Err(error) = told {
                failed.push(format!("record {} ({}): {error}", one.number, one.what));
            }
        }
        println!(
            "xtask: package-test: the typing program: {} of {} records told of as they have to be, in {} s",
            records.len() - failed.len(),
            records.len(),
            began.elapsed().as_secs()
        );
        if failed.is_empty() {
            return Ok(());
        }
        Err(failed.join("\n"))
    }

    /// `start.sh` has the same rows, which its own host tests try with the same records (TASKS item 444).
    #[cfg(not(windows))]
    fn tells_of_the_typing_program(&self) -> Result {
        println!(
            "xtask: package-test: not run: start.cmd's rows on the typing program, which start.sh's own host tests have for it (TASKS item 444)"
        );
        Ok(())
    }

    /// TASKS item 390 and SF-47: what the start file says and leaves of QEMU's own words, where QEMU fails. A program in
    /// the machine can cause lines among them, so no byte of them may act on the terminal: `start.sh` says them through
    /// its filter, and `start.cmd`, which has none for a whole file, says them only where the record has no line of the
    /// system's or its loader's (role 16's section 3), and else names the file. Every file that QEMU is given comes from
    /// the package's folder, so what it says of one that it cannot open names no folder of this computer's. It may
    /// still name its own program or its own files, which this does not show.
    ///
    /// The real QEMU fails here at once, since the start file gives it a firmware file that is not there, and its error
    /// has that file's name. The controls: the filter, or on Windows the question, taken out, which must let the byte
    /// through; the filter taken out for the record's last line, and for a panic's row, whose record is start 8a's of
    /// [`planted_records`]; and a firmware file in the person's home folder, as the
    /// start files named it before, which must be found in what a report could carry.
    fn says_a_failed_qemu_s_words_safely(&self) -> Result {
        const FAILED: &str = "QEMU stopped with an error. It said:\n";
        let stops = package::STOPS;
        let run = self.folder.join(RUN_FOLDER).join("qemu-said.txt");
        let none = format!("{RUN_FOLDER}/package-test-none.fd");
        let acts = format!("{RUN_FOLDER}/package-test-\u{1b}[2J.fd");
        let begun = format!("{}firmware\r\n", stops.loader_prefix);
        let changed = |code: &str, more: Vec<(String, String)>| {
            let mut changes = kept_record(START_FILE);
            changes.push(firmware_at(START_FILE, code));
            changes.extend(more);
            changes
        };

        // Nothing of ours ran: its words are said, and these name no folder of this computer's.
        let what = "a QEMU that fails before anything of ours ran";
        let (words, bytes) = self.ends_with_record(what, "", &changed(&none, Vec::new()))?;
        let said = words.split_once(FAILED).map_or("", |(_, said)| said);
        if !said.contains("package-test-none.fd") || !bytes.is_empty() {
            return Err(format!(
                "{what}: QEMU's words are not said as they should be; bytes that are no printable ASCII: {}; it said:\n{words}",
                hex(&bytes)
            ));
        }
        self.leaves_no_host_path(what)?;

        // The loader's line is in the record, and a byte that acts is in QEMU's words.
        let what = "a QEMU that fails after the system's loader ran, with ESC in its words";
        let (words, bytes) = self.ends_with_record(what, &begun, &changed(&acts, Vec::new()))?;
        if !read_file(&run)?.contains(&0x1b) {
            return Err(format!(
                "{what}: QEMU's words have no ESC, so this start showed nothing"
            ));
        }
        let right = if cfg!(windows) {
            !words.contains("package-test-")
                && words.contains(
                    "QEMU stopped with an error. What it said is in run\\qemu-said.txt.\n",
                )
        } else {
            words.contains("package-test-?[2J.fd")
        };
        if !right || !bytes.is_empty() {
            return Err(format!(
                "{what}: QEMU's words are not said as they should be; bytes that are no printable ASCII: {}; it said:\n{words}",
                hex(&bytes)
            ));
        }
        self.leaves_no_host_path(what)?;

        // The first control: without the filter, or on Windows without the question, the byte comes through.
        let open = if cfg!(windows) {
            without_question()
        } else {
            without_filter(START_FILE)
        };
        let what = "the control: QEMU's words with ESC, and nothing between them and the terminal";
        let (_, bytes) = self.ends_with_record(what, &begun, &changed(&acts, open))?;
        if !bytes.contains(&0x1b) {
            return Err(format!("{what}: no ESC came, so the check would miss one"));
        }

        // The second: the same for the record's last line, whose filter on Windows is another.
        let written = format!("{}a {UNPRINTABLE} e", stops.kernel_prefix);
        let mut changes = quiet_record(START_FILE, 3);
        changes.extend(without_filter(START_FILE));
        let what = "the control: the record's last line with ESC, and no filter";
        let (_, bytes) = self.ends_with_record(what, &format!("{begun}{written}\r\n"), &changes)?;
        if !bytes.contains(&0x1b) {
            return Err(format!("{what}: no ESC came, so the check would miss one"));
        }

        // The third: the same for a stop's row, which says only the beginning of a panic's words. The record is the
        // table's own, so this fails too if the bytes there stand behind the row's cut (TASKS item 390).
        let panic = planted_records()
            .into_iter()
            .find(|planted| planted.number == "8a")
            .ok_or("the planted records have no start 8a")?;
        let mut changes = quiet_record(START_FILE, panic.quiet);
        changes.extend(without_filter(START_FILE));
        let what = "the control: a panic's words with ESC, and no filter";
        let (words, _) = self.ends_with_record(what, &panic.record, &changes)?;
        let row = words
            .lines()
            .find(|line| line.starts_with("  panic: "))
            .ok_or_else(|| format!("{what}: the panic's row did not come"))?;
        if !row.contains('\u{1b}') {
            return Err(format!(
                "{what}: its row came without ESC, so the check would miss one"
            ));
        }

        // The fourth: a firmware file in the person's home folder.
        let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
        let home = env::var(name).map_err(|e| format!("{name}: {e}"))?;
        let at_home = Path::new(&home).join("package-test-none.fd");
        if at_home.exists() {
            return Err(format!("{name} has a file package-test-none.fd"));
        }
        let what = "the control: a QEMU that is given a path in the person's home folder";
        let changes = changed(&at_home.to_string_lossy(), Vec::new());
        let (words, _) = self.ends_with_record(what, "", &changes)?;
        if holds_a_mark(&read_file(&run)?, &host_marks(&self.folder)).is_none() {
            return Err(format!("{what}: the folder was not found in QEMU's words"));
        }
        if !cfg!(windows) && (words.contains(&home) || !words.contains("~/package-test-none.fd")) {
            return Err(format!("{what}: the start file did not say it as \"~\""));
        }
        println!(
            "xtask: package-test: QEMU's words after a failure: no byte that acts on a terminal was said, and its words on a file that it could not open named no folder of this computer's; four controls were caught, and without the filter ESC came through in a panic's row"
        );
        Ok(())
    }

    /// TASKS item 399 (W1), with role 16's QE6: on Windows, a QEMU that does not act on `quit` is ended by the start
    /// file itself, by its own number, [`alpha_package::launcher::END_WAIT_SECONDS`] seconds after it was asked; the
    /// start ends by itself, and says so before the quiet ending's rows. Its monitor is taken from it, which makes W1
    /// certain. A QEMU of another's, the decoy, idle and with no guest, runs beside it throughout, and its number is in
    /// the start's environment as `pid` (R1's control): it must still run after. `start.sh` has host tests of its own for
    /// such a QEMU, with a program in its place (TASKS item 443), so this case is Windows's alone.
    fn ends_a_qemu_that_does_not_quit(&self) -> Result {
        if !cfg!(windows) {
            println!(
                "xtask: package-test: not run: a QEMU that does not quit when asked, which start.sh's own host tests have (TASKS items 399 and 443)"
            );
            return Ok(());
        }
        let qemu = qemu_the_start_file_takes()?;
        let mut decoy = Command::new(&qemu)
            .args([
                "-nodefaults",
                "-machine",
                "none",
                "-display",
                "none",
                "-monitor",
                "none",
                "-S",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("the decoy, {}: {e}", qemu.display()))?;
        let stops = package::STOPS;
        let written = format!("{}{SPECIAL}", stops.kernel_prefix);
        let planted = PlantedRecord {
            number: "W1".into(),
            what:
                "a QEMU that does not quit when asked, beside a QEMU of another's (TASKS item 399)"
                    .into(),
            record: format!("{}firmware\r\n{written}\r\n", stops.loader_prefix),
            rows: vec![
                format!(
                    "QEMU did not quit when asked, so after {} seconds the start file made it quit.\n",
                    alpha_package::launcher::END_WAIT_SECONDS
                ),
                format!(
                    "The last line it wrote there was:\n  {}\nPlease keep ",
                    fault_cut(&written)
                ),
            ],
            status: 1,
            quiet: 3,
            quits: false,
            pid: Some(decoy.id()),
        };
        let programs = self.said.with_file_name("letters");
        let marks = self.said.with_file_name("letters-ran");
        let said = self.says_as_text(&planted, &programs, &marks);
        let running = matches!(decoy.try_wait(), Ok(None));
        decoy.kill().ok();
        decoy.wait().ok();
        said?;
        if !running {
            return Err(
                "the start file ended the QEMU of another's, whose number it was given as pid"
                    .into(),
            );
        }
        println!(
            "xtask: package-test: W1: the start file ended its own QEMU by its number, and left the QEMU of another's running"
        );
        Ok(())
    }

    /// TASKS item 399, QE3 with role 16's segment A (`csa-t399-qe3-segment-a-contingency-2026-12-20.md`, 29618ede…,
    /// adopted): on Windows, a number file is taken by the packaged `start.cmd`'s own lines, cut from it at their marks
    /// ([`number_lines`]) and run by `cmd.exe` with no QEMU: the check and the take, then the file's own end where they
    /// refuse. The end that runs `taskkill` is never among them. Each planted file ([`NUMBER_FILES`]) is taken as exactly
    /// `12345`, or refused with its reason, its row said and `run\ended-nothing` left; and each is printed with what came
    /// of it, so that anything but digits taken shows by name.
    fn takes_the_number_file_as_data(&self) -> Result {
        if !cfg!(windows) {
            println!(
                "xtask: package-test: not run: the start file's own lines on a number file, which only start.cmd has (TASKS item 399)"
            );
            return Ok(());
        }
        let file = String::from_utf8(read_file(&self.folder.join(START_FILE))?)
            .map_err(|e| e.to_string())?;
        let step = number_step(&file)?;
        // The step runs the start file's own lines, byte for byte; its control, a copy one byte off, is caught.
        shipping_lines_in(&step, &file)?;
        let off = step.replacen(" leq 12 ", " leq 13 ", 1);
        if off == step || shipping_lines_in(&off, &file).is_ok() {
            return Err(
                "the check that the step runs the start file's own lines missed a byte".into(),
            );
        }
        let base = self.said.with_file_name("number-files");
        if base.exists() {
            fs::remove_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
        }
        let mut faults = Vec::new();
        for (at, (name, bytes, wanted)) in NUMBER_FILES.iter().enumerate() {
            let came = number_taken(&base.join(at.to_string()), &step, bytes)?;
            let what = match (&came.taken, &came.refused) {
                (Some(value), _) => format!("taken as {value:?}"),
                (None, Some(reason)) => format!("refused, {reason}"),
                (None, None) => "neither taken nor refused".to_owned(),
            };
            println!(
                "xtask: package-test: the number file {name} ({}): {what}",
                hex(bytes)
            );
            if let Some(value) = &came.taken
                && !value.bytes().all(|byte| byte.is_ascii_digit())
            {
                faults.push(format!(
                    "STOP: {name}: what would reach taskkill is not digits alone: {value:?}"
                ));
            }
            let refused = came.taken.is_none()
                && came.refused.is_some()
                && came.nothing
                && came.said
                && !came.made_quit;
            let taken = came.taken.as_deref() == Some("12345")
                && came.refused.is_none()
                && !came.nothing
                && !came.made_quit;
            let right = match wanted {
                Wanted::Taken => taken,
                Wanted::Refused => refused,
                Wanted::Limit => refused || taken,
            };
            if !right {
                faults.push(format!("{name}: {what}"));
            }
            if matches!(wanted, Wanted::Limit) && taken {
                println!(
                    "xtask: package-test: a named limit, as the Founder session ruled: for /f took {name} as digits alone"
                );
            }
        }
        if faults.is_empty() {
            println!(
                "xtask: package-test: the start file's own lines took each number file as data, or refused it, as they must"
            );
            return Ok(());
        }
        Err(format!(
            "the start file's own lines took a number file wrongly:\n{}",
            faults.join("\n")
        ))
    }

    /// Runs `then` with the start file that this computer runs ([`START_FILE`]) changed as `changes` say, each of them
    /// in the one place the file has it ([`rewritten`]), and the manifest with it. The file and the manifest are put
    /// back after, whatever `then` came to.
    fn with_start_file(
        &self,
        changes: &[(String, String)],
        then: impl FnOnce() -> Result,
    ) -> Result {
        let (good, changed) = self.change_start_file(changes)?;
        let done = then();
        let path = self.folder.join(START_FILE);
        fs::write(&path, &good).map_err(|e| format!("{}: {e}", path.display()))?;
        self.renumber(&changed, &good)?;
        done
    }

    /// Makes `changes` in the start file that this computer runs, each of them in the one place the file has it
    /// ([`rewritten`]), and the manifest with it. Gives the file as it was and as it is now.
    fn change_start_file(&self, changes: &[(String, String)]) -> Result<(Vec<u8>, Vec<u8>)> {
        let path = self.folder.join(START_FILE);
        let good = read_file(&path)?;
        let text = String::from_utf8(good.clone()).map_err(|e| e.to_string())?;
        let text = rewritten(&text, changes).map_err(|e| format!("{START_FILE}: {e}"))?;
        let changed = text.into_bytes();
        fs::write(&path, &changed).map_err(|e| format!("{}: {e}", path.display()))?;
        self.renumber(&good, &changed)?;
        Ok((good, changed))
    }

    /// One start that must end by itself without a result, a few seconds after the record has one of `lines`, with
    /// each of `rows` among its words and nothing of it left running (TASKS item 338).
    fn ends_early(
        &self,
        what: &str,
        options: &[&str],
        lines: &[&str],
        closing: &[&str],
        rows: &[&str],
    ) -> Result {
        println!("xtask: package-test: starting the package: {what}");
        let mut start = self.start(options)?;
        let ended = start.ends().and_then(|status| {
            let (words, log) = (start.words(), start.log());
            // A start that stops for want of memory as its checks begin has the timer's proof behind it.
            println!("{}", timer_said(&log));
            if status.code() != Some(1) {
                return Err(format!(
                    "it ended with {status}, and not as a start that stopped early"
                ));
            }
            if words.contains("Its result:") {
                return Err("a start that stopped early counted as one that finished".into());
            }
            if !lines.iter().any(|line| log.contains(line)) {
                return Err(format!("its record has none of {lines:?}"));
            }
            // TASKS item 373: where the loader refused, its closing lines, and never the firmware's after them.
            if let Some(line) = closing.iter().find(|line| !log.contains(**line)) {
                return Err(format!("its record does not have {line:?}"));
            }
            if let Some(line) = alpha::FIRMWARE_AFTER
                .iter()
                .find(|line| log.contains(**line))
            {
                return Err(format!("the firmware went on: its record has {line:?}"));
            }
            if let Some(row) = rows.iter().find(|row| !words.contains(**row)) {
                return Err(format!("it did not say {row:?}"));
            }
            start.left_nothing("it ended by itself")
        });
        ended.map_err(|e| start.failed(e))?;
        println!(
            "xtask: package-test: {what}: it ended by itself in {:.1} s and said why",
            start.began.elapsed().as_secs_f64()
        );
        Ok(())
    }

    /// Whether the package's files are as they were put in, with nothing beside them but the
    /// folder `run` and `records`.
    fn unchanged(&self, records: &[&str]) -> Result {
        self.package.is_in(&self.folder, records)
    }
}

/// A start of the package that was made.
struct Start {
    pid: u32,
    /// Until it has ended. Afterwards its number is no longer its own, and nothing may act on it.
    running: Option<Running>,
    over: Option<ExitStatus>,
    said: PathBuf,
    record: PathBuf,
    began: Instant,
    /// When, in seconds since 1970.
    since: u64,
    /// How long it may take.
    until: Duration,
    /// Each QEMU that was seen beneath it: its number and its command line.
    qemus: Vec<(u32, String)>,
    /// How late this computer is while the start runs (TASKS item 460). Nothing is judged by it.
    computer: this_computer::Watch,
}

impl Start {
    /// What the start file has said.
    fn words(&self) -> String {
        fs::read(&self.said).map_or_else(
            |_| String::new(),
            |bytes| String::from_utf8_lossy(&bytes).replace("\r\n", "\n"),
        )
    }

    /// The bytes among what the start file has said that a terminal could act on ([`unprintable`]).
    fn unprintable(&self) -> Result<Vec<u8>> {
        Ok(unprintable(&read_file(&self.said)?))
    }

    /// The record, once this start has begun it.
    fn log(&self) -> String {
        // The start file moves the one before away before it says which processor it took.
        if chosen(&self.words()).is_none() {
            return String::new();
        }
        fs::read(&self.record).map_or_else(|_| String::new(), |bytes| serial::clean(&bytes))
    }

    fn in_time(&self) -> Result {
        if self.began.elapsed() < self.until {
            return Ok(());
        }
        Err(format!("it had not ended after {} s", self.until.as_secs()))
    }

    /// How it ended, if it has.
    fn ended(&mut self) -> Result<Option<ExitStatus>> {
        if let Some(running) = &mut self.running {
            self.over = running
                .child()
                .try_wait()
                .map_err(|e| format!("the start file: {e}"))?;
            if self.over.is_some()
                && let Some(running) = self.running.take()
            {
                drop(running.release());
                self.computer.stop();
            }
        }
        Ok(self.over)
    }

    /// Waits for its end.
    fn ends(&mut self) -> Result<ExitStatus> {
        loop {
            if let Some(status) = self.ended()? {
                return Ok(status);
            }
            self.in_time()?;
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Waits for its end, for at most `bound` from its beginning (TASKS item 392): a start not over by then fails here,
    /// before [`Start::in_time`]'s bound for every start.
    fn ends_within(&mut self, bound: Duration) -> Result<ExitStatus> {
        loop {
            if let Some(status) = self.ended()? {
                return Ok(status);
            }
            if self.began.elapsed() >= bound {
                return Err(format!("it had not ended after {} s", bound.as_secs()));
            }
            self.in_time()?;
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// As [`Start::ends_within`], and looking each second at what runs beneath it ([`Start::look`]), so that
    /// [`Start::left_nothing`] knows this start's own QEMU afterwards (TASKS item 399, role 16's QE6).
    fn ends_within_looking(&mut self, bound: Duration) -> Result<ExitStatus> {
        let mut looked: Option<Instant> = None;
        loop {
            if let Some(status) = self.ended()? {
                return Ok(status);
            }
            if self.began.elapsed() >= bound {
                return Err(format!("it had not ended after {} s", bound.as_secs()));
            }
            self.in_time()?;
            if looked.is_none_or(|at| at.elapsed() >= Duration::from_secs(1)) {
                self.look()?;
                looked = Some(Instant::now());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Waits for its end after `what`, for at most [`CLOSED`].
    fn ends_soon(&mut self, what: &str) -> Result<ExitStatus> {
        let since = Instant::now();
        loop {
            if let Some(status) = self.ended()? {
                return Ok(status);
            }
            if since.elapsed() > CLOSED {
                return Err(format!(
                    "{what}, and the start file had not ended {} s after",
                    CLOSED.as_secs()
                ));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// Sends the start file Ctrl+C's signal, and gives how it ended, with its QEMU ended too (TASKS item 424). The start ran on
    /// for [`RUNS_ON`] before, so its end within [`CLOSED`] shows that the signal came to it, which the sending cannot show:
    /// a process that has gone is no error there. Where whoever began package-test had that signal ignored, as a script's
    /// `&` does, the start file never sees it, and this fails.
    #[cfg(unix)]
    fn interrupted(&mut self) -> Result<ExitStatus> {
        let before = Instant::now();
        while before.elapsed() < RUNS_ON {
            if let Some(status) = self.ended()? {
                return Err(format!("it ended with {status} before Ctrl+C"));
            }
            thread::sleep(Duration::from_millis(100));
        }
        if !self.look()? {
            return Err("no QEMU ran beneath it before Ctrl+C".into());
        }
        system::signal("INT", &[self.pid])?;
        let status = self.ends_soon("Ctrl+C's signal was sent")?;
        self.left_nothing("Ctrl+C ended it")?;
        Ok(status)
    }

    /// Waits for `text` in the record.
    fn says(&mut self, text: &str) -> Result {
        while !self.log().contains(text) {
            if let Some(status) = self.ended()? {
                return Err(format!(
                    "it ended with {status} before the log had {text:?}"
                ));
            }
            self.in_time()?;
            thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    /// Ends it and waits for that: as a person does with `kill`, and then its QEMU must have ended
    /// with it, or with all beneath it where the system has no such signal. Whether it was asked,
    /// and so ended itself.
    fn stop(&mut self) -> Result<bool> {
        self.look()?;
        if !system::end(self.pid)? {
            let running = self.running.take().ok_or("it has ended by itself")?;
            process_tree::stop(&mut running.release())?;
            return self.frees_the_folder().map(|()| false);
        }
        let status = self.ends()?;
        self.left_nothing("a signal ended it")?;
        match status.code() {
            Some(130) => Ok(true),
            _ => Err("the start file did not end as one that was stopped".into()),
        }
    }

    /// Waits until nothing has this start's file open, which the next start from the folder asks
    /// too. A program that the start file began while the tree beneath it was being listed is not
    /// ended with that tree, and the one it uses to count a second lives that long.
    fn frees_the_folder(&self) -> Result {
        let path = self.record.with_file_name(RUN_FOLDER).join("process");
        let ended = Instant::now();
        while let Err(e) = OpenOptions::new().write(true).open(&path) {
            if ended.elapsed() > FREE_WITHIN {
                return Err(format!(
                    "{} cannot be opened {} s after the start was ended: {e}",
                    path.display(),
                    FREE_WITHIN.as_secs()
                ));
            }
            thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    /// Fails if a QEMU that was seen beneath it still runs, now that the start file has ended. That
    /// QEMU is ended first: the fault found here must leave nothing on the computer that finds it.
    fn left_nothing(&mut self, how: &str) -> Result {
        let seen = std::mem::take(&mut self.qemus);
        let pids: Vec<u32> = seen.iter().map(|(pid, _)| *pid).collect();
        // By its command line too, since a number may be another process's by now.
        let mut left = system::commands(&pids)?;
        left.retain(|one| seen.contains(one));
        let Some((_, command)) = left.first() else {
            return Ok(());
        };
        let pids: Vec<u32> = left.iter().map(|(pid, _)| *pid).collect();
        system::signal("KILL", &pids)?;
        Err(format!(
            "{how}, and the start file left this running, which was then killed: {command}"
        ))
    }

    /// Whether QEMU is running. Fails if it or the start file has a network port of this computer
    /// open.
    fn look(&mut self) -> Result<bool> {
        let mut pids = process_tree::beneath(self.pid)?;
        let found = system::commands(&pids)?;
        let mut qemu = false;
        for one in found.into_iter().filter(|(_, command)| is_qemu(command)) {
            qemu = true;
            if !self.qemus.contains(&one) {
                self.qemus.push(one);
            }
        }
        pids.push(self.pid);
        let open = system::open_ports(&pids)?;
        if open.is_empty() {
            return Ok(qemu);
        }
        Err(format!(
            "network ports are open on this computer: {}",
            open.join("; ")
        ))
    }

    /// `error`, with all that was said printed before it. The start itself ends with this value, and
    /// its QEMU with it: one that a start file left behind is ended here.
    fn failed(&mut self, error: String) -> String {
        let error = match self.over.map(|_| self.left_nothing("it ended")) {
            Some(Err(left)) => format!("{error}; and {left}"),
            _ => error,
        };
        eprintln!("{}", self.said_in_full());
        error
    }

    /// All that was said in this start, and how late this computer was while it ran (TASKS item 460).
    fn said_in_full(&mut self) -> String {
        let computer = self.computer.line().unwrap_or_default();
        let qemu = self.record.with_file_name(RUN_FOLDER).join("qemu-said.txt");
        format!(
            "--- the start file ---\n{}\n--- the record ---\n{}\n--- this computer ---\n{computer}\n--- QEMU ---\n{}",
            self.words(),
            self.log(),
            fs::read_to_string(qemu).unwrap_or_default()
        )
    }
}

/// The boot that a start must be, on `machine` with this version of QEMU.
fn scenario(machine: &Settings, version: &str) -> Scenario {
    let mut scenario = alpha::scenario(machine);
    // The package has the program's file, and its check "sealed image" an image to test. A start in which the loader
    // gave the kernel none has failed, whatever the reason and with every QEMU (the Chief Security Architect's
    // condition for TASKS item 275). It is the first in the list: the check on the program's file fails later in the
    // same start, and this is why.
    scenario.failures.insert(0, first_program::NO_IMAGE);
    // The machine has this computer's clock, which `right_time` reads.
    swap_marker(
        &mut scenario,
        &format!("{WALL_CLOCK}{RTC_BASE_MARKER}"),
        WALL_CLOCK.into(),
    );
    // The CPU accounting proof's 10% clause may say that it was not measured here, and only as
    // [`accounting_clause`] allows (TASKS item 295; owner item 518): the marker holds the clause's
    // words up to its verdict, which that function reads.
    swap_marker(&mut scenario, TENTH_TRUE, TENTH.into());
    if version != TESTED {
        scenario.markers.retain(|marker| needed(marker));
    }
    // A tester's computer may be busy or slow (TASKS item 266). Where the boot tests run, no timer
    // may come late. Nor may a check go unmeasured there (TASKS item 278); here it may, where the
    // record shows a slow host by another sign as well ([`unmeasured`]).
    scenario
        .failures
        .retain(|failure| *failure != LATE_TIMER && *failure != NOT_MEASURED);
    scenario
}

/// What a start that has ended came to: `verdict`, or, where it has come to none, that its record `log` lacks a line
/// that `scenario` asks for, and which one is the first.
fn at_its_end(verdict: Option<Result>, log: &str, scenario: &Scenario) -> Result {
    verdict.unwrap_or_else(|| {
        let markers: Vec<&str> = scenario.markers.iter().map(String::as_str).collect();
        let missing = serial::first_missing(log, &markers).unwrap_or("(none)");
        Err(format!("first missing marker {missing:?}"))
    })
}

/// The checks that a tester's start may leave not measured (TASKS item 394; ADR-0013): those whose own rule in the
/// kernel lets a slow host be why. Any other check that says it was not measured fails the start until it is put here,
/// with its rule.
const MAY_GO_UNMEASURED: [Proof; 3] = [Proof::Weights, Proof::WaitTiming, Proof::CpuAccounting];

/// The names of the checks that could not be measured in the record `log`, if there are any (TASKS item 278). They may
/// be only where the record shows by another sign that the host was slow ([`slow_host_shown`]), as the kernel requires,
/// and only those of [`MAY_GO_UNMEASURED`], each by its whole name.
fn unmeasured(log: &str) -> Result<Option<&str>> {
    accounting_clause(log)?;
    let Some(said) = log.lines().find(|line| line.contains(NOT_MEASURED)) else {
        return Ok(None);
    };
    if !slow_host_shown(log) {
        return Err(format!(
            "a check was {NOT_MEASURED}, and the record shows no other sign of a slow host: {said:?}"
        ));
    }
    let names = line(log, RECORDED_UNMEASURED)
        .and_then(|l| l.strip_prefix(RECORDED_UNMEASURED))
        .ok_or_else(|| {
            format!("the record has no line that names the checks {NOT_MEASURED}: {said:?}")
        })?;
    let allowed = MAY_GO_UNMEASURED.map(Proof::name);
    // The kernel puts ", " between them (`alpha_page`).
    if let Some(other) = names.split(", ").find(|name| !allowed.contains(name)) {
        return Err(format!(
            "{other:?} was {NOT_MEASURED}, which only these may be: {}",
            allowed.join(", ")
        ));
    }
    Ok(Some(names))
}

/// How the CPU accounting proof's line begins (`accounting_proof::prove`).
const ACCOUNTING: &str = "intuence-kernel: scheduler: CPU accounting: two equal threads on CPU ";
/// Its first clause, each thread's wait the other's run, where it held.
const HUNDREDTH_TRUE: &str = "each one's wait the other's run within 1% and a tick true (";
/// Its second clause, each thread's run its own measure, up to its verdict.
const TENTH: &str = " ms), each one's run its own measure within 10% ";
/// The second clause where it held: the marker of every boot of ours.
const TENTH_TRUE: &str = " ms), each one's run its own measure within 10% true (";
/// The second clause where its threads ran unseen too long, in each window it measured.
const TENTH_UNMEASURED: &str = " ms), each one's run its own measure within 10% not measured (";
/// Its third clause, the busy time of the threads' own processor, where it held.
const BUSY_TRUE: &str = "its processor's busy time in that window their runs within a tick true (";
/// Its third clause on a machine of one processor, each thread's run and wait its processor's busy time, where it
/// held: it stands for the busy time there (TASKS item 297; owner item 530).
const BUSY_ONE_TRUE: &str = "its processor's busy time in that window each one's run and wait within a tick (10000000 ns) true (";
/// Where the line says how many processors the machine has: "… since its start on {whole} of {processors}; …".
const PROCESSORS: &str = " its clock since its start on ";

/// How many processors the CPU accounting proof's line `said` says the machine has.
fn processors(said: &str) -> Option<u32> {
    let (_, after) = said.split_once(PROCESSORS)?;
    let (_, after) = after.split_once(" of ")?;
    after.split(';').next()?.parse().ok()
}

/// Whether the CPU accounting proof's line `said` says that its busy time held, in the words for its machine: on one
/// processor each thread's run and wait against it (TASKS item 297; owner item 530), on more the threads' runs. The
/// one's words on a machine of more, or the more's on a machine of one, are no such word.
fn busy_held(said: &str) -> bool {
    match processors(said) {
        Some(1) => said.contains(BUSY_ONE_TRUE),
        Some(_) => said.contains(BUSY_TRUE),
        None => false,
    }
}

/// Fails unless the CPU accounting proof's line in the record `log`, if it has one, says its second clause held, or says
/// that clause was not measured only as package-test may let it be (TASKS item 295; R295-4, owner item 518): its first
/// clause and its busy time held, in the same line ([`busy_held`]: on one processor, each thread's run and wait against
/// it, as TASKS item 297 and owner item 530 have it), and the record shows a slow host by another sign before that line
/// ([`slow_host_shown`], as for TASKS item 278). The boots of ours refuse it whatever else the line says.
fn accounting_clause(log: &str) -> Result {
    let mut before = 0;
    for line in log.split_inclusive('\n') {
        if line.contains(ACCOUNTING) {
            let said = line.trim_end();
            let earlier = log.get(..before).unwrap_or("");
            return if said.contains(TENTH_TRUE) {
                Ok(())
            } else if !said.contains(TENTH_UNMEASURED) {
                Err(format!(
                    "the CPU accounting proof's 10% clause is neither true nor {NOT_MEASURED}: {said:?}"
                ))
            } else if !said.contains(HUNDREDTH_TRUE) {
                Err(format!(
                    "the CPU accounting proof's 10% clause was {NOT_MEASURED}, and its 1% clause did not hold: {said:?}"
                ))
            } else if !busy_held(said) {
                Err(format!(
                    "the CPU accounting proof's 10% clause was {NOT_MEASURED}, and its busy time did not hold: {said:?}"
                ))
            } else if !slow_host_shown(earlier) {
                Err(format!(
                    "the CPU accounting proof's 10% clause was {NOT_MEASURED}, and the record shows no other sign of a slow host before it: {said:?}"
                ))
            } else {
                Ok(())
            };
        }
        before += line.len();
    }
    Ok(())
}

/// The line that says which checks the starts could not measure, `by_start` a start's names each: none if no start
/// had one. It has [`NOT_MEASURED`]'s words, a colon and the names, as the kernel's verdict has them.
fn unmeasured_line(by_start: &[String]) -> Option<String> {
    let mut names: Vec<&str> = by_start
        .iter()
        .flat_map(|names| names.split(", "))
        .collect();
    names.sort_unstable();
    names.dedup();
    (!names.is_empty()).then(|| {
        format!(
            "xtask: package-test: {NOT_MEASURED}: {}, in {} of its starts, where the computer was too slow to measure it (TASKS item 278)",
            names.join(", "),
            by_start.len()
        )
    })
}

/// Adds `line` to the page that GitHub shows of the job that runs this, if there is one.
fn step_summary(line: &str) {
    let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") else {
        return;
    };
    let added = OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .and_then(|mut file| writeln!(file, "### package-test\n\n{line}\n"));
    if let Err(e) = added {
        println!("xtask: package-test: the job's summary, {path}: {e}");
    }
}

/// `list`, the package's manifest, as another build's: another number for each file that a build makes, and the names of
/// those files in its order. A build makes START-HERE.txt and the two start files, which say which build it is, the boot
/// partition's files, the test disk and what QEMU's network serves. The others are the same files in every build.
fn another_build_s(list: &str) -> (String, Vec<String>) {
    let made = |name: &str| {
        [
            "START-HERE.txt",
            "start.cmd",
            "start.sh",
            contents::TEST_DISK,
        ]
        .contains(&name)
            || name.split_once('/').is_some_and(|(folder, _)| {
                [contents::BOOT_FOLDER, contents::NETWORK_FOLDER].contains(&folder)
            })
    };
    let (mut other, mut names) = (String::new(), Vec::new());
    for line in list.lines() {
        match line.split_once("  ") {
            Some((number, name)) if !line.starts_with('#') && made(name) => {
                other += &format!("{}  {name}\n", manifest::sha256(number.as_bytes()));
                names.push(name.to_owned());
            }
            _ => other += &format!("{line}\n"),
        }
    }
    (other, names)
}

/// The files that the start file's `words` call missing or damaged, in its order. `start.sh` gives the lines of the
/// program that checked them, which end with ": FAILED", and `start.cmd` a margin and the name.
fn named_as_damaged(words: &str) -> Vec<&str> {
    words
        .lines()
        .skip_while(|line| {
            *line != "These files are missing or damaged. Unpack the ZIP file again:"
        })
        .skip(1)
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let name = line.trim();
            name.strip_suffix(": FAILED").unwrap_or(name)
        })
        .collect()
}

/// What a start file says once [`without_its_check`] has taken its check of the package's files out.
const UNCHECKED: &str = "This start file did not check the files of the package.";

/// The changes that take the check of the package's files out of the start file `name`. It then says [`UNCHECKED`] right
/// after that place and starts nothing, before it looks for QEMU.
fn without_its_check(name: &str) -> Vec<(String, String)> {
    let (from, to) = if name == "start.cmd" {
        (
            concat!(
                "for /f \"usebackq eol=# tokens=1,*\" %%h in (\"MANIFEST.txt\") do call :check \"%%h\" \"%%i\"\r\n",
                "if defined damaged goto not_started\r\n",
            ),
            format!("echo {UNCHECKED}\r\ngoto not_started\r\n"),
        )
    } else {
        (
            concat!(
                "fi || stop \"These files are missing or damaged. Unpack the ZIP file again:\" \\\n",
                "    \"$(printf '%s\\n' \"$checked\" | grep -v ': OK$')\"\n",
            ),
            format!("fi\nstop \"{UNCHECKED}\"\n"),
        )
    };
    vec![(from.into(), to)]
}

/// Where the pictures of a typed start go: beside [`FOLDER`] and not in it, since on Windows QEMU is given a path of
/// printable ASCII alone (`control_line`).
fn typed_picture() -> PathBuf {
    target_dir().join("package").join("typed.ppm")
}

/// What a start in a window said before its last question on Windows, with the last row's own line end. Between the two
/// stands one empty row, in which `cmd.exe` writes a space: `start.cmd` has `echo( & pause`. The question is in whatever
/// language. A `pause` without a person gets the end of its input, and may or may not end its row. `None` if `words` end
/// in another way.
fn before_the_question(words: &str) -> Option<&str> {
    let (rows, question) = words.trim_end_matches('\n').rsplit_once('\n')?;
    let rows = rows.strip_suffix(' ').unwrap_or(rows);
    (!question.trim().is_empty() && rows.ends_with('\n')).then_some(rows)
}

/// Whether `words`, all that a start in a window said, end with the row on its full record. What a start says of the typing
/// program, of lines that are missing, or of how somebody left stands behind that row or takes its place. On Windows
/// (`asks`) the last question stands behind it ([`before_the_question`]).
fn ends_with_the_full_record(words: &str, asks: bool) -> bool {
    let rows = if asks {
        before_the_question(words)
    } else {
        Some(words)
    };
    let last = format!("\nThe full record is in {LOG}, in this folder.\n");
    rows.is_some_and(|rows| rows.ends_with(&last))
}

/// A start of the package's as the steps of a typed start have it (TASKS item 444): the screen and the keys by QEMU's
/// second control line, and the record that the start file's QEMU writes.
struct Typed<'a, M> {
    monitor: &'a mut M,
    /// Where a picture of the screen goes. The last one stays there.
    picture: &'a Path,
    start: &'a mut Start,
    began: Instant,
}

/// QEMU's second control line, as a typed start uses it: a socket on macOS and Linux, and a pipe on Windows.
trait Monitor {
    /// The screen as it is now, at `to`, once `seen` accepts it, or after some seconds as it is then.
    fn picture(&mut self, to: &Path, seen: &dyn Fn(&Image) -> Result) -> Result<Image>;
    /// Sends QEMU `orders`, which press keys, each with its pause in milliseconds behind it.
    fn press(&mut self, orders: &[(&str, u64)]) -> Result;
    /// QEMU's pointing devices, a row each, with a star before the current one.
    fn pointers(&mut self) -> Result<Vec<String>>;
    /// Tells QEMU to use the device with this number of that list.
    fn point_with(&mut self, number: u32) -> Result;
    /// Tells QEMU to end, as closing its window does, and waits until the line closes.
    fn end(&mut self) -> Result;
}

#[cfg(unix)]
impl Monitor for SecondMonitor {
    fn picture(&mut self, to: &Path, seen: &dyn Fn(&Image) -> Result) -> Result<Image> {
        self.look(to, seen)
    }

    fn press(&mut self, orders: &[(&str, u64)]) -> Result {
        self.send(orders)
    }

    fn pointers(&mut self) -> Result<Vec<String>> {
        SecondMonitor::pointers(self)
    }

    fn point_with(&mut self, number: u32) -> Result {
        self.send(&[(&format!("mouse_set {number}"), 0)])
    }

    fn end(&mut self) -> Result {
        self.quit()
    }
}

/// The pipe's end on Windows. It is gone once QEMU was told to end.
#[cfg(windows)]
struct Pipe(Option<control_line::ControlLine<File>>);

#[cfg(windows)]
impl Pipe {
    fn line(&mut self) -> Result<&mut control_line::ControlLine<File>> {
        self.0
            .as_mut()
            .ok_or_else(|| "QEMU was told to end before".into())
    }
}

#[cfg(windows)]
impl Monitor for Pipe {
    fn picture(&mut self, to: &Path, seen: &dyn Fn(&Image) -> Result) -> Result<Image> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            self.line()?.new_picture(to, ANSWERED)?;
            let image = parse_ppm(&read_file(to)?)?;
            if seen(&image).is_ok() || Instant::now() > deadline {
                return Ok(image);
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn press(&mut self, orders: &[(&str, u64)]) -> Result {
        self.line()?.keys(&keys_of(orders)?, ANSWERED)
    }

    fn pointers(&mut self) -> Result<Vec<String>> {
        let said = self.line()?.pointers(ANSWERED)?;
        Ok(crate::second_monitor::pointers_in(&said))
    }

    fn point_with(&mut self, number: u32) -> Result {
        self.line()?.point_with(number, ANSWERED)
    }

    fn end(&mut self) -> Result {
        let line = self.0.take().ok_or("QEMU was told to end before")?;
        line.quit(ANSWERED)
    }
}

/// The names of the keys in `orders`, each with its pause. The steps of a typed start say `sendkey` before each, and the
/// pipe's end says it itself.
#[cfg(any(windows, test))]
fn keys_of<'a>(orders: &[(&'a str, u64)]) -> Result<Vec<(&'a str, u64)>> {
    orders
        .iter()
        .map(|&(order, pause)| {
            let key = order
                .strip_prefix("sendkey ")
                .ok_or_else(|| format!("{order:?} presses no key"))?;
            Ok((key, pause))
        })
        .collect()
}

/// What the test's own copy of `start.cmd` has for a typed start: a QEMU without a window, and its control line on the pipe
/// `name`. Everything else of the start is the package's own.
#[cfg(any(windows, test))]
fn piped(name: &str) -> Vec<(String, String)> {
    vec![(
        "-display %display% -monitor none ".into(),
        format!(
            "-display none -chardev pipe,id=typed,path={name} -mon chardev=typed,mode=readline "
        ),
    )]
}

impl<M: Monitor> typed_start::Machine for Typed<'_, M> {
    fn look(&mut self) -> Result<Image> {
        // Whatever it shows: the steps judge it.
        self.monitor.picture(self.picture, &|_| Ok(()))
    }

    fn press(&mut self, keys: &[(&str, u64)]) -> Result {
        self.monitor.press(keys)
    }

    fn pointers(&mut self) -> Result<Vec<String>> {
        self.monitor.pointers()
    }

    fn point_with(&mut self, number: u32) -> Result {
        self.monitor.point_with(number)
    }

    fn record(&mut self) -> Result<String> {
        if let Some(status) = self.start.ended()? {
            return Err(format!(
                "the start file ended with {status} while the program was typed into"
            ));
        }
        Ok(self.start.log())
    }

    fn wait(&mut self, time: Duration) {
        thread::sleep(time);
    }

    fn now(&self) -> Duration {
        self.began.elapsed()
    }
}

/// What the start file took, by its own words.
struct Chosen {
    version: String,
    accel: Accel,
}

/// A start that finished.
struct Finished {
    log: String,
    /// The list that this very record was judged by ([`empty_checks::judge`]; TASKS item 430).
    empty: Accepted,
    accel: Accel,
    version: String,
}

/// What the start file says it took, once it has said both.
fn chosen(words: &str) -> Option<Chosen> {
    let version = line(words, "QEMU: ")?.strip_prefix("QEMU: ")?;
    let accel = match line(words, "Processor: ")? {
        "Processor: this computer's own, through KVM." => Accel::Kvm,
        _ => Accel::Tcg,
    };
    Some(Chosen {
        version: version.split(". ").next()?.into(),
        accel,
    })
}

/// Fails unless the start file's `words` end with what the kernel said in `log`, whose result is the one of a machine
/// with `accel` that is `found` so, and on which the checks of `empty` had nothing to test. `empty` is the same start's:
/// a check that the machine's list does not name was refused before there was one. The start file repeats the record's
/// reasons as they stand there, so those are held against the list's first (TASKS item 430).
fn tells(words: &str, log: &str, accel: Accel, found: Found, empty: &Accepted) -> Result {
    let (result, expected) = (
        alpha::recorded(log)?,
        alpha::result(log, accel, found, empty)?,
    );
    if result != expected {
        return Err(format!(
            "the kernel's result is {result:?}, and not {expected:?}"
        ));
    }
    empty.has_the_reasons_of(log)?;
    let told = told(log)?;
    if !words.contains(&told) {
        return Err(format!("the start file did not say {told:?}"));
    }
    let heard = heard(words, result);
    if !heard.is_empty() {
        return Err(format!(
            "the result is {result:?}, and beside it stands {heard:?}"
        ));
    }
    Ok(())
}

/// The lines of the start file's `words` that would tell a person beside `result` that nothing is wrong: those with one
/// of the [`CALMING`] words, where the result is no good one (the Founder session, 2026-12-04). Owner item 500's two
/// marks, "(expected here)" and "(N of them expected here)", are not heard on the result's own line or the line of its
/// failures where the result ends "Please report it." (TASKS items 282 and 298). A mark anywhere else, or in any other
/// form, is heard. Under the keyboard's line one row says "That is a fault" ([`NO_PERSON`]): it is not heard there, and
/// is heard anywhere else (TASKS item 429).
fn heard<'a>(words: &'a str, result: &str) -> Vec<&'a str> {
    if alpha_page::is_good(result) {
        return Vec::new();
    }
    let result = without_a_window(result);
    let reports = result.ends_with(alpha_page::REPORT);
    let its_line = format!("  {result}");
    let (before, after) = words
        .split_once(&not_checked(&package::texts().keys_came))
        .unwrap_or((words, ""));
    before
        .lines()
        .chain(after.lines())
        .filter(|&line| {
            let marked = reports && (line == its_line || line.starts_with("  FAILED: "));
            if marked {
                !calming(&without_marks(line)).is_empty()
            } else {
                !calming(line).is_empty()
            }
        })
        .collect()
}

/// `line` without owner item 500's marks: each " (expected here)", and each " (N of them expected here)" whose N is a
/// count. A bracket with anything else before "of them" is no mark, and stays.
fn without_marks(line: &str) -> String {
    const SOME: &str = " of them expected here)";
    let mut line = line.replace(" (expected here)", "");
    let mut from = 0;
    while let Some(end) = line
        .get(from..)
        .and_then(|rest| rest.find(SOME))
        .map(|at| from + at)
    {
        let start = line[..end].rfind(" (");
        match start {
            Some(start)
                if end > start + 2 && line[start + 2..end].bytes().all(|b| b.is_ascii_digit()) =>
            {
                line.replace_range(start..end + SOME.len(), "");
                from = start;
            }
            _ => from = end + SOME.len(),
        }
    }
    line
}

/// The lines of `said` that have one of the [`CALMING`] words.
fn calming(said: &str) -> Vec<&str> {
    let calms = |line: &&str| {
        line.to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .any(|word| CALMING.contains(&word))
    };
    said.lines().filter(calms).collect()
}

/// Fails unless `status`, with which a start ended, is the one of the result in its record `log`: 0 for a good result, and
/// 1 for any other (TASKS item 428).
fn ended_as_its_result(status: ExitStatus, log: &str) -> Result {
    let ended = format!("the start file ended with {status}");
    let result = alpha::recorded(log).map_err(|e| format!("{ended}: {e}"))?;
    let wanted = i32::from(!alpha_page::is_good(result));
    if status.code() == Some(wanted) {
        return Ok(());
    }
    Err(format!(
        "{ended}, and not with {wanted}, where its result is {result:?}"
    ))
}

/// Fails where `log`, the record of a start that finished, has a line after which neither the system nor its loader goes
/// on. The start files look for those in a finished record too, and say no result where one stands there (TASKS item 428):
/// so a line of a good start's that only looks like one would take its result away. That a record has one result,
/// [`alpha::recorded`] holds.
fn has_no_stop(log: &str) -> Result {
    package::STOPS
        .all()
        .into_iter()
        .find(|stop| log.contains(*stop))
        .map_or(Ok(()), |stop| {
            Err(format!(
                "the record of a start that finished has a line that ends one: {stop:?}"
            ))
        })
}

/// What the start file says under the keyboard's check where keys kept coming, in a start without a window (TASKS item
/// 429, in the HCI Architect's words): nobody can have pressed one there. Every start of `package-test`'s is such a one.
const NO_PERSON: &str = "\
\x20   This start has no window, so nobody can have pressed a key.
    That is a fault. Please keep intuence-log.txt and report it.
    START-HERE.txt says how.
";

/// The start file's rows, without a window, for a check that could not check what it is for: `unchecked` is its name
/// with the reason, as the record has it after [`RECORDED_UNCHECKED`].
fn not_checked(unchecked: &str) -> String {
    let under = if unchecked == package::texts().keys_came {
        NO_PERSON
    } else {
        ""
    };
    format!("  Not checked: {unchecked}\n{under}")
}

/// `result` as a start file says it without a window: one that asks for a new start, because keys came, asks for a
/// report there (TASKS item 429). Every other stays as it is.
fn without_a_window(result: &str) -> String {
    result.strip_suffix(alpha_page::AGAIN).map_or_else(
        || result.to_string(),
        |rest| format!("{rest}{}", alpha_page::REPORT),
    )
}

/// What the start file must say at the end of a start whose record is `log`: the kernel's own result, the checks that
/// failed, those that had nothing to test, each with its reason (TASKS item 430), the parts that did not work, and the
/// checks not measured and not checked. A late timer is no fault by itself, and so it must be told of where the result is
/// a good one, and must not be under any other.
fn told(log: &str) -> Result<String> {
    let result = alpha::recorded(log)?;
    let shown = without_a_window(result);
    let mut told = format!(" started, checked itself and finished. Its result:\n  {shown}\n");
    let verdict = line(log, BOOT_VERDICT).ok_or("the log has no verdict")?;
    if let Some((_, names)) = verdict.split_once("; failed: ") {
        told += &format!("  FAILED: {names}\n");
    }
    for row in log
        .lines()
        .filter_map(|line| line.strip_prefix(RECORDED_EMPTY))
    {
        told += &format!("  Nothing to test: {row}\n");
    }
    if let Some(parts) = line(log, RECORDED_PARTS).and_then(|l| l.strip_prefix(RECORDED_PARTS)) {
        told += &format!("  Did not work, or was not tested: {parts}\n");
    }
    if let Some(names) =
        line(log, RECORDED_UNMEASURED).and_then(|l| l.strip_prefix(RECORDED_UNMEASURED))
    {
        told += &format!("  NOT MEASURED: {names}\n");
        for row in UNMEASURED_TEXT.lines() {
            told += &format!("    {row}\n");
        }
    }
    for unchecked in log
        .lines()
        .filter_map(|line| line.strip_prefix(RECORDED_UNCHECKED))
    {
        told += &not_checked(unchecked);
    }
    if log.contains(LATE_TIMER) && alpha_page::is_good(result) {
        told += SLOW;
    }
    Ok(told + "The full record is in ")
}

/// The start file `file` for a machine that has no test disk, no IOMMU and one processor. What it looks for to find a
/// late timer is in every record, so that it must keep silent about one here.
fn with_less(file: &str) -> Result<String> {
    let [disk, iommu, two] = ["nvme0", "-device intel-iommu,", " -smp 2 "];
    let gone = |line: &&str| line.contains(disk) || line.contains(iommu);
    let found = [disk, iommu, two, LATE_TIMER].map(|word| file.matches(word).count());
    if found != [2, 1, 1, 1] {
        return Err(format!(
            "the start file has the disk, the IOMMU, the processors and the late timer {found:?} times"
        ));
    }
    let kept = file.split_inclusive('\n').filter(|line| !gone(line));
    Ok(kept
        .collect::<String>()
        .replace(two, " -smp 1 ")
        .replace(LATE_TIMER, BOOT_VERDICT))
}

/// Whether the kernel cannot use the software processor of this QEMU.
fn too_old(version: &str) -> bool {
    let first = version.split('.').next().and_then(|n| n.parse().ok());
    first.is_some_and(|first: u32| first < X2APIC_SINCE)
}

/// The first line of `text` that begins so.
fn line<'a>(text: &'a str, begins: &str) -> Option<&'a str> {
    text.lines().find(|line| line.starts_with(begins))
}

/// The checks that failed and must not on a start with `accel`. [`KVM_LACKS`] may under KVM, if what
/// its proof found wrong are the two steps that the boot tests know of KVM, and nothing else.
fn failed_beyond(log: &str, accel: Accel) -> Result<Vec<&str>> {
    let wrong: Vec<&str> = log.lines().filter(|l| l.contains(IOAPIC_FAILED)).collect();
    let limit = matches!(wrong.as_slice(), [first, second]
        if is_pin_limit(first) && first.contains(" not present: ")
            && is_pin_limit(second) && second.contains(" checking source ID "));
    let allowed: &[&str] = if accel == Accel::Kvm && limit {
        &[QEMU_LACKS, KVM_LACKS]
    } else {
        &[QEMU_LACKS]
    };
    verdict_failed_beyond(log, allowed)
}

/// Whether a QEMU that the package is not tested with is held to `marker` too.
fn needed(marker: &str) -> bool {
    marker.starts_with("intuence-boot: kernel signature verified: ")
        || NETWORK
            .iter()
            .any(|begins| marker.starts_with(begins.trim_end()))
        || marker.starts_with("intuence-kernel: alpha: ")
        || marker == BOOT_VERDICT
        || marker == CHECKS_ENDED_LINE
}

/// The kernel read the time of this computer: it is between the two, with some seconds' room for a
/// clock that was read at its edge.
fn right_time(log: &str, since: u64, until: u64) -> Result {
    const ROOM: u64 = 3;
    let said = line(log, WALL_CLOCK).ok_or("the log has no time")?;
    let time = said
        .split_once("(Unix time ")
        .and_then(|(_, rest)| rest.split('.').next()?.parse::<u64>().ok())
        .ok_or_else(|| format!("the time cannot be read: {said:?}"))?;
    if (since.saturating_sub(ROOM)..=until + ROOM).contains(&time) {
        return Ok(());
    }
    Err(format!(
        "the kernel read {} while it was between {} and {}",
        turns::utc(time),
        turns::utc(since),
        turns::utc(until)
    ))
}

fn is_qemu(command: &str) -> bool {
    command.contains("qemu-system-x86_64")
}

/// What the package's machine changes in the boot tests' markers: it has two PCI functions more. Its
/// boot partition is a virtio disk, and not a SATA disk that hangs on the chipset's own controller,
/// and its tablet hangs on a USB controller, which has a PCI Express capability.
pub(crate) fn machine_markers(scenario: &mut Scenario) {
    for (old, new) in [
        (
            "intuence-kernel: PCIe: bus mastering: the firmware left it on for 7 of 7 functions (",
            "intuence-kernel: PCIe: bus mastering: the firmware left it on for 9 of 9 functions (",
        ),
        (
            "intuence-kernel: PCIe: bus mastering: 1 of 7 functions have a PCI Express capability; Transactions Pending clear on 1 of them after waiting ",
            "intuence-kernel: PCIe: bus mastering: 2 of 9 functions have a PCI Express capability; Transactions Pending clear on 2 of them after waiting ",
        ),
        (
            "intuence-kernel: IOMMU: unit 0 at 0xfed90000 (segment 0, 4 KiB of registers): 7 PCI scope(s), I/O APIC 0 (source ID 0xff00)",
            "intuence-kernel: IOMMU: unit 0 at 0xfed90000 (segment 0, 4 KiB of registers): 9 PCI scope(s), I/O APIC 0 (source ID 0xff00)",
        ),
        (
            "intuence-kernel: PCIe: bus mastering: off on all 7 functions before any driver attached: true",
            "intuence-kernel: PCIe: bus mastering: off on all 9 functions before any driver attached: true",
        ),
        (
            "intuence-kernel: PCIe: bus mastering: on for exactly the 2 attached function(s) (00:02.0 domain 1, 00:03.0 domain 2) and the 0 bridge(s) above them, off on the other 5; IOMMU translating true; consistent true",
            "intuence-kernel: PCIe: bus mastering: on for exactly the 2 attached function(s) (00:02.0 domain 1, 00:03.0 domain 2) and the 0 bridge(s) above them, off on the other 7; IOMMU translating true; consistent true",
        ),
        (
            "bus/pci/count=7, block/nvme0/size_mib=16; read back pci count Some(7)",
            "bus/pci/count=9, block/nvme0/size_mib=16; read back pci count Some(9)",
        ),
    ] {
        swap_marker(scenario, old, new.into());
    }
}

/// Its starts run on Windows alone. What it judges by is tested on every system.
#[cfg(any(windows, test))]
#[allow(
    dead_code,
    unused_imports,
    reason = "on this control branch its command begins the try in QEMU's own window"
)]
mod ctrl_c;

/// Its pipe is Windows' alone too, and everything else in it is tested on every system.
#[cfg(any(windows, test))]
mod control_line;

/// Its tests run the job's own script, with functions of bash in the place of programs.
#[cfg(all(test, unix))]
mod installer;

mod its_program;

#[cfg(test)]
mod paths;

/// The start whose picture it judges needs a stand-in that is a POSIX shell script. The judge is tested on every system.
#[cfg(any(unix, test))]
mod refusal_picture;

mod this_computer;

/// Its starts run on Windows alone too, and its table and its judge are tested on every system.
#[cfg(any(windows, test))]
mod typing_records;

/// The package in QEMU's own window, on this control branch alone (TASKS item 425).
#[cfg(windows)]
mod own_window;

/// What it reads in texts, which every system tests.
#[cfg(any(windows, test))]
mod window_record;

#[cfg(test)]
mod tests {
    use framekernel::alpha_page::Picture;
    use framekernel::bootproof::{Answer, Proof, Tally, Why};
    use framekernel::preemption_window::{
        Holders, HoldersLine, Part, Seen, Shares, ThrownAway, WindowLine,
    };

    use super::*;

    fn package(accel: Accel) -> Scenario {
        let base = Settings {
            accel,
            ..Settings::default()
        };
        alpha::scenario(&base.of_the_package())
    }

    /// A start is held to every failure that a boot test is, but for a timer that came late, and to the line of a start
    /// that had no program.
    #[test]
    fn a_late_timer_alone_is_let_through() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            let mut boot = alpha::scenario(&machine).failures;
            for version in [TESTED, "8.2.2"] {
                let mut start = scenario(&machine, version).failures;
                assert!(!start.contains(&LATE_TIMER));
                // Nor are the words of a check not measured, which `unmeasured` judges (TASKS item 278).
                assert!(!start.contains(&NOT_MEASURED));
                // A check not checked stays a failure here too: a network that is not QEMU's own (TASKS item 288, owner
                // item 496's N1), and keys that nobody sent (TASKS item 429, ADR-0013 Amendment 7's N1).
                assert!(start.contains(&crate::NOT_CHECKED));
                assert!(!boot.contains(&first_program::NO_IMAGE));
                start.retain(|f| *f != first_program::NO_IMAGE);
                start.push(LATE_TIMER);
                start.push(NOT_MEASURED);
                start.sort_unstable();
                boot.sort_unstable();
                assert_eq!(start, boot);
            }
        }
    }

    /// The start with one processor shows the kernel's own lines on its window, and no other processor's (TASKS item 402),
    /// and those on the windows before it that were thrown away (TASKS item 461).
    #[test]
    fn the_window_s_figures_are_the_kernel_s_lines_in_their_order() {
        let shares = Shares {
            workers: [Part { turns: 17, ran: 1 }; 2],
            rest: Part { turns: 17, ran: 1 },
        };
        let window = |cpu: usize| {
            let line = WindowLine {
                cpu,
                boot: cpu == 0,
                workers: [2 * cpu, 2 * cpu + 1],
                shares: Some(shares),
                ticks: 51,
                longest: 1,
                tsc_hz: 1000,
            };
            format!("intuence-kernel: scheduler: {line}")
        };
        let holders = HoldersLine {
            cpu: 0,
            boot: true,
            workers: [0, 1],
            slots: [1, 2],
            holders: &Holders::new(),
            ticks: 2,
            tsc_hz: 1000,
        };
        let mut thrown_away = ThrownAway::default();
        thrown_away.add(Seen {
            cpu: 0,
            workers: [0, 1],
            counts: [9, 8],
            shares: Some(shares),
            ticks: 51,
            longest: 1,
        });
        let thrown_away = thrown_away.line(1, 1000).expect("a processor");
        let shown = [
            "intuence-kernel: APIC timer: 50 interrupts at 100 Hz in 1434 ms".to_string(),
            format!("intuence-kernel: scheduler: {thrown_away}"),
            "intuence-kernel: scheduler: CPU 0: workers 0 and 1 counted 9 and 8, 51 context switches"
                .to_string(),
            window(0),
            format!("intuence-kernel: scheduler: {holders}"),
        ];
        let mut log = shown.to_vec();
        log.insert(1, "intuence-kernel: wall clock: ".into());
        log.push(window(1));
        assert_eq!(window_figures(&log.join("\r\n")), shown);
        assert!(window_figures("intuence-kernel: scheduler: window of 517 ms, run 1").is_empty());
    }

    /// Each line of the timer's proof, whole and in its order, whatever stands between them; and a record without one says
    /// that it has none (TASKS item 435).
    #[test]
    fn a_start_shows_every_line_of_its_timer_s_proof() {
        let shown = [
            "intuence-kernel: APIC timer: run 1: brackets from 0 ns, steps to 154 us; spoilt: 1 gap",
            "intuence-kernel: APIC timer: run 1 of 4 took 49 of 50 interrupts in 2000 ms (period 999903 ppm), late under a hypervisor, measured again",
            "intuence-kernel: APIC timer: run 2: brackets from 0 ns, steps to 21 us; spoilt: 0 gap",
            "intuence-kernel: APIC timer: 50 interrupts at 100 Hz in 502 ms (initial count 625293)",
        ];
        let others = [
            "BdsDxe: starting Boot0001",
            "intuence-kernel: begins: APIC timer",
            "intuence-kernel: APIC timer calibrated against the PIT: 62516 kHz (divide by 16), TSC 1000 MHz",
            " intuence-kernel: APIC timer: not at a line's beginning",
        ];
        let mut log = others.to_vec();
        for (at, line) in shown.into_iter().enumerate() {
            log.insert(2 * at + 1, line);
        }
        let head = "xtask: package-test: its record has";
        for end in ["\n", "\r\n"] {
            assert_eq!(
                timer_said(&log.join(end)),
                format!(
                    "{head} 4 line(s) of the timer's proof\n  | {}",
                    shown.join("\n  | ")
                )
            );
            assert_eq!(
                timer_said(&others.join(end)),
                format!("{head} 0 line(s) of the timer's proof")
            );
        }
        assert_eq!(timer_said(""), timer_said(&others.join("\n")));
    }

    #[test]
    fn every_marker_the_package_s_machine_changes_is_there() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            let markers = package(accel).markers;
            let missing = |m: &&String| m.starts_with("xtask: ");
            assert_eq!(markers.iter().find(missing), None);
            let seven = |m: &&String| m.contains("7 functions") || m.contains("count=7");
            assert_eq!(markers.iter().find(seven), None);
        }
    }

    /// The package has the program's file (TASKS item 275). So a start asks for what `boot-alpha` asks for: that the
    /// loader verified it and the kernel listed it, each line that the check "sealed image" says when it had an image,
    /// and the one run of the program. With every QEMU it fails at the line that there was none, and none of the lines
    /// that it asks for is that line.
    #[test]
    fn the_package_s_start_asks_for_its_program() {
        let sealed = [
            "intuence-kernel: sealed image: a map of its ",
            "intuence-kernel: code integrity: page ",
        ];
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            for version in [TESTED, "8.2.2"] {
                let start = scenario(&machine, version);
                assert_eq!(
                    start.markers.iter().find(|m| m.starts_with("xtask: ")),
                    None
                );
                assert!(
                    start.failures.contains(&first_program::NO_IMAGE),
                    "{version}"
                );
                let none = |m: &&String| first_program::NO_IMAGE.starts_with(m.as_str());
                assert_eq!(start.markers.iter().find(none), None, "{version}");
            }
            let start = scenario(&machine, TESTED).markers;
            let at = |line: &str| start.iter().position(|m| m.starts_with(line));
            let of_the_file = [
                first_program::VERIFIED,
                first_program::COST,
                crate::HANDOVER_LINE,
                first_program::LISTED,
                first_program::ONE_LISTED,
                crate::BOOT_STEPS_LINE,
            ];
            let places: Vec<_> = of_the_file.iter().map(|line| at(line)).collect();
            assert!(places.iter().all(Option::is_some), "{places:?}");
            assert!(places.is_sorted(), "{places:?}");
            for line in sealed {
                assert!(at(line).is_some(), "{line:?}");
            }
            // Each line that begins with the name of one of the two checks is asked for as the alpha's boot does.
            let of_the_checks = |markers: &[String]| -> Vec<String> {
                let names = [Proof::SealedImage, Proof::FirstFile]
                    .map(|proof| format!("intuence-kernel: {}: ", proof.name()));
                let named = markers
                    .iter()
                    .filter(|m| names.iter().any(|name| m.starts_with(name)));
                named.cloned().collect()
            };
            let asked = of_the_checks(&start);
            assert_eq!(asked, of_the_checks(&alpha::scenario(&machine).markers));
            let waits = "intuence-kernel: program from its file: the program waits until the checks have ended, and holds ";
            assert_eq!(asked.last().map(String::as_str), Some(waits));
        }
    }

    /// TASKS item 275, the Chief Security Architect's sixth fault: the package's start is held to each line that the check
    /// "sealed image" says when it had an image. They stand here by hand, in the kernel's words and in its order, and
    /// the record is what a good start of `boot-alpha` has to say. So this fails if the package's start asks for the
    /// lines of a start without a program, and if one of the eleven is no longer asked for.
    #[test]
    fn a_start_without_one_of_sealed_image_s_lines_is_refused() {
        const LINES: [&str; 11] = [
            "sealed image: a map of its ",
            "sealed image: it was refused a change of the mapping to be written: ",
            "sealed image: what it sent of the first ",
            "sealed image: it called a ret in page ",
            " ns once it is in, each with the proof's own loop, over ",
            "sealed image: through handles with every right it was not mapped writable, here or in another process, nor executable but for the ",
            "sealed image: of pages mapped to be read, a write of one that was not in ended its thread: ",
            "sealed image: with the list of hashes moved by one, under the listed root, a read of a page ended its thread with an integrity fault: ",
            " pages were each unmapped as soon as the comparison of them had begun: nothing was left in, and a program that came too late faulted, ",
            "sealed image: two threads had its first page read without pause while it was mapped and unmapped, every other time once both had read it and otherwise at once: ",
            " comparisons that a touch had made in this boot, ",
        ];
        const ROUTED: &str = " PIT interrupts routed through the I/O APIC in ";
        // KVM lets the interrupts of these two lines through, so a start under it expects both to end as failed. They are
        // from a record under KVM (run 47278680600). The start asks for them in pieces, one behind the other.
        const MISSING: &str = "intuence-kernel: I/O APIC: IRTE 5 not present: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        const SOURCE: &str = "intuence-kernel: I/O APIC: IRTE 5 checking source ID 0xff01 instead of 0xff00: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        // A line that ends as they do and is neither.
        const OTHER: &str = "intuence-kernel: I/O APIC: remapped: 3 PIT interrupts arrived on CPU 1 (APIC ID 1) through IRTE 5 in 2000 ms, 0 on other CPUs; fault recorded: none; consistent false: I/O APIC failed";
        const PIECES: [&str; 7] = [
            " not present: ",
            "; fault recorded: none; IRTE restored, ",
            " again: true; consistent false: I/O APIC failed",
            "intuence-kernel: I/O APIC: IRTE ",
            " checking source ID 0xff01 instead of 0xff00: ",
            "; fault recorded: none; IRTE restored, ",
            " again: true; consistent false: I/O APIC failed",
        ];
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            let start = scenario(&machine, TESTED);
            let judged = |record: &[String]| {
                let log = record.join("\n") + "\n";
                let markers: Vec<&str> = start.markers.iter().map(String::as_str).collect();
                // As a real start is judged: the two lines under KVM are taken out before a failure is looked for.
                let looked_at = accel.judged(&log);
                let verdict = crate::verdict_so_far(&looked_at, &log, &start.failures, &markers);
                at_its_end(verdict, &log, &start)
            };
            let mut good = alpha::scenario(&machine).markers;
            assert!(!good.iter().any(|line| line == first_program::NO_IMAGE));
            // The start asks for the middle of this one line, and the judge then reads the line whole. So the record
            // has all of it, as the kernel prints it. Three starts of ours printed this time on 2026-12-30.
            let middles: Vec<usize> = (0..good.len()).filter(|&at| good[at] == ROUTED).collect();
            assert_eq!(middles.len(), 1, "{accel:?}: {ROUTED:?}");
            good[middles[0]] = format!("intuence-kernel: I/O APIC: 20{ROUTED}203 ms");
            match accel {
                // Only a whole line is taken out, so the record has both of them whole, in the place of their pieces.
                Accel::Kvm => {
                    let begins: Vec<usize> = (0..good.len())
                        .filter(|&at| good[at] == PIECES[0])
                        .collect();
                    assert_eq!(begins.len(), 1, "{:?}", PIECES[0]);
                    let pieces = begins[0]..begins[0] + PIECES.len();
                    assert_eq!(good[pieces.clone()], PIECES);
                    drop(good.splice(pieces, [MISSING, SOURCE].map(String::from)));
                }
                Accel::Tcg => {
                    let failed = good.iter().find(|line| line.contains(": I/O APIC failed"));
                    assert_eq!(failed, None);
                }
            }
            assert_eq!(judged(&good), Ok(()), "{accel:?}");

            if accel == Accel::Kvm {
                // The two lines are let through only as they are. The judge of a running start refuses one of them that is
                // cut in two, though each piece that the start asks for is still there, and it refuses any other line that
                // ends so.
                let refused: Result =
                    Err(r#"the serial output contains ": I/O APIC failed""#.into());
                let at = good.iter().position(|line| line == MISSING).unwrap();
                let (begin, end) = MISSING.split_at(MISSING.find(" again: true").unwrap());
                let mut cut = good.clone();
                cut[at] = end.into();
                cut.insert(at, begin.into());
                assert_eq!(judged(&cut), refused);
                let mut beside = good.clone();
                beside.insert(at, OTHER.into());
                assert_eq!(judged(&beside), refused);
                // It looks at each line by itself, so it lets one of the two through twice. What refuses that, once the
                // start has ended, is `failed_beyond`: it wants exactly these two.
                let twice = format!(
                    "{MISSING}\n{SOURCE}\n{MISSING}\n{BOOT_VERDICT}degraded: 83 of 84 proofs passed; failed: {KVM_LACKS}\n"
                );
                assert_eq!(failed_beyond(&twice, accel), Ok(vec![KVM_LACKS]));
            }

            let mut before = 0;
            for words in LINES {
                let places: Vec<usize> = (0..good.len())
                    .filter(|&at| good[at].contains(words))
                    .collect();
                assert_eq!(places.len(), 1, "{accel:?}: {words:?}");
                assert!(places[0] > before, "{accel:?}: {words:?}");
                before = places[0];
                let mut less = good.clone();
                let gone = less.remove(before);
                let refused = judged(&less).expect_err(words);
                assert_eq!(refused, format!("first missing marker {gone:?}"));
            }

            // The line that there was no image is refused by itself, beside every line that the start asks for.
            let mut more = good.clone();
            more.insert(before, first_program::NO_IMAGE.into());
            assert!(judged(&more).is_err(), "{accel:?}");
        }
    }

    /// A QEMU that the package is not tested with is held to the same order of fewer lines.
    #[test]
    fn another_qemu_is_held_to_the_network_the_picture_and_the_verdict() {
        for accel in [Accel::Tcg, Accel::Kvm] {
            let mut markers = package(accel).markers;
            markers.retain(|marker| needed(marker));
            let begins: Vec<&str> = markers
                .iter()
                .map(|m| m.get(..40).unwrap_or(m.as_str()))
                .collect();
            assert_eq!(
                begins,
                [
                    "intuence-boot: kernel signature verified",
                    "intuence-kernel: virtio-net: 52:54:00:aa",
                    "intuence-kernel: virtio-net TX: ",
                    "intuence-kernel: virtio-net ping: 10.0.2",
                    "intuence-kernel: virtio-net TFTP: initra",
                    "intuence-kernel: virtio-net initramfs: t",
                    "intuence-kernel: boot verdict: ",
                    "intuence-kernel: alpha: the picture is o",
                    "intuence-kernel: alpha: the picture: wor",
                    framekernel::alpha_page::RECORDED,
                    CHECKS_ENDED_LINE,
                ]
            );
        }
    }

    /// TASKS item 428: a start's status is held to its record's result: 0 for each of the two good ones, and 1 for any
    /// other, one that is cut and one that nobody has written yet among them.
    #[cfg(unix)]
    #[test]
    fn a_start_s_status_is_held_to_its_result() {
        use std::os::unix::process::ExitStatusExt;

        let texts = package::texts();
        let expected = format!("1 of 2 checks passed. 1 FAILED, {}", texts.expected);
        let reports = format!("1 of 2 checks passed. 1 FAILED. {}", alpha_page::REPORT);
        for (result, right) in [
            (texts.passed.as_str(), 0),
            (expected.as_str(), 0),
            (reports.as_str(), 1),
            ("1 of 2 checks passed.", 1),
            ("1 of 2 checks passed. Please start it again.", 1),
        ] {
            let log = format!("{}{result}\n{}\n", texts.result, texts.last_line);
            for status in [0, 1, 130] {
                let ended = ended_as_its_result(ExitStatus::from_raw(status << 8), &log);
                assert_eq!(ended.is_ok(), status == right, "{status}: {result:?}");
            }
        }
        // No status is right for a record that has no result.
        assert!(ended_as_its_result(ExitStatus::from_raw(0), &texts.last_line).is_err());
    }

    /// TASKS item 428: each line that ends a start is found in a finished record, wherever it stands.
    #[test]
    fn a_finished_record_has_no_line_that_ends_a_start() {
        let texts = package::texts();
        let good = format!("{}{}\n{}\n", texts.result, texts.passed, texts.last_line);
        assert_eq!(has_no_stop(&good), Ok(()));
        for stop in package::STOPS.all() {
            for log in [format!("{stop}\n{good}"), format!("{good}{stop}\n")] {
                let said = has_no_stop(&log).unwrap_err();
                assert!(said.contains(&format!("{stop:?}")), "{said}");
            }
        }
    }

    /// The records of run 47278680600, where the package was started under KVM for the first time.
    #[test]
    fn under_kvm_one_check_more_may_fail_and_only_by_its_two_lines() {
        const MISSING: &str = "intuence-kernel: I/O APIC: IRTE 5 not present: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        const SOURCE: &str = "intuence-kernel: I/O APIC: IRTE 5 checking source ID 0xff01 instead of 0xff00: 10 interrupts arrived in 100 ms; fault recorded: none; IRTE restored, 5 interrupts arrived on CPU 1 (APIC ID 1) again: true; consistent false: I/O APIC failed";
        let failed = |accel, lines: &[&str], names: &str| {
            let passed = 84 - names.split(", ").count();
            let log = format!(
                "{}\n{BOOT_VERDICT}degraded: {passed} of 84 proofs passed; failed: {names}\n",
                lines.join("\n")
            );
            failed_beyond(&log, accel).unwrap().join(", ")
        };
        let known = [MISSING, SOURCE];
        for names in [
            "remapped I/O APIC",
            "speculation controls, remapped I/O APIC",
            "speculation controls",
        ] {
            assert_eq!(failed(Accel::Kvm, &known, names), "", "{names}");
        }

        // Another check beside it, one of the same device too.
        for other in ["I/O APIC routing", "rasterizer", "NVMe (no storage)"] {
            let names = format!("{other}, remapped I/O APIC");
            let name = other.split(" (").next().unwrap();
            assert_eq!(failed(Accel::Kvm, &known, &names), name);
        }
        // The same check by other lines: one of the two gone or twice, one that is not KVM's, a
        // third beside them, or none.
        let blocked = MISSING.replace("fault recorded: none", "fault recorded: source ID 0x0010");
        let lost = SOURCE.replace("again: true", "again: false");
        let third = "intuence-kernel: I/O APIC: remapped: 3 PIT interrupts arrived on CPU 1 (APIC ID 1) through IRTE 5 in 2000 ms, 0 on other CPUs; fault recorded: none; consistent false: I/O APIC failed";
        for lines in [
            &[MISSING][..],
            &[SOURCE],
            &[MISSING, MISSING],
            &[&blocked, SOURCE],
            &[MISSING, &lost],
            &[third, MISSING, SOURCE],
            &[third],
            &[],
        ] {
            let names = "speculation controls, remapped I/O APIC";
            assert_eq!(failed(Accel::Kvm, lines, names), KVM_LACKS, "{lines:?}");
        }
        // And with the software processor never.
        assert_eq!(failed(Accel::Tcg, &known, KVM_LACKS), KVM_LACKS);
        assert_eq!(failed(Accel::Tcg, &[], QEMU_LACKS), "");
    }

    #[test]
    fn what_the_start_file_took_is_read_from_its_words() {
        let words = "Intuence Operating System\nQEMU: 11.1.3. Intuence Operating System was tested with 11.1.3.\n";
        assert!(chosen(words).is_none());
        let software = format!("{words}Processor: QEMU's software processor, which is slower.\n");
        let found = chosen(&software).unwrap();
        assert_eq!(
            (found.version.as_str(), found.accel),
            ("11.1.3", Accel::Tcg)
        );
        let own = format!("{words}Processor: this computer's own, through KVM.\n");
        assert_eq!(chosen(&own).unwrap().accel, Accel::Kvm);
    }

    /// TASKS item 460: what is printed of a refused start says behind its record how late this computer was. How late is
    /// not asked here. The start is made up: it never ran, and has only what its two files say.
    #[test]
    fn a_refused_start_says_how_late_this_computer_was() {
        let folder = env::temp_dir().join(format!("a refused start {}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let (said, record) = (folder.join("said.txt"), folder.join(LOG));
        fs::write(
            &said,
            "QEMU: 11.2.0. Intuence Operating System was tested with it.\nProcessor: QEMU's software processor, which is slower.\n",
        )
        .unwrap();
        fs::write(&record, "the record's last line\n").unwrap();
        let began = Instant::now();
        let mut start = Start {
            pid: 0,
            running: None,
            over: None,
            said,
            record,
            began,
            since: 0,
            until: Duration::ZERO,
            qemus: Vec::new(),
            computer: this_computer::Watch::since(began),
        };
        let said = start.said_in_full();
        fs::remove_dir_all(&folder).unwrap();
        let (before, behind) = said.split_once("\n--- this computer ---\n").unwrap();
        assert!(
            before.trim_end().ends_with("the record's last line"),
            "{said}"
        );
        assert!(
            behind.starts_with("xtask: package-test: this computer"),
            "{said}"
        );
        assert!(
            behind.contains("nothing is judged by it (TASKS item 460)\n--- QEMU ---\n"),
            "{said}"
        );
    }

    /// The start files look for the end of the kernel's own line that refuses its timer, and so does every boot that
    /// `cargo xtask` judges (TASKS item 269).
    #[test]
    fn the_refused_timer_s_words_are_the_kernel_s() {
        let timer = include_str!("../../../framekernel/frame/src/timer.rs");
        assert_eq!(
            timer
                .matches(&format!("){}\",", crate::TIMER_WRONG))
                .count(),
            1
        );
        assert!(crate::boot_failures().contains(&crate::TIMER_WRONG));
        assert_eq!(crate::package::texts().timer_wrong, crate::TIMER_WRONG);
    }

    /// The marker of a start without a program is the kernel's own line, whole (TASKS item 430). The test of the
    /// package's start asks for the constant alone, so without this one only a real start would show other words.
    #[test]
    fn the_line_of_a_start_without_a_program_is_the_kernel_s() {
        let proof = include_str!("../../../framekernel/src/ipc_proof/sealed_image.rs");
        let line = first_program::NO_IMAGE;
        assert_eq!(proof.matches(&format!("\"{line}\"")).count(), 1);
        // And what it gives as the reason are the words of the kernel's table.
        let row = bootproof::CAN_BE_EMPTY
            .iter()
            .find(|row| row.proof == Proof::SealedImage)
            .expect("its row");
        let why = row.words(Why::DidNotWork).expect("its words");
        assert!(line.contains(&format!(": {why}, so ")), "{line}");
    }

    /// The words [`chosen`] reads are the start file's.
    #[test]
    fn the_start_file_says_what_is_read() {
        let texts = alpha_package::launcher::Texts {
            name: "N".into(),
            snapshot: ", s".into(),
            label: alpha_package::contents::Label::Unmarked,
            version: "V".into(),
            limits: Vec::new(),
            result: "r".into(),
            passed: "o".into(),
            expected: "e".into(),
            parts: "p".into(),
            verdict: "v".into(),
            last_line: "l".into(),
            late: "t".into(),
            timer_wrong: "x".into(),
            too_little: "m".into(),
            too_little_at_most: "a".into(),
            too_little_free: "f".into(),
            unmeasured: "u".into(),
            unmeasured_text: vec!["w".into()],
            empty: "n".into(),
            unchecked: "c".into(),
            keys_came: "k".into(),
            again: "g".into(),
            report: "h".into(),
            again_text: vec!["i".into()],
            ..package::texts()
        };
        let files = alpha_package::launcher::write(&texts);
        let script = files.iter().find(|f| f.name == "start.sh").unwrap();
        let script = String::from_utf8_lossy(&script.bytes);
        for words in [
            "say \"QEMU: $version. N was tested with ",
            "say \"Processor: this computer's own, through KVM.\"",
            "say \"Processor: QEMU's software processor,\" ",
            "say \"\" \"N started, checked itself and finished. Its result:\" \"  $shown\"",
            // Without a window it asks for a report where the system asks for a new start (TASKS item 429).
            "    if [ $window = no ]; then\n        case $shown in\n        *'g') shown=\"${shown%g}h\" ;;\n",
            "        say \"  Not checked: $unchecked\"\n        [ \"$unchecked\" = 'k' ] || continue\n",
            &format!(
                "            say \"{}\"\n",
                NO_PERSON
                    .trim_end()
                    .replace('\n', "\" \\\n                \"")
            ),
            // Ctrl+C: "Stopped." first, through the rows of a start that had not finished (TASKS item 338).
            "unfinished \"Stopped.\"",
            "if [ \"$1\" = \"It ended before N had finished.\" ]; then say \"\"; else say \"\" \"$1\"; fi",
            "\"It is already running from this folder, ",
            &format!("\"{}$left.\"", STILL_RUNS.replace('\n', "\" \"")),
            "\"  kill $left\"",
            &SLOW.trim().replace('\n', "\" \\\n                \""),
            &format!("    stop \"{}\"\n", NOT_BOTH.trim().replace('\n', "\" \"")),
        ] {
            assert!(script.contains(words), "{words}");
        }
        let windows = files.iter().find(|f| f.name == "start.cmd").unwrap();
        let windows = String::from_utf8_lossy(&windows.bytes);
        assert!(windows.contains(&format!("\r\necho {}\r\n", NOT_HERE.trim())));
    }

    /// TASKS item 338, after the pull request's first run on Windows: each change that package-test makes to a start
    /// file is in both start files, as the package fills them, in one place each, so that a start on Windows gets the
    /// 64 MiB and the processor below the baseline as a start elsewhere does. The control: a change that is nowhere, or
    /// twice, is refused.
    #[test]
    fn each_change_to_a_start_file_is_in_one_place_of_either() {
        let files = alpha_package::launcher::write(&crate::package::texts());
        for name in ["start.sh", "start.cmd"] {
            let file = files.iter().find(|file| file.name == name).expect(name);
            let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
            for changes in [
                less_memory(name),
                memory_alone(name, "1G"),
                memory_alone(name, "1T"),
                below_the_baseline(name),
                without_its_check(name),
                without_filter(name),
                vec![firmware_at(name, "run/package-test-none.fd")],
            ] {
                let changed = rewritten(&text, &changes).unwrap_or_else(|e| panic!("{name}: {e}"));
                for (from, to) in &changes {
                    assert!(
                        !changed.contains(from.as_str()) && changed.contains(to.as_str()),
                        "{name}: {from:?}"
                    );
                }
            }
            // The start file's own line that begins with -m then has the amount that was asked for.
            for (changes, amount) in [
                (less_memory(name), "-m 64M "),
                (memory_alone(name, "1G"), "-m 1G "),
                (memory_alone(name, "1T"), "-m 1T "),
            ] {
                let memory = rewritten(&text, &changes).expect("the memory");
                let lines = memory
                    .lines()
                    .filter(|line| line.trim_start().starts_with(amount));
                assert_eq!(lines.count(), 1, "{name}: {amount}");
            }
        }
        let cmd = files.iter().find(|file| file.name == "start.cmd");
        let cmd = String::from_utf8(cmd.expect("start.cmd").bytes.clone()).expect("UTF-8");
        assert_ne!(
            rewritten(&cmd, &without_question()).expect("the question"),
            cmd
        );
        assert_eq!(
            rewritten("a b", &[("a".into(), "c".into())]).expect("one"),
            "c b"
        );
        assert!(rewritten("a b", &[("x".into(), "c".into())]).is_err());
        assert!(rewritten("a a", &[("a".into(), "c".into())]).is_err());
    }

    /// TASKS item 444: the pictures of a typed start go where QEMU's control line on Windows can name them. In the package's
    /// own folder it couldn't.
    #[test]
    fn a_typed_start_s_pictures_go_where_windows_can_name_them() {
        let build = target_dir();
        let named = |path: &Path| {
            control_line::in_quotation_marks(path.strip_prefix(&build).expect("in the build's"))
        };
        assert_eq!(
            named(&typed_picture()),
            Ok("\"package/typed.ppm\"".to_string())
        );
        let in_it = build.join("package").join(FOLDER).join("typed.ppm");
        assert!(named(&in_it).is_err());
    }

    /// TASKS item 444: a start that ends well says nothing behind the row on its full record, but for the last question on
    /// Windows. A row more is refused, and so is the row of a record with gaps.
    #[test]
    fn a_whole_record_s_row_is_the_last_one() {
        let good = "It started, checked itself and finished. Its result:\n  89 of 89 checks passed.\nThe full record is in intuence-log.txt, in this folder.\n";
        // As `cmd.exe` wrote it on Windows on 2027-01-01, and with a row that has no space in it.
        let asked = |rows: &str| format!("{rows} \nPress any key to continue . . . \n");
        assert!(ends_with_the_full_record(good, false));
        assert!(ends_with_the_full_record(&asked(good), true));
        assert!(ends_with_the_full_record(
            &format!("{good}\nPress any key to continue . . . "),
            true
        ));
        // A row behind the question, and a word in the row before it.
        assert!(!ends_with_the_full_record(
            &(asked(good) + "Please report it.\n"),
            true
        ));
        assert!(!ends_with_the_full_record(
            &asked(good).replace(" \nPress", " x\nPress"),
            true
        ));
        for wrong in [
            format!("{good}START-HERE.txt says how.\n"),
            format!("{good}\nPlease report it.\n"),
            good.replace("The full record is", "The record is"),
            good.replace("The full record is", "  The full record is"),
            String::new(),
        ] {
            assert!(!ends_with_the_full_record(&wrong, false), "{wrong:?}");
            assert!(
                !ends_with_the_full_record(&asked(&wrong), true),
                "{wrong:?}"
            );
        }
        // Without the question on Windows, and with one elsewhere.
        assert!(!ends_with_the_full_record(good, true));
        assert!(!ends_with_the_full_record(&asked(good), false));
    }

    /// TASKS item 444: a typed start on Windows changes the one line of `start.cmd` that starts QEMU in a window, and in it
    /// the window and the monitor alone. The machine and the record are the package's own.
    #[test]
    fn a_typed_start_on_windows_has_a_pipe_in_the_window_s_place() {
        let files = alpha_package::launcher::write(&crate::package::texts());
        let cmd = files.iter().find(|file| file.name == "start.cmd");
        let cmd = String::from_utf8(cmd.expect("start.cmd").bytes.clone()).expect("UTF-8");
        let changed = rewritten(&cmd, &piped("intuence-typed-7")).expect("the window's line");
        assert_eq!(cmd.lines().count(), changed.lines().count());
        let differ: Vec<_> = cmd
            .lines()
            .zip(changed.lines())
            .filter(|(old, new)| old != new)
            .collect();
        let line = |shown: &str| {
            format!(
                "\"%qemu%\" %machine% {shown} -serial file:{LOG} >{RUN_FOLDER}\\qemu-said.txt 2>&1"
            )
        };
        let old = line("-display %display% -monitor none");
        let new = line(
            "-display none -chardev pipe,id=typed,path=intuence-typed-7 -mon chardev=typed,mode=readline",
        );
        assert_eq!(differ, [(old.as_str(), new.as_str())]);
    }

    /// The pipe's end says `sendkey` itself, so it gets each key's name alone, with its pause. An order that presses no key
    /// is refused.
    #[test]
    fn the_keys_of_a_typed_start_are_named_without_their_order() {
        let orders = [("sendkey a", 300), ("sendkey esc", 0)];
        assert_eq!(keys_of(&orders), Ok(vec![("a", 300), ("esc", 0)]));
        assert_eq!(
            keys_of(&[("sendkey a", 300), ("info mice", 0)]),
            Err("\"info mice\" presses no key".to_string())
        );
    }

    /// TASKS item 390: the copy of QEMU's firmware alone is let off [`HOMES`], and off nothing else; every other file,
    /// QEMU's words among them, is held to every mark.
    #[test]
    fn only_the_firmware_s_copy_may_name_another_computer_s_home() {
        let marks = host_marks(Path::new("the package"));
        let homes = marks.iter().filter(|(kind, _)| *kind == HOMES).count();
        assert_eq!(homes, 3);
        let run = Path::new(RUN_FOLDER);
        let firmware = marks_for(&run.join(launcher::FIRMWARE_CODE), &marks);
        assert_eq!(firmware.len(), marks.len() - homes);
        for (_, place) in marks.iter().filter(|(kind, _)| *kind == HOMES) {
            assert_eq!(holds_a_mark(place.as_bytes(), &marks), Some(HOMES));
            assert!(holds_a_mark(place.as_bytes(), &firmware).is_none());
        }
        assert!(holds_a_mark(b"the package/x", &firmware).is_some());
        for name in ["qemu-said.txt", FIRMWARE_VARIABLES, FIRMWARE_VARIABLES_FROM] {
            assert_eq!(marks_for(&run.join(name), &marks), marks, "{name}");
        }
        assert_eq!(marks_for(Path::new(LOG), &marks), marks);
        assert_eq!(marks_for(Path::new(launcher::FIRMWARE_CODE), &marks), marks);
    }

    /// SF-47: the bytes that a terminal could act on are found wherever they stand, as bytes and not as text; a line's
    /// end is none, and a CR elsewhere is one.
    #[test]
    fn a_byte_that_a_terminal_could_act_on_is_found() {
        assert!(unprintable(b"").is_empty());
        assert!(unprintable(b"a ~\r\nb\n").is_empty());
        assert_eq!(unprintable(b"a\rb\n"), b"\r");
        assert_eq!(unprintable(b"\x1b[2J\0\t\n\x7f\x9b"), b"\x1b\0\t\x7f\x9b");
        assert_eq!(unprintable("\u{a7}".as_bytes()), [0xc2, 0xa7]);
        // Each of what the starts plant has bytes that are found, ESC first.
        for front in ["", AT_THE_FRONT] {
            let planted = special_every(front);
            assert_eq!(unprintable(planted.as_bytes()).first(), Some(&0x1b));
        }
    }

    /// The starts of [`planted_records`] whose rows say text of the record's that has characters outside printable ASCII,
    /// each with the number of its rows that do.
    const SHOWS_THE_FILTER: &[(&str, usize)] = &[
        ("1", 7),
        ("2", 1),
        ("3", 1),
        ("4", 1),
        ("6", 1),
        ("7", 1),
        ("8a", 1),
        ("9a", 1),
        ("10a", 1),
        ("11a", 1),
        ("13", 1),
        ("15", 1),
        ("19a", 1),
        ("20a", 1),
        ("26a", 1),
        ("28", 1),
    ];

    /// The other starts, none of whose rows does, each with the reason.
    const LEFT_OUT: &[(&str, &str)] = &[
        (
            "5",
            "it names a feature of the processor, in the start file's own words",
        ),
        ("8", "its row ends before them, and 8a has them in front"),
        ("9", "its row ends before them, and 9a has them in front"),
        ("10", "its row ends before them, and 10a has them in front"),
        ("11", "its row ends before them, and 11a has them in front"),
        (
            "12",
            "its line is printable and has to come out unchanged; 13, 15 and 28 go the same way",
        ),
        ("14", "it says two figures of the line, as digits"),
        ("16", "it says two figures of the line, as digits"),
        ("17", "its line has no figures that it could say"),
        ("18", "its line has no figures that it could say"),
        ("19", "its row ends before them, and 19a has them in front"),
        ("20", "its row ends before them, and 20a has them in front"),
        ("21", "it says nothing of the firmware's"),
        ("22", "its record has nothing in it"),
        ("23", "it says the start file's own words alone"),
        ("24", "its result has to be a sentence of the system's"),
        ("25", "its result has to be a sentence of the system's"),
        ("26", "its row ends before them, and 26a has them in front"),
        ("27", "it says the start file's own words alone"),
        ("29", "its record has the system's own words alone"),
    ];

    /// The numbers of the starts that break a rule of `each_row_that_says_the_record_s_text_shows_the_filter`, for the
    /// start file and the code page that `windows` and `per_character` name, with `front` before the planted text. First,
    /// those of which more or fewer rows than [`SHOWS_THE_FILTER`] says differ from what a start file whose filter does
    /// nothing would say; none may in one that is left out. Then those of which such a row lacks a part of
    /// [`AT_THE_FRONT`], but for 13 and 15, which have other characters. Last, those on neither list, or on both.
    fn starts_refused(windows: bool, per_character: bool, front: &str) -> [Vec<String>; 3] {
        let piece = as_said(AT_THE_FRONT.trim_end(), per_character);
        let filtered = |text: &str| as_said(text, per_character);
        let starts = planted_for(windows, &filtered, front);
        let without = planted_for(windows, &str::to_owned, front);
        let mut refused = [Vec::new(), Vec::new(), Vec::new()];
        for (start, open) in starts.iter().zip(&without) {
            let number = start.number.as_str();
            let shows = SHOWS_THE_FILTER.iter().find(|(name, _)| *name == number);
            let left_out = LEFT_OUT.iter().any(|(name, _)| *name == number);
            let wanted = match (shows, left_out) {
                (Some((_, rows)), false) => *rows,
                (None, true) => 0,
                _ => {
                    refused[2].push(number.to_owned());
                    continue;
                }
            };
            let rows: Vec<&String> = start
                .rows
                .iter()
                .zip(&open.rows)
                .filter(|(row, open)| row != open)
                .map(|(row, _)| row)
                .collect();
            if rows.len() != wanted {
                refused[0].push(number.to_owned());
            } else if !["13", "15"].contains(&number)
                && !rows.iter().all(|row| row.contains(&piece))
            {
                refused[1].push(number.to_owned());
            }
        }
        refused
    }

    /// TASKS item 390 and SF-47: each row that says text of the record's says some of its characters outside printable
    /// ASCII, so that `package-test` sees a filter that does nothing in each such start. It judges what the row says, and
    /// not where the characters stand in the planted line: `start.cmd` ends some rows at the first backquote, and both
    /// start files cut a stop's. The starts whose row ends before such characters stay beside those that have them in
    /// front. The control is the planted text with such characters at its end alone, in all of them.
    #[test]
    fn each_row_that_says_the_record_s_text_shows_the_filter() {
        let numbers = |starts: &[String]| {
            if starts.is_empty() {
                "none".to_owned()
            } else {
                starts.join(", ")
            }
        };
        let mut wrong = Vec::new();
        for (file, windows, per_character) in [
            ("start.sh", false, false),
            ("start.cmd", true, false),
            ("start.cmd on code page 65001", true, true),
        ] {
            let refused = starts_refused(windows, per_character, AT_THE_FRONT);
            if refused.iter().any(|starts| !starts.is_empty()) {
                let [counted, in_part, unlisted] = refused.map(|starts| numbers(&starts));
                wrong.push(format!(
                    "{file}: more or fewer rows than the list says show a filter that does nothing in: {counted}; the piece is not whole in: {in_part}; on neither list, or on both: {unlisted}"
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert_eq!(
            planted_records().len(),
            SHOWS_THE_FILTER.len() + LEFT_OUT.len()
        );
        let [counted, ..] = starts_refused(false, false, "");
        assert_eq!(
            counted,
            ["8a", "9a", "10a", "11a", "19a", "20a", "26a", "28"]
        );
        for per_character in [false, true] {
            let [counted, ..] = starts_refused(true, per_character, "");
            assert_eq!(
                counted,
                [
                    "3", "4", "6", "7", "8a", "9a", "10a", "11a", "19a", "20a", "26a", "28"
                ]
            );
        }
    }

    /// TASKS item 424: the ending of a start with too little memory is named by the system's last word on it, from its
    /// line's beginning on. The controls: a word in neither form, one further on in its line, and none.
    #[test]
    fn the_ending_with_too_little_memory_is_named_by_the_system_s_last_word() {
        use framekernel::bootproof::{TOO_LITTLE_AT_MOST, TOO_LITTLE_FREE, TOO_LITTLE_MEMORY};
        let word = |between: &str| format!("a: first\n{TOO_LITTLE_MEMORY}12{between}34 MiB\n");
        assert!(memory_ending(&word(TOO_LITTLE_AT_MOST)).starts_with("early"));
        assert!(memory_ending(&word(TOO_LITTLE_FREE)).starts_with("later"));
        for other in [
            word(" MiB here, "),
            format!("a: {TOO_LITTLE_MEMORY}12{TOO_LITTLE_AT_MOST}34 MiB\n"),
            "a: first\n".into(),
        ] {
            assert!(memory_ending(&other).starts_with("another"), "{other}");
        }
    }

    /// The end of a record whose loader wrote `line` last, as real ones have it.
    fn loader_ended(line: &str) -> String {
        let prefix = package::STOPS.loader_prefix;
        format!("{prefix}kernel verified\n{prefix}{line}\nThis start has stopped.\n")
    }

    /// TASKS item 476: the loader's ending is named by its last line, if that says that it could not get memory. The
    /// controls: its line on the program's file, another reason, two of them with half of such a line, one more line of
    /// the loader's, and a line of the kernel's on either side.
    #[test]
    fn the_loader_s_ending_with_too_little_memory_is_named_by_its_own_last_line() {
        use framekernel::bootproof::{TOO_LITTLE_FREE, TOO_LITTLE_MEMORY};
        let stops = package::STOPS;
        let pages = "cannot allocate 1806 pages for the kernel";
        let file = "cannot read \\EFI\\INTUENCE\\KERNEL.VNBF: EFI_OUT_OF_RESOURCES";
        for line in [pages, file, "cannot allocate the kernel stack"] {
            let log = loader_ended(line);
            assert_eq!(loader_without_memory(&log), Some(line));
            assert!(memory_ending(&log).starts_with("in the loader"), "{log}");
        }
        let log = loader_ended(pages);
        let kernel = format!("{}first\n", stops.kernel_prefix);
        // The loader goes on where it had no memory for the program's file alone, so that line ends no start.
        let program = "no program: \\EFI\\INTUENCE\\FIRST.PROGRAM: the file cannot be read: EFI_OUT_OF_RESOURCES";
        let without = format!(
            "{}{TOO_LITTLE_MEMORY}12{TOO_LITTLE_FREE}34 MiB\n",
            loader_ended(program)
        );
        assert_eq!(loader_without_memory(&without), None);
        assert!(memory_ending(&without).starts_with("later"), "{without}");
        for other in [
            loader_ended(program),
            loader_ended("cannot read \\EFI\\INTUENCE\\KERNEL.VNBF: EFI_NOT_FOUND"),
            loader_ended("cannot start it: EFI_OUT_OF_RESOURCES"),
            loader_ended(&format!("it says {pages}")),
            format!("{log}{}it went on\n", stops.loader_prefix),
            format!("{log}{kernel}"),
            format!("{kernel}{log}"),
        ] {
            assert_eq!(loader_without_memory(&other), None, "{other}");
            assert!(memory_ending(&other).starts_with("another"), "{other}");
        }
    }

    /// TASKS item 443: each ending with too little memory asks for its own row. The controls: the other ending's row, and
    /// the row on a changed file alone, which nearly every ending has.
    #[test]
    fn a_start_with_too_little_memory_has_to_say_its_reason() {
        use framekernel::bootproof::{TOO_LITTLE_AT_MOST, TOO_LITTLE_FREE, TOO_LITTLE_MEMORY};
        let word = |between: &str| format!("a: first\n{TOO_LITTLE_MEMORY}12{between}34 MiB\n");
        let early = "Its record,\nintuence-log.txt, says it had too little memory: it could use 12 MiB at most,\nwhere its checks need 34 MiB.\n";
        let later = "Its record,\nintuence-log.txt, says it had too little memory: 12 MiB free as its checks\nbegan, where they need 34 MiB.\n";
        let changed = "It was started with 64 MiB. The start file gives it 512 MiB: start it again\nfrom the start file, unchanged.\n";
        for (between, right, wrong) in [
            (TOO_LITTLE_AT_MOST, early, later),
            (TOO_LITTLE_FREE, later, early),
        ] {
            let log = word(between);
            assert!(says_its_reason(&log, &format!("{right}{changed}")).is_ok());
            for words in [format!("{wrong}{changed}"), changed.into()] {
                assert!(says_its_reason(&log, &words).is_err(), "{words}");
            }
        }
        // Where nobody can name the ending, no row is reason enough (TASKS item 476).
        let map = "Its record, intuence-log.txt, says:\n  no usable region can hold it\n";
        for words in [map, early, later, changed] {
            assert!(says_its_reason("a: first\n", words).is_err(), "{words}");
        }
    }

    /// TASKS item 476: an ending in the loader asks for its own sentence, with the record's own line below it. The
    /// controls: no sentence, another line, one that goes on, the two other endings' rows, and the changed file's alone.
    #[test]
    fn a_start_that_ends_in_the_loader_has_to_say_so_with_its_line() {
        let changed = "It was started with 64 MiB. The start file gives it 512 MiB: start it again\nfrom the start file, unchanged.\n";
        let said = |line: &str| {
            format!(
                "It ended before Intuence Operating System had started: its loader could not\nget the memory it needs. Its record, intuence-log.txt, says:\n  {line}\n{changed}"
            )
        };
        let line = "cannot allocate 1806 pages for the kernel";
        let log = loader_ended(line);
        assert!(says_its_reason(&log, &said(line)).is_ok());
        for words in [
            said(line).replace("get the memory it needs", "go on"),
            said("cannot allocate 9 pages for the kernel"),
            said(&format!("{line}'s stack")),
            format!(
                "Its record,\nintuence-log.txt, says it had too little memory: it could use 12 MiB at most,\nwhere its checks need 34 MiB.\n{changed}"
            ),
            format!(
                "Its record,\nintuence-log.txt, says it had too little memory: 12 MiB free as its checks\nbegan, where they need 34 MiB.\n{changed}"
            ),
            changed.into(),
        ] {
            assert!(says_its_reason(&log, &words).is_err(), "{words}");
        }
        // Of a line that is too long, both start files say the beginning.
        let long = format!("cannot allocate 9 pages for {}", "x".repeat(60));
        let short = format!("cannot allocate 9 pages for {}...", "x".repeat(45));
        assert!(says_its_reason(&loader_ended(&long), &said(&short)).is_ok());
        assert!(says_its_reason(&loader_ended(&long), &said(&long)).is_err());
    }

    /// TASKS item 403: another build's list has another number for each file that a build makes and leaves every other
    /// line as it was, and what either start file says of it is read to the same names. The controls: a list without
    /// such a file names none, and so do words that call no file damaged.
    #[test]
    fn another_build_s_list_has_other_numbers_for_what_a_build_makes() {
        let files = [
            "LICENSE-MIT",
            "START-HERE.txt",
            "boot/EFI/a.vnbf",
            "bootable.txt",
            "net/b.tar",
            "start.cmd",
            "start.sh",
            "test-disk.img",
        ];
        let in_every_build = |name: &str| ["LICENSE-MIT", "bootable.txt"].contains(&name);
        let number = |name: &str| manifest::sha256(name.as_bytes());
        let mut list = "# A build\n# Source: commit 0123\n".to_owned();
        let mut wanted = list.clone();
        for name in files {
            list += &format!("{}  {name}\n", number(name));
            let other = if in_every_build(name) {
                number(name)
            } else {
                number(&number(name))
            };
            wanted += &format!("{other}  {name}\n");
        }
        let (other, names) = another_build_s(&list);
        assert_eq!(other, wanted);
        let made: Vec<&str> = files
            .into_iter()
            .filter(|name| !in_every_build(name))
            .collect();
        assert_eq!(names, made);
        for (margin, end) in [("", ": FAILED"), ("  ", "")] {
            let rows = made.join(&format!("{end}\n{margin}"));
            let said = format!(
                "First words.\n\nThese files are missing or damaged. Unpack the ZIP file again:\n{margin}{rows}{end}\n\nN was not started.\n"
            );
            assert_eq!(named_as_damaged(&said), made);
        }
        assert_eq!(
            another_build_s("# A build\n"),
            ("# A build\n".to_owned(), Vec::new())
        );
        assert!(named_as_damaged("First words.\n\nN was not started.\n").is_empty());
    }

    /// A late timer must be told of where the result is a good one, and must not be under any other: not where it asks
    /// for a report, and not where it is cut. The parts that did not work have their own line.
    #[test]
    fn a_late_timer_is_told_of_only_where_the_result_is_good() {
        use framekernel::alpha_page::RECORDED;
        let begins = " started, checked itself and finished. Its result:\n";
        let ends = "The full record is in ";
        let failed = "  FAILED: speculation controls\n";
        for (result, parts, says) in [
            ("1 FAILED, as expected here.", None, [failed, SLOW].concat()),
            ("1 FAILED. Please report it.", None, failed.into()),
            ("83 of 84 checks passed.", None, failed.into()),
            ("1 FAILED, as expected he", None, failed.into()),
            (
                "1 FAILED. Please report it.",
                Some("disk, picture"),
                format!("{failed}  Did not work, or was not tested: disk, picture\n"),
            ),
        ] {
            let mut log = format!(
                "{BOOT_VERDICT}degraded: 83 of 84 proofs passed; failed: speculation controls\n{RECORDED}{result}\n"
            );
            if let Some(parts) = parts {
                log += &format!("{RECORDED_PARTS}{parts}\n");
            }
            let in_time = says.replace(SLOW, "");
            assert_eq!(
                told(&log),
                Ok(format!("{begins}  {result}\n{in_time}{ends}"))
            );
            log += LATE_TIMER;
            assert_eq!(told(&log), Ok(format!("{begins}  {result}\n{says}{ends}")));
        }
        let all = "all 84 checks passed.";
        let log = format!("{BOOT_VERDICT}84 of 84 proofs passed\n{RECORDED}{all}\n{LATE_TIMER}");
        assert_eq!(told(&log), Ok(format!("{begins}  {all}\n{SLOW}{ends}")));
        assert!(told(BOOT_VERDICT).is_err() && told(&format!("{RECORDED}x")).is_err());
    }

    /// TASKS item 278: a check not measured is named under the result with the kernel's rows, and is let through only
    /// where the record shows a slow host by another sign; the last line and the job's page name it.
    #[test]
    fn a_check_not_measured_is_told_of_and_needs_a_sign_of_a_slow_host() {
        use framekernel::alpha_page::RECORDED;
        let result = "82 of 84 checks passed. 1 FAILED, 1 not measured. Please report it.";
        let wait = "intuence-kernel: wait queues: timed waits: ticks lost 7 and 2, boot flow away 0 per mille, run 8 of 8 (after a stalled run): wait timing not measured";
        let log = format!(
            "{wait}\n{BOOT_VERDICT}degraded: 82 of 84 proofs passed; not measured: wait timing; failed: speculation controls\n{RECORDED}{result}\n{RECORDED_UNMEASURED}wait timing\n"
        );
        let rows: String = UNMEASURED_TEXT
            .lines()
            .map(|row| format!("    {row}\n"))
            .collect();
        assert_eq!(
            told(&log),
            Ok(format!(
                " started, checked itself and finished. Its result:\n  {result}\n  FAILED: speculation controls\n  NOT MEASURED: wait timing\n{rows}The full record is in "
            ))
        );
        // No word in it calls the result one that needs no report.
        assert!(calming(UNMEASURED_TEXT).is_empty());
        // Without another sign of a slow host, it is a failure; with one, the names.
        let refused = unmeasured(&log).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host"),
            "{refused}"
        );
        // The calibration's disturbed windows are no sign (the coordinating session's check): a record with them
        // alone before eight runs measured again is a failure, as the kernel's flag is not set by them either.
        let calibration = "intuence-kernel: APIC timer calibrated against the PIT: 1000 kHz (divide by 16), TSC 3000 MHz (1024 disturbed windows discarded)\nintuence-kernel: calibration: disturbed 50 ms window: start 43 us, end 120, reading 43 (limit 100); min 43, 120, 43; 632 short, 78 long in 10240 ms";
        assert!(!slow_host_shown(calibration));
        assert!(
            unmeasured(&format!("{calibration}\n{log}"))
                .is_err_and(|e| e.contains("no other sign of a slow host"))
        );
        let sign = "intuence-kernel: scheduler: window of 523 ms, run 1, 0 s of 30 spent: CPU 0's 15th switch at 612 ms, longest gap 40 ms: stalled, run again";
        for signed in [format!("{sign}\n{log}"), format!("{LATE_TIMER}\n{log}")] {
            assert_eq!(unmeasured(&signed), Ok(Some("wait timing")));
        }
        // A record that says it without the line of the names is refused too.
        let unnamed = format!("{sign}\n{wait}\n");
        assert!(unmeasured(&unnamed).is_err());
        assert_eq!(
            unmeasured(&format!("{sign}\n{RECORDED}all 84 checks passed.\n")),
            Ok(None)
        );
        // The last line, and the job's page, name them once each, and say how many starts had them.
        let said = unmeasured_line(&["wait timing".into(), "wait timing".into()]).unwrap();
        assert!(
            said.contains("not measured: wait timing, in 2 of its starts"),
            "{said}"
        );
        assert_eq!(unmeasured_line(&[]), None);
    }

    /// The record of the whole machine under the software processor in which `failed` failed and `unchecked` could not
    /// check what they are for (TASKS item 429), with its result.
    fn with_unchecked(failed: &[Proof], unchecked: &[Proof]) -> (String, String) {
        let mut tally = tally_where(failed, &[]);
        for &proof in unchecked {
            tally.record_unchecked(proof);
        }
        let log = record_from(tally);
        let result = alpha::recorded(&log).unwrap().to_string();
        (log, result)
    }

    /// TASKS item 429: a check not checked is named under the result with its reason. Under the keyboard's stand the rows
    /// of a start without a window, and the result asks for a report there also where the kernel asks for a new start.
    /// One of those rows says "That is a fault", which is heard nowhere else, nor a second time.
    #[test]
    fn a_check_not_checked_is_told_of_with_its_reason() {
        let speculation = Proof::SpeculationControls;
        let keyboard = "  Not checked: keyboard (keys kept coming)\n    This start has no window, so nobody can have pressed a key.\n    That is a fault. Please keep intuence-log.txt and report it.\n    START-HERE.txt says how.\n";
        let network = "  Not checked: network card (not QEMU's own network)\n";
        let both = format!("{keyboard}{network}");
        for (failed, unchecked, ends, rows) in [
            (vec![], vec![Proof::Keyboard], alpha_page::AGAIN, keyboard),
            (
                vec![speculation],
                vec![Proof::Keyboard],
                alpha_page::AGAIN,
                keyboard,
            ),
            (
                vec![speculation, Proof::Vfs],
                vec![Proof::Keyboard],
                alpha_page::REPORT,
                keyboard,
            ),
            (
                vec![speculation],
                vec![Proof::NetworkCard],
                alpha_page::REPORT,
                network,
            ),
            (
                vec![speculation],
                vec![Proof::Keyboard, Proof::NetworkCard],
                alpha_page::REPORT,
                both.as_str(),
            ),
        ] {
            let (log, result) = with_unchecked(&failed, &unchecked);
            assert!(result.ends_with(ends), "{result}");
            let words = told(&log).unwrap();
            assert!(
                words.ends_with(&format!("{rows}The full record is in ")),
                "{words}"
            );
            let shown = without_a_window(&result);
            assert!(shown.ends_with(alpha_page::REPORT), "{shown}");
            assert!(
                words.contains(&format!(" Its result:\n  {shown}\n")),
                "{words}"
            );
            assert!(!words.contains(alpha_page::AGAIN), "{words}");
            assert_eq!(tells_whole(&words, &log), Ok(()));
            // The controls: the kernel's own ending is not what such a start says, nor is it without the rows; and the
            // row on the fault is heard by itself.
            for wrong in [
                words.replace(alpha_page::REPORT, alpha_page::AGAIN),
                words.replace(rows, ""),
            ] {
                let refused = tells_whole(&wrong, &log).unwrap_err();
                assert!(refused.contains("did not say"), "{refused}");
            }
            let alone = "    That is a fault. Please keep intuence-log.txt and report it.";
            for more in [format!("{alone}\n{words}"), format!("{words}\n{alone}\n")] {
                assert_eq!(heard(&more, &result), [alone], "{more}");
            }
            let twice = format!("{words}\n{keyboard}");
            let again = usize::from(unchecked.contains(&Proof::Keyboard));
            assert_eq!(heard(&twice, &result).len(), again, "{twice}");
        }
    }

    /// TASKS item 394: on a host that its record shows was slow, a tester's start may leave three checks not measured,
    /// each by its whole name, and no other. Without that sign, none.
    #[test]
    fn only_the_checks_with_a_rule_for_it_may_go_unmeasured() {
        let sign = "intuence-kernel: scheduler: window of 523 ms, run 1, 0 s of 30 spent: CPU 0's 15th switch at 612 ms, longest gap 40 ms: stalled, run again";
        let record = |sign: &str, names: &str| {
            format!("{sign}\na check was {NOT_MEASURED}\n{RECORDED_UNMEASURED}{names}\n")
        };
        assert_eq!(
            MAY_GO_UNMEASURED.map(Proof::name),
            ["scheduler weights", "wait timing", "CPU accounting"]
        );
        for proof in Proof::ALL {
            let name = proof.name();
            let log = record(sign, name);
            if MAY_GO_UNMEASURED.contains(proof) {
                assert_eq!(unmeasured(&log), Ok(Some(name)));
            } else {
                let refused = unmeasured(&log).unwrap_err();
                assert!(refused.starts_with(&format!("{name:?} was")), "{refused}");
            }
            assert!(
                unmeasured(&record("", name)).is_err_and(|e| e.contains("no other sign")),
                "{name}"
            );
        }
        let all = "scheduler weights, wait timing, CPU accounting";
        assert_eq!(unmeasured(&record(sign, all)), Ok(Some(all)));
        // A fourth beside them, first, between and last; an allowed name with more after it or before it; the
        // separator otherwise than the kernel writes it; and no name at all.
        for names in [
            "scheduler fairness, wait timing",
            "wait timing, scheduler fairness, CPU accounting",
            "scheduler weights, wait timing, CPU accounting, scheduler fairness",
            "wait timing of a thread",
            "wait timing.",
            "the wait timing",
            "Wait timing",
            "wait timing,CPU accounting",
            "wait timing, ",
            "",
        ] {
            assert!(
                unmeasured(&record(sign, names)).is_err_and(|e| e.contains("only these may be")),
                "{names:?}"
            );
        }
    }

    /// The CPU accounting proof's line with its first clause `hundredth`, its second `tenth` and its busy time `busy`,
    /// in the kernel's words for two processors, and how the kernel ends it: written for these tests.
    fn accounting(hundredth: &str, tenth: &str, busy: &str) -> String {
        let end = match (hundredth, tenth, busy) {
            ("true", "true", "true") => "",
            ("true", "not measured", "true") => ": CPU accounting not measured",
            _ => ": scheduler failed",
        };
        format!(
            "{ACCOUNTING}1 for 1 s: each one's wait the other's run within 1% and a tick {hundredth} (ran 505 and 497 ms, waited 497 and 505 ms), each one's run its own measure within 10% {tenth} (447 and 486 ms of 503 and 496 ms in window 2 of 2, time it ran unseen 56 and 10 ms, at most a twentieth of its run), its processor's busy time in that window their runs within a tick {busy} (999 and 999 ms), both preempted true; a thread that yielded 20 times gave the processor up 21 times; moved 4 times, counted 4; every processor's busy, idle and running stretch its clock since its start on 2 of 2; accounting at a switch 27 ns (B25's 20 ns, a trend, judging nothing); ended true{end}"
        )
    }

    /// The CPU accounting proof's line on a machine of one processor, its clauses as [`accounting`]'s, in the kernel's
    /// words for one processor (TASKS item 297): written for these tests.
    fn accounting_one(hundredth: &str, tenth: &str, busy: &str) -> String {
        let end = match (hundredth, tenth, busy) {
            ("true", "true", "true") => "",
            ("true", "not measured", "true") => ": CPU accounting not measured",
            _ => ": scheduler failed",
        };
        format!(
            "{ACCOUNTING}0 for 1 s: each one's wait the other's run within 1% and a tick {hundredth} (ran 1037 and 1168 ms, waited 1171 and 1040 ms), each one's run its own measure within 10% {tenth} (468 and 524 ms of 496 and 566 ms in window 2 of 2, time it ran unseen 27 and 41 ms, at most a twentieth of its run), its processor's busy time in that window each one's run and wait within a tick (10000000 ns) {busy} (1066 and 1066 ms of 1066 ms), both preempted true; a thread that yielded 20 times gave the processor up 21 times; moves need two processors taking part (1): not run; every processor's busy, idle and running stretch its clock since its start on 1 of 1; accounting at a switch 115 ns (B25's 20 ns, a trend, judging nothing); ended true{end}"
        )
    }

    /// A sign of a slow host that is not the accounting proof's own: a scheduler window that stalled and was run again,
    /// as `slow_host_shown` reads it. Written for these tests.
    const STALLED: &str = "intuence-kernel: scheduler: window of 517 ms, run 1, 0 s of 30 spent: CPU 1's 9th switch at 588 ms, longest gap 61 ms: stalled, run again";

    /// A start's record with `before` ahead of the accounting line `said` and `after` behind it, and the kernel's verdict
    /// and the start file's lines for one check not measured.
    fn record(before: &str, said: &str, after: &str) -> String {
        use framekernel::alpha_page::RECORDED;
        format!(
            "{before}\n{said}\n{after}\n{BOOT_VERDICT}degraded: 85 of 87 proofs passed; not measured: CPU accounting; failed: speculation controls\n{RECORDED}85 of 87 checks passed. 1 FAILED, 1 not measured. Please report it.\n{RECORDED_UNMEASURED}CPU accounting\n"
        )
    }

    /// TASKS item 295 (R295-4, owner item 518): the accounting proof's 10% clause not measured is let through where its
    /// 1% clause and its busy time held and a sign of a slow host came before it, and is told of as TASKS item 278's
    /// checks are. The start's marker holds the clause's words up to its verdict; every boot's holds "true".
    #[test]
    fn accounting_not_measured_is_let_through_with_a_sign_before_it() {
        let said = accounting("true", "not measured", "true");
        assert_eq!(accounting_clause(&record(STALLED, &said, "")), Ok(()));
        assert_eq!(
            unmeasured(&record(STALLED, &said, "")),
            Ok(Some("CPU accounting"))
        );
        let told = unmeasured_line(&["CPU accounting".into()]).unwrap();
        assert!(
            told.contains("not measured: CPU accounting, in 1 of its starts"),
            "{told}"
        );
        // A late APIC timer is a sign as well, and a line whose clause held needs none.
        let late = format!("intuence-kernel: APIC timer: run 1{LATE_TIMER}");
        assert_eq!(accounting_clause(&record(&late, &said, "")), Ok(()));
        assert_eq!(
            accounting_clause(&accounting("true", "true", "true")),
            Ok(())
        );
        assert_eq!(accounting_clause("intuence-kernel: no such line"), Ok(()));
        for accel in [Accel::Tcg, Accel::Kvm] {
            let machine = Settings {
                accel,
                ..Settings::default()
            }
            .of_the_package();
            let start = scenario(&machine, TESTED).markers;
            assert!(start.iter().any(|m| m == TENTH), "{accel:?}");
            assert!(!start.iter().any(|m| m == TENTH_TRUE), "{accel:?}");
        }
    }

    /// TASKS item 295 (R295-4): without any sign of a slow host, the clause not measured is refused.
    #[test]
    fn accounting_not_measured_without_a_sign_is_refused() {
        let said = accounting("true", "not measured", "true");
        let refused = unmeasured(&record("", &said, "")).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host before it"),
            "{refused}"
        );
    }

    /// TASKS item 295 (R295-4): a sign of a slow host after the accounting line is not one before it.
    #[test]
    fn accounting_not_measured_with_its_sign_only_after_it_is_refused() {
        let said = accounting("true", "not measured", "true");
        let log = record("", &said, STALLED);
        assert!(slow_host_shown(&log));
        let refused = accounting_clause(&log).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host before it"),
            "{refused}"
        );
    }

    /// TASKS item 295 (R295-4): where the 1% clause did not hold, the 10% clause not measured is refused, sign or none.
    #[test]
    fn accounting_not_measured_with_its_hundredth_clause_false_is_refused() {
        let said = accounting("false", "not measured", "true");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its 1% clause did not hold"), "{refused}");
    }

    /// TASKS item 295 (R295-4): where the busy time did not hold, the 10% clause not measured is refused, sign or none.
    #[test]
    fn accounting_not_measured_with_its_busy_clause_false_is_refused() {
        let said = accounting("true", "not measured", "false");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
    }

    /// TASKS item 295 (R295-4): a 10% clause that failed is a failure, with a sign of a slow host before it too.
    #[test]
    fn accounting_false_with_a_sign_is_refused() {
        let said = accounting("true", "false", "true");
        let refused = unmeasured(&record(STALLED, &said, "")).unwrap_err();
        assert!(
            refused.contains("10% clause is neither true nor not measured"),
            "{refused}"
        );
    }

    /// TASKS item 297 (owner item 530): on one processor, each thread's run and wait against its processor's busy time
    /// stands for the busy time, and the 10% clause not measured is let through as on more, with a sign before it.
    #[test]
    fn one_processor_s_not_measured_is_let_through_where_each_run_and_wait_held() {
        let said = accounting_one("true", "not measured", "true");
        assert_eq!(processors(&said), Some(1));
        assert!(busy_held(&said));
        assert_eq!(
            unmeasured(&record(STALLED, &said, "")),
            Ok(Some("CPU accounting"))
        );
        assert_eq!(
            accounting_clause(&accounting_one("true", "true", "true")),
            Ok(())
        );
    }

    /// TASKS item 297: on one processor, without a sign before the line, with the 1% clause false or with each run and
    /// wait off the busy time, the 10% clause not measured is refused.
    #[test]
    fn one_processor_s_not_measured_is_refused_without_its_terms() {
        let said = accounting_one("true", "not measured", "true");
        let refused = accounting_clause(&record("", &said, "")).unwrap_err();
        assert!(
            refused.contains("no other sign of a slow host before it"),
            "{refused}"
        );
        let said = accounting_one("false", "not measured", "true");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its 1% clause did not hold"), "{refused}");
        let said = accounting_one("true", "not measured", "false");
        let refused = accounting_clause(&record(STALLED, &said, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
    }

    /// TASKS item 297: the one processor's words stand for the busy time on a machine of one alone, and the clause it
    /// had before, "not run", stands for nothing.
    #[test]
    fn one_processor_s_words_count_on_one_processor_alone() {
        // The one processor's words in a line of two processors.
        let two = accounting("true", "not measured", "true").replace(
            "their runs within a tick true (999 and 999 ms)",
            "each one's run and wait within a tick (10000000 ns) true (999 and 999 ms of 999 ms)",
        );
        assert_eq!(processors(&two), Some(2));
        assert!(two.contains(BUSY_ONE_TRUE) && !two.contains(BUSY_TRUE));
        let refused = accounting_clause(&record(STALLED, &two, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
        // The two processors' words in a line of one.
        let one = accounting_one("true", "not measured", "true").replace(
            "each one's run and wait within a tick (10000000 ns) true (1066 and 1066 ms of 1066 ms)",
            "their runs within a tick true (1066 and 1066 ms)",
        );
        assert!(one.contains(BUSY_TRUE) && !one.contains(BUSY_ONE_TRUE));
        let refused = accounting_clause(&record(STALLED, &one, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
        // The words before TASKS item 297.
        let before = accounting_one("true", "not measured", "true").replace(
            "in that window each one's run and wait within a tick (10000000 ns) true (1066 and 1066 ms of 1066 ms)",
            "against their runs needs a processor apart from the boot flow's: not run",
        );
        assert!(
            before.contains(": not run, both preempted true"),
            "{before}"
        );
        let refused = accounting_clause(&record(STALLED, &before, "")).unwrap_err();
        assert!(refused.contains("its busy time did not hold"), "{refused}");
        // A line that says no number of processors.
        assert_eq!(processors("intuence-kernel: no such line"), None);
        assert!(!busy_held(&format!("{ACCOUNTING}0 {BUSY_ONE_TRUE}")));
    }

    /// TASKS item 295 (R295-4): the boots of ours still refuse the clause not measured, whatever its line says, by
    /// their marker and by the words they fail on.
    #[test]
    fn the_boots_still_refuse_accounting_not_measured() {
        let said = accounting("true", "not measured", "true");
        let log = record(STALLED, &said, "");
        for accel in [Accel::Tcg, Accel::Kvm] {
            let boot = alpha::scenario(
                &Settings {
                    accel,
                    ..Settings::default()
                }
                .of_the_package(),
            );
            assert!(boot.markers.iter().any(|m| m == TENTH_TRUE), "{accel:?}");
            assert!(boot.failures.contains(&NOT_MEASURED), "{accel:?}");
            let markers: Vec<&str> = boot.markers.iter().map(String::as_str).collect();
            let refused = crate::verdict_so_far(&log, &log, &boot.failures, &markers);
            assert!(
                refused.as_ref().is_some_and(|r| r
                    .as_ref()
                    .is_err_and(|e| e.contains("a proof could not be measured"))),
                "{accel:?}: {refused:?}"
            );
        }
        // The kernel's markers hold this file's words for the line's clauses.
        for cpus in [1, 2] {
            let markers = crate::accounting_markers(cpus).concat();
            assert!(markers.contains(ACCOUNTING) && markers.contains(TENTH_TRUE));
            assert!(markers.contains(HUNDREDTH_TRUE));
        }
        assert!(crate::accounting_markers(2).concat().contains(BUSY_TRUE));
        // On one processor, each thread's run and wait against the busy time (TASKS item 297).
        let one = crate::accounting_markers(1).concat();
        assert!(one.contains(BUSY_ONE_TRUE) && !one.contains(BUSY_TRUE));
        assert!(!one.contains("apart from the boot flow's"));
    }

    /// What both start files say of a test picture that somebody ended from the keyboard (TASKS item 425).
    const TAKEN_BACK_ROW: &str =
        "  The test picture was ended early from the keyboard. That is no fault.";

    /// The rule of [`nobody_who_is_asked_to_report_hears_that_nothing_is_wrong`] for the start file `name` whose text is
    /// `text`: each of `refused` is in it once, as it is; and of its other lines outside comments, those with a calming
    /// word are exactly four: the guard `asks`, then the late timer's two rows, and then [`TAKEN_BACK_ROW`], in their order.
    fn calm_only_behind_the_result(
        name: &str,
        text: &str,
        remark: &str,
        asks: &str,
        refused: &[String],
    ) -> Result<()> {
        let printed: Vec<&str> = text
            .lines()
            .filter(|line| !line.trim_start().starts_with(remark))
            .collect();
        // Each of them is in the file once, as it is, and no other line goes with it.
        for line in refused {
            let found = printed
                .iter()
                .filter(|printed| printed.trim() == line.as_str())
                .count();
            if found != 1 {
                return Err(format!("{name}: {line}"));
            }
        }
        let printed: Vec<&str> = printed
            .into_iter()
            .filter(|printed| !refused.iter().any(|line| printed.trim() == line.as_str()))
            .collect();
        let printed = printed.join("\n");
        let calm = calming(&printed);
        let (busy, no_fault) = SLOW.trim_end().split_once('\n').expect("two rows");
        if matches!(calm.as_slice(), [first, one, two, three]
            if first.trim() == asks
                && one.contains(busy)
                && two.contains(no_fault)
                && three.contains(TAKEN_BACK_ROW))
        {
            Ok(())
        } else {
            Err(format!("{name}: {calm:?}"))
        }
    }

    /// No start whose result is no good one says that nothing is wrong, on neither screen. Of everything that the start
    /// files can print, two sentences say so (the other line with such a word prints nothing: it asks for the end of a
    /// good result), and they say those two behind the result alone, where it is one of the two good ones: of a late timer
    /// (`a_late_timer_is_told_of_behind_the_result` in `alpha-package`), and of a picture that somebody ended (TASKS item 425;
    /// `a_picture_that_somebody_ended_is_no_fault_under_a_good_result_alone` there). The last page says "expected" in prose only
    /// where its result is one, and elsewhere only as a failed check's mark where the result asks for a report (owner
    /// item 500). The refused timer's lines (TASKS item 269), three rows of TASKS item 428, two of TASKS item 429 and three
    /// of TASKS item 444 are the only others, each one whole line matched exactly (owner item 499). Item 444's are about the
    /// program that a person types into, and stand under a good result alone
    /// (`each_end_of_the_typing_program_has_its_row_and_what_to_do` in `alpha-package`). Item 429's stand under the keyboard's check
    /// where keys kept coming: "that is no fault" where the result asks for a new start, and "That is a fault" in a start
    /// without a window (`start_sh_names_each_check_that_was_not_checked` and its fellow for `start.cmd` in
    /// `alpha-package`). Of the timer's, each file has its condition, and the row that
    /// quotes the kernel. Of item 428's, a start without a result says that nothing is wrong to who closed its window or
    /// left it, at one place, which only a record without a reason comes to
    /// (`a_window_that_is_gone_says_the_record_s_reason_and_never_that_nothing_is_wrong` in `alpha-package`); and a system
    /// that stopped after its checks is called a fault.
    #[test]
    fn nobody_who_is_asked_to_report_hears_that_nothing_is_wrong() {
        let texts = package::texts();
        let files = alpha_package::launcher::write(&texts);
        let (passed, expected) = (&texts.passed, &texts.expected);
        let wrong = &texts.timer_wrong;
        let words = wrong.trim_start_matches(": ");
        // start.cmd compares the record's text under delayed expansion (TASKS item 392): its guard's per cent form is one
        // of SF-48's sites, which `no_record_text_is_percent_expanded` in alpha-package forbids.
        let cmd_asks = format!("if \"!result:*{expected}=!\"==\"\" goto late");
        let cmd_refused = vec![
            // A condition that prints nothing.
            format!(
                "\"%system%\\findstr.exe\" /l /c:\"{wrong}\" {LOG} >nul 2>nul && goto refused_timer"
            ),
            // A quote of the kernel's failure word.
            format!("echo {LOG}, says \"{words}\"."),
            // A window that is gone, whose record gives no reason, and a system that stopped after its checks.
            "echo If you closed it to leave, nothing is wrong.".into(),
            "echo That is a fault, even if every check passed.".into(),
            // Keys kept coming: with a window, where the result asks for a new start, and without one.
            format!("echo(    {}", texts.again_text[0]),
            format!("echo     That is a fault. Please keep {LOG} and report it."),
            // The program that a person types into (TASKS item 444). Five lines print nothing: they ask what its two lines
            // in the record say, and what the start asks for in the end. The next two name what went wrong.
            format!(
                "for /f \"delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /b /l /c:\"{0}{1}\" {LOG}^\"') do if \"%%a\"==\"%ending%\" set \"became=by_a_fault\"",
                texts.program.begins, texts.program.by_a_fault
            ),
            format!(
                "for /f \"tokens=1* delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /b /l /c:\"{0}{1}\" {LOG}^\"') do if \"%%a\"==\"%memory%\" if \"%%b\"==\"{0}{1}\" set \"freed=busy\"",
                texts.program.begins, texts.program.not_in_time
            ),
            "if \"%became%\"==\"by_a_fault\" set \"asks=report\"".into(),
            "if \"%asks%\"==\"busy\" goto busy_computer".into(),
            ":busy_computer".into(),
            "if \"%became%\"==\"by_a_fault\" echo   The typing program FAILED: an error ended it.".into(),
            "if \"%freed%\"==\"busy\" echo   The typing program's memory could not be counted in time.".into(),
            // And three are said under a good result alone, each beside what to do if it happens again.
            "echo Your computer may only have been busy. Please close other programs and start".into(),
            "echo If you left at that moment, nothing is wrong.".into(),
            "echo If you closed the window or pressed Ctrl+C to leave, nothing is wrong.".into(),
        ];
        let again_rows: Vec<String> = texts
            .again_text
            .iter()
            .map(|row| format!("'    {row}'"))
            .collect();
        for (name, remark, asks, refused) in [
            (
                "start.sh",
                "#",
                format!("'{passed}' | *'{expected}')"),
                vec![
                    // A condition that prints nothing.
                    format!("if recorded '{wrong}'; then"),
                    // A quote of the kernel's failure word.
                    format!("say \"$ended Its record,\" \"{LOG}, says \\\"{words}\\\".\" \\"),
                    // Who left a window whose record gives no reason, or whose window is gone, and a system that
                    // stopped after its checks.
                    "\"If you only wanted to leave, nothing is wrong.\"".into(),
                    "\"If you closed it to leave, nothing is wrong.\"".into(),
                    "\"That is a fault, even if every check passed.\" \\".into(),
                    // Keys kept coming: with a window, where the result asks for a new start, and without one.
                    format!("*'{}') say {} ;;", texts.again, again_rows.join(" ")),
                    format!("\"    That is a fault. Please keep {LOG} and report it.\" \\"),
                    // The program that a person types into (TASKS item 444). Three lines print nothing: they ask what
                    // its line in the record says, and what the start asks for in the end.
                    format!("'{}'*)", texts.program.by_a_fault),
                    "asks=${asks:-busy}".into(),
                    "busy0)".into(),
                    // And three are said under a good result alone, each beside what to do if it happens again.
                    "\"Your computer may only have been busy. Please close other programs and start\" \\".into(),
                    "say \"If you left at that moment, nothing is wrong.\" \\".into(),
                    "say \"If you closed the window to leave, nothing is wrong. If it closed by itself,\" \\"
                        .into(),
                ],
            ),
            ("start.cmd", "rem ", cmd_asks.clone(), cmd_refused.clone()),
        ] {
            let file = files.iter().find(|file| file.name == name).unwrap();
            let text = String::from_utf8_lossy(&file.bytes);
            if let Err(e) = calm_only_behind_the_result(name, &text, remark, &asks, &refused) {
                panic!("{e}");
            }
        }
        // Its control (TASKS item 392): start.cmd with the late row also where a start ended early, and with its guard
        // back in the per cent form, each fails the rule at its calming lines, so the pin takes nothing broader.
        let cmd = files.iter().find(|file| file.name == "start.cmd").unwrap();
        let cmd = String::from_utf8_lossy(&cmd.bytes).replace("\r\n", "\n");
        let guard = format!("{cmd_asks}\n");
        let taken_back = format!("\nif defined taken_back echo {TAKEN_BACK_ROW}\n");
        let late: String = cmd
            .lines()
            .filter(|line| SLOW.lines().any(|row| line.contains(row)))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(late.lines().count(), 2, "start.cmd's late rows");
        for (what, copy) in [
            (
                "with the late rows where a start ended early",
                cmd.replacen("\n:told_early\n", &format!("\n{late}:told_early\n"), 1),
            ),
            (
                "without the picture's row (TASKS item 425)",
                cmd.replacen(&taken_back, "\n", 1),
            ),
            (
                "with the picture's row where a start ended early",
                cmd.replacen(
                    "\n:told_early\n",
                    &format!("\necho {TAKEN_BACK_ROW}\n:told_early\n"),
                    1,
                ),
            ),
            (
                "with the picture's row before its guard",
                cmd.replacen(&taken_back, "\n", 1).replacen(
                    &guard,
                    &format!("echo {TAKEN_BACK_ROW}\n{guard}"),
                    1,
                ),
            ),
            (
                "with its guard in the per cent form",
                cmd.replacen(
                    &guard,
                    &format!("if \"%result:*{expected}=%\"==\"\" goto late\n"),
                    1,
                ),
            ),
        ] {
            assert_ne!(copy, cmd, "{what}: the plant changed nothing");
            let held =
                calm_only_behind_the_result("start.cmd", &copy, "rem ", &cmd_asks, &cmd_refused);
            assert!(
                held.is_err_and(|e| e.starts_with("start.cmd: [")),
                "the control missed start.cmd {what}"
            );
        }

        let picture = |picture| Found {
            picture,
            ..alpha::WORKED
        };
        let without = |others| Found {
            others,
            ..alpha::WORKED
        };
        let parts = [
            alpha::WORKED,
            without(Others {
                protection: false,
                ..Others::ALL
            }),
            without(Others {
                second_processor: false,
                ..Others::ALL
            }),
            Found {
                disk: Disk::None,
                ..alpha::WORKED
            },
            Found {
                disk: Disk::ReadOnly,
                ..alpha::WORKED
            },
            Found {
                network_card: false,
                ..alpha::WORKED
            },
            picture(Picture::NotRun),
            picture(Picture::NotTested),
            picture(Picture::Failed),
        ];
        // No check failed, one of them, and one of them beside the one that always does.
        let mut boots = vec![vec![]];
        for &proof in Proof::ALL {
            boots.push(vec![proof]);
            boots.push(vec![proof, Proof::SpeculationControls]);
        }
        // Each of them again on a network that is not QEMU's own, where the network card's check did not fail (TASKS
        // item 288), and again where keys kept coming through the keyboard's check, if that did not fail (TASKS item 429).
        let mut tallies = Vec::new();
        for failed in boots {
            let mut tally = Tally::new();
            for &proof in Proof::ALL {
                tally.record(proof, !failed.contains(&proof));
            }
            tallies.push(tally);
            for proof in [Proof::NetworkCard, Proof::Keyboard] {
                if tally.passed(proof) {
                    let mut tally = tally;
                    tally.record_unchecked(proof);
                    tallies.push(tally);
                }
            }
        }
        // What a person who may have pressed keys is told, where the result asks for a new start, and only there.
        let new_start: String = alpha_page::AGAIN_TEXT
            .lines()
            .map(|row| format!("    {row}\n"))
            .collect();
        let (mut asked, mut again, mut calm) = (0, 0, 0);
        for tally in tallies {
            for accel in [Accel::Tcg, Accel::Kvm] {
                let known = alpha::known(accel, tally);
                for found in parts {
                    let page = alpha::rows(|p| alpha_page::write_last(p, tally, found, known));
                    // The checks' own names are no words about the start.
                    let page = Proof::ALL
                        .iter()
                        .fold(page.unwrap().join("\n"), |page, proof| {
                            page.replace(proof.name(), "")
                        });
                    // A result too long for one row goes on in the next, and may break "Please report it." in two.
                    let result = result_of(&page);
                    if alpha_page::is_good(&result) {
                        calm += 1;
                    } else if result.ends_with(alpha_page::AGAIN) {
                        again += 1;
                        assert!(tally.unchecked(Proof::Keyboard), "{page}");
                        let rest = page.replacen(&new_start, "", 1);
                        assert_ne!(rest, page);
                        assert_eq!(calming(&unmarked(&rest)), [""; 0], "{page}");
                    } else {
                        asked += 1;
                        // Owner item 500: "expected here" only as a failure's mark (TASKS item 282).
                        assert_eq!(calming(&unmarked(&page)), [""; 0], "{page}");
                        assert!(result.ends_with(alpha_page::REPORT), "{page}");
                    }
                }
            }
        }
        // On each of the two machines: no failure, and "speculation controls" alone (twice in the list). Under KVM
        // the filter's check too, alone and beside it. None of them on a network that is not QEMU's own; and where keys
        // kept coming, each of the same eight asks for a new start. Of the boots' tallies, all but the two in which the
        // network card's check failed have that one too, and all but the two in which the keyboard's did have the other.
        let tallies = 3 * (1 + 2 * Proof::ALL.len()) - 4;
        assert_eq!((asked, again, calm), (2 * parts.len() * tallies - 16, 8, 8));
    }

    /// The rows of `page` that hold its result: the row "  RESULT: …", and those that go on behind the same margin.
    fn result_rows(rows: &[&str]) -> std::ops::RangeInclusive<usize> {
        let at = rows
            .iter()
            .position(|row| row.starts_with("  RESULT: "))
            .unwrap();
        let mut end = at;
        while rows
            .get(end + 1)
            .is_some_and(|row| row.starts_with("          "))
        {
            end += 1;
        }
        at..=end
    }

    /// The result of `page` as one line, without "RESULT:", however many rows it takes there.
    fn result_of(page: &str) -> String {
        let rows: Vec<&str> = page.lines().collect();
        let result: Vec<&str> = rows[result_rows(&rows)]
            .iter()
            .map(|row| row.trim())
            .collect();
        result.join(" ").trim_start_matches("RESULT: ").to_string()
    }

    /// `page` without the marks that owner item 500 allows (TASKS item 282): "(expected here)" and "(N of them expected
    /// here)", in the rows of a result that ends "Please report it." or "Please start it again." (TASKS item 429) and on
    /// a failed check's row. A mark anywhere else, or in any other form, stays, and is heard.
    fn unmarked(page: &str) -> String {
        let rows: Vec<&str> = page.lines().collect();
        let at = result_rows(&rows);
        let result = result_of(page);
        let reports = result.ends_with(alpha_page::REPORT) || result.ends_with(alpha_page::AGAIN);
        let rows: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(n, &row)| {
                if reports && (at.contains(&n) || row.starts_with("  FAILED: ")) {
                    without_marks(row)
                } else {
                    row.to_string()
                }
            })
            .collect();
        rows.join("\n")
    }

    /// The package test hears it too, wherever in the start file's words it stands.
    #[test]
    fn a_calming_word_beside_a_report_is_heard() {
        let no_disk = Found {
            disk: Disk::None,
            ..alpha::WORKED
        };
        let total = Proof::ALL.len();
        let mut log = format!(
            "{BOOT_VERDICT}degraded: {} of {total} proofs passed; failed: speculation controls\n",
            total - 1
        );
        let none = empty_checks::none_empty();
        let result = alpha::result(&log, Accel::Tcg, no_disk, &none).unwrap();
        assert!(result.ends_with(alpha_page::REPORT), "{result}");
        log += &format!("{}{result}\n{RECORDED_PARTS}disk\n", alpha_page::RECORDED);
        let words = told(&log).unwrap();
        let tells = |words: &str| tells(words, &log, Accel::Tcg, no_disk, &none);
        assert_eq!(tells(&words), Ok(()));
        for (before, after) in [
            ("Is it busy?\n", ""),
            ("", "\n  That is no fault.\n"),
            ("", "\nNormal."),
        ] {
            let more = format!("{before}{words}{after}");
            assert!(tells(&more).is_err(), "{more}");
        }
        assert_eq!(calming("Its default is usable.\nIts business"), [""; 0]);
    }

    /// A tally in which every check ran: those in `failed` failed, those in `unmeasured` could not be measured, and every
    /// other passed.
    fn tally_where(failed: &[Proof], unmeasured: &[Proof]) -> Tally {
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            if unmeasured.contains(&proof) {
                tally.record_unmeasured(proof);
            } else {
                tally.record(proof, !failed.contains(&proof));
            }
        }
        tally
    }

    /// A record of the whole machine under the software processor whose kernel came to `tally`: a line before it, the
    /// kernel's verdict as the kernel's own writer makes it (`Tally::write_verdict`), and the alpha's lines that the
    /// kernel writes beside it ([`alpha::record`]). That writer goes by its own build's list, and this build's has IBPB
    /// alone, so "degraded" goes where the alpha's list would not have it (TASKS item 430).
    fn record_from(tally: Tally) -> String {
        let mut log = String::from("intuence-kernel: before it\n");
        tally.write_verdict(&mut log).unwrap();
        if !tally.is_degraded(EXPECTED_EMPTY_IN_THE_ALPHA) {
            log = log.replace(DEGRADED, "");
        }
        let empty = empty_checks::of_tally(tally);
        let record = alpha::record(&log, Accel::Tcg, alpha::WORKED, &empty).unwrap();
        log + &record
    }

    /// [`tells`] for a start of the whole machine under the software processor in which no check had nothing to test.
    fn tells_whole(words: &str, log: &str) -> Result {
        let none = empty_checks::none_empty();
        tells(words, log, Accel::Tcg, alpha::WORKED, &none)
    }

    /// [`super::alike`] of two records, a name beside each, by the list that the record names itself: whether a record is
    /// held against its machine's has a test of its own ([`no_start_is_compared_without_the_list_it_was_judged_by`]).
    fn alike(a: (&str, &str), b: (&str, &str)) -> Result<Vec<String>> {
        let own = [a.1, b.1].map(empty_checks::of_record);
        super::alike((a.0, a.1, &own[0]), (b.0, b.1, &own[1]))
    }

    /// [`super::behaves_alike`] in the same way.
    fn behaves_alike(a: (&str, &str), b: (&str, &str)) -> Result {
        let own = [a.1, b.1].map(empty_checks::of_record);
        super::behaves_alike((a.0, a.1, &own[0]), (b.0, b.1, &own[1]))
    }

    /// The tally of a start of the package's: the checks in `failed` failed, and those of the machine's list had nothing
    /// to test (TASKS item 430).
    fn of_the_package(failed: &[Proof]) -> Tally {
        let mut tally = Tally::new();
        for &proof in Proof::ALL {
            let row = EXPECTED_EMPTY_IN_THE_ALPHA
                .iter()
                .find(|row| row.proof == proof);
            match row {
                Some(row) => tally.record(proof, Answer::NothingToTest(row.why)),
                None => tally.record(proof, !failed.contains(&proof)),
            }
        }
        tally
    }

    /// TASKS item 430: the start file names each check with nothing to test on a row of its own, with its reason, behind
    /// the failed ones. The result calls them expected and is a good one, so nothing that stands there is heard. A row
    /// left out and one with another reason are refused. The words cannot show a check that this machine should have had
    /// something to test for: over the same record, the machine's own list refuses that ([`empty_checks::check`]), which
    /// each start is asked before its words are.
    #[test]
    fn a_check_with_nothing_to_test_is_told_of_with_its_reason() {
        let tally = of_the_package(&[Proof::SpeculationControls]);
        let (log, empty) = (record_from(tally), empty_checks::of_tally(tally));
        let result = alpha::recorded(&log).unwrap();
        assert!(
            result.ends_with(" 1 FAILED and 1 had nothing to test, as expected here."),
            "{result}"
        );
        assert!(alpha_page::is_good(result));
        let words = told(&log).unwrap();
        let rows = "  FAILED: speculation controls\n  Nothing to test: IBPB at each change of process (no such guard here)\nThe full record is in ";
        assert!(words.ends_with(rows), "{words}");
        let tells =
            |words: &str, empty: &Accepted| tells(words, &log, Accel::Tcg, alpha::WORKED, empty);
        assert_eq!(tells(&words, &empty), Ok(()));
        for wrong in [
            words.replace(
                "  Nothing to test: IBPB at each change of process (no such guard here)\n",
                "",
            ),
            words.replace("(no such guard here)", "(no such guard there)"),
        ] {
            assert_ne!(wrong, words);
            let refused = tells(&wrong, &empty).unwrap_err();
            assert!(refused.contains("did not say"), "{refused}");
        }
        // The package's own machine is the one that this record is of. `boot-alpha`'s has the same list since TASKS item
        // 275, and `boot-test`'s since TASKS item 444.
        let whole = |log: &str| format!("{}\n{log}", empty_checks::LACKS);
        for machine in [Machine::PACKAGE, Machine::ALPHA, Machine::WHOLE] {
            let checked = empty_checks::check(&whole(&log), &machine);
            assert_eq!(checked.as_ref(), Ok(&empty));
        }
        // A package whose machine has lost its keyboard: none of the three accepts its record.
        let mut lost = tally;
        for proof in [Proof::I8042, Proof::Keyboard] {
            lost.record(proof, Answer::NothingToTest(Why::Missing));
        }
        for machine in [Machine::PACKAGE, Machine::ALPHA, Machine::WHOLE] {
            let refused = empty_checks::check(&whole(&record_from(lost)), &machine).unwrap_err();
            assert!(
                refused.contains("too many: i8042, keyboard; missing: none; "),
                "{refused}"
            );
        }

        // One more, which the alpha's list does not have: the result asks for a report, marks the other, and no longer
        // calls the failure expected. Its reason is the record's one for any such check, and no word of it is a calming
        // one.
        let mut more = tally;
        more.record(Proof::Iommu, Answer::NothingToTest(Why::Missing));
        let (log, empty) = (record_from(more), empty_checks::of_tally(more));
        let result = alpha::recorded(&log).unwrap();
        assert!(
            result.ends_with(
                " 1 FAILED, 2 had nothing to test (1 of them expected here). Please report it."
            ),
            "{result}"
        );
        let words = told(&log).unwrap();
        let row = format!(
            "  Nothing to test: {} (something it needs is missing)\n",
            Proof::Iommu.name()
        );
        assert!(words.contains(&row), "{words}");
        assert_eq!(heard(&words, result), [""; 0]);
        let judged = super::tells(&words, &log, Accel::Tcg, alpha::WORKED, &empty);
        assert_eq!(judged, Ok(()));
    }

    /// TASKS item 430: a record that is wrong in one reason alone. Its result is the right one, and the start file repeats
    /// the wrong reason, so its words are those of the record. Only the list's reason, held against the record's, finds
    /// it.
    #[test]
    fn a_wrong_reason_in_the_record_is_refused_though_the_start_file_repeats_it() {
        let tally = of_the_package(&[Proof::SpeculationControls]);
        let (log, empty) = (record_from(tally), empty_checks::of_tally(tally));
        let wrong = log.replace(
            "IBPB at each change of process (no such guard here)",
            "IBPB at each change of process (something it needs did not work)",
        );
        assert_ne!(wrong, log);
        assert_eq!(alpha::recorded(&wrong), alpha::recorded(&log));
        assert_eq!(empty.is_of(&wrong), Ok(()));
        let words = told(&wrong).unwrap();
        let row =
            "  Nothing to test: IBPB at each change of process (something it needs did not work)\n";
        assert!(words.contains(row), "{words}");
        assert_eq!(
            tells(&words, &wrong, Accel::Tcg, alpha::WORKED, &empty),
            Err("the record's reason for IBPB at each change of process is not the one of this machine's list (TASKS item 430): did not work, and not missing".into())
        );
        let words = told(&log).unwrap();
        assert_eq!(
            tells(&words, &log, Accel::Tcg, alpha::WORKED, &empty),
            Ok(())
        );
    }

    /// TASKS item 430: what [`came_to`] reads of the checks with nothing to test, and what it refuses: a record without
    /// one of the rows, with one twice, with a reason that the check's row cannot have or with a check that never has
    /// nothing to test, and a result that counts them otherwise. Two starts that differ in one are not alike.
    #[test]
    fn the_checks_with_nothing_to_test_are_read_from_the_record() {
        let record = record_from(of_the_package(&[Proof::SpeculationControls]));
        let came = came_to(&record).expect(&record);
        let expected: BTreeMap<_, _> = EXPECTED_EMPTY_IN_THE_ALPHA
            .iter()
            .map(|row| (row.proof.name(), row.words))
            .collect();
        assert_eq!(came.empty, expected, "{record}");
        assert_eq!(came.failed, BTreeSet::from(["speculation controls"]));
        let ibpb = Proof::Ibpb.name();
        let line = format!("{RECORDED_EMPTY}{ibpb} (no such guard here)\n");
        assert_eq!(record.matches(&line).count(), 1, "{record}");
        for (what, broken) in [
            ("no row", record.replace(&line, "")),
            ("one row twice", record.replace(&line, &line.repeat(2))),
            (
                "a reason of no row's",
                record.replace(&line, &line.replace("guard here", "guard there")),
            ),
            (
                "a check that always has something to test",
                record.replace(&line, &line.replace(ibpb, Proof::FrameAllocator.name())),
            ),
            (
                "another count",
                record.replace(" 1 had nothing to test", " 2 had nothing to test"),
            ),
        ] {
            assert_ne!(broken, record, "{what}");
            assert!(came_to(&broken).is_err(), "{what}: {broken}");
        }
        // Where nothing but IBPB is empty, no verdict is a degraded one. For another check it is.
        let mut clean = tally_where(&[], &[]);
        clean.record(Proof::Ibpb, Answer::NothingToTest(Why::Missing));
        let guard = record_from(clean);
        assert!(!guard.contains(DEGRADED), "{guard}");
        assert!(came_to(&guard).is_ok(), "{guard}");
        let mut unexpected = clean;
        unexpected.record(Proof::Iommu, Answer::NothingToTest(Why::Missing));
        let other = record_from(unexpected);
        assert!(
            other.contains(DEGRADED) && came_to(&other).is_ok(),
            "{other}"
        );
        assert!(came_to(&other.replace(DEGRADED, "")).is_err());
        // The right result and a clean verdict, where a row of the alpha's own list has another reason than the list's.
        // One that the kernel can write asks for a degraded verdict, and one that it can't is no reason at all.
        let listed_alone = record_from(of_the_package(&[]));
        assert!(!listed_alone.contains(DEGRADED), "{listed_alone}");
        assert!(came_to(&listed_alone).is_ok(), "{listed_alone}");
        for (words, refuses) in [
            ("something it needs did not work", "does not add up"),
            (
                "something it needs is missing",
                "no such check with this reason",
            ),
            // The words that the keyboard had until TASKS item 444.
            ("not in this package yet", "no such check with this reason"),
        ] {
            let turned =
                listed_alone.replace(&line, &format!("{RECORDED_EMPTY}{ibpb} ({words})\n"));
            assert_ne!(turned, listed_alone);
            let refused = came_to(&turned).unwrap_err();
            assert!(refused.contains(refuses), "{words}: {refused}");
        }

        // Two starts are alike only where the same checks had nothing to test. One not measured in the other is no
        // exception.
        assert_eq!(alike(("a", &guard), ("b", &guard)), Ok(vec![]));
        let passed = record_from(tally_where(&[], &[]));
        for (one, two) in [(&guard, &passed), (&passed, &guard), (&guard, &other)] {
            let differs = alike(("a", one), ("b", two)).unwrap_err();
            assert!(differs.contains(" had nothing to test for "), "{differs}");
        }
    }

    /// TASKS item 430: every check that can have nothing to test, with each reason that the kernel's own table has for it,
    /// goes through the kernel's writer and both readers here. Only the alpha's own list's reasons leave the verdict
    /// clean, and a verdict that begins otherwise is refused with each of them.
    #[test]
    fn each_reason_is_read_back_as_the_kernel_writes_it() {
        let mut told = [0; 3];
        for row in bootproof::CAN_BE_EMPTY {
            for why in [Why::Missing, Why::DidNotWork] {
                if row.words(why).is_none() {
                    continue;
                }
                let listed = EXPECTED_EMPTY_IN_THE_ALPHA
                    .iter()
                    .find(|one| one.proof == row.proof && one.why == why);
                let (kind, words) = match (listed, why) {
                    (Some(one), _) => (0, one.words),
                    (None, Why::Missing) => (1, "something it needs is missing"),
                    (None, Why::DidNotWork) => (2, "something it needs did not work"),
                };
                let mut tally = tally_where(&[], &[]);
                tally.record(row.proof, Answer::NothingToTest(why));
                let record = record_from(tally);
                let came = came_to(&record).expect(&record);
                let read = BTreeMap::from([(row.proof.name(), words)]);
                assert_eq!(came.empty, read, "{record}");
                let read = empty_checks::recorded_why(&record, row.proof);
                assert_eq!(read, Ok(why), "{record}");
                assert_eq!(record.contains(DEGRADED), listed.is_none(), "{record}");
                let turned = if listed.is_some() {
                    record.replacen("boot verdict: ", "boot verdict: degraded: ", 1)
                } else {
                    record.replace(DEGRADED, "")
                };
                assert_ne!(turned, record);
                let refused = came_to(&turned).unwrap_err();
                assert!(refused.contains("does not add up"), "{refused}");
                told[kind] += 1;
            }
        }
        // The alpha's list has one name since TASKS item 444.
        assert_eq!((told[0], EXPECTED_EMPTY_IN_THE_ALPHA.len()), (1, 1));
        assert!(told[1] > 1 && told[2] > 1, "{told:?}");
    }

    /// TASKS item 430, the Founder session's condition of 2026-12-30: no start of the package's is compared with another
    /// unless its record was judged by its machine's list. In both starts here the IOMMU's check had nothing to test,
    /// though the package's machine has an IOMMU. The two are the same, so the comparison alone would call them alike.
    #[test]
    fn no_start_is_compared_without_the_list_it_was_judged_by() {
        let listed = record_from(of_the_package(&[]));
        let judged = |log: &str| {
            empty_checks::check(
                &format!("{}\n{log}", empty_checks::LACKS),
                &Machine::PACKAGE,
            )
        };
        let package = judged(&listed).expect(&listed);
        let start = ("a start", listed.as_str(), &package);
        assert_eq!(super::alike(start, start), Ok(vec![]));

        let mut more = of_the_package(&[]);
        more.record(Proof::Iommu, Answer::NothingToTest(Why::Missing));
        let record = record_from(more);
        // The judge refuses each of the two, so the package's list can stand beside them only by a mistake.
        assert!(judged(&record).is_err(), "{record}");
        assert_eq!(alike(("a", &record), ("b", &record)), Ok(vec![]));
        let own = empty_checks::of_tally(more);
        for (a, b, refuses) in [
            (&package, &package, "a"),
            (&package, &own, "a"),
            (&own, &package, "b"),
        ] {
            let refused = super::alike(("a", &record, a), ("b", &record, b)).unwrap_err();
            let words =
                format!("{refuses}: this record was not judged by the list that stands beside it");
            assert!(refused.starts_with(&words), "{refused}");
            let name = format!("{:?}", Proof::Iommu.name());
            assert_eq!(refused.matches(&name).count(), 1, "{refused}");
        }
    }

    /// TASKS item 389, as the Founder session narrowed it (owner item 441): a check not measured in one start and passed
    /// in the other leaves the two alike, and is given back with the start that lost it, both ways round. Nothing else
    /// that differs does: (i) a check FAILED in one and passed in the other, (ii) one not measured in one and FAILED in
    /// the other, (iii) two sets of failed checks that differ by one, (iv) verdicts that count different totals, (v) a
    /// record whose verdict does not parse, which is never alike, (vi) the same failed checks named in another order,
    /// with nothing tolerated, where the rule before it was narrowed holds whole, and (vii) a check not checked in one
    /// and passed in the other.
    #[test]
    fn two_starts_are_alike_but_for_a_check_not_measured_in_one() {
        let total = Proof::ALL.len();
        let speculation = Proof::SpeculationControls;
        let accounting = Proof::CpuAccounting;
        let template = record_from(tally_where(&[speculation], &[]));
        let store = record_from(tally_where(&[speculation], &[accounting]));
        let unmeasured_row = format!("{RECORDED_UNMEASURED}CPU accounting\n");
        assert!(store.contains(&unmeasured_row), "{store}");
        // Alike both ways round, with the check given back and the start that lost it named.
        let given = "CPU accounting was not measured in store, and passed in template";
        assert_eq!(
            alike(("template", &template), ("store", &store)).unwrap(),
            [given]
        );
        assert_eq!(
            alike(("store", &store), ("template", &template)).unwrap(),
            [given]
        );
        // A record is like itself, with nothing given back, a check not measured in both included.
        for record in [&template, &store] {
            assert_eq!(alike(("a", record), ("b", record)), Ok(vec![]));
        }
        // (i), (ii) and (iii), both ways round.
        let both = record_from(tally_where(&[speculation, accounting], &[]));
        let other = record_from(tally_where(&[speculation, Proof::Vfs], &[]));
        for (one, two) in [(&template, &both), (&store, &both), (&both, &other)] {
            assert!(alike(("a", one), ("b", two)).is_err(), "{two}");
            assert!(alike(("b", two), ("a", one)).is_err(), "{two}");
        }
        let failed_there = alike(("a", &store), ("b", &both));
        let words = "CPU accounting was not measured in a, and FAILED in b";
        assert_eq!(failed_there, Err(words.to_string()));
        // (iv): a record that counts one check more, its verdict and its result alike.
        let more = template.replace(
            &format!("{} of {total} ", total - 1),
            &format!("{total} of {} ", total + 1),
        );
        assert!(came_to(&more).is_ok(), "{more}");
        assert!(alike(("a", &template), ("b", &more)).is_err(), "{more}");
        assert!(alike(("b", &more), ("a", &template)).is_err(), "{more}");
        // (v): verdicts that do not parse: a word before the counts, "degraded: " left out of a degraded verdict and put
        // into a clean one, a name that is no check's, no verdict, and two.
        let clean = record_from(tally_where(&[], &[]));
        assert!(came_to(&clean).is_ok(), "{clean}");
        let line = template
            .lines()
            .find(|l| l.starts_with(BOOT_VERDICT))
            .unwrap();
        let no_such = "failed: no such check\n";
        for broken in [
            template.replace(" proofs passed", " proofs went"),
            template.replace(DEGRADED, "degraded: about "),
            template.replace(DEGRADED, ""),
            clean.replace(BOOT_VERDICT, &format!("{BOOT_VERDICT}{DEGRADED}")),
            template.replace("failed: speculation controls\n", no_such),
            template.replace(BOOT_VERDICT, "intuence-kernel: something else: "),
            format!("{template}{line}\n"),
        ] {
            assert!(came_to(&broken).is_err(), "{broken}");
            assert!(alike(("a", &template), ("b", &broken)).is_err());
            assert!(alike(("b", &broken), ("a", &template)).is_err());
        }
        // (vi): the same failed checks, named in the other order, parse, and nothing is tolerated.
        let reversed = both.replace(
            "failed: speculation controls, CPU accounting\n",
            "failed: CPU accounting, speculation controls\n",
        );
        assert_ne!(reversed, both);
        assert!(came_to(&reversed).is_ok(), "{reversed}");
        let differs = alike(("a", &both), ("b", &reversed));
        let words = "nothing was tolerated, and their lines differ";
        assert_eq!(differs, Err(words.to_string()));
        // (vii): the keyboard not checked in one alone is a difference, both ways round, and in both it is none (TASKS
        // item 429).
        let (keys, _) = with_unchecked(&[speculation], &[Proof::Keyboard]);
        for (one, two) in [(&template, &keys), (&keys, &template)] {
            let differs = alike(("a", one), ("b", two)).unwrap_err();
            assert!(differs.contains(" did not check "), "{differs}");
        }
        assert_eq!(alike(("a", &keys), ("b", &keys)), Ok(vec![]));
    }

    /// Every check of this kernel's, failed alone and then not measured alone, comes through [`came_to`] from records
    /// that the kernel's and the alpha's own writers make: no check's name, nor what one withdraws, breaks the verdict's
    /// lists apart at its ", " or "; ".
    #[test]
    fn every_check_comes_through_the_verdict_s_parse() {
        let total = Proof::ALL.len();
        for &proof in Proof::ALL {
            for unmeasured in [false, true] {
                let alone = [proof];
                let tally = if unmeasured {
                    tally_where(&[], &alone)
                } else {
                    tally_where(&alone, &[])
                };
                let record = record_from(tally);
                let came = came_to(&record).expect(&record);
                let named = BTreeSet::from([proof.name()]);
                let (failed, lost) = if unmeasured {
                    (BTreeSet::new(), named)
                } else {
                    (named, BTreeSet::new())
                };
                assert_eq!((came.failed, came.unmeasured), (failed, lost), "{record}");
                assert_eq!((came.total, came.not_run), (total, 0), "{record}");
            }
        }
        // Each that can have nothing to test, for each reason it can have, with a line of its own (TASKS item 430).
        for row in bootproof::CAN_BE_EMPTY {
            for why in [Why::Missing, Why::DidNotWork] {
                if row.words(why).is_none() {
                    continue;
                }
                let mut tally = tally_where(&[], &[]);
                tally.record(row.proof, Answer::NothingToTest(why));
                let record = record_from(tally);
                let came = came_to(&record).expect(&record);
                assert!(
                    came.empty.keys().eq([&row.proof.name()]) && came.failed.is_empty(),
                    "{record}"
                );
                assert_eq!((came.total, came.not_run), (total, 0), "{record}");
            }
        }
        // The two that can be not checked, alone and both, each with a line of its own (TASKS item 429). A record that
        // lacks one of the lines, has it twice, gives another reason or counts otherwise is refused.
        let two = [Proof::Keyboard, Proof::NetworkCard];
        for unchecked in [&two[..1], &two[1..], &two[..]] {
            let (record, _) = with_unchecked(&[], unchecked);
            let came = came_to(&record).expect(&record);
            let named: BTreeSet<&str> = unchecked.iter().map(|proof| proof.name()).collect();
            assert_eq!(came.unchecked, named, "{record}");
            assert!(came.failed.is_empty() && came.unmeasured.is_empty());
            let row = record
                .lines()
                .find(|line| line.starts_with(RECORDED_UNCHECKED))
                .unwrap();
            let line = format!("{row}\n");
            let count = format!(" {} not checked. ", unchecked.len());
            for broken in [
                record.replace(&line, ""),
                record.replace(&line, &format!("{line}{line}")),
                record.replace(&line, &line.replace(" (", " (for another reason, ")),
                record.replace(&count, " 3 not checked. "),
            ] {
                assert_ne!(broken, record);
                assert!(came_to(&broken).is_err(), "{broken}");
            }
        }
    }

    /// The words of a start of the whole machine under the software processor, whose speculation controls fail as
    /// expected there, with `verdict`, and its log: as `tells` reads them.
    fn whole_machine(verdict: &str, unmeasured: Option<&str>) -> (String, String, String) {
        let mut log = format!("{BOOT_VERDICT}{verdict}\n");
        let none = empty_checks::none_empty();
        let result = alpha::result(&log, Accel::Tcg, alpha::WORKED, &none).unwrap();
        // The record as the kernel writes it, with a row for each failure (TASKS item 264).
        log += &alpha::record(&log, Accel::Tcg, alpha::WORKED, &none).unwrap();
        let unmeasured_line = unmeasured.map(|names| format!("{RECORDED_UNMEASURED}{names}\n"));
        assert_eq!(
            unmeasured_line.is_some_and(|line| log.contains(&line)),
            unmeasured.is_some(),
            "{log}"
        );
        (told(&log).unwrap(), log, result)
    }

    /// TASKS item 264, M3: the record's failure rows are no more failures. Where a check fails beside the one that the
    /// machine expects, the record has a row for each, and the start file names both once, as the verdict does; it is
    /// told so, and nothing beside it is heard. No row of any check that fails alone, on either processor, with its text,
    /// is one of a boot's failure markers.
    #[test]
    fn the_record_s_failure_rows_are_counted_once() {
        let total = Proof::ALL.len();
        let verdict = format!(
            "degraded: {} of {total} proofs passed; failed: speculation controls, CPU accounting",
            total - 2
        );
        let (words, log, result) = whole_machine(&verdict, None);
        let rows: Vec<&str> = log
            .lines()
            .filter(|line| line.starts_with(alpha_page::RECORDED_FAILED))
            .collect();
        assert_eq!(rows.len(), 2, "{log}");
        assert!(
            rows[1].contains("speculation controls (expected here). "),
            "{log}"
        );
        assert!(
            result.contains(" 2 FAILED (1 of them expected here). "),
            "{result}"
        );
        assert_eq!(words.matches("FAILED: ").count(), 1, "{words}");
        assert!(
            words.contains("\n  FAILED: speculation controls, CPU accounting\n"),
            "{words}"
        );
        assert_eq!(tells_whole(&words, &log), Ok(()));
        assert_eq!(heard(&words, &result), [""; 0]);
        let markers = crate::boot_failures();
        let none = empty_checks::none_empty();
        for &proof in Proof::ALL {
            for accel in [Accel::Tcg, Accel::Kvm] {
                let one = format!(
                    "{BOOT_VERDICT}degraded: {} of {total} proofs passed; failed: {}\n",
                    total - 1,
                    proof.name()
                );
                let record = alpha::record(&one, accel, alpha::WORKED, &none).unwrap();
                let row = record
                    .lines()
                    .find(|line| line.starts_with(alpha_page::RECORDED_FAILED))
                    .unwrap();
                let found: Vec<&&str> = markers.iter().filter(|m| row.contains(**m)).collect();
                assert_eq!(found, [&""; 0], "{row}");
            }
        }
    }

    /// TASKS item 298: owner item 500's marks, on a result that asks for a report, are no calming words in the start
    /// file's words either. A check not measured beside a failure that the machine expects, as items 278 and 518 let
    /// one through, is told with its mark and not refused; so is a second failure beside it.
    #[test]
    fn a_marked_result_with_a_check_not_measured_is_told() {
        let total = Proof::ALL.len();
        for (verdict, unmeasured, mark) in [
            (
                format!(
                    "degraded: {} of {total} proofs passed; not measured: CPU accounting; failed: speculation controls",
                    total - 2
                ),
                Some("CPU accounting"),
                " 1 FAILED (expected here), 1 not measured. ",
            ),
            (
                format!(
                    "degraded: {} of {total} proofs passed; not measured: wait timing; failed: speculation controls",
                    total - 2
                ),
                Some("wait timing"),
                " 1 FAILED (expected here), 1 not measured. ",
            ),
            (
                format!(
                    "degraded: {} of {total} proofs passed; failed: speculation controls, CPU accounting",
                    total - 2
                ),
                None,
                " 2 FAILED (1 of them expected here). ",
            ),
        ] {
            let (words, log, result) = whole_machine(&verdict, unmeasured);
            assert!(
                result.contains(mark) && result.ends_with(alpha_page::REPORT),
                "{result}"
            );
            // The words hold "expected", and only in the mark.
            assert_eq!(calming(&words), [format!("  {result}").as_str()], "{words}");
            assert_eq!(heard(&words, &result), [""; 0], "{words}");
            assert_eq!(tells_whole(&words, &log), Ok(()));
        }
    }

    /// TASKS item 298: beside a marked result that asks for a report, every other calming word is still heard, and so
    /// is a mark on any other line or in any other form.
    #[test]
    fn a_calming_word_beside_a_marked_report_is_still_heard() {
        let total = Proof::ALL.len();
        let verdict = format!(
            "degraded: {} of {total} proofs passed; not measured: CPU accounting; failed: speculation controls",
            total - 2
        );
        let (words, log, _) = whole_machine(&verdict, Some("CPU accounting"));
        assert_eq!(tells_whole(&words, &log), Ok(()));
        for (before, after) in [
            ("Is it busy?\n", ""),
            ("", "\n  That is no fault.\n"),
            ("", "\nNormal."),
            ("", "\n  (expected here)\n"),
            ("As expected.\n", ""),
            ("", "\n  1 FAILED (2 expected here)\n"),
        ] {
            let more = format!("{before}{words}{after}");
            let refused = tells_whole(&more, &log).unwrap_err();
            assert!(refused.contains("and beside it stands"), "{refused}");
        }
        // On the result's own line, a bracket in another form is no mark: "expected" is heard in it.
        for other in [
            " (x of them expected here)",
            " ( of them expected here)",
            " (expected  here)",
            " (expected)",
        ] {
            let result = format!(
                "85 of {total} checks passed. 1 FAILED{other}, 1 not measured. Please report it."
            );
            let words = format!("Its result:\n  {result}\n");
            assert_eq!(
                heard(&words, &result),
                [format!("  {result}").as_str()],
                "{result}"
            );
        }
    }

    /// TASKS item 298: a mark on a result that does not end "Please report it." is heard (owner item 500), wherever the
    /// result ends otherwise; and nothing is heard beside a good one.
    #[test]
    fn a_mark_on_a_result_that_asks_for_no_report_is_heard() {
        for result in [
            "85 of 87 checks passed. 1 FAILED (expected here), 1 not measured.",
            "85 of 87 checks passed. 2 FAILED (1 of them expected here).",
            "85 of 87 checks passed. 1 FAILED (expected here), 1 not measured. Please report",
        ] {
            let line = format!("  {result}");
            let words =
                format!("Its result:\n{line}\n  FAILED: speculation controls (expected here)\n");
            assert_eq!(
                heard(&words, result),
                [
                    line.as_str(),
                    "  FAILED: speculation controls (expected here)"
                ],
                "{result}"
            );
        }
        let good = "86 of 87 checks passed. 1 FAILED, as expected here.";
        assert_eq!(heard(&format!("  {good}\n"), good), [""; 0]);
    }

    /// The two results that the start files know as good ones are the kernel's own.
    #[test]
    fn the_start_files_know_the_good_results() {
        let total = Proof::ALL.len();
        let none = empty_checks::none_empty();
        let result = |log: &str| alpha::result(log, Accel::Tcg, alpha::WORKED, &none);
        let log = |passed, failed| {
            let verdict = format!("{BOOT_VERDICT}degraded: {passed} of {total} proofs passed");
            result(&(verdict + failed + "\n")).unwrap()
        };
        let texts = package::texts();
        let all = format!("{BOOT_VERDICT}{total} of {total} proofs passed\n");
        assert_eq!(result(&all), Ok(texts.passed));
        let one = log(total - 1, "; failed: speculation controls");
        assert!(one.ends_with(&texts.expected), "{one}");
        assert!(alpha_page::is_good(&one));
        let other = log(total - 1, "; failed: rasterizer");
        assert!(!alpha_page::is_good(&other), "{other}");
        // The package's own result, in which checks had nothing to test, ends as the other good one does (TASKS item
        // 430), and so does one in which nothing failed beside them.
        for failed in [&[Proof::SpeculationControls][..], &[]] {
            let record = record_from(of_the_package(failed));
            let result = alpha::recorded(&record).unwrap();
            assert!(result.ends_with(&texts.expected), "{result}");
        }
    }

    /// Both start files can be made to start a machine that lacks three parts, and nothing else of them changes.
    #[test]
    fn three_parts_can_be_taken_out_of_both_start_files() {
        let texts = alpha_package::launcher::Texts {
            name: "N".into(),
            snapshot: ", s".into(),
            label: alpha_package::contents::Label::Unmarked,
            version: "V".into(),
            limits: Vec::new(),
            result: "r".into(),
            passed: "o".into(),
            expected: "e".into(),
            parts: "p".into(),
            verdict: "v".into(),
            last_line: "l".into(),
            late: LATE_TIMER.into(),
            timer_wrong: crate::TIMER_WRONG.into(),
            too_little: framekernel::bootproof::TOO_LITTLE_MEMORY.into(),
            too_little_at_most: framekernel::bootproof::TOO_LITTLE_AT_MOST.into(),
            too_little_free: framekernel::bootproof::TOO_LITTLE_FREE.into(),
            unmeasured: "u".into(),
            unmeasured_text: vec!["w".into()],
            empty: "n".into(),
            unchecked: "c".into(),
            keys_came: "k".into(),
            again: "g".into(),
            report: "h".into(),
            again_text: vec!["i".into()],
            ..package::texts()
        };
        for name in ["start.sh", "start.cmd"] {
            let files = alpha_package::launcher::write(&texts);
            let file = files.iter().find(|f| f.name == name).unwrap();
            let whole = String::from_utf8(file.bytes.clone()).unwrap();
            let changed = with_less(&whole).unwrap();
            let end = if name == "start.cmd" {
                " ^\r\n"
            } else {
                " \\\n"
            };
            let gone: Vec<&str> = whole
                .split_inclusive('\n')
                .filter(|line| !changed.contains(line) && !line.contains(LATE_TIMER))
                .map(|line| line.strip_suffix(end).unwrap().trim())
                .collect();
            let begin = [
                "-smp 2",
                "-device intel-iommu,",
                "-drive if=none,id=nvme0,",
                "-device nvme,",
            ];
            assert_eq!(gone.len(), begin.len(), "{gone:?}");
            for (gone, begins) in gone.iter().zip(begin) {
                assert!(gone.starts_with(begins), "{gone}");
            }
            assert!(!changed.contains("nvme") && !changed.contains(LATE_TIMER));
            let one = format!("-smp 1{end}");
            assert_eq!(changed.matches(&one).count(), 1);
            assert_eq!(changed.matches(BOOT_VERDICT).count(), 1);
            assert_eq!(changed.lines().count() + 3, whole.lines().count());
            assert!(with_less(&changed).is_err());
        }
    }

    #[test]
    fn the_time_must_be_the_one_of_the_start() {
        let log = "intuence-kernel: wall clock: 2026-12-04T00:00:05Z (Unix time 1796342405.007), from the CMOS RTC\n";
        assert_eq!(right_time(log, 1_796_342_400, 1_796_342_460), Ok(()));
        assert!(right_time(log, 1_796_342_409, 1_796_342_460).is_err());
        assert!(right_time(log, 1_796_342_300, 1_796_342_401).is_err());
        assert!(right_time("", 0, u64::MAX / 2).is_err());
    }

    /// A pull request has the package started for the same files as a push to `main`, the whole
    /// kernel and loader among them (TASKS item 293). A file that is named there and has moved would
    /// no longer be looked at.
    #[test]
    fn the_package_is_started_for_the_same_files_on_main() {
        let root = crate::repo_root();
        let text = fs::read_to_string(root.join(".github/workflows/package.yml")).unwrap();
        let lists = super::paths::lists(&text);
        let [asked, merged] = lists.as_slice() else {
            panic!("{} lists", lists.len());
        };
        let only = |list: &[&str], other: &[&str]| -> Vec<String> {
            list.iter()
                .filter(|path| !other.contains(path))
                .map(|path| path.to_string())
                .collect()
        };
        assert!(
            asked == merged,
            "the two lists of paths differ: only pull_request's names {:?}, only push's names {:?}, \
             and the order must be the same",
            only(asked, merged),
            only(merged, asked)
        );
        assert!(asked.contains(&"framekernel/**") && asked.contains(&"boot/**"));
        // TASKS item 416: what types Ctrl+C on Windows, which nothing of the package is built from.
        for path in [
            "developer-tools/pseudo-console/**",
            "developer-tools/xtask/src/package_test/**",
            // And five files that package-test uses itself, but not what those use in turn.
            "developer-tools/xtask/src/first_program.rs",
            "developer-tools/xtask/src/process_tree.rs",
            "developer-tools/xtask/src/second_monitor.rs",
            "developer-tools/xtask/src/serial.rs",
            "developer-tools/xtask/src/turns.rs",
        ] {
            assert!(asked.contains(&path), "{path} is not named");
        }
        for file in asked.iter().filter(|file| !file.contains('*')) {
            assert!(root.join(file).exists(), "{file}");
        }
        for (_, run) in text
            .lines()
            .filter_map(|line| line.split_once("run: bash "))
        {
            assert!(asked.contains(&run), "{run} is run and not named");
        }
    }

    /// TASKS item 416: where there is no `cmd.exe`, the command fails and says why, so that a run which tried nothing
    /// never looks like one that passed.
    #[cfg(not(windows))]
    #[test]
    fn package_ctrl_c_is_refused_where_there_is_no_cmd() {
        let refused = super::ctrl_c(&Settings::default());
        assert_eq!(refused, Err(WINDOWS_ALONE.to_string()));
        assert!(WINDOWS_ALONE.starts_with("package-ctrl-c runs on Windows alone"));
    }

    #[test]
    fn a_qemu_without_x2apic_is_known_by_its_first_number() {
        for (version, old) in [("8.2.2", true), ("9.0.0", false), ("11.1.3", false)] {
            assert_eq!(too_old(version), old, "{version}");
        }
    }

    /// The start file takes a computer's own processor only if it has what the kernel needs.
    #[test]
    fn the_start_file_asks_for_what_the_kernel_refuses_to_start_without() {
        let none = framekernel::features::Features::default();
        let kernel: Vec<&str> = none.missing_baseline().collect();
        let script = alpha_package::launcher::PROCESSOR_NEEDS.map(|(kernel, _)| kernel);
        assert_eq!(kernel, script);
    }

    #[test]
    fn the_page_names_the_record_the_start_file_writes() {
        assert_eq!(framekernel::alpha_page::LOG_FILE, LOG);
    }

    /// TASKS item 389: the rule that sets aside a line that carries a time, and the lines it leaves, a number of
    /// something else among them.
    #[test]
    fn a_line_carries_a_time_by_its_number_and_unit() {
        for line in [
            "intuence-kernel: count moved 29 in 1000 us",
            "intuence-kernel: CPU 1 (APIC ID 1) online after 24691 us",
            "intuence-kernel: calibrated against the PM timer: 10ms",
            "xtask: it ended by itself in 5.5 s",
            "intuence-kernel: TSC 2400 MHz",
            "within a tick (10000000 ns) true",
            "intuence-kernel: wall clock: 2026-12-19 10:00:00 UTC",
        ] {
            assert!(carries_a_time(line), "{line}");
        }
        for line in [
            "intuence-kernel: the processor has no x2APIC",
            "intuence-kernel: 2 sockets, 3 dies",
            "intuence-kernel: frame allocator: 61204 free frames (239 MiB), bitmap of 1 pages at 0x1000",
            "intuence-kernel: NVMe: 256 namespaces, MDTS 7",
            "intuence-kernel: alpha: RESULT: 86 of 87 checks passed. 1 FAILED, as expected here.",
            "BdsDxe: loading Boot0002",
        ] {
            assert!(!carries_a_time(line), "{line}");
        }
    }

    /// TASKS item 389: two records whose checks came to the same behave alike, whatever their other lines, and so do two
    /// in which a check was not measured in one and passed in the other, by the narrowed rule (the Founder session's
    /// word, owner item 441); two in which it was not measured in one and FAILED in the other do not. A record whose
    /// failures differ does not, and neither does one with no verdict at all. The records are made by the kernel's and
    /// the alpha's own writers ([`record_from`]), each with its other lines after.
    #[test]
    fn two_starts_behave_alike_by_their_checks() {
        let tail = "\nintuence-kernel: took 5 ms\n";
        let record = |tally: Tally, other: &str| record_from(tally) + other + tail;
        let speculation = Proof::SpeculationControls;
        let a = record(tally_where(&[speculation], &[]), "intuence-kernel: one");
        let b = record(tally_where(&[speculation], &[]), "intuence-kernel: two");
        assert!(behaves_alike(("a", &a), ("b", &b)).is_ok());
        let lost = tally_where(&[speculation], &[Proof::CpuAccounting]);
        let lost = record(lost, "intuence-kernel: one");
        assert!(behaves_alike(("a", &a), ("lost", &lost)).is_ok());
        let fewer = tally_where(&[speculation, Proof::CpuAccounting], &[]);
        let fewer = record(fewer, "intuence-kernel: one");
        assert!(behaves_alike(("a", &a), ("fewer", &fewer)).is_err());
        // The narrowing's other edge: not measured in one, and FAILED in the other.
        assert!(behaves_alike(("lost", &lost), ("fewer", &fewer)).is_err());
        let other = record(tally_where(&[Proof::Vfs], &[]), "intuence-kernel: one");
        assert!(behaves_alike(("a", &a), ("other", &other)).is_err());
        assert!(behaves_alike(("none", "x\n"), ("none", "x\n")).is_err());
    }

    /// TASKS item 389: a place of this computer's, or its person's name, is found in a file as text and as UEFI's
    /// UTF-16, and is said by its kind alone; a file with neither holds none.
    #[test]
    fn a_host_path_is_found_as_text_and_as_utf_16() {
        let marks = vec![
            ("a folder of people's homes", "/Users/".to_string()),
            ("this computer's person's name", "a-person".to_string()),
        ];
        assert_eq!(
            holds_a_mark(b"intuence-kernel: nothing of the host", &marks),
            None
        );
        assert_eq!(
            holds_a_mark(
                b"qemu-system-x86_64: could not open /Users/runner/code.fd",
                &marks
            ),
            Some("a folder of people's homes")
        );
        let wide: Vec<u8> = "Boot0001 a-person"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(
            holds_a_mark(&wide, &marks),
            Some("this computer's person's name")
        );
        let all = host_marks(Path::new("/tmp/x/Für Tester, neu/p"));
        assert!(
            all.iter()
                .any(|(kind, mark)| *kind == "the package's own folder"
                    && mark == "/tmp/x/Für Tester, neu/p")
        );
        assert!(all.iter().all(|(_, mark)| !mark.is_empty()));
    }

    /// TASKS item 389: what the start file says it copied is the package's one store by its name, or QEMU's
    /// template by its file's name, and never a path: a person's home, a Mac's or Windows' folders, or a store's
    /// path written with Windows' separator.
    #[test]
    fn what_was_copied_is_a_name_and_never_a_path() {
        for took in [
            "firmware-variables/528k.fd",
            "QEMU's own template, edk2-i386-vars.fd",
            "QEMU's own template, OVMF_VARS_4M.fd",
        ] {
            assert!(named_not_a_path(took).is_ok(), "{took}");
        }
        assert!(from_an_empty_store("firmware-variables/528k.fd"));
        assert!(!from_an_empty_store(
            "QEMU's own template, edk2-i386-vars.fd"
        ));
        for took in [
            "/Users/runner/qemu/edk2-i386-vars.fd",
            "/home/runner/qemu/edk2-i386-vars.fd",
            "C:\\Program Files\\qemu\\share\\edk2-i386-vars.fd",
            "QEMU's own template, /home/runner/edk2-i386-vars.fd",
            "QEMU's own template, C:\\edk2-i386-vars.fd",
            "QEMU's own template, ",
            "firmware-variables\\528k.fd",
            "firmware-variables/64k.fd",
            "/tmp/Päckchen, neu/firmware-variables/528k.fd",
            "",
        ] {
            assert!(named_not_a_path(took).is_err(), "{took}");
        }
    }
}
