//! The files a person starts the package with, and the one they read first: `start.sh`,
//! `start.cmd` and `START-HERE.txt` (TASKS item 253). macOS gets no file for a double-click: it
//! refuses one that it does not know the maker of, and offers to delete it (owner item 472).
//!
//! The scripts are templates beside this file, filled in from [`machine`], from [`Texts`] and from
//! the lists here, so that the machine they make and the one the boot tests know are one.

use crate::contents::{
    self, BOOT_FOLDER, EMPTY_STORES, FIRMWARE_VARIABLES, FIRMWARE_VARIABLES_FROM, LOG, LOG_BEFORE,
    NETWORK_FOLDER, RUN_FOLDER, TEST_DISK,
};
use crate::emulator::{Argument, Place, path_value};
use crate::machine::{self, Processor};
use crate::zip::Entry;

/// The QEMU versions the package is tested with, as the texts say them.
pub const TESTED: &str = "11.2.0";

/// Where else than in the person's `PATH` QEMU is looked for: Homebrew's two folders, and
/// MacPorts'. A window opened by a double-click may know none of them.
pub const QEMU_FOLDERS: &str = "/opt/homebrew/bin /usr/local/bin /opt/local/bin";

/// The first QEMU whose software processor has x2APIC, which the kernel needs: its first number.
/// (QEMU's commit `774204cf9874`, which is in 9.0.0 and not in 8.2; the research ledger of
/// 2026-12-03 on the package's formats.)
pub const X2APIC_SINCE: u32 = 9;

/// How many seconds a start without a window goes on after a line after which neither the system nor its loader goes
/// on, so that what they write right after it is in the record too (TASKS item 338).
pub const SETTLE_SECONDS: u32 = 3;

/// How long a start's record may stay the same before the start is stuck, in whole minutes: START-HERE.txt's "no new
/// dot has come for 2 minutes", which a start without a window ends by itself (TASKS item 338). The start files and
/// START-HERE.txt take it from here.
pub const QUIET_MINUTES: u32 = 2;

/// How many characters of what the record says of a stop the start files print, on one row: a fault's words, then
/// its place, cut with "..." (TASKS item 338, the Founder session's condition 4).
pub const FAULT_WIDTH: usize = 76;

/// How many seconds a start file waits for QEMU to end once it has asked it to, before it ends that QEMU itself by its
/// own number: `start.cmd` without a window (TASKS item 399), since QEMU on Windows has been seen not to act on `quit`,
/// and `start.sh` in every start (TASKS item 443). Each wait and the row that says it take this one figure.
pub const END_WAIT_SECONDS: u32 = 15;

/// The same on Windows: the folder of the installer that QEMU's download page leads to, which puts
/// nothing in the `PATH`.
const WINDOWS_QEMU_FOLDER: &str = r"%ProgramFiles%\qemu";

/// The UEFI firmware that comes with QEMU itself: its code for x86-64 without Secure Boot, and the
/// variables to copy. On Windows, where nobody else gives a QEMU its firmware, it is looked for by
/// these names. QEMU 11.2 has the code and no such template (TASKS item 389): the start files then
/// copy the package's one store, for code of the one length it carries a store for ([`FIRMWARE_LAYOUT`]).
pub const QEMUS_FIRMWARE: [&str; 2] = ["edk2-x86_64-code.fd", "edk2-i386-vars.fd"];

/// The copy of the firmware's code that QEMU reads, in [`RUN_FOLDER`] (TASKS item 390). QEMU's own lines name the files that
/// it is given, and where its firmware lies can hold the person's name.
pub const FIRMWARE_CODE: &str = "firmware-code.fd";

/// The one firmware layout that the package carries a store for: the length in bytes of the firmware's code file, and
/// of its variables store, which lies below the code in the flash. It is the 4 MB layout of EDK2's own `OvmfPkg/README`,
/// under "OVMF Flash Layout" (its blob `1dbcaad1`, the same at QEMU 11.2.0's EDK2 submodule `2970e569`): 256 KiB of
/// variables, the event log and the FTW work block, and 264 KiB of FTW spare blocks. QEMU's own x86-64 firmware has this
/// code. The store is QEMU 11.1.3's own empty template ([`crate::contents::empty_store_bytes`]). A code file of any
/// other length, the README's 1 and 2 MB layouts included, is refused in the HCI Architect's words (TASKS item 389).
pub const FIRMWARE_LAYOUT: (u64, u64) = (0x37_C000, 0x8_4000);

/// The length of the variables store that a firmware code file of `code` bytes needs, by [`FIRMWARE_LAYOUT`], or `None`
/// for any other length, which the package carries no store for.
#[must_use]
pub fn store_size(code: u64) -> Option<u64> {
    (code == FIRMWARE_LAYOUT.0).then_some(FIRMWARE_LAYOUT.1)
}

/// What the kernel refuses to start without (`framekernel::features`, x86-64-v3), by the kernel's
/// name for it and the name Linux has for it in `/proc/cpuinfo`.
pub const PROCESSOR_NEEDS: [(&str, &str); 21] = [
    ("long mode", "lm"),
    ("FPU", "fpu"),
    ("CMOV", "cmov"),
    ("SSE", "sse"),
    ("SSE2", "sse2"),
    ("SSE3", "pni"),
    ("SSSE3", "ssse3"),
    ("SSE4.1", "sse4_1"),
    ("SSE4.2", "sse4_2"),
    ("POPCNT", "popcnt"),
    ("CMPXCHG16B", "cx16"),
    ("LAHF/SAHF", "lahf_lm"),
    ("AVX", "avx"),
    ("AVX2", "avx2"),
    ("FMA", "fma"),
    ("F16C", "f16c"),
    ("BMI1", "bmi1"),
    ("BMI2", "bmi2"),
    ("LZCNT", "abm"),
    ("MOVBE", "movbe"),
    ("XSAVE", "xsave"),
];

/// How the loader's two lines go on, after its first word, that say it could not get memory (TASKS item 424): what it could
/// not allocate, and the kernel's file that it could not read. The second is one only where it holds
/// [`NO_MEMORY`] too, since a file can be unreadable for other reasons.
pub const NOT_ALLOCATED: &str = "cannot allocate ";
/// See [`NOT_ALLOCATED`].
pub const NOT_READ: &str = "cannot read ";
/// The firmware's name for memory that is not there, as the loader writes it. Alone it says nothing of a stop: the loader
/// goes on after "no program: ...", which can hold it.
pub const NO_MEMORY: &str = "EFI_OUT_OF_RESOURCES";

/// How the loader's line goes on, after its first word, that refuses a processor without NX. The rows are a processor's
/// that lacks what the system needs, since KVM lends the computer's own (TASKS item 428).
pub const NO_NX: &str = "the processor has no NX bit";
/// How its two lines go on that say, beside [`Stops::rejected`], that it found no kernel it can use: there is no such file,
/// or it is not whole.
pub const NO_KERNEL_FILE: &str = "no Framekernel image at ";
/// See [`NO_KERNEL_FILE`].
pub const BAD_KERNEL_FILE: &str = "the kernel file cannot be used: ";
/// A part of each line that the loader writes under a refusal, whatever the reason: where it stays, and where it goes back
/// to the firmware (TASKS item 428). Neither it nor the system goes on after one, so each ends a start without a window.
/// The second stops short of an apostrophe, which would end a quoted word in `start.sh`. No line of a loader that is
/// built for a real computer has either.
pub const LOADER_CLOSED: [&str; 2] = [
    "for the reason above. Nothing more will happen here.",
    "for the reason above. The firmware",
];

/// The lines of the record after which neither the system nor its loader goes on (TASKS item 338). A start without a
/// window ends a few seconds after one of them, and the start files say why, with rows for each. Each is part of a
/// line, as `grep -F` and `findstr /l` find it, and none has a quotation mark, a per cent sign, or an exclamation mark,
/// which `start.cmd` would read as an expansion where it uses one under delayed expansion (TASKS item 392).
#[derive(Clone, Copy, Debug)]
pub struct Stops {
    /// A check failed that the system cannot go on without (ADR-0013). The names of the checks follow it, after ": ",
    /// and " failed; " follows them.
    pub refused: &'static str,
    /// How the line ends in which the processor lacks what the system needs, which it names after "missing:".
    pub baseline: &'static str,
    /// How the loader's line ends in which it refuses that processor before it starts the system, which it names
    /// after "missing:" too (TASKS item 22). Where the loader refuses it, the system's own line never comes.
    pub loader_baseline: &'static str,
    /// The system cannot keep itself from user pages, and stops (TASKS item 374). What failed follows it, after ": ",
    /// and " failed" follows that.
    pub isolation: &'static str,
    /// How the line ends, before that one, in which the system names each of [`Stops::isolation_features`] with
    /// `true` or `false`. A feature that is `false` is one the processor lacks.
    pub isolation_incomplete: &'static str,
    /// The processor's features that line names, each a plain word.
    pub isolation_features: &'static [&'static str],
    /// A fault in the system's own code: Rust's place follows it, and its words are on the next line.
    pub panic: &'static str,
    /// The last line of the system's report of an exception, which has only registers.
    pub exception: &'static str,
    /// How the line of that report begins that names the exception.
    pub exception_named: &'static str,
    /// Lines after which the system halts on an error in its own code that has no place to name, such as a kernel that
    /// did not start on its boot flow (TASKS item 378). Each is said as its line is, as a line of [`Stops::unusable`] is.
    pub halted: &'static [&'static str],
    /// The memory map, or the start-up information, that the loader handed the system, which it could not use.
    pub unusable: &'static [&'static str],
    /// The loader refused the kernel.
    pub rejected: &'static str,
    /// A fault in the loader's own code, written as the system's is.
    pub loader_panic: &'static str,
    /// How the system's own lines begin.
    pub kernel_prefix: &'static str,
    /// How the loader's own lines begin.
    pub loader_prefix: &'static str,
}

impl Stops {
    /// Every line, in the order the start files look for them.
    #[must_use]
    pub fn all(&self) -> Vec<&'static str> {
        let mut all = vec![
            self.refused,
            self.baseline,
            self.loader_baseline,
            self.isolation,
            self.panic,
            self.exception,
        ];
        all.extend_from_slice(self.halted);
        all.extend_from_slice(self.unusable);
        all.extend([self.rejected, self.loader_panic]);
        all.extend(LOADER_CLOSED);
        all
    }
}

/// What the record says of the program that a person types into, behind the checks' last line (TASKS item 444). The start
/// files say rows of their own for it, and never a part of these lines.
#[derive(Clone, Copy, Debug)]
pub struct Program {
    /// How each line about it begins. The texts below stand behind that, each up to its line's end, but for
    /// [`Program::by_a_fault`].
    pub begins: &'static str,
    /// It was started. The next line is about its end.
    pub started: &'static str,
    /// It was not started, though it should have been.
    pub did_not_start: &'static str,
    /// How the line goes on in which an error ended it: the kind of the error follows, whichever it is.
    pub by_a_fault: &'static str,
    /// Its memory could not be shown to be free again. This one and the next stand behind the line about its end.
    pub not_accounted_for: &'static str,
    /// Its memory could not be counted in time.
    pub not_in_time: &'static str,
}

/// What the system calls itself, says of itself and prints, for the scripts and the text.
#[derive(Clone, Debug)]
pub struct Texts {
    /// The system's name.
    pub name: String,
    /// Which build it is, after the name and a comma: which alpha, or that it is none, and its version (TASKS item 403).
    pub version: String,
    /// What follows that in a start's first row: that it is a development snapshot, for an alpha, and nothing for a
    /// build that is none, whose words say it.
    pub snapshot: String,
    /// What the package says of its publication, for START-HERE.txt's second line.
    pub label: contents::Label,
    /// What it must not be trusted with, a sentence or two each.
    pub limits: Vec<String>,
    /// How the line of the record begins that has the last page's result, in one sentence.
    pub result: String,
    /// That sentence, whole, where every check passed and nothing is to be reported.
    pub passed: String,
    /// How it ends where checks failed and each of them was expected to.
    pub expected: String,
    /// How the line of the record begins that names the parts that did not work, if there are any.
    pub parts: String,
    /// How the line of the record begins that says what its checks came to, and names those that failed.
    pub verdict: String,
    /// The record's last line about the checks, of a start that finished. Behind it stand the lines about the program that
    /// a person types into ([`Texts::program`]), and those of a stop.
    pub last_line: String,
    /// What the record says of a timer whose interrupts came late, which a slow or busy computer does.
    pub late: String,
    /// How the line of the record begins that says what became of the test picture (TASKS item 425).
    pub picture: String,
    /// What follows that, whole, where somebody ended the picture from the keyboard. That is no fault, and in a start with
    /// a window the start files say so under a good result.
    pub taken_back: String,
    /// How the record's line ends in which the system refused its timer, with the colon before it. A busy or slow
    /// computer can make it do that, and the terminal says so in place of the rows for any start that ended early
    /// (TASKS item 269).
    pub timer_wrong: String,
    /// How the record's line begins that says the system had too little memory for its checks, which it writes last
    /// where it stopped or a check failed for it (TASKS item 264). The start files say so, with its figures, in place of
    /// the rows for any start that ended early.
    pub too_little: String,
    /// What stands between that line's two figures where the system stopped before it knew what it had for its checks:
    /// the first is all it could use (TASKS item 424).
    pub too_little_at_most: String,
    /// What stands between them where it knew: the first is what was free as its checks began.
    pub too_little_free: String,
    /// How the line of the record begins that names the checks that could not be measured, if there are any.
    pub unmeasured: String,
    /// What is said under them, a row each.
    pub unmeasured_text: Vec<String>,
    /// How each line of the record begins that names a check which had nothing to test, with its reason (TASKS item
    /// 430). There can be any number of them, and a good result can have some.
    pub empty: String,
    /// How each line of the record begins that names a check which could not check what it is for, with its reason
    /// (TASKS item 429). Two checks can come to that, the network card's and the keyboard's: `start.cmd` reads the first
    /// such line and the last.
    pub unchecked: String,
    /// What follows that for the keyboard's check, in whose every try keys came, whole.
    pub keys_came: String,
    /// How a result ends that asks for a new start: keys came, and nothing else is wrong.
    pub again: String,
    /// How one ends that asks for a report. A start without a window says this in place of [`Texts::again`], since
    /// nobody can have pressed a key there.
    pub report: String,
    /// What is said under the keyboard's check where the result asks for a new start, a row each.
    pub again_text: Vec<String>,
    /// What the record says of the program that a person types into (TASKS item 444).
    pub program: Program,
    /// How each line begins in which the system's console says that lines of the record were lost (TASKS item 444).
    pub lost: &'static [&'static str],
    /// The lines after which neither the system nor its loader goes on (TASKS item 338).
    pub stops: Stops,
}

/// The package's files for the person: what to read, and what to start.
#[must_use]
pub fn write(texts: &Texts) -> Vec<Entry> {
    let file = |name: &str, executable, text: &str| Entry {
        name: name.into(),
        bytes: fill(text, texts).into_bytes(),
        executable,
    };
    // `cmd.exe` loses its place in a file whose lines end as elsewhere.
    let for_windows = fill(include_str!("start.cmd"), texts).replace('\n', "\r\n");
    vec![
        file("START-HERE.txt", false, include_str!("START-HERE.txt")),
        Entry {
            name: "start.cmd".into(),
            bytes: for_windows.into_bytes(),
            executable: false,
        },
        file("start.sh", true, include_str!("start.sh")),
    ]
}

/// `template` with each of its `@NAMES@` filled in.
fn fill(template: &str, texts: &Texts) -> String {
    let flags = PROCESSOR_NEEDS.map(|(_, linux)| linux).join(" ");
    let limits: String = texts.limits.iter().map(|limit| item(limit)).collect();
    let processor = |which| shell(&machine::processor(which), "        ");
    // The rows under the checks that could not be measured, and under the keyboard's where keys came, behind the margin of
    // a row under a check's name.
    let rows_under = |rows: &[String]| -> String {
        let row = |row: &String| format!("    {row}\n");
        rows.iter().map(row).collect()
    };
    let unmeasured_rows = rows_under(&texts.unmeasured_text);
    let again_rows = rows_under(&texts.again_text);
    let say = |rows: &str| words(&rows.lines().collect::<Vec<_>>());
    // The loader's lines that say it found no kernel it can use.
    let loader_says = |rest: &str| format!("{}{rest}", texts.stops.loader_prefix);
    let files = [NO_KERNEL_FILE, BAD_KERNEL_FILE].map(loader_says);
    let no_kernel = [texts.stops.rejected, &files[0], &files[1]];
    let values = [
        ("@NAME@", texts.name.clone()),
        ("@VERSION@", texts.version.clone()),
        ("@SNAPSHOT@", texts.snapshot.clone()),
        ("@LABEL@", texts.label.heading().into()),
        ("@LIMITS@", limits.trim_end().into()),
        ("@TESTED@", TESTED.into()),
        ("@X2APIC_SINCE@", X2APIC_SINCE.to_string()),
        ("@FOLDERS@", QEMU_FOLDERS.into()),
        ("@FLAGS@", flags),
        ("@LOG@", LOG.into()),
        ("@LOG_BEFORE@", LOG_BEFORE.into()),
        ("@RESULT@", texts.result.clone()),
        ("@PASSED@", texts.passed.clone()),
        ("@EXPECTED@", texts.expected.clone()),
        ("@PARTS@", texts.parts.clone()),
        ("@VERDICT@", texts.verdict.clone()),
        ("@LAST_LINE@", texts.last_line.clone()),
        ("@LATE@", texts.late.clone()),
        ("@PICTURE@", texts.picture.clone()),
        ("@TAKEN_BACK@", texts.taken_back.clone()),
        ("@TIMER_WRONG@", texts.timer_wrong.clone()),
        (
            "@TIMER_WORDS@",
            texts.timer_wrong.trim_start_matches(": ").into(),
        ),
        ("@TOO_LITTLE@", texts.too_little.clone()),
        ("@TOO_LITTLE_LENGTH@", texts.too_little.len().to_string()),
        ("@TOO_LITTLE_AT_MOST@", texts.too_little_at_most.clone()),
        ("@TOO_LITTLE_FREE@", texts.too_little_free.clone()),
        ("@GIVEN_MIB@", machine::MEMORY_MIB.to_string()),
        ("@UNMEASURED@", texts.unmeasured.clone()),
        ("@UNMEASURED_SAY@", say(&unmeasured_rows)),
        ("@CMD_UNMEASURED@", batch_echo(&unmeasured_rows)),
        ("@UNMEASURED_LENGTH@", texts.unmeasured.len().to_string()),
        ("@EMPTY@", texts.empty.clone()),
        ("@EMPTY_LENGTH@", texts.empty.len().to_string()),
        ("@UNCHECKED@", texts.unchecked.clone()),
        ("@UNCHECKED_LENGTH@", texts.unchecked.len().to_string()),
        ("@KEYS_CAME@", texts.keys_came.clone()),
        ("@AGAIN@", texts.again.clone()),
        ("@REPORT@", texts.report.clone()),
        ("@AGAIN_SAY@", say(&again_rows)),
        ("@CMD_AGAIN@", batch_echo(&again_rows)),
        ("@PROGRAM@", texts.program.begins.into()),
        ("@STARTED@", texts.program.started.into()),
        ("@DID_NOT_START@", texts.program.did_not_start.into()),
        ("@BY_A_FAULT@", texts.program.by_a_fault.into()),
        (
            "@NOT_ACCOUNTED_FOR@",
            texts.program.not_accounted_for.into(),
        ),
        ("@NOT_IN_TIME@", texts.program.not_in_time.into()),
        ("@LOST@", words(texts.lost)),
        ("@CMD_LOST@", findstr_words(texts.lost)),
        ("@STOP_LINES@", grep_words(&texts.stops.all())),
        ("@CMD_STOP_LINES@", findstr_words(&texts.stops.all())),
        ("@UNUSABLE@", words(texts.stops.unusable)),
        ("@CMD_UNUSABLE@", findstr_words(texts.stops.unusable)),
        ("@HALTED@", words(texts.stops.halted)),
        ("@CMD_HALTED@", findstr_words(texts.stops.halted)),
        ("@REFUSED@", texts.stops.refused.into()),
        ("@BASELINE@", texts.stops.baseline.into()),
        ("@LOADER_BASELINE@", texts.stops.loader_baseline.into()),
        ("@ISOLATION@", texts.stops.isolation.into()),
        (
            "@ISOLATION_INCOMPLETE@",
            texts.stops.isolation_incomplete.into(),
        ),
        (
            "@ISOLATION_FEATURES@",
            words(texts.stops.isolation_features),
        ),
        ("@PANIC@", texts.stops.panic.into()),
        ("@EXCEPTION@", texts.stops.exception.into()),
        ("@EXCEPTION_NAMED@", texts.stops.exception_named.into()),
        ("@NO_NX@", loader_says(NO_NX)),
        ("@NO_KERNEL@", words(&no_kernel)),
        ("@CMD_NO_KERNEL@", findstr_words(&no_kernel)),
        ("@LOADER_CLOSED@", words(&LOADER_CLOSED)),
        ("@CMD_LOADER_CLOSED@", findstr_words(&LOADER_CLOSED)),
        ("@LOADER_PANIC@", texts.stops.loader_panic.into()),
        ("@NOT_ALLOCATED@", NOT_ALLOCATED.into()),
        ("@NOT_READ@", NOT_READ.into()),
        ("@NO_MEMORY@", NO_MEMORY.into()),
        ("@KERNEL_PREFIX@", texts.stops.kernel_prefix.into()),
        (
            "@KERNEL_PREFIX_LENGTH@",
            texts.stops.kernel_prefix.len().to_string(),
        ),
        ("@LOADER_PREFIX@", texts.stops.loader_prefix.into()),
        (
            "@LOADER_PREFIX_LENGTH@",
            texts.stops.loader_prefix.len().to_string(),
        ),
        ("@SETTLE@", SETTLE_SECONDS.to_string()),
        ("@QUIET@", (QUIET_MINUTES * 60).to_string()),
        ("@QUIET_WORDS@", quiet_words()),
        ("@FAULT_WIDTH@", FAULT_WIDTH.to_string()),
        ("@FAULT_CUT@", (FAULT_WIDTH - 3).to_string()),
        ("@KVM@", processor(Processor::Kvm)),
        ("@SOFTWARE@", processor(Processor::Software)),
        (
            "@MACHINE@",
            shell(&machine::rest(&texts.name), "    ") + " \\",
        ),
        ("@CMD_FOLDER@", WINDOWS_QEMU_FOLDER.into()),
        ("@CMD_LIMITS@", batch_echo(&limits)),
        (
            "@CMD_MACHINE@",
            batch(
                &[
                    machine::processor(Processor::Software),
                    machine::rest(&texts.name),
                ]
                .concat(),
            ),
        ),
        ("@CODE@", QEMUS_FIRMWARE[0].into()),
        ("@VARIABLES@", QEMUS_FIRMWARE[1].into()),
        ("@OWN_VARIABLES@", FIRMWARE_VARIABLES.into()),
        ("@OWN_CODE@", FIRMWARE_CODE.into()),
        ("@VARIABLES_FROM@", FIRMWARE_VARIABLES_FROM.into()),
        ("@LAYOUTS@", layouts_for_sh()),
        ("@CMD_LAYOUTS@", layouts_for_cmd()),
        ("@STORE_CODE@", FIRMWARE_LAYOUT.0.to_string()),
        ("@TEST_DISK@", TEST_DISK.into()),
        ("@RESULT_LENGTH@", texts.result.len().to_string()),
        ("@PARTS_LENGTH@", texts.parts.len().to_string()),
        ("@VERDICT_LENGTH@", texts.verdict.len().to_string()),
        ("@END_WAIT@", END_WAIT_SECONDS.to_string()),
        // Last, so that no name after it is looked for in its characters.
        ("@CMD_PRINTABLE@", printable_for_cmd()),
    ];
    let filled = values
        .iter()
        .fold(template.into(), |text: String, (name, value)| {
            text.replace(name, value)
        });
    // The rule under the heading is as long as the heading's longest line, in characters, so that it follows the name
    // and the version, whatever their length.
    match filled.split_once("@RULE@") {
        Some((heading, rest)) => {
            let width = heading.lines().map(|line| line.chars().count()).max();
            format!("{heading}{}{rest}", "=".repeat(width.unwrap_or(0)))
        }
        None => filled,
    }
}

/// [`FIRMWARE_LAYOUT`] as the one arm of `start.sh`'s `case` on the code file's length, setting `store` to the
/// package's one store.
fn layouts_for_sh() -> String {
    let (code, store) = FIRMWARE_LAYOUT;
    format!(
        "    {code}) store={EMPTY_STORES}/{} ;;",
        contents::empty_store(store)
    )
}

/// The same for `start.cmd`: one line, setting `store` where `length` is the one code file's.
fn layouts_for_cmd() -> String {
    let (code, store) = FIRMWARE_LAYOUT;
    format!(
        "if \"%length%\"==\"{code}\" set \"store={EMPTY_STORES}\\{}\"",
        contents::empty_store(store)
    )
}

/// The line of `start.cmd` that sets `printable` to the 95 printable characters of ASCII, which alone it says the
/// record's text in (TASKS item 385). It is read where delayed expansion is off: the per cent sign is doubled, and the
/// quotation mark goes last, so that every other character is inside the quotes, and `set` takes the value up to the
/// line's last quotation mark.
fn printable_for_cmd() -> String {
    let mut line = String::from("set \"printable=");
    for c in (b' '..=b'~').map(char::from).filter(|c| *c != '"') {
        line.push(c);
        if c == '%' {
            line.push(c);
        }
    }
    line.push_str("\"\"");
    line
}

/// [`QUIET_MINUTES`] in words.
fn quiet_words() -> String {
    match QUIET_MINUTES {
        1 => "1 minute".into(),
        minutes => format!("{minutes} minutes"),
    }
}

/// `lines` as words of a POSIX shell, a space between each.
fn words(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| quoted(line))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `lines` as the patterns of one `grep -F`.
fn grep_words(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| format!("-e {}", quoted(line)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `lines` as the strings of one `findstr /l`, which finds a line that has any of them. More than one have `/i` before
/// them: a search for several texts that heeds upper and lower case can miss a line that has the shorter of two that
/// overlap. That is from general knowledge, and not from a trial (TASKS item 428).
fn findstr_words(lines: &[&str]) -> String {
    let texts = lines
        .iter()
        .map(|line| format!("/c:\"{line}\""))
        .collect::<Vec<_>>()
        .join(" ");
    if lines.len() > 1 {
        format!("/i {texts}")
    } else {
        texts
    }
}

/// One point of a list, at most 78 columns wide.
fn item(text: &str) -> String {
    let mut lines = String::from("  *");
    let mut column = 3;
    for word in text.split(' ') {
        if column + 1 + word.len() > 78 {
            lines.push_str("\n   ");
            column = 3;
        }
        lines.push(' ');
        lines.push_str(word);
        column += 1 + word.len();
    }
    lines.push('\n');
    lines
}

/// `arguments` as a POSIX shell's words, an option and its value on a line, each line after
/// `indent` and with a backslash between them.
fn shell(arguments: &[Argument], indent: &str) -> String {
    options(arguments, indent, word).join(" \\\n")
}

/// `arguments` as the value of one `set` of `cmd.exe`'s, which goes on after a caret.
fn batch(arguments: &[Argument]) -> String {
    options(arguments, " ", batch_word).join(" ^\n")
}

/// `arguments` as `written`, an option and its value on a line, each line after `indent`.
fn options(
    arguments: &[Argument],
    indent: &str,
    written: impl Fn(&Argument) -> String,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for argument in arguments {
        let word = written(argument);
        match lines.last_mut() {
            // A value belongs to the option before it.
            Some(line) if !word.starts_with('-') => {
                line.push(' ');
                line.push_str(&word);
            }
            _ => lines.push(format!("{indent}{word}")),
        }
    }
    lines
}

/// One argument as a POSIX shell's word. Every file of the machine's has its place below the package's folder.
fn word(argument: &Argument) -> String {
    match argument {
        Argument::Text(text) => quoted(text),
        Argument::Path { before, place } => quoted(&path_value(before, &below(*place))),
    }
}

/// Where a file of the machine's is, from the package's folder.
fn below(place: Place) -> String {
    match place {
        Place::BootPartition => BOOT_FOLDER.into(),
        Place::NetworkFiles => NETWORK_FOLDER.into(),
        Place::TestDisk => format!("{RUN_FOLDER}/{TEST_DISK}"),
        Place::FirmwareVariables => format!("{RUN_FOLDER}/{FIRMWARE_VARIABLES}"),
        Place::FirmwareCode => format!("{RUN_FOLDER}/{FIRMWARE_CODE}"),
        // The package's machine has no such table.
        Place::ProcessorTable => String::new(),
    }
}

/// `text` as one word of a POSIX shell.
fn quoted(text: &str) -> String {
    if plain(text) {
        return text.into();
    }
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Whether a shell and `cmd.exe` both take `text` for a word that means itself.
fn plain(text: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_.,:=/".contains(c);
    !text.is_empty() && text.chars().all(plain)
}

/// One argument as `cmd.exe` hands it on and a Windows program reads it. A host test keeps what quotation marks do not
/// hold out of the machine's own words.
fn batch_word(argument: &Argument) -> String {
    let text = match argument {
        Argument::Text(text) => text.clone(),
        Argument::Path { before, place } => path_value(before, &below(*place)),
    };
    if plain(&text) {
        return text;
    }
    format!("\"{text}\"")
}

/// `text` as lines of `echo`: a character that `cmd.exe` would act on has a caret before it.
fn batch_echo(text: &str) -> String {
    let lines: Vec<String> = text
        .trim_end()
        .lines()
        .map(|line| {
            let mut echo = String::from("echo(");
            for c in line.chars() {
                if "^&|<>\"".contains(c) {
                    echo.push('^');
                }
                echo.push(c);
                if c == '%' {
                    echo.push(c);
                }
            }
            echo
        })
        .collect();
    lines.join("\n")
}

/// The lines that the tests give the start files: the kernel's and its loader's own words (TASKS item 338).
#[cfg(test)]
pub(crate) const EXAMPLE_STOPS: Stops = Stops {
    refused: "intuence-kernel: boot refused",
    baseline: ": CPU baseline failed",
    loader_baseline: "; the kernel is not started",
    isolation: "intuence-kernel: supervisor protection from user pages is not in force",
    isolation_incomplete: ": supervisor isolation from user pages incomplete",
    isolation_features: &["SMEP", "SMAP"],
    panic: "intuence-kernel: panic:",
    exception: "intuence-kernel: rsp ",
    exception_named: "intuence-kernel: exception ",
    halted: &["intuence-kernel: the kernel did not start on the boot flow"],
    unusable: &[
        "intuence-kernel: the memory map needs more page tables than can be counted",
        "intuence-kernel: no usable region can hold",
        "intuence-kernel: frame allocator: TooManyReserved",
        "intuence-kernel: frame allocator: BitmapTooSmall",
        "intuence-kernel: invalid boot info",
        "intuence-kernel: invalid image",
    ],
    rejected: "intuence-boot: kernel rejected",
    loader_panic: "intuence-boot: panic:",
    kernel_prefix: "intuence-kernel: ",
    loader_prefix: "intuence-boot: ",
};

/// The kernel's own words for the program that a person types into, for the tests too (TASKS item 444).
#[cfg(test)]
pub(crate) const EXAMPLE_PROGRAM: Program = Program {
    begins: "intuence-kernel: alpha: typing program: ",
    started: "started",
    did_not_start: "did not start",
    by_a_fault: "ended by a fault: ",
    not_accounted_for: "its memory could not be fully accounted for",
    not_in_time: "its memory could not be counted in time",
};

/// Its console's two notices that lines of the record were lost.
#[cfg(test)]
pub(crate) const EXAMPLE_LOST: &[&str] = &[
    "intuence-kernel: console: some lines were lost here",
    "intuence-kernel: console: the loader's UART stopped taking bytes",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn texts() -> Texts {
        Texts {
            name: "The System".into(),
            version: "Alpha 1 (1.2.3-alpha.1)".into(),
            snapshot: ", a development snapshot".into(),
            label: contents::Label::Unmarked,
            limits: vec!["Never use it.".into(), "Do not.".into()],
            result: "The result: ".into(),
            passed: "All passed.".into(),
            expected: "as expected.".into(),
            parts: "The parts: ".into(),
            verdict: "kernel: result: ".into(),
            last_line: "kernel: the end".into(),
            late: "came late".into(),
            picture: "kernel: picture: ".into(),
            taken_back: "taken back".into(),
            timer_wrong: ": the timer is wrong".into(),
            too_little: "kernel: too little memory: ".into(),
            too_little_at_most: " MiB at most, and the checks need ".into(),
            too_little_free: " MiB free as the checks began, and they need ".into(),
            unmeasured: "kernel: not measured: ".into(),
            unmeasured_text: vec!["It was not measured.".into(), "Try it's 100% again.".into()],
            empty: "kernel: nothing to test: ".into(),
            unchecked: "kernel: not checked: ".into(),
            keys_came: "the keys (they came)".into(),
            again: "Start again.".into(),
            report: "Report it.".into(),
            again_text: vec!["If it's you, start again,".into(), "and press none.".into()],
            program: EXAMPLE_PROGRAM,
            lost: EXAMPLE_LOST,
            stops: EXAMPLE_STOPS,
        }
    }

    fn text(name: &str) -> String {
        let files = write(&texts());
        let file = files.iter().find(|file| file.name == name).expect(name);
        String::from_utf8(file.bytes.clone()).unwrap()
    }

    /// TASKS item 389, choice 2b: the package carries a store for one layout alone, EDK2's 4 MB one, a whole flash of
    /// 4 MiB, its store whole blocks of 4 KiB. Any other length has none: the README's 1 and 2 MB layouts, one block
    /// short of the 4 MB one, one block over, one byte over.
    #[test]
    fn the_package_carries_a_store_for_the_4_mb_layout_alone() {
        assert_eq!(FIRMWARE_LAYOUT, (3_653_632, 540_672));
        let (code, store) = FIRMWARE_LAYOUT;
        assert_eq!(code + store, 4 << 20);
        assert_eq!(store % 4096, 0);
        assert_eq!(store_size(code), Some(store));
        for other in [
            917_504,
            1_966_080,
            3_653_632 - 4096,
            3_653_632 + 4096,
            3_653_633,
            3_653_631,
            4,
            0,
        ] {
            assert_eq!(store_size(other), None, "{other}");
        }
    }

    /// TASKS item 389: both start files take the code file's length to the one store, and refuse every other length
    /// in the HCI Architect's words (`t389-2b-size-refusal-2.md`), the same rows in both, each at most 79 columns.
    /// Neither needs QEMU's template to choose the firmware.
    #[test]
    fn both_start_files_take_the_one_store_and_refuse_every_other_length() {
        let sh = text("start.sh");
        let cmd = text("start.cmd");
        let (code, store) = FIRMWARE_LAYOUT;
        let name = contents::empty_store(store);
        assert!(sh.contains(&format!("    {code}) store=firmware-variables/{name} ;;\n")));
        assert_eq!(sh.matches(") store=firmware-variables/").count(), 1);
        assert!(cmd.contains(&format!(
            "if \"%length%\"==\"{code}\" set \"store=firmware-variables\\{name}\"\r\n"
        )));
        assert_eq!(cmd.matches("set \"store=firmware-variables").count(), 1);
        assert!(sh.contains("if [ ! -r \"$variables\" ]; then\n"));
        assert!(!sh.contains("[ -r \"$code\" ] && [ -r \"$variables\" ]"));
        assert!(cmd.contains("if exist \"%variables%\" goto stored\r\n"));
        assert!(cmd.contains(
            "if exist \"%home%share\\edk2-x86_64-code.fd\" set \"firmware=%home%share\"\r\n"
        ));
        let rows = [
            "QEMU's UEFI firmware for x86-64 is here, but not the file for its settings."
                .to_string(),
            format!("This folder has one of its own, but only for firmware of {code} bytes,"),
            "and yours is LENGTH bytes. Please get QEMU the way START-HERE.txt says.".to_string(),
            "If yours came that way, please report it, with your QEMU's version, VERSION."
                .to_string(),
            "START-HERE.txt says how.".to_string(),
        ];
        for row in &rows {
            assert!(row.len() <= 79 && row.is_ascii(), "{row}");
            let sh_row = row
                .replace("LENGTH", "$length")
                .replace("VERSION", "$version");
            assert!(sh.contains(&format!("        \"{sh_row}\"")), "{sh_row}");
            let cmd_row = row
                .replace("LENGTH", "%length%")
                .replace("VERSION", "%version%");
            assert!(cmd.contains(&format!("echo {cmd_row}\r\n")), "{cmd_row}");
        }
        assert!(
            !sh.contains("has a size that this start file does not know")
                && !cmd.contains("has a size that this start file does not know")
        );
        // What each start copied is said in run/ by its name, never its path, which can hold the person's own name.
        assert!(sh.contains("from=\"QEMU's own template, ${variables##*/}\"\n"));
        assert!(sh.contains("    from=$store\n"));
        assert!(sh.contains("printf '%s\\n' \"$from\" >run/firmware-variables-from.txt"));
        assert!(cmd.contains("set \"from=QEMU's own template, edk2-i386-vars.fd\"\r\n"));
        assert!(cmd.contains("set \"from=%store:\\=/%\"\r\n"));
        assert!(cmd.contains(">run\\firmware-variables-from.txt echo(!from!\r\n"));
        assert!(!sh.contains("\"$variables\" >run/") && !cmd.contains("echo(!variables!"));
    }

    #[test]
    fn nothing_is_left_to_fill_in() {
        for file in write(&texts()) {
            let text = String::from_utf8(file.bytes).unwrap();
            let left = text.split('@').find(|part| {
                !part.is_empty() && part.chars().all(|c| c.is_ascii_uppercase() || c == '_')
            });
            assert_eq!(left, None, "{}", file.name);
            assert!(text.is_ascii() && text.ends_with('\n'), "{}", file.name);
            assert_eq!(file.executable, file.name == "start.sh", "{}", file.name);
        }
    }

    #[test]
    fn the_text_to_read_first_is_narrow_and_has_each_limit() {
        let text = text("START-HERE.txt");
        let wide = text.lines().find(|line| line.chars().count() > 80);
        assert_eq!(wide, None);
        // The heading: the name and the version on a line of their own, the label's words, and a rule as long as the
        // longer of the two lines (TASKS items 338 and 403).
        let mut texts = texts();
        for (label, second, width) in [
            (contents::Label::Unmarked, "A development snapshot", 35),
            (
                contents::Label::NotForPublication,
                "A development snapshot, not for publication",
                43,
            ),
            (
                contents::Label::TypingTests,
                "A test build for our own typing tests. It is not for anybody else.",
                66,
            ),
        ] {
            texts.label = label;
            let files = write(&texts);
            let start_here = files
                .iter()
                .find(|file| file.name == "START-HERE.txt")
                .unwrap();
            let text = std::str::from_utf8(&start_here.bytes).unwrap();
            let heading = format!(
                "The System, Alpha 1 (1.2.3-alpha.1)\n{second}\n{}\n\n",
                "=".repeat(width)
            );
            assert!(text.starts_with(&heading), "{text}");
        }
        assert!(text.contains("\n  * Never use it.\n  * Do not.\n\n"));
    }

    /// TASKS item 403: both start files say first which build they start, with an alpha's last words after it, or with
    /// nothing after it.
    #[test]
    fn both_start_files_say_first_which_build_it_is() {
        let mut texts = texts();
        for (version, snapshot, row) in [
            (
                "Alpha 1 (1.2.3-alpha.1)",
                ", a development snapshot",
                "The System, Alpha 1 (1.2.3-alpha.1), a development snapshot",
            ),
            (
                "not an alpha (1.2.3-alpha.1.dev)",
                "",
                "The System, not an alpha (1.2.3-alpha.1.dev)",
            ),
        ] {
            texts.version = version.into();
            texts.snapshot = snapshot.into();
            let files = write(&texts);
            for (name, line) in [
                ("start.sh", format!("\nsay \"{row}\" \"\"\n")),
                ("start.cmd", format!("\r\necho {row}\r\n")),
            ] {
                let file = files.iter().find(|file| file.name == name).unwrap();
                let text = std::str::from_utf8(&file.bytes).unwrap();
                assert_eq!(text.matches(&line).count(), 1, "{name}: {line:?}");
            }
        }
    }

    #[test]
    fn the_qemu_named_for_windows_is_the_one_that_ci_installs() {
        let script = include_str!("../../../.github/ci/install-qemu-windows.sh");
        let name = script.lines().find_map(|line| line.strip_prefix("name="));
        let named = format!("{}, in the folder 2026. ", name.unwrap());
        assert!(text("START-HERE.txt").contains(&named), "{named}");
        assert!(script.contains("/w64/2026/$name"));
    }

    #[test]
    fn a_long_limit_is_wrapped_under_itself() {
        let long = "word ".repeat(20);
        let item = item(long.trim_end());
        assert_eq!(
            item,
            format!(
                "  * {}\n    {}\n",
                "word ".repeat(15).trim_end(),
                "word ".repeat(5).trim_end()
            )
        );
    }

    /// The whole of what the script gives QEMU but the window and the record, so that a change of
    /// the machine is read here once more as a tester's computer will have it.
    #[test]
    fn the_script_gives_qemu_this_machine() {
        let script = text("start.sh");
        let expected = r#"
if [ $processor = kvm ]; then
    set -- \
        -machine q35,i8042=off,accel=kvm,kernel-irqchip=split \
        -cpu host
else
    set -- \
        -machine q35,i8042=off \
        -cpu max
fi
set -- "$@" \
    -nodefaults \
    -no-user-config \
    -no-reboot \
    -name 'The System' \
    -m 512M \
    -smp 2 \
    -object memory-backend-ram,id=onuma0,size=256M \
    -object memory-backend-ram,id=onuma1,size=256M \
    -numa node,nodeid=0,memdev=onuma0 \
    -numa node,nodeid=1,memdev=onuma1 \
    -numa dist,src=0,dst=1,val=21 \
    -drive if=pflash,format=raw,readonly=on,file=run/firmware-code.fd \
    -drive if=pflash,format=raw,file=run/firmware-variables.fd \
    -device intel-iommu,intremap=on,eim=on \
    -drive if=none,id=nvme0,format=raw,file=run/test-disk.img \
    -device nvme,serial=TESTDISK0001,drive=nvme0 \
    -netdev user,id=net0,restrict=on,tftp=net \
    -device virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on \
    -drive if=none,id=boot,format=raw,readonly=on,file=fat:boot \
    -device virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0 \
    -vga std \
    -device qemu-xhci,id=usb \
    -device usb-tablet,bus=usb.0 \
    -device i8042 \
    -display $display$pointer$size \
    -monitor none \
    -serial file:intuence-log.txt
"#;
        assert!(script.contains(expected), "{script}");
    }

    /// The same machine as above on QEMU's software processor, for `cmd.exe`.
    #[test]
    fn the_windows_file_gives_qemu_the_same_machine() {
        let script = text("start.cmd").replace("\r\n", "\n");
        let expected = r#"
set machine=^
 -machine q35,i8042=off ^
 -cpu max ^
 -nodefaults ^
 -no-user-config ^
 -no-reboot ^
 -name "The System" ^
 -m 512M ^
 -smp 2 ^
 -object memory-backend-ram,id=onuma0,size=256M ^
 -object memory-backend-ram,id=onuma1,size=256M ^
 -numa node,nodeid=0,memdev=onuma0 ^
 -numa node,nodeid=1,memdev=onuma1 ^
 -numa dist,src=0,dst=1,val=21 ^
 -drive if=pflash,format=raw,readonly=on,file=run/firmware-code.fd ^
 -drive if=pflash,format=raw,file=run/firmware-variables.fd ^
 -device intel-iommu,intremap=on,eim=on ^
 -drive if=none,id=nvme0,format=raw,file=run/test-disk.img ^
 -device nvme,serial=TESTDISK0001,drive=nvme0 ^
 -netdev user,id=net0,restrict=on,tftp=net ^
 -device virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on ^
 -drive if=none,id=boot,format=raw,readonly=on,file=fat:boot ^
 -device virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0 ^
 -vga std ^
 -device qemu-xhci,id=usb ^
 -device usb-tablet,bus=usb.0 ^
 -device i8042

"#;
        assert!(script.contains(expected), "{script}");
        // Quotation marks do not keep these from `cmd.exe`, and it must find none but the script's.
        for argument in machine::rest(&texts().name) {
            let word = batch_word(&argument);
            assert!(!word.contains(['%', '^', '!']), "{word}");
            assert!(word.matches('"').count().is_multiple_of(2), "{word}");
        }
    }

    /// Whether `line` has the program `name` by its name alone, without the folder that it has to have: as a word of its
    /// own, with a space behind it. "typing" has no `ping` in it (TASKS item 444).
    fn by_its_name_alone(line: &str, name: &str) -> bool {
        line.match_indices(&format!("{name} "))
            .any(|(at, _)| !line[..at].ends_with(|c: char| c.is_ascii_alphanumeric()))
    }

    /// No host of these tests has `cmd.exe`, so this reads what CI's Windows job runs.
    #[test]
    fn the_windows_file_is_whole() {
        let script = text("start.cmd");
        assert_eq!(script.matches('\n').count(), script.matches("\r\n").count());
        let lines: Vec<&str> = script.lines().map(str::trim).collect();
        let labels: Vec<&str> = lines
            .iter()
            .filter_map(|line| line.strip_prefix(':'))
            .collect();
        let mut used = Vec::new();
        for line in lines.iter().filter(|line| !line.starts_with("rem ")) {
            for before in ["goto ", "call :"] {
                for (at, _) in line.match_indices(before) {
                    let name = line[at + before.len()..].split([' ', ')']).next();
                    used.push(name.expect("a label"));
                }
            }
            // The system's programs, by their own place: the folder of the script is searched first.
            for name in ["certutil", "findstr", "attrib", "ping", "fltmc", "taskkill"] {
                for (at, _) in line.match_indices(&format!("{name}.exe")) {
                    assert!(line[..at].ends_with(r"%system%\"), "{line}");
                }
                assert!(!by_its_name_alone(line, name), "{line}");
            }
            // `cmd.exe` reads a command of `for` twice and counts its quotation marks each time. Both
            // counts agree only if the outer two have a caret.
            if let Some((_, command)) = line.split_once(" in ('") {
                let command = command.split_once("') do ").expect("its end").0;
                assert!(
                    command.starts_with("^\"\"%") && command.ends_with("^\""),
                    "{line}"
                );
            }
            // An expansion ends on its line, and so does a quotation: on every line but the one that sets the printable
            // characters, whose last is a quotation mark (TASKS item 385), and which the test of its own reads whole.
            if !line.starts_with("set \"printable=") {
                assert!(line.matches('"').count().is_multiple_of(2), "{line}");
            }
        }
        for label in &labels {
            assert!(used.contains(label), "{label} is never used");
        }
        for label in used {
            assert!(labels.contains(&label), "there is no {label}");
        }
        // `cmd.exe` closes a block at the first `)`, whatever a person is told in it. `echo(` opens
        // none: it is an empty line.
        let depth = lines.iter().filter(|line| line.ends_with(" (")).count();
        assert_eq!(depth, 1, "one block, around the start");
        // The control of the search for a program by its name alone: each way to start one so, and a row that has none.
        for (line, found) in [
            ("ping -n 2 127.0.0.1", true),
            ("(ping -n 2 127.0.0.1)", true),
            ("if defined a ping -n 2 127.0.0.1", true),
            ("\"%system%\"\\ping -n 2 127.0.0.1", true),
            ("%system%ping -n 2 127.0.0.1", true),
            ("echo   The typing program had not started yet.", false),
        ] {
            assert_eq!(by_its_name_alone(line, "ping"), found, "{line}");
        }
    }

    /// `start.cmd` has no way to fill a screen, and says so in one sentence before it looks at anything: alone, and with
    /// `--headless` in either order. `cargo xtask package-test` runs it on Windows.
    #[test]
    fn the_windows_file_refuses_a_full_screen_at_its_options() {
        let script = text("start.cmd").replace("\r\n", "\n");
        let options = r#"
set "window=yes"
if "%~1"=="" goto known
if "%~1"=="--headless" if "%~2"=="" set "window=no" & goto known
if "%~1"=="--full-screen" goto no_full_screen
if "%~1"=="--headless" if "%~2"=="--full-screen" goto no_full_screen
echo Usage: start.cmd [--headless]
echo   --headless  without a window, for a computer you reach from another one
goto stopped
:no_full_screen
echo Please start this without --full-screen, which has been tried only on a Mac.
goto stopped
:known
"#;
        assert!(script.contains(options), "{script}");
        assert!(!script.contains("full-screen=on"));
    }

    /// A Mac hides the window's buttons in full screen. A control run pushed a mouse to the very top of the screen, which
    /// brought Terminal's back and not QEMU's (TASKS item 253, the seventh part). So no file of the person's may name the
    /// red one, or the top of a screen.
    #[test]
    fn no_text_sends_a_person_to_look_for_the_red_button() {
        for file in write(&texts()) {
            let text = String::from_utf8(file.bytes).unwrap().to_lowercase();
            let words: Vec<_> = text.split(|c: char| !c.is_ascii_alphanumeric()).collect();
            for word in ["red", "top"] {
                assert!(!words.contains(&word), "{}: {word}", file.name);
            }
        }
    }

    /// The end of a start, in both files: the late timer's line is behind the question whether the result is one of the
    /// two good ones.
    #[test]
    fn a_late_timer_is_told_of_behind_the_result() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "/c:\"The parts: \" intuence-log.txt",
            "if defined parts set \"parts=!parts:~11!\"\ncall :printable parts 8191\nif defined parts echo(  Did not work, or was not tested: !parts!\n",
            "if not defined result goto told\nif \"!result:*as expected.=!\"==\"\" goto late\nif not \"!result:~12!\"==\"All passed.\" goto told\n:late\n",
            "/l /c:\"came late\" intuence-log.txt >nul 2>nul || goto good\necho   Your computer ",
            "\n:good\nif defined taken_back echo   The test picture was ended early from the keyboard. That is no fault.\nendlocal\nset \"status=0\"\ngoto kept\n:told\nendlocal\n:kept\n",
            "\necho The full record is in ",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        let script = text("start.sh");
        assert!(script.contains(
            "    outcome=1\n    case $result in\n    'All passed.' | *'as expected.')\n        outcome=0\n        ! recorded 'came late' ||\n"
        ));
    }

    /// What both start files say of a window that is gone before the result, to whoever pressed Ctrl, Alt and Delete, in the
    /// HCI Architect's words (TASKS item 425).
    const KEYS_ROWS: [&str; 2] = [
        "Ctrl, Alt and Delete can restart the simulated computer, and the window closes.",
        "If you pressed them, please start it again.",
    ];
    /// And of a test picture that somebody ended from the keyboard.
    const TAKEN_BACK_ROW: &str =
        "  The test picture was ended early from the keyboard. That is no fault.";

    /// TASKS item 425: both files say these three rows letter for letter. The second one is advice, so `start.sh` has it
    /// twice, with a record and without one, each time as the first row of what a file that was changed does not say.
    #[test]
    fn both_start_files_have_the_same_rows_on_keys_that_somebody_pressed() {
        let script = text("start.sh");
        let batch = windows();
        let [restart, again] = KEYS_ROWS;
        for row in [restart, again, TAKEN_BACK_ROW] {
            assert!(row.len() <= 79, "{row}");
        }
        for (piece, times) in [
            (format!("say \"{restart}\"\n"), 1),
            (format!("advice \"{again}\" \\\n"), 2),
            (format!("say \"{TAKEN_BACK_ROW}\"\n"), 1),
        ] {
            assert_eq!(script.matches(&piece).count(), times, "start.sh: {piece}");
        }
        for piece in [
            format!("\necho {restart}\n"),
            format!("\necho {again}\n"),
            format!("\nif defined taken_back echo {TAKEN_BACK_ROW}\n"),
        ] {
            assert_eq!(batch.matches(&piece).count(), 1, "start.cmd: {piece}");
        }
    }

    /// TASKS item 425: `start.cmd` says that somebody ended the test picture from the keyboard under a good result alone, and
    /// only in a start with a window. The record's line counts as a whole, and before the checks' last line. So nothing that
    /// a program writes behind that one brings the row.
    fn an_ended_picture_is_told_of(script: &str) -> Result<(), String> {
        let numbered = once(script, "\nset /a until=at >nul\n")?;
        let asked = once(
            script,
            "\nset \"taken_back=\"\nfor /f \"tokens=1* delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /b /l /c:\"kernel: picture: taken back\" intuence-log.txt^\"') do if %%a lss %until% if \"%%b\"==\"kernel: picture: taken back\" set \"taken_back=yes\"\nif \"%window%\"==\"no\" set \"taken_back=\"\n",
        )?;
        let said = once(
            script,
            &format!(
                "\n:good\nif defined taken_back echo {TAKEN_BACK_ROW}\nendlocal\nset \"status=0\"\n"
            ),
        )?;
        if numbered > asked || asked > said {
            return Err("the picture's line is not asked for in its place".into());
        }
        if script.matches("taken_back").count() != 4 || script.matches(TAKEN_BACK_ROW).count() != 1
        {
            return Err("the picture's row hangs on something else too".into());
        }
        Ok(())
    }

    /// Each fault here names the record or the start that shows it to a person.
    #[test]
    fn the_windows_file_tells_of_a_picture_that_somebody_ended() {
        let row = format!("\nif defined taken_back echo {TAKEN_BACK_ROW}\n");
        holds_and_catches(
            an_ended_picture_is_told_of,
            &[
                ("no row: the line, and a good result", planted(&row, "\n")),
                (
                    "a line that goes on: more text behind it",
                    planted(
                        " if \"%%b\"==\"kernel: picture: taken back\" set \"taken_back=yes\"",
                        " set \"taken_back=yes\"",
                    ),
                ),
                (
                    "a program's line: the line only behind the checks' last one",
                    planted(
                        " if %%a lss %until% if \"%%b\"==\"kernel: picture: ",
                        " if \"%%b\"==\"kernel: picture: ",
                    ),
                ),
                (
                    "a start without a window: the line, with --headless",
                    planted("\nif \"%window%\"==\"no\" set \"taken_back=\"\n", "\n"),
                ),
                (
                    "a result that asks for a report: the line, and one check failed",
                    planted("\n:told\nendlocal\n", &format!("\n:told{row}endlocal\n")),
                ),
                (
                    "before a busy computer's rows: the line, and a late timer",
                    windows().replacen(&row, "\n", 1).replacen(
                        "\n:late\n",
                        &format!("\n:late{row}"),
                        1,
                    ),
                ),
                (
                    "a value of the caller's: no such line, and the name set before the start",
                    planted("\nset \"taken_back=\"\nfor /f ", "\nfor /f "),
                ),
            ],
        );
    }

    /// The checks that could not be measured, in both files: named after the parts that did not work, with the rows
    /// under them, each as it is (TASKS item 278).
    #[test]
    fn the_checks_not_measured_are_named_with_their_rows() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        // Each line is read first, with delayed expansion off, and said after (TASKS item 392).
        let order = [
            "/c:\"kernel: not measured: \" intuence-log.txt",
            "if defined parts echo(  Did not work, or was not tested: !parts!\n",
            "if not defined unmeasured goto measured\nset \"unmeasured=!unmeasured:~22!\"\ncall :printable unmeasured 8191\necho(  NOT MEASURED: !unmeasured!\necho(    It was not measured.\necho(    Try it's 100%% again.\n:measured\n",
            "if not defined result goto told\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        let script = text("start.sh");
        let order = [
            "say \"  Did not work, or was not tested: $parts\"\n",
            "    unmeasured=$(said_before 'kernel: not measured: ')\n    [ -z \"$unmeasured\" ] || say \"  NOT MEASURED: $unmeasured\" '    It was not measured.' '    Try it'\\''s 100% again.'\n",
            "    case $result in\n",
        ];
        let mut rest = script.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
    }

    /// TASKS item 430, `start.cmd`'s side: each check that had nothing to test has a row with its reason, behind the
    /// failed ones and before the parts that did not work. There can be any number, so each is found behind the one
    /// before, by its number in the record and before the record's last line. The record's lines are read with delayed
    /// expansion off, and one is touched only under it, through the filter.
    fn the_checks_with_nothing_to_test_have_their_rows(script: &str) -> Result<(), String> {
        let mut rest = script;
        for piece in [
            "\nif defined failed echo(  FAILED: !failed!\n:judged\ncall :nothing_to_test\nif defined parts set ",
            "\n:nothing_to_test\nsetlocal DisableDelayedExpansion\nset \"from=0\"\n:next_empty\nset \"at=\"\nset \"empty=\"\nfor /f \"tokens=1* delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /b /l /c:\"kernel: nothing to test: \" intuence-log.txt^\"') do if not defined at if %%a gtr %from% if %%a lss %until% set \"at=%%a\" & set \"empty=%%b\"\nif not defined at goto no_more_empty\nset /a from=at >nul\nsetlocal EnableDelayedExpansion\nset \"said=!empty:~25!\"\ncall :printable said 8191\necho(  Nothing to test: !said!\nendlocal\ngoto next_empty\n:no_more_empty\nendlocal\nexit /b\n",
        ] {
            once(script, piece)?;
            rest = rest
                .split_once(piece)
                .ok_or_else(|| format!("{piece:?} is not in its place"))?
                .1;
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_names_each_check_that_had_nothing_to_test() {
        assert_eq!(texts().empty.len(), 25);
        holds_and_catches(
            the_checks_with_nothing_to_test_have_their_rows,
            &[
                ("no row at all", planted("call :nothing_to_test\n", "")),
                ("the first row alone", planted("goto next_empty\n", "")),
                (
                    "the same row again and again",
                    planted("if %%a gtr %from% ", ""),
                ),
                (
                    "a line of a program's behind the last one",
                    planted(
                        "if %%a gtr %from% if %%a lss %until% set",
                        "if %%a gtr %from% set",
                    ),
                ),
                (
                    "the record's lines read under delayed expansion",
                    planted(
                        "setlocal DisableDelayedExpansion\nset \"from=0\"\n",
                        "set \"from=0\"\n",
                    ),
                ),
                (
                    "a row that has not been through the filter",
                    planted(
                        "call :printable said 8191\necho(  Nothing to test",
                        "echo(  Nothing to test",
                    ),
                ),
            ],
        );
    }

    /// The same in `start.sh`, whose own tests run it (`tests/start_script.rs`).
    #[test]
    fn start_sh_names_each_check_that_had_nothing_to_test() {
        let piece = "|| say \"  FAILED: $failed\"\n    # The checks that had nothing to test, a row each with its reason (TASKS item 430).\n    each_before 'kernel: nothing to test: ' | while IFS= read -r empty; do\n        say \"  Nothing to test: $empty\"\n    done\n    parts=$(said_before ";
        assert_eq!(text("start.sh").matches(piece).count(), 1);
    }

    /// TASKS item 429, `start.cmd`'s side: each check that could not check what it is for has a row, after the checks not
    /// measured. Under the keyboard's stands what to do, and that depends on two things: whether the result asks for a
    /// new start, and whether the start has a window. Without one, the result's own row asks for a report too.
    fn the_checks_not_checked_have_their_rows(script: &str) -> Result<(), String> {
        let mut rest = script;
        for piece in [
            "\necho The System started, checked itself and finished. Its result:\nset \"again=\"\nif defined result goto its_own\n",
            "\ncall :printable said 8191\nrem The system does not know",
            "\nif \"!result:*Start again.=!\"==\"\" set \"again=yes\"\nif defined again if \"%window%\"==\"no\" set \"said=!said:Start again.=Report it.!\"\necho(  !said!\n",
            "\n:measured\nif not defined unchecked goto checked\nif \"!other!\"==\"!unchecked!\" set \"other=\"\ncall :not_checked unchecked\ncall :not_checked other\n:checked\n",
            "\nif not defined result goto told\n",
            "\n:not_checked\nif not defined %1 exit /b\nset \"said=!%1:~21!\"\ncall :printable said 8191\necho(  Not checked: !said!\nif not \"!said!\"==\"the keys (they came)\" exit /b\nif \"%window%\"==\"no\" goto no_person\nif not defined again exit /b\necho(    If it's you, start again,\necho(    and press none.\nexit /b\n:no_person\necho     This start has no window, so nobody can have pressed a key.\necho     That is a fault. Please keep intuence-log.txt and report it.\necho     START-HERE.txt says how.\nexit /b\n",
        ] {
            once(script, piece)?;
            rest = rest
                .split_once(piece)
                .ok_or_else(|| format!("{piece:?} is not in its place"))?
                .1;
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_names_each_check_that_was_not_checked() {
        holds_and_catches(
            the_checks_not_checked_have_their_rows,
            &[
                (
                    "a start without a window that asks for a new start",
                    planted(
                        "if defined again if \"%window%\"==\"no\" set \"said=",
                        "if defined again if \"%window%\"==\"yes\" set \"said=",
                    ),
                ),
                (
                    "the second check left out",
                    planted("call :not_checked other\n", ""),
                ),
                (
                    "what to do under every check",
                    planted("if not \"!said!\"==\"the keys (they came)\" exit /b\n", ""),
                ),
                (
                    "a new start asked for beside a result that asks for a report",
                    planted("if not defined again exit /b\n", ""),
                ),
                (
                    "keys that nobody can have pressed, taken for a person's",
                    planted("if \"%window%\"==\"no\" goto no_person\n", ""),
                ),
            ],
        );
    }

    /// The same in `start.sh`, whose own tests run it (`tests/start_script.rs`): here only that it says each such line
    /// through its filter and from before the checks' last line, as it does the result.
    #[test]
    fn start_sh_names_each_check_that_was_not_checked() {
        let script = text("start.sh");
        for piece in [
            "    each_before() {\n        plain intuence-log.txt | LC_ALL=C awk -v begins=\"$1\" -v last='kernel: the end' '\n            index($0, last) { exit }\n",
            "    said_before() { each_before \"$1\" | LC_ALL=C sed -n 1p; }\n",
            "        *'Start again.') shown=\"${shown%Start again.}Report it.\" ;;\n",
            "    each_before 'kernel: not checked: ' | while IFS= read -r unchecked; do\n        say \"  Not checked: $unchecked\"\n        [ \"$unchecked\" = 'the keys (they came)' ] || continue\n",
            "        *'Start again.') say '    If it'\\''s you, start again,' '    and press none.' ;;\n",
        ] {
            assert_eq!(script.matches(piece).count(), 1, "{piece}");
        }
    }

    /// A start that the system's refused timer ended, in both files: its own rows in place of those of any start that
    /// ended early, read from the record only where it ended early (TASKS item 269).
    #[test]
    fn a_refused_timer_has_rows_of_its_own_in_both_files() {
        let rows = "It ended before The System had finished. Its record,\n\
            intuence-log.txt, says \"the timer is wrong\".\n\
            That can happen when your computer is slow or has too much else to do.\n\
            Close other programs and try again: each start is a new one.\n\
            If it happens again, please keep intuence-log.txt and report it.\n\
            START-HERE.txt says how.";
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            // After Ctrl+C, "Stopped." first (TASKS item 338), then the timer's line.
            "\n:early\n",
            "\nif defined interrupted set \"status=130\"\nif defined interrupted echo(\nif defined interrupted echo Stopped.\n\"%system%\\findstr.exe\" /l /c:\": the timer is wrong\" intuence-log.txt >nul 2>nul && goto refused_timer\n",
            // Too little memory's branch (TASKS item 264) comes next, then the other stop lines' (TASKS item 338), then
            // the start that ended early.
            "\"%system%\\findstr.exe\" /b /l /c:\"kernel: too little memory: \" intuence-log.txt >nul 2>nul && goto too_little\n",
            "\nif defined interrupted goto stopped_early\nif \"%window%\"==\"yes\" goto window_closed\necho(\necho It ended before The System had finished.\nif defined changed goto changed_rows\necho Did it end by itself",
            "\n:refused_timer\nif not defined interrupted echo(\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        // What to do comes behind the question whether the file was changed (TASKS item 424).
        let echoed = rows
            .lines()
            .map(|row| format!("echo {row}\n"))
            .collect::<String>()
            .replacen(
                "echo Close",
                "if defined changed goto changed_rows\necho Close",
                1,
            );
        assert!(rest.starts_with(&echoed), "{rest}");
        let script = text("start.sh");
        let said = rows.replace('"', "\\\"");
        let said: Vec<&str> = said.lines().collect();
        let order = [
            "unfinished() {\n    ended=\"It ended before The System had finished.\"\n    if recorded ': the timer is wrong'; then\n",
            &format!(
                "        say \"{}\" \"{}\" \\\n            \"{}\"\n        advice \"{}\" \\\n            \"{}\" \"{}\"\n        return\n    fi\n",
                said[0].replace("It ended before The System had finished.", "$ended"),
                said[1],
                said[2],
                said[3],
                said[4],
                said[5]
            ),
        ];
        let mut rest = script.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
    }

    /// What `%machine:* -m =%` leaves of the machine's words in `windows`: `cmd.exe` takes away all up to the first " -m ",
    /// in upper or lower case, and nothing where there is none. In lower case here.
    fn after_the_first_m(windows: &str) -> String {
        let (_, words) = windows.split_once("\nset machine=^\n").expect("a machine");
        let (words, _) = words.split_once("\n\n").expect("its end");
        let words = words.replace("^\n", "").to_lowercase();
        match words.split_once(" -m ") {
            Some((_, after)) => after.into(),
            None => words,
        }
    }

    /// A start that ended with too little memory for the system's checks, in both files: its own rows in place of those
    /// of any start that ended early, with the record's figures, and the memory that the file gives the machine only where
    /// that is not the package's (TASKS item 264).
    #[test]
    fn too_little_memory_has_rows_of_its_own_in_both_files() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            // Whether the file gives the machine other memory than the package's, in MiB, before any row, those on an error
            // of QEMU's too, which end with the changed file's (TASKS item 443).
            "\n:ended\n",
            "\nset \"given=%machine:* -m =%\"\nfor /f \"tokens=1\" %%m in (\"%given%\") do set \"given=%%m\"\nif defined given for /f \"delims=0123456789MmGg\" %%u in (\"%given%\") do set \"given=\"\nset \"gib=\"\nif defined given if /i \"%given:~-1%\"==\"G\" set \"gib=yes\"\nif defined gib set \"given=%given:~0,-1%\"\nset \"mib=\"\nif not defined gib if defined given if /i \"%given:~-1%\"==\"M\" set \"mib=yes\"\nif defined mib set \"given=%given:~0,-1%\"\nif defined given for /f \"delims=0123456789\" %%u in (\"%given%\") do set \"given=\"\nif defined given if \"%given:~0,1%\"==\"0\" set \"given=\"\nif defined gib if defined given set /a given*=1024 >nul\nset \"changed=\"\nif defined given if not \"%given%\"==\"512\" set \"changed=yes\"\n",
            "\nif \"%ended%\"==\"0\" goto finished\n",
            "Yours is %version%.\nif defined changed goto changed_rows\nexit /b\n:finished\n",
            "\n:early\nif defined after goto stopped_after\n",
            "&& goto refused_timer\n\"%system%\\findstr.exe\" /b /l /c:\"kernel: too little memory: \" intuence-log.txt >nul 2>nul && goto too_little\n",
            "\nif defined interrupted goto stopped_early\nif \"%window%\"==\"yes\" goto window_closed\necho(\necho It ended before The System had finished.\nif defined changed goto changed_rows\necho Did it end by itself",
            "\n:too_little\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        // The file's own line that gives the machine its memory, which `package-test` changes, and no other.
        let lines: Vec<&str> = windows
            .lines()
            .filter(|line| line.starts_with(" -m "))
            .collect();
        assert_eq!(lines, [" -m 512M ^"]);
        // What `start.cmd` reads there: that memory first, and no quotation mark, which would end the text that `for` is
        // given. The control: an option before it that differs in its case alone. And no program is given this file's
        // whole path, whose letters it may not know (TASKS item 443).
        let after = after_the_first_m(&windows);
        assert!(
            after.starts_with("512m ") && !after.contains('"'),
            "{after}"
        );
        let other = windows.replacen("\n -cpu max ^\n", "\n -cpu max ^\n -M q35 ^\n", 1);
        assert!(after_the_first_m(&other).starts_with("q35 "));
        assert!(!windows.contains("%~f0"));
        let script = text("start.sh");
        let order = [
            "    [ \"$argument\" != -m ] || next=yes\n",
            "changed() { [ -n \"$given\" ] && [ \"$given\" != 512 ]; }\n",
            "advice() {\n    if changed; then\n        say \"It was started with $given MiB. The start file gives it 512 MiB: start it again\" \\\n            \"from the start file, unchanged.\"\n    else\n        say \"$@\"\n    fi\n}\n",
            "enough() {\n    [ -z \"$given\" ] ||\n        advice \"The start file gave it 512 MiB, which should be enough. Please keep\" \\\n            \"intuence-log.txt and report it, with your QEMU's version, $version.\" \\\n            \"START-HERE.txt says how.\"\n}\n",
            "unfinished() {\n",
            "    if recorded 'kernel: too little memory: '; then\n",
            // The first line that begins so, in one of its two forms, with figures of 1 to 4 digits (TASKS item 424).
            "        short=$(plain intuence-log.txt | LC_ALL=C sed -n -e '/^kernel: too little memory: /!d' \\\n            -e 's/^kernel: too little memory: \\([0-9]\\{1,4\\}\\) MiB at most, and the checks need \\([0-9]\\{1,4\\}\\) MiB.*$/most \\1 \\2/p' \\\n            -e 's/^kernel: too little memory: \\([0-9]\\{1,4\\}\\) MiB free as the checks began, and they need \\([0-9]\\{1,4\\}\\) MiB.*$/free \\1 \\2/p' \\\n            -e q)\n",
            "            say \"$ended Its record,\" \\\n                \"intuence-log.txt, says it had too little memory: it could use ${figures% *} MiB at most,\" \\\n                \"where its checks need ${figures#* } MiB.\"\n",
            "            say \"$ended Its record,\" \\\n                \"intuence-log.txt, says it had too little memory: ${figures% *} MiB free as its checks\" \\\n                \"began, where they need ${figures#* } MiB.\"\n",
            "        *) say \"$ended Its record,\" \"intuence-log.txt, says it had too little memory.\" ;;\n",
            "        enough\n        return\n    fi\n",
        ];
        let mut rest = script.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
    }

    /// TASKS item 424: `start.cmd` says too little memory as `start.sh` does, by the two forms of the kernel's line. K1:
    /// each form's words once, and a form only where the line is so from its beginning to its second " MiB". K2: both
    /// figures by `:digits`, of 1 to 4 digits. K3: each form's rows, and those of a line in neither. K4: a report asked for
    /// only where this file gave what it came with, and never by the memory map's rows. K5: neither that nor the changed
    /// file's rows where this file's own line says nothing. K6: the first line that begins so counts.
    fn memory_in_two_forms(script: &str) -> Result<(), String> {
        let part = segment(script, "\n:too_little\n", "\n:changed_rows\n")?;
        let form = segment(script, "\n:figures\n", "\n\n")?;
        let gap = "echo The start file gave it 512 MiB, which should be enough. Please keep\n";
        for (what, within, piece) in [
            (
                "K6",
                part,
                "/c:\"kernel: too little memory: \" intuence-log.txt^\"') do if not defined short set \"short=%%r\"\n",
            ),
            (
                "K1, the forms",
                part,
                "\nset \"rest=\"\nif defined short set \"rest=!short:~27!\"\nset \"form=\"\ncall :figures at_most \" MiB at most, and the checks need \"\nif not defined form call :figures free \" MiB free as the checks began, and they need \"\n",
            ),
            (
                "K3",
                part,
                "\necho It ended before The System had finished. Its record,\nif \"%form%\"==\"at_most\" echo intuence-log.txt, says it had too little memory: it could use !had! MiB at most,\nif \"%form%\"==\"at_most\" echo where its checks need !need! MiB.\nif \"%form%\"==\"free\" echo intuence-log.txt, says it had too little memory: !had! MiB free as its checks\nif \"%form%\"==\"free\" echo began, where they need !need! MiB.\nif not defined form echo intuence-log.txt, says it had too little memory.\nendlocal\n",
            ),
            ("K5", part, "\nif not defined given goto told_early\n"),
            (
                "K4",
                part,
                "\nif defined changed goto changed_rows\necho The start file gave it 512 MiB, which should be enough. Please keep\necho intuence-log.txt and report it, with your QEMU's version, %version%.\necho START-HERE.txt says how.\ngoto told_early\n",
            ),
            (
                "K2",
                form,
                "\nset \"had=!rest!\"\nset \"need=\"\nif defined rest set \"need=!rest:*%~2=!\"\ncall :digits had\ncall :digits need\nif not defined had exit /b\nif not defined need exit /b\nif not \"!had:~4!\"==\"\" exit /b\nif not \"!need:~4!\"==\"\" exit /b\n",
            ),
            (
                "K1, the whole line",
                form,
                "\nset \"figures=!had!%~2!need! MiB\"\nfor /f \"delims=\" %%l in (\"!figures!\") do if \"!figures!!rest:*%%l=!\"==\"!rest!\" set \"form=%1\"\n",
            ),
        ] {
            if within.matches(piece).count() != 1 {
                return Err(format!("{what}: there is not one {piece:?}"));
            }
        }
        if script.matches(gap).count() != 1 {
            return Err("K4: a report is asked for elsewhere".into());
        }
        if !script.contains(
            "\n:changed_rows\necho It was started with %given% MiB. The start file gives it 512 MiB: start it again\necho from the start file, unchanged.\ngoto told_early\n",
        ) {
            return Err("K3: the changed file's rows".into());
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_says_too_little_memory_in_its_two_forms() {
        let gone = |piece: &str| planted(piece, "");
        holds_and_catches(
            memory_in_two_forms,
            &[
                (
                    "K1, the early form",
                    gone("call :figures at_most \" MiB at most, and the checks need \"\n"),
                ),
                (
                    "K1, the later form",
                    gone(
                        "if not defined form call :figures free \" MiB free as the checks began, and they need \"\n",
                    ),
                ),
                (
                    "K1, a line that only begins so",
                    planted("if \"!figures!!rest:*%%l=!\"==\"!rest!\" set", "set"),
                ),
                (
                    "K2, a first figure of 5 digits",
                    gone("if not \"!had:~4!\"==\"\" exit /b\n"),
                ),
                (
                    "K2, a second figure of 5 digits",
                    gone("if not \"!need:~4!\"==\"\" exit /b\n"),
                ),
                (
                    "K3, a line in neither form",
                    gone(
                        "if not defined form echo intuence-log.txt, says it had too little memory.\n",
                    ),
                ),
                (
                    "K4, a report whatever this file gave",
                    planted(
                        "if defined changed goto changed_rows\necho The start file gave",
                        "echo The start file gave",
                    ),
                ),
                (
                    "K4, a report for the memory map",
                    planted(
                        "\n:unusable\n",
                        "\n:unusable\necho The start file gave it 512 MiB, which should be enough. Please keep\n",
                    ),
                ),
                (
                    "K5, a line of its own that says nothing",
                    gone("if not defined given goto told_early\n"),
                ),
                (
                    "K6, the last line that begins so",
                    planted("do if not defined short set", "do set"),
                ),
            ],
        );
    }

    /// TASKS item 424: a loader that could not get memory, in `start.cmd`: known by its own line from the beginning on,
    /// said as a stop's row, with what to do as after the system's own too little memory. The firmware's word is looked for
    /// only behind a file that the loader could not read. `start.sh`'s rows are run by the start-file tests.
    fn loader_memory_by_its_own_line(script: &str) -> Result<(), String> {
        let find = "/b /r /c:\"intuence-boot: cannot allocate \" /c:\"intuence-boot: cannot read .*EFI_OUT_OF_RESOURCES\" intuence-log.txt";
        for piece in [
            format!(
                "&& goto loader_panicked\n\"%system%\\findstr.exe\" {find} >nul 2>nul && goto no_memory\n\"%system%\\findstr.exe\" /l /i /c:\"intuence-boot: kernel rejected\" "
            ),
            format!(
                "\n:no_memory\nset \"line=\"\nfor /f \"delims=\" %%r in ('^\"\"%system%\\findstr.exe\" {find}^\"') do if not defined line set \"line=%%r\"\nif not defined interrupted echo(\necho It ended before The System had started: its loader could not\necho get the memory it needs. Its record, intuence-log.txt, says:\ncall :row\ngoto enough\n"
            ),
        ] {
            if script.matches(piece.as_str()).count() != 1 {
                return Err(format!("there is not one {piece:?}"));
            }
        }
        if script.matches(NO_MEMORY).count() != 2 {
            return Err("the firmware's word is looked for elsewhere".into());
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_knows_a_loader_without_memory_by_its_own_line() {
        holds_and_catches(
            loader_memory_by_its_own_line,
            &[
                (
                    "the firmware's word alone",
                    planted("cannot read .*EFI_OUT", "EFI_OUT"),
                ),
                (
                    "a file that could not be read for another reason",
                    planted("cannot read .*EFI_OUT_OF_RESOURCES", "cannot read "),
                ),
                (
                    "a line that has it further on",
                    planted(
                        "/b /r /c:\"intuence-boot: cannot allocate ",
                        "/r /c:\"intuence-boot: cannot allocate ",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 424: after a start without a result, each row of `start.cmd` that says what to do comes behind the
    /// question whether this file was changed, in the same part of the file. So nobody is asked to report, or to try
    /// something else with, a package that was changed; and a new ending without the question is found here.
    fn advice_only_of_an_unchanged_file(script: &str) -> Result<(), String> {
        let endings = segment(script, "\n:early\n", "\n:changed_rows\n")?;
        let mut asked = false;
        let mut rows = 0;
        for line in endings.lines() {
            if line.starts_with(':') {
                asked = false;
            }
            asked |= line == "if defined changed goto changed_rows";
            let advises = [
                "lease ",
                "try again",
                "Unpack",
                "Did it end by itself",
                "Did it close by itself",
            ]
            .iter()
            .any(|word| line.contains(word));
            if line.starts_with("echo ") && advises {
                rows += 1;
                if !asked {
                    return Err(format!("{line:?} is said of a changed file too"));
                }
            }
        }
        if rows < 15 {
            return Err(format!("only {rows} rows that say what to do were found"));
        }
        Ok(())
    }

    #[test]
    fn a_changed_windows_file_is_never_told_to_report_or_to_try_anything_else() {
        let unasked =
            |row: &str| planted(&format!("if defined changed goto changed_rows\n{row}"), row);
        holds_and_catches(
            advice_only_of_an_unchanged_file,
            &[
                ("the timer's rows", unasked("echo Close other programs")),
                ("any other ending", unasked("echo Did it end by itself")),
                (
                    "a window that is gone",
                    planted(
                        "if defined changed goto changed_rows\necho If you pressed them, please start it again.\nif \"%size%\"==\"0\" goto closed_unrecorded",
                        "if \"%size%\"==\"0\" goto closed_unrecorded",
                    ),
                ),
                (
                    "the row on the three keys, before the question",
                    planted(
                        "if defined changed goto changed_rows\necho If you pressed them, please start it again.\n",
                        "echo If you pressed them, please start it again.\nif defined changed goto changed_rows\n",
                    ),
                ),
                (
                    "a window that is gone, without a record",
                    unasked("echo It had written no record yet. If it closed"),
                ),
                (
                    "a system that stopped after its checks",
                    unasked("echo Please keep that file and report it."),
                ),
                (
                    "the firmware's",
                    unasked(
                        "echo Please try again: each start is a new one.\necho If it happens again, please keep",
                    ),
                ),
                (
                    "the memory map's",
                    unasked("echo Please keep intuence-log.txt and report it, with your"),
                ),
                (
                    "a new ending",
                    planted(
                        "\n:halted\n",
                        "\n:new_ending\necho Please keep intuence-log.txt and report it.\n:halted\n",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 22: where the loader refused the processor, before the system started, both start files give the
    /// rows they give where the system refused it (QA's E3), with the names the loader's line has between "missing:"
    /// and its own ending. `start.sh`'s rows are run by the start-file tests; `start.cmd`'s are held to its text here.
    #[test]
    fn a_processor_the_loader_refused_has_the_processor_s_rows_in_both_files() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "\"%system%\\findstr.exe\" /l /c:\": CPU baseline failed\" intuence-log.txt >nul 2>nul && goto below\n\"%system%\\findstr.exe\" /l /c:\"; the kernel is not started\" intuence-log.txt >nul 2>nul && goto loader_below\n",
            "\n:loader_below\ncall :line \"; the kernel is not started\"\nsetlocal EnableDelayedExpansion\nset \"lacks=\"\nif defined line set \"lacks=!line:*missing:=!\"\ncall :strip_end lacks \"; the kernel is not started\"\ngoto lacks\n:below\ncall :line \": CPU baseline failed\"\nsetlocal EnableDelayedExpansion\nset \"lacks=\"\nif defined line set \"lacks=!line:*missing:=!\"\ncall :strip_end lacks \": CPU baseline failed\"\n:lacks\ncall :printable lacks 8191\nif not defined interrupted echo(\necho It ended before The System had finished. Its record,\necho intuence-log.txt, says the processor it was given lacks what\necho The System needs:!lacks!.\nendlocal\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        assert_eq!(windows.matches(":loader_below\n").count(), 1);
        // From the loader's two lines, and from user isolation's where the processor lacks a feature (TASKS items 374
        // and 428).
        assert_eq!(windows.matches("goto lacks\n").count(), 3);
        let script = text("start.sh");
        assert!(script.contains(
            "    if recorded ': CPU baseline failed' || recorded '; the kernel is not started'; then\n        lead \"$1\"\n        lacks=$(plain intuence-log.txt | LC_ALL=C sed -n -e 's/^.*missing:\\(.*\\): CPU baseline failed.*$/\\1/p' \\\n            -e 's/^.*missing:\\(.*\\); the kernel is not started.*$/\\1/p' | head -n 1)\n        lacking \"$lacks\"\n"
        ), "{script}");
        assert!(script.contains(
            "\nlacking() {\n    say \"$ended Its record,\" \"intuence-log.txt, says the processor it was given lacks what\" \"The System needs:$1.\"\n"
        ), "{script}");
    }

    /// TASKS item 428: in `start.cmd`, every refusal of the loader's has rows. One of a processor without NX has the
    /// processor's. The others are asked for in the HCI Architect's order: an error in the loader's own code, memory, the
    /// kernel's file, and then its closing line, which stands under each of them. So a refusal that has no mark here is told
    /// of too, by the loader's last own line. The record's quiet ending comes only after that. `start.sh`'s rows are run by
    /// the start-file tests.
    fn every_refusal_of_the_loader_has_rows(script: &str) -> Result<(), String> {
        let asks = |find: &str, part: &str| {
            format!("\"%system%\\findstr.exe\" {find} intuence-log.txt >nul 2>nul && goto {part}\n")
        };
        let processor = [
            asks(
                "/l /c:\"intuence-boot: the processor has no NX bit\"",
                "no_nx",
            ),
            asks("/l /c:\": CPU baseline failed\"", "below"),
        ];
        let others = [
            asks("/l /c:\"intuence-boot: panic:\"", "loader_panicked"),
            asks(
                "/b /r /c:\"intuence-boot: cannot allocate \" /c:\"intuence-boot: cannot read .*EFI_OUT_OF_RESOURCES\"",
                "no_memory",
            ),
            asks(
                "/l /i /c:\"intuence-boot: kernel rejected\" /c:\"intuence-boot: no Framekernel image at \" /c:\"intuence-boot: the kernel file cannot be used: \"",
                "no_kernel",
            ),
            asks(
                "/l /i /c:\"for the reason above. Nothing more will happen here.\" /c:\"for the reason above. The firmware\"",
                "loader_refused",
            ),
            "if not defined interrupted if exist run\\quiet goto quiet\n".into(),
        ];
        for piece in [
            processor.concat().as_str(),
            others.concat().as_str(),
            "\n:no_nx\nsetlocal EnableDelayedExpansion\nset \"lacks= NX\"\ngoto lacks\n",
            "\n:no_kernel\nif not defined interrupted echo(\necho It ended before The System had started: its loader found no\nif defined changed echo kernel that it can use.\nif defined changed goto changed_rows\necho kernel that it can use. Unpack the ZIP file again.\necho If it ends so again, please report it. START-HERE.txt says how.\ngoto told_early\n",
            "\n:loader_refused\nset \"line=\"\nfor /f \"delims=\" %%r in ('^\"\"%system%\\findstr.exe\" /b /l /c:\"intuence-boot: \" intuence-log.txt^\"') do set \"line=%%r\"\nif not defined interrupted echo(\necho It ended before The System had started: its loader could not go\necho on. Its record, intuence-log.txt, says:\ncall :row\nif defined changed goto changed_rows\necho Please keep intuence-log.txt and report it, with your QEMU's version, %version%.\necho START-HERE.txt says how.\ngoto told_early\n",
        ] {
            once(script, piece)?;
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_tells_of_every_refusal_of_the_loader() {
        let closing = "\"%system%\\findstr.exe\" /l /i /c:\"for the reason above. Nothing more will happen here.\" /c:\"for the reason above. The firmware\" intuence-log.txt >nul 2>nul && goto loader_refused\n";
        let memory = "\"%system%\\findstr.exe\" /b /r /c:\"intuence-boot: cannot allocate ";
        holds_and_catches(
            every_refusal_of_the_loader_has_rows,
            &[
                (
                    "all others before memory",
                    planted(closing, "").replacen(memory, &format!("{closing}{memory}"), 1),
                ),
                ("no question for all others", planted(closing, "")),
                (
                    "a missing file, with the rows of all others",
                    planted(" /c:\"intuence-boot: no Framekernel image at \"", ""),
                ),
                (
                    "the loader's first line in place of its last",
                    planted(
                        "/b /l /c:\"intuence-boot: \" intuence-log.txt^\"') do set",
                        "/b /l /c:\"intuence-boot: \" intuence-log.txt^\"') do if not defined line set",
                    ),
                ),
                (
                    "no NX, with the rows of all others",
                    planted(" && goto no_nx\n", "\n"),
                ),
            ],
        );
    }

    /// TASKS item 374: where the system stops as it cannot keep itself from user pages, both start files give the
    /// processor's rows, naming each feature that the line before names as false, or else, where none is, the rows
    /// of a check that failed, named by the stop line after its colon. `start.sh`'s rows are run by the start-file
    /// tests; `start.cmd`'s are held to its text here.
    #[test]
    fn a_stop_for_user_isolation_has_the_processor_s_or_a_check_s_rows_in_both_files() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "goto loader_below\n\"%system%\\findstr.exe\" /l /c:\"intuence-kernel: supervisor protection from user pages is not in force\" intuence-log.txt >nul 2>nul && goto unprotected\n\"%system%\\findstr.exe\" /l /c:\"intuence-kernel: boot refused\"",
            // `:lacking` is folded in: each line is read with delayed expansion off, and its text touched only in the
            // block after (TASKS item 392).
            "\n:unprotected\ncall :line \": supervisor isolation from user pages incomplete\"\nsetlocal EnableDelayedExpansion\nset \"lacks=\"\nif defined line for %%f in (SMEP SMAP) do if not \"!line:%%f false=!\"==\"!line!\" set \"lacks=!lacks! %%f\"\nif defined lacks goto lacks\nendlocal\ncall :line \"intuence-kernel: supervisor protection from user pages is not in force\"\nsetlocal EnableDelayedExpansion\nset \"checks=\"\nif defined line set \"checks=!line:*intuence-kernel: supervisor protection from user pages is not in force: =!\"\ncall :strip_end checks \" failed\"\ngoto checks\n:refused\n",
            "call :strip_end checks \" failed; \"\n:checks\ncall :printable checks 8191\nif not defined interrupted echo(\necho It ended before The System had finished. Its record,\necho intuence-log.txt, says what failed that it cannot go on without:\necho(!checks!.\nendlocal\nif defined changed echo So it stopped.\nif defined changed goto changed_rows\necho So it stopped. Please keep intuence-log.txt and report it.\necho START-HERE.txt says how.\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        for label in [":unprotected\n", ":checks\n", "goto checks\n"] {
            assert_eq!(windows.matches(label).count(), 1, "{label}");
        }
        assert!(!windows.contains(":lacking"));
        // The features are words that both files take as themselves.
        assert!(
            EXAMPLE_STOPS
                .isolation_features
                .iter()
                .all(|feature| plain(feature))
        );
        let script = text("start.sh");
        assert!(script.contains(
            "    if recorded 'intuence-kernel: supervisor protection from user pages is not in force'; then\n        lead \"$1\"\n        lacks=\n        for feature in SMEP SMAP; do\n            plain intuence-log.txt | LC_ALL=C grep -F ': supervisor isolation from user pages incomplete' | LC_ALL=C grep -q -F \"$feature false\" &&\n                lacks=\"$lacks $feature\"\n        done\n"
        ), "{script}");
    }

    /// TASKS item 378: the kernel's two halts that named no stop line before. A kernel off its boot flow is a halt on an
    /// error in its own code, looked for in both files right after a panic's or an exception's line, with a fault's
    /// rows said as its line; relocations not applied are a sixth line of what the loader handed the kernel, with the
    /// rows those have. `start.sh`'s rows are run by the start-file tests; `start.cmd`'s are held to its text here.
    #[test]
    fn the_kernel_s_own_halts_have_rows_in_both_files() {
        assert_eq!(EXAMPLE_STOPS.unusable.len(), 6);
        assert_eq!(
            EXAMPLE_STOPS.halted.to_vec(),
            vec!["intuence-kernel: the kernel did not start on the boot flow"]
        );
        let windows = text("start.cmd").replace("\r\n", "\n");
        let order = [
            "&& goto excepted\n\"%system%\\findstr.exe\" /l /c:\"intuence-kernel: the kernel did not start on the boot flow\" intuence-log.txt >nul 2>nul && goto halted\n\"%system%\\findstr.exe\" /l /i /c:\"intuence-kernel: the memory map needs more page tables",
            "\n:halted\nset \"line=\"\nfor /f \"delims=\" %%r in ('^\"\"%system%\\findstr.exe\" /l /c:\"intuence-kernel: the kernel did not start on the boot flow\" intuence-log.txt^\"') do if not defined line set \"line=%%r\"\nif not defined interrupted echo(\necho It ended before The System had finished: it stopped on an error\necho in its own code. Its record, intuence-log.txt, says:\ncall :row\nif defined changed goto changed_rows\necho Please keep intuence-log.txt and report it. START-HERE.txt says how.\ngoto told_early\n:unusable\n",
        ];
        let mut rest = windows.as_str();
        for part in order {
            rest = rest.split_once(part).unwrap_or_else(|| panic!("{part}")).1;
        }
        for label in [":halted\n", "goto halted\n"] {
            assert_eq!(windows.matches(label).count(), 1, "{label}");
        }
        let script = text("start.sh");
        let at = |piece: &str| script.find(piece).unwrap_or_else(|| panic!("{piece}"));
        let halted = at(
            "    for line in 'intuence-kernel: the kernel did not start on the boot flow'; do\n        recorded \"$line\" || continue\n        lead \"$1\"\n        say \"${ended%.}: it stopped on an error\" \"in its own code. Its record, intuence-log.txt, says:\"\n        said \"$line\" line\n",
        );
        let fault = at("|| recorded 'intuence-kernel: rsp '; then\n");
        let unusable = at("    for line in 'intuence-kernel: the memory map needs");
        assert!(fault < halted && halted < unusable);
    }

    /// TASKS item 374: at the quiet ending, `start.cmd` says the record's last line of the system's or its loader's
    /// own, whole, two spaces in and cut to [`FAULT_WIDTH`] characters with "...", as `start.sh` does. Where the record
    /// has none, or is empty, it says that and quotes nothing (TASKS item 424). `start.sh`'s rows are run by the
    /// start-file tests; `start.cmd`'s are held to its text here.
    #[test]
    fn the_quiet_rows_say_the_last_line_the_system_wrote_in_both_files() {
        let windows = text("start.cmd").replace("\r\n", "\n");
        for part in [
            ":quiet\nif not defined interrupted echo(\nset \"size=\"\nfor %%f in (intuence-log.txt) do set \"size=%%~zf\"\nif not defined size goto no_record\nif \"%size%\"==\"0\" goto no_record\nset \"last=\"\nfor /f \"delims=\" %%r in ('^\"\"%system%\\findstr.exe\" /b /l /i /c:\"intuence-kernel: \" /c:\"intuence-boot: \" intuence-log.txt^\"') do set \"last=%%r\"\nif not defined last goto never_started\necho It ended before The System had finished: nothing new came in its\necho record, intuence-log.txt, for 2 minutes, so the start file ended it.\necho The last line it wrote there was:\nsetlocal EnableDelayedExpansion\ncall :printable last 76\nif not \"!last:~76!\"==\"\" set \"last=!last:~0,73!...\"\necho(  !last!\nendlocal\nif defined changed goto changed_rows\necho Please keep intuence-log.txt, which says how far it came, and try again:\necho each start is a new one.\necho If it happens again, please report it. START-HERE.txt says how.\ngoto told_early\n",
            "\n:never_started\necho It ended before The System had started: QEMU's firmware never\necho started it. Nothing new came for 2 minutes, so the start file ended it.\nif defined changed goto changed_rows\necho Please try again: each start is a new one.\necho If it happens again, please keep intuence-log.txt and report it, with your\necho QEMU's version, %version%. START-HERE.txt says how.\ngoto told_early\n",
            "\n:no_record\necho It ended before The System had finished: it wrote no record in\necho 2 minutes, so the start file ended it.\nif defined changed goto changed_rows\necho Please try again: each start is a new one.\necho If it happens again, please report it, with your QEMU's version, %version%.\necho START-HERE.txt says how.\n:told_early\n",
        ] {
            assert!(windows.contains(part), "{part}\n\n{windows}");
        }
        let script = text("start.sh");
        assert!(
            script.contains("\"The last line it wrote there was:\" \"$last\""),
            "{script}"
        );
    }

    #[test]
    fn a_line_means_itself_to_cmd() {
        assert_eq!(
            batch_echo("  * 5% < \"a\" & b\n    (c)\n"),
            "echo(  * 5%% ^< ^\"a^\" ^& b\necho(    (c)"
        );
    }

    #[test]
    fn a_word_means_itself_to_a_shell() {
        assert_eq!(quoted("a=b,c:d/e"), "a=b,c:d/e");
        assert_eq!(quoted("a b"), "'a b'");
        assert_eq!(quoted("a$(b)"), "'a$(b)'");
        assert_eq!(quoted("it's"), r"'it'\''s'");
        assert_eq!(quoted(""), "''");
    }

    /// TASKS item 338: both start files end a start without a window a few seconds after any of the stop lines, or
    /// after the record has stayed the same for the bound, and cut what the record says of a stop to
    /// [`FAULT_WIDTH`] characters with "...". `start.cmd` is held to its text alone: it has never been run on Windows.
    #[test]
    fn both_start_files_end_a_start_without_a_window_on_the_stop_lines() {
        let script = text("start.sh");
        let batch = text("start.cmd").replace("\r\n", "\n");
        let all = EXAMPLE_STOPS.all();
        assert_eq!(all.len(), 17);
        let grep: Vec<String> = all.iter().map(|line| format!("-e '{line}'")).collect();
        assert!(
            script.contains(&format!(
                "stopped() {{ LC_ALL=C grep -q -F {} intuence-log.txt",
                grep.join(" ")
            )),
            "{script}"
        );
        let findstr: Vec<String> = all.iter().map(|line| format!("/c:\"{line}\"")).collect();
        assert!(
            batch.contains(&format!("\"%system%\\findstr.exe\" /l /i {} intuence-log.txt >nul 2>nul && set /a since+=1 >nul\n", findstr.join(" "))),
            "{batch}"
        );
        for (file, words) in [
            (
                &script,
                ["[ $since -le 3 ]", "[ $quiet -lt 120 ]", "-v width=76 "],
            ),
            (
                &batch,
                [
                    "if %since% gtr 3 goto asked",
                    "if %quiet% geq 120 ",
                    "!said:~76!",
                ],
            ),
        ] {
            for word in words {
                assert!(file.contains(word), "{word}");
            }
        }
        // The cut: 73 characters and "...", which is 76.
        assert!(script.contains("substr(line, 1, width - 3) \"...\""));
        assert_eq!(batch.matches("set \"said=!said:~0,73!...\"").count(), 2);
        // Both say the bound in words where START-HERE.txt does.
        for name in ["start.sh", "start.cmd", "START-HERE.txt"] {
            assert!(text(name).contains("for 2 minutes"), "{name}");
        }
        // Only the start without a window is ended: the loop is in no other branch of start.sh.
        assert_eq!(
            script
                .matches("while [ -z \"$stopping\" ] && kill -0 $machine")
                .count(),
            1
        );
    }

    /// TASKS item 428: every `findstr` of `start.cmd` that looks for more than one text as it is has `/i`, for the reason at
    /// [`findstr_words`]. Each search names its texts by `/c:`, since `findstr` takes any other apart at its spaces, and that
    /// would be several texts as well.
    fn several_texts_are_looked_for_in_any_case(script: &str) -> Result<(), String> {
        let mut several = 0;
        for line in code(script) {
            let mut searches = line.split("findstr.exe\"").skip(1);
            let Some(search) = searches.next() else {
                continue;
            };
            if searches.next().is_some() {
                return Err(format!("two searches on one line: {line}"));
            }
            let (flags, _) = search
                .split_once(" /c:")
                .ok_or_else(|| format!("a search whose text has no /c: {line}"))?;
            let has = |flag: &str| flags.split(' ').any(|one| one == flag);
            if has("/l") && search.matches(" /c:").count() > 1 {
                several += 1;
                if !has("/i") {
                    return Err(format!(
                        "a search for several texts heeds upper and lower case: {line}"
                    ));
                }
            }
        }
        if several == 0 {
            return Err("no search for several texts was found".into());
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_looks_for_several_texts_in_any_case() {
        holds_and_catches(
            several_texts_are_looked_for_in_any_case,
            &[
                (
                    "the question before QEMU's words",
                    planted(
                        " /l /i /c:\"intuence-boot: \" /c:",
                        " /l /c:\"intuence-boot: \" /c:",
                    ),
                ),
                (
                    "the last line of ours",
                    planted(" /b /l /i /c:", " /b /l /c:"),
                ),
                (
                    "a new search for two texts",
                    planted(
                        "\n:quiet\n",
                        "\n:quiet\n\"%system%\\findstr.exe\" /l /c:\"one\" /c:\"one more\" intuence-log.txt >nul\n",
                    ),
                ),
                (
                    "a text that is taken apart at its spaces",
                    planted(
                        "\n:quiet\n",
                        "\n:quiet\n\"%system%\\findstr.exe\" /l \"one more\" intuence-log.txt >nul\n",
                    ),
                ),
            ],
        );
        // One text needs none, and a list has it once, before its texts.
        assert_eq!(findstr_words(&["one"]), "/c:\"one\"");
        assert_eq!(
            findstr_words(&["one", "one more"]),
            "/i /c:\"one\" /c:\"one more\""
        );
    }

    /// What stands behind the first value of `line` that is taken apart, as in `%name:~0,1%` and `%name:a=b%`, if it has
    /// one. It goes through the line as `cmd.exe` does: `%%` is one sign, and `%1`, `%*` and `%~2` are what a part was
    /// called with, which have no `%` at their end.
    fn behind_a_part(line: &str) -> Option<&str> {
        let mut rest = line;
        loop {
            let (_, after) = rest.split_once('%')?;
            rest = match after.chars().next()? {
                '%' | '*' | '0'..='9' => &after[1..],
                '~' => after[1..].trim_start_matches(|c: char| c.is_ascii_alphabetic()),
                _ => {
                    let end = after.find(['%', ':'])?;
                    let (name, next) = after.split_at(end + 1);
                    if name.ends_with(':') {
                        return next.split_once('%').map(|(_, behind)| behind);
                    }
                    next
                }
            };
        }
    }

    /// The lines of `start.cmd` on which something is filled in behind a value that is taken apart, each with the line
    /// right above it, which keeps that value from being empty there.
    const NEVER_EMPTY: [(&str, &str); 1] = [
        // A file's sum, which is "none" where Windows gave none.
        (
            "if not defined sum set \"sum=none\"",
            "if /i \"%sum: =%\"==\"%~1\" exit /b",
        ),
    ];

    /// TASKS item 443: a value that is taken apart is the last thing on its line of `start.cmd` that `cmd.exe` fills in,
    /// and no `:` stands behind it. `cmd.exe` fills in a whole line before it carries out any of it, `if defined` too.
    /// Of an empty value it takes `%name:` away and goes on behind that, so the `%` at the value's end begins another
    /// name, which reaches to the next `%` or `:`. What is left may be no command, and then `cmd.exe` ends the whole
    /// file there. Only the lines of [`NEVER_EMPTY`] may have more behind such a value.
    fn a_part_is_the_last_to_be_filled_in(script: &str) -> Result<(), String> {
        let code = code(script);
        let mut named = NEVER_EMPTY.to_vec();
        for (at, line) in code.iter().enumerate() {
            let behind = behind_a_part(line).unwrap_or_default();
            if !behind.contains(['%', ':']) {
                continue;
            }
            let above = if at == 0 { "" } else { code[at - 1] };
            let Some(one) = named.iter().position(|pair| *pair == (above, *line)) else {
                return Err(format!(
                    "line {}: more is filled in behind a value that may be empty: {line}",
                    at + 1
                ));
            };
            named.remove(one);
        }
        if named.is_empty() {
            Ok(())
        } else {
            Err(format!("named, and not there: {named:?}"))
        }
    }

    #[test]
    fn nothing_is_filled_in_behind_a_value_that_is_taken_apart() {
        holds_and_catches(
            a_part_is_the_last_to_be_filled_in,
            &[
                (
                    "the letter M, asked for and taken off on one line",
                    planted(" set \"mib=yes\"\nif defined mib set ", " set "),
                ),
                (
                    "a sum that can be empty",
                    planted("if not defined sum set \"sum=none\"\n", ""),
                ),
                (
                    "a named line that is not there any more",
                    planted("if /i \"%sum: =%\"==", "if /i \"%sum%\"=="),
                ),
                (
                    "a name of for's behind the value",
                    planted(
                        "\n:quiet\n",
                        "\n:quiet\nfor %%u in (\"%given:~0,1%\") do set \"one=%%u\"\n",
                    ),
                ),
                (
                    "what a part was called with, behind the value",
                    planted(
                        "\n:quiet\n",
                        "\n:quiet\nif \"%given:~0,1%\"==\"%1\" exit /b\n",
                    ),
                ),
                (
                    "a label with its sign, behind the value",
                    planted(
                        "\n:quiet\n",
                        "\n:quiet\nif \"%given:~0,1%\"==\"0\" goto :told\n",
                    ),
                ),
            ],
        );
        // How a line is gone through: what is no value that is taken apart is passed over.
        for (line, behind) in [
            ("set \"a=%b%%c:~0,1%\"", Some("\"")),
            ("set \"a=%b:c=d%%e%\"", Some("%e%\"")),
            ("for %%a in (%1 %~f2 %*) do echo %b%: !c:~0,1!", None),
            ("echo 100%% of it: %a%", None),
        ] {
            assert_eq!(behind_a_part(line), behind, "{line}");
        }
    }

    /// Each `set "NAME=SOURCE"` of `line`, with its source up to the next quotation mark.
    fn sets(line: &str) -> Vec<(String, String)> {
        let mut found = Vec::new();
        for (at, word) in line.match_indices("set \"") {
            let rest = &line[at + word.len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let starts = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
            if let Some(after) = rest[name.len()..].strip_prefix('=')
                && let Some((source, _)) = after.split_once('"')
                && starts
            {
                found.push((name, source.to_owned()));
            }
        }
        found
    }

    /// Whether `text` has `name` between one of `before` and one of `after`, as `%name%`, `!name!` or `%name:` do.
    fn names(text: &str, name: &str, before: &str, after: &str) -> bool {
        before.chars().any(|open| {
            after
                .chars()
                .any(|close| text.contains(&format!("{open}{name}{close}")))
        })
    }

    /// The lines of the `start.cmd` template `template`, each comment made empty, so that the numbers stay.
    fn code(template: &str) -> Vec<&str> {
        template
            .lines()
            .map(|line| {
                if line.trim_start().to_lowercase().starts_with("rem ") {
                    ""
                } else {
                    line
                }
            })
            .collect()
    }

    /// Each line of `code` that `keep` keeps, as its number and the line.
    fn numbered(code: &[&str], keep: impl Fn(&str) -> bool) -> Vec<String> {
        code.iter()
            .enumerate()
            .filter(|(_, line)| keep(line))
            .map(|(at, line)| format!("{}: {}", at + 1, line.trim()))
            .collect()
    }

    /// The variables of `code` that can hold the record's text (TASKS item 392, SF-48): one that a `for /f` over the
    /// record sets, one set from such a variable, and one that a `for` over such a variable sets. It is `start.cmd`'s
    /// half of `guest_lines2.py` (TASKS 392's HT1 list, f1601ee7…), ported.
    fn holding_the_record(code: &[&str]) -> Vec<String> {
        let mut held: Vec<String> = Vec::new();
        for line in code
            .iter()
            .filter(|line| line.contains("@LOG@") && line.contains("for /f"))
        {
            for (name, source) in sets(line) {
                if source.starts_with("%%") && !held.contains(&name) {
                    held.push(name);
                }
            }
        }
        loop {
            let mut more: Vec<String> = Vec::new();
            for line in code {
                for (name, source) in sets(line) {
                    if held.iter().any(|one| names(&source, one, "%!", "%!:")) {
                        more.push(name);
                    }
                }
                // A `for` over a variable that holds the record's text gives its targets that text.
                if let Some((_, rest)) = line.split_once(" in (")
                    && let Some((over, body)) = rest.split_once(") do ")
                    && held.iter().any(|one| names(over, one, "%!", "%!:"))
                {
                    for (name, source) in sets(body) {
                        if source.starts_with("%%") {
                            more.push(name);
                        }
                    }
                }
            }
            more.retain(|name| !held.contains(name));
            more.sort();
            more.dedup();
            if more.is_empty() {
                break;
            }
            held.extend(more);
        }
        held
    }

    /// Each line of the `start.cmd` template `template` that expands, with `%`, a variable that can hold the record's
    /// text (TASKS item 392, SF-48): `cmd.exe` reads such a line again once it is filled, so a `&`, `|`, `<`, `>` or `"`
    /// of the record's would act there.
    fn percent_expansions_of_the_record(template: &str) -> Vec<String> {
        let code = code(template);
        let held = holding_the_record(&code);
        numbered(&code, |line| {
            held.iter().any(|one| names(line, one, "%", "%:"))
        })
    }

    /// Each line of the `start.cmd` template `template` on which a variable that can hold the record's text, as `%x%` or
    /// as `!x!`, reaches a command line that `cmd.exe` parses again (TASKS item 392; role 16's S3 on SF-48): `call`,
    /// which repeats percent expansion after delayed expansion; either side of a pipe, `cmd /c` and `start`, each of
    /// which hands its line to another `cmd.exe`; and a `for /f` command string.
    fn reparsed_lines_of_the_record(template: &str) -> Vec<String> {
        let code = code(template);
        let held = holding_the_record(&code);
        let has = |text: &str| held.iter().any(|one| names(text, one, "%!", "%!:"));
        numbered(&code, |line| {
            let lower = line.to_lowercase();
            let in_a_command_string = line
                .split_once(" in ('")
                .and_then(|(_, rest)| rest.split_once("')"))
                .is_some_and(|(string, _)| has(string));
            let parsed_again = lower
                .split(['&', '|', '(', ')'])
                .map(str::trim_start)
                .any(|command| command.starts_with("call ") || command.starts_with("start "))
                || line.contains('|')
                || lower.contains("cmd /c")
                || lower.contains("cmd.exe /c")
                || lower.contains("cmd.exe\" /c");
            in_a_command_string || (has(line) && parsed_again)
        })
    }

    /// Role 16's S2 on SF-48 (`csa-t392-r3-conditions-2026-12-19.md`, c50e0a68…): one planted line of each form among
    /// the 20 sites that `main` 446a636a's `start.cmd` had, and two that a second variable reaches. Each must be listed.
    const PERCENT_FORMS: [(&str, &str); 8] = [
        ("an echo", "echo   PLANTED: %verdict%"),
        ("a set with a substring", "set \"planted_a=%verdict:~3%\""),
        (
            "a set with a substitution",
            "set \"planted_b=%verdict: x=y%\"",
        ),
        ("an if comparison", "if \"%verdict%\"==\"x\" echo planted"),
        (
            "a for over (\"%x%\")",
            "for /f \"tokens=1\" %%p in (\"%verdict%\") do set \"planted_c=%%p\"",
        ),
        (
            "an endlocal & set",
            "endlocal & set \"planted_d=%verdict%\"",
        ),
        (
            "a second variable, set from !x!",
            "echo   PLANTED: %planted_y%",
        ),
        (
            "a second variable, set by a for over !x!",
            "echo   PLANTED: %planted_z%",
        ),
    ];

    /// The lines that give `planted_y` and `planted_z` the record's text, under delayed expansion, so are no percent sites
    /// themselves.
    const SECOND_VARIABLES: [&str; 2] = [
        "set \"planted_y=!verdict!\"",
        "for /f \"delims=\" %%p in (\"!verdict!\") do set \"planted_z=%%p\"",
    ];

    /// Role 16's S3: one planted line of each form in which the record's text, `!x!` included, reaches a line that
    /// `cmd.exe` parses again. Each must be flagged.
    const REPARSED_FORMS: [(&str, &str); 6] = [
        ("a call", "call :planted !verdict!"),
        (
            "the left side of a pipe",
            "echo !verdict!| \"%system%\\findstr.exe\" /l /c:\"x\"",
        ),
        (
            "the right side of a pipe",
            "echo x| \"%system%\\findstr.exe\" /l /c:\"!verdict!\"",
        ),
        (
            "a for /f command string",
            "for /f %%p in ('echo !verdict!') do rem planted",
        ),
        ("a cmd /c", "cmd /c echo !verdict!"),
        ("a start", "start \"\" \"%system%\\notepad.exe\" !verdict!"),
    ];

    /// Role 16's S4: each of the 20 lines on which `main` 446a636a's `start.cmd` expanded the record's text with `%`
    /// (TASKS 392's list, `guest-3.txt`, 546b59f5…), and the start of `package-test`'s table (`planted_records`, in
    /// xtask's `package_test.rs`) whose record reaches it. Line 429 is reached by none.
    const SITES: [(&str, &str); 20] = [
        (
            "219: set \"verdict=%verdict:~@VERDICT_LENGTH@%\"",
            "1 and 2: every finished start",
        ),
        (
            "220: set \"verdict=%verdict: proofs = checks %\"",
            "1 and 2",
        ),
        (
            "224: echo   %verdict%",
            "2: a finished start without a result",
        ),
        (
            "227: echo   %result:~@RESULT_LENGTH@%",
            "1: a finished start with a result",
        ),
        ("228: set \"failed=%verdict:*; failed: =%\"", "1"),
        (
            "229: if not \"%failed%\"==\"%verdict%\" echo   FAILED: %failed%",
            "1",
        ),
        (
            "233: if defined parts echo   Did not work, or was not tested: %parts:~@PARTS_LENGTH@%",
            "1",
        ),
        (
            "238: echo   NOT MEASURED: %unmeasured:~@UNMEASURED_LENGTH@%",
            "1",
        ),
        ("245: if \"%result:*@EXPECTED@=%\"==\"\" goto late", "1"),
        (
            "246: if not \"%result:~@RESULT_LENGTH@%\"==\"@PASSED@\" goto told",
            "1, whose result is neither the whole pass nor an expected failure",
        ),
        (
            "286: set \"lacks=%line:*missing:=%\"",
            "3: the loader's processor refusal",
        ),
        (
            "291: set \"lacks=%line:*missing:=%\"",
            "4: the system's processor refusal",
        ),
        (
            "312: set \"checks=%line:*@ISOLATION@: =%\"",
            "6: the isolation stop, a check",
        ),
        (
            "317: set \"checks=%line:*@REFUSED@: =%\"",
            "7: a refused check",
        ),
        (
            "404: set \"short=%short:~@TOO_LITTLE_LENGTH@%\"",
            "14: too little memory",
        ),
        (
            "405: for /f \"tokens=1\" %%f in (\"%short%\") do set \"free=%%f\"",
            "14",
        ),
        ("406: set \"need=%short:*they need =%\"", "14"),
        (
            "407: for /f \"tokens=1\" %%n in (\"%need%\") do set \"need=%%n\"",
            "14",
        ),
        (
            "410: echo says it had too little memory: %free% MiB free as its checks began, where they need %need% MiB.",
            "14, where free and need hold its figures alone",
        ),
        (
            "429: endlocal & set \"lacks=%lacks% %~1\"",
            "none: on its one path, the isolation stop's (5), lacks holds only the fixed names SMEP and SMAP",
        ),
    ];

    /// TASKS item 392 (SF-48): no line of `start.cmd` expands the record's text with `%`, and none hands it to a line
    /// that `cmd.exe` parses again. The controls come first: a copy with one planted line of each of S2's and S3's
    /// forms must have each listed, so a search that finds only some forms fails; and every line found must be one of
    /// the 20 that S4 maps to a start, so a new one cannot pass unmapped.
    #[test]
    fn no_record_text_is_percent_expanded() {
        let template = include_str!("start.cmd");
        let read = "set \"verdict=%%b\"";
        assert_eq!(template.matches(read).count(), 1);
        let planted_lines: Vec<&str> = SECOND_VARIABLES
            .into_iter()
            .chain(PERCENT_FORMS.iter().map(|(_, line)| *line))
            .chain(REPARSED_FORMS.iter().map(|(_, line)| *line))
            .collect();
        let mut planted: Vec<&str> = Vec::new();
        for line in template.lines() {
            planted.push(line);
            if line.contains(read) {
                planted.extend(&planted_lines);
            }
        }
        let planted = planted.join("\n");
        let found = percent_expansions_of_the_record(template);
        let reparsed = reparsed_lines_of_the_record(template);
        // S2's controls.
        let found_planted = percent_expansions_of_the_record(&planted);
        for (form, line) in PERCENT_FORMS {
            assert!(
                found_planted.iter().any(|one| one.ends_with(line)),
                "S2's control missed {form}: {line}"
            );
        }
        assert_eq!(
            found_planted.len(),
            found.len() + PERCENT_FORMS.len(),
            "{found_planted:#?}"
        );
        // S3's controls.
        let reparsed_planted = reparsed_lines_of_the_record(&planted);
        for (form, line) in REPARSED_FORMS {
            assert!(
                reparsed_planted.iter().any(|one| one.ends_with(line)),
                "S3's control missed {form}: {line}"
            );
        }
        assert_eq!(
            reparsed_planted.len(),
            reparsed.len() + REPARSED_FORMS.len(),
            "{reparsed_planted:#?}"
        );
        // S4's map.
        for site in &found {
            assert!(
                SITES.iter().any(|(line, _)| line == site),
                "S4: {site} is mapped to no start"
            );
        }
        assert!(
            reparsed.is_empty(),
            "start.cmd hands the record's text to a line parsed again:\n{}",
            reparsed.join("\n")
        );
        assert!(
            found.is_empty(),
            "start.cmd expands the record's text with %, {} lines:\n{}",
            found.len(),
            found.join("\n")
        );
    }

    /// The lines of `script` with a `!` that is not one end of a delayed expansion, `!name…!` on one line, outside its
    /// comments and the line that sets the printable characters (TASKS item 385).
    fn stray_exclamation_marks(script: &str) -> Vec<String> {
        script
            .lines()
            .enumerate()
            .filter(|(_, line)| {
                let line = line.trim_start();
                !line.to_lowercase().starts_with("rem ") && !line.starts_with("set \"printable=")
            })
            .filter(|(_, line)| {
                let parts: Vec<&str> = line.split('!').collect();
                parts.len().is_multiple_of(2)
                    || parts.iter().skip(1).step_by(2).any(|inside| {
                        !inside
                            .starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '%')
                    })
            })
            .map(|(at, line)| format!("{}: {line}", at + 1))
            .collect()
    }

    /// TASKS item 392, R7: in `start.cmd`, every `!` is one end of a delayed expansion, so no fixed word has one for
    /// delayed expansion to eat. Its control: a planted row with one is found.
    #[test]
    fn every_exclamation_mark_in_the_windows_file_is_an_expansion() {
        let script = text("start.cmd").replace("\r\n", "\n");
        assert_eq!(stray_exclamation_marks(&script), Vec::<String>::new());
        let planted = script.replacen("echo It ended before", "echo Hello! It ended before", 1);
        assert_ne!(planted, script);
        let found = stray_exclamation_marks(&planted);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("Hello! It ended before"), "{found:#?}");
    }

    /// Every way in which `start.sh` may touch the record or the file of QEMU's words without saying a part of either as
    /// it came (SF-47): the filter; the question whether a mark is in it; its size; its name for QEMU and for `mv`; and
    /// what QEMU writes.
    const ALLOWED: [&str; 11] = [
        "plain @LOG@ | ",
        "LC_ALL=C tr '\\000' '?' <run/qemu-said.txt | LC_ALL=C awk '",
        "LC_ALL=C grep -q -F \"$1\" @LOG@ 2>/dev/null",
        "LC_ALL=C grep -q -F @STOP_LINES@ @LOG@ 2>/dev/null",
        "if [ ! -s run/qemu-said.txt ]; then",
        "if grep -q \"'fat'\\|vvfat\" run/qemu-said.txt; then",
        "[ ! -f @LOG@ ] || mv -f @LOG@ @LOG_BEFORE@",
        "[ ! -s @LOG@ ]",
        "LC_ALL=C wc -c @LOG@ 2>/dev/null",
        "-serial file:@LOG@",
        ">run/qemu-said.txt 2>&1 &",
    ];

    /// The lines of the `start.sh` template `template` that could put a byte of the record's or of QEMU's on the terminal
    /// without the filter, each with its number. That is a line which still names either file once the ways of
    /// [`ALLOWED`] are taken out of it, unless it does so only inside a row's quotation marks, with no command there; and
    /// a line that starts the machine and leaves an output of its on the terminal.
    fn unfiltered(template: &str) -> Vec<String> {
        let names = |text: &str| {
            ["@LOG@", "@LOG_BEFORE@", "qemu-said.txt"]
                .iter()
                .any(|name| text.contains(name))
        };
        let mut found = Vec::new();
        for (at, line) in template.lines().enumerate() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let begins = line.contains("\"$qemu\" \"$@\"");
            let left = ALLOWED
                .iter()
                .fold(line.replace("\\\"", ""), |left, way| left.replace(way, ""));
            let outside = left.split('"').step_by(2).any(names);
            let command = names(&left) && (left.contains("$(") || left.contains('`'));
            if outside || command || (begins && !line.ends_with(" >run/qemu-said.txt 2>&1 &")) {
                found.push(format!("{}: {line}", at + 1));
            }
        }
        found
    }

    /// SF-47, HT1 and HT3: a program in the machine can write to the record, and can cause lines among QEMU's words. So
    /// `start.sh` says neither before its filter has seen it. Each planted copy has one line that would.
    #[test]
    fn start_sh_says_the_record_and_qemu_s_words_only_through_its_filter() {
        let template = include_str!("start.sh");
        assert_eq!(unfiltered(template), Vec::<String>::new());
        // The filter itself, by role 16's rules: each step in the C locale; one CR right before a line's end goes, and
        // every byte but the line's end and 0x20 to 0x7E is a "?". No other program sees a byte before `tr` has.
        let filter = "\nplain() {\n    {\n        LC_ALL=C cat \"$@\" | LC_ALL=C tr -c '\\012\\015\\040-\\176' '?' |\n            LC_ALL=C sed \"s/$(printf '\\r')\\$//\" | LC_ALL=C tr '\\015' '?'\n    } 2>/dev/null\n}\n";
        assert_eq!(template.matches(filter).count(), 1);
        // QEMU's words end in it, after the home folder's name is out of them.
        assert_eq!(template.matches("\n        }' | plain\n").count(), 1);
        assert_eq!(template.matches("\"$qemu\" \"$@\"").count(), 2);
        let last = "    say \"The full record is in @LOG@, in this folder.\"\n";
        assert_eq!(template.matches(last).count(), 1);
        for (what, line) in [
            ("the record as it is", "    cat @LOG@"),
            ("its last line", "    tail -n 1 @LOG@"),
            (
                "a part of it in a row",
                "    say \"  $(LC_ALL=C sed -n 1p @LOG@)\"",
            ),
            (
                "a part of it, with quotation marks inside",
                "    say \"  $(LC_ALL=C sed -n \"s/^x//p\" @LOG@)\"",
            ),
            ("the record from its start", "    head -n 3 <@LOG@"),
            ("the record before it", "    cat @LOG_BEFORE@"),
            ("QEMU's words as they are", "    cat run/qemu-said.txt"),
            (
                "the question whether QEMU spoke, which also prints its words",
                "    if [ ! -s run/qemu-said.txt ] || cat run/qemu-said.txt; then",
            ),
            (
                "a filter that comes too late",
                "    grep -F '@RESULT@' @LOG@ | plain",
            ),
            (
                "a start with an output on the terminal",
                "    /bin/sh -c \"$begin\" \"$qemu\" \"$@\" 2>run/qemu-said.txt &",
            ),
        ] {
            let planted = template.replacen(last, &format!("{line}\n{last}"), 1);
            let found = unfiltered(&planted);
            assert_eq!(found.len(), 1, "the control missed {what}: {found:#?}");
            assert!(found[0].ends_with(line.trim()), "{what}: {found:#?}");
        }
    }

    /// Whether `script`, `start.cmd` as the package fills it, keeps role 16's rule on QEMU's words (section 3 of its
    /// answer on SF-47): both starts of the machine write its outputs to a file or to nothing; and its words are said
    /// once, right after the question whether the record has a line of the system's or its loader's, anywhere in a row,
    /// has gone to the rows that name the file.
    fn qemu_s_words_wait_for_an_empty_record(script: &str) -> Result<(), String> {
        let starts: Vec<&str> = script
            .lines()
            .filter(|line| line.contains("\"%qemu%\" %machine% "))
            .collect();
        if starts.len() != 2 {
            return Err(format!("{} starts of the machine", starts.len()));
        }
        for line in starts {
            if !line.ends_with(" >run\\qemu-said.txt 2>&1")
                && !line.ends_with(" >nul 2>run\\qemu-said.txt")
            {
                return Err(format!("an output is left on the terminal: {line}"));
            }
        }
        let stops = &texts().stops;
        let rows = format!(
            "\nfor %%s in (run\\qemu-said.txt) do if \"%%~zs\"==\"0\" goto did_not_say\n\"%system%\\findstr.exe\" /l /i /c:\"{}\" /c:\"{}\" intuence-log.txt >nul 2>nul && goto said_in_its_file\necho QEMU stopped with an error. It said:\ntype run\\qemu-said.txt\ngoto said_by_qemu\n:said_in_its_file\necho QEMU stopped with an error. What it said is in run\\qemu-said.txt.\nif defined changed goto said_by_qemu\necho If you did not end it yourself, please copy that file and intuence-log.txt to\necho another folder before you start again, since the next start replaces them.\necho Then report it, with both files. START-HERE.txt says how.\ngoto said_by_qemu\n:did_not_say\necho QEMU stopped with an error, and did not say why.\n:said_by_qemu\necho(\n",
            stops.loader_prefix, stops.kernel_prefix
        );
        if script.matches(&rows).count() != 1 {
            return Err("the question and its rows are not there as they were read".into());
        }
        let said = script
            .lines()
            .map(str::trim_start)
            .filter(|line| line.starts_with("type ") || line.contains(" type "))
            .filter(|line| !line.starts_with("rem ") && !line.starts_with("echo "))
            .count();
        if said != 1 {
            return Err(format!("{said} lines say a file as it is"));
        }
        Ok(())
    }

    /// SF-47 in `start.cmd`, held to its text here: `package-test` runs it on Windows.
    #[test]
    fn the_windows_file_says_qemu_s_words_only_where_nothing_of_ours_ran() {
        holds_and_catches(
            qemu_s_words_wait_for_an_empty_record,
            &[
                (
                    "a window whose QEMU writes on the terminal",
                    planted(" >run\\qemu-said.txt 2>&1\n", " 2>run\\qemu-said.txt\n"),
                ),
                (
                    "a question for a line's beginning alone",
                    planted(
                        "findstr.exe\" /l /i /c:\"intuence-boot: \" /c:",
                        "findstr.exe\" /b /l /i /c:\"intuence-boot: \" /c:",
                    ),
                ),
                (
                    "no question",
                    planted(" >nul 2>nul && goto said_in_its_file\n", " >nul 2>nul\n"),
                ),
                (
                    "the record said as it is",
                    planted(
                        "\n:said_by_qemu\n",
                        "\n:said_by_qemu\ntype intuence-log.txt\n",
                    ),
                ),
                (
                    "a silent QEMU that is said to have spoken",
                    planted(
                        "for %%s in (run\\qemu-said.txt) do if \"%%~zs\"==\"0\" goto did_not_say\n",
                        "",
                    ),
                ),
                (
                    "a report of a package that was changed",
                    planted("if defined changed goto said_by_qemu\n", ""),
                ),
                (
                    "the rows without the file's name",
                    planted(
                        "echo QEMU stopped with an error. What it said is in run\\qemu-said.txt.\n",
                        "echo QEMU stopped with an error.\n",
                    ),
                ),
            ],
        );
    }

    /// `start.cmd` as the package fills it, with its lines ended as elsewhere.
    fn windows() -> String {
        text("start.cmd").replace("\r\n", "\n")
    }

    /// `start.cmd` with the first `from` in it made `to`: a planted control.
    fn planted(from: &str, to: &str) -> String {
        windows().replacen(from, to, 1)
    }

    /// The part of `script` from `from`, which it begins with, up to `to`.
    fn segment<'a>(script: &'a str, from: &str, to: &str) -> Result<&'a str, String> {
        let start = script
            .find(from)
            .ok_or_else(|| format!("there is no {from:?}"))?;
        let length = script[start..]
            .find(to)
            .ok_or_else(|| format!("there is no {to:?} after {from:?}"))?;
        Ok(&script[start..start + length])
    }

    /// Asserts that `check` holds for `start.cmd`, and fails for each of `plants`: a copy of it with one change, by name.
    fn holds_and_catches(check: fn(&str) -> Result<(), String>, plants: &[(&str, String)]) {
        let script = windows();
        if let Err(e) = check(&script) {
            panic!("{e}");
        }
        for (what, copy) in plants {
            assert_ne!(*copy, script, "{what}: the plant changed nothing");
            assert!(check(copy).is_err(), "the control missed {what}");
        }
    }

    /// Where `piece` stands in `script`, which must have it once.
    fn once(script: &str, piece: &str) -> Result<usize, String> {
        match script.matches(piece).count() {
            1 => Ok(script.find(piece).unwrap_or_default()),
            other => Err(format!("{piece:?} is there {other} times, and not once")),
        }
    }

    /// TASKS item 428: which endings of `start.cmd` give 0. The status is 1 from a start's beginning on. It becomes 0 at one
    /// place, behind the question whether the result is one of the two good ones, and 130 at one, after Ctrl+C without a
    /// result. So a window that is gone, a result that asks for a report and one that nobody knows here all give 1. Under a
    /// good result, what became of the program that a person types into makes it 1 again at three places, each of which asks
    /// for something (TASKS item 444).
    fn only_a_good_result_gives_0(script: &str) -> Result<(), String> {
        for piece in [
            "set \"status=0\"",
            "set \"status=130\"",
            "goto good\n",
            "goto kept\n",
            "\nset \"alone=\"\nset \"status=1\"\nset \"interrupted=\"\nset \"after=\"\n",
            "\nif not defined result goto told\nif \"!result:*as expected.=!\"==\"\" goto late\nif not \"!result:~12!\"==\"All passed.\" goto told\n:late\n",
            "\n:good\nif defined taken_back echo   The test picture was ended early from the keyboard. That is no fault.\nendlocal\nset \"status=0\"\ngoto kept\n:told\nendlocal\n:kept\n",
            "\nif defined interrupted set \"status=130\"\n",
            "\n:stopped\nset \"status=1\"\n",
            "\n:report_it\nset \"status=1\"\necho Please keep intuence-log.txt, in this folder, and report it.\n",
            "\n:busy_computer\nset \"status=1\"\n",
            "\n:begin_again\nset \"status=1\"\n",
        ] {
            once(script, piece)?;
        }
        // The one at a start's beginning, the one of a start that did not come to its machine, and the three.
        match script.matches("set \"status=1\"").count() {
            5 => Ok(()),
            other => Err(format!("the status becomes 1 at {other} places")),
        }
    }

    #[test]
    fn the_windows_file_gives_0_for_a_good_result_alone() {
        holds_and_catches(
            only_a_good_result_gives_0,
            &[
                (
                    "0 for every result",
                    planted(
                        "\n:told\nendlocal\n",
                        "\n:told\nendlocal\nset \"status=0\"\n",
                    ),
                ),
                (
                    "0 for a result that nobody knows here",
                    planted("if not \"!result:~12!\"==\"All passed.\" goto told\n", ""),
                ),
                (
                    "0 for a window without a result",
                    planted(
                        "\n:told_early\n",
                        "\n:told_early\nif \"%window%\"==\"yes\" set \"status=0\"\n",
                    ),
                ),
                (
                    "1 for a good result without a late timer",
                    planted(" >nul 2>nul || goto good\n", " >nul 2>nul || goto told\n"),
                ),
                (
                    "130 after a result",
                    planted(
                        "\n:kept\n",
                        "\n:kept\nif defined interrupted set \"status=130\"\n",
                    ),
                ),
                (
                    "0 although a report is asked for",
                    planted("\n:report_it\nset \"status=1\"\n", "\n:report_it\n"),
                ),
                (
                    "1 for a program that was still running",
                    planted(
                        "\nif \"%became%\"==\"running\" set \"asks=running\"\n",
                        "\nif \"%became%\"==\"running\" set \"asks=running\" & set \"status=1\"\n",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 428: what `start.cmd` says of a finished start comes from before the checks' last line, and each part of
    /// it is the first line that begins so. What stands after that line can be a program's in the machine.
    fn the_result_is_from_before_the_last_line(script: &str) -> Result<(), String> {
        let mut rest = segment(
            script,
            "\n:finished\n",
            "\nsetlocal EnableDelayedExpansion\n",
        )?;
        let until = "\nset \"at=\"\nfor /f \"delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /l /c:\"kernel: the end\" intuence-log.txt^\"') do if not defined at set \"at=%%a\"\nset /a until=at >nul\n";
        let texts = texts();
        let parts = [
            ("result", &texts.result),
            ("verdict", &texts.verdict),
            ("parts", &texts.parts),
            ("unmeasured", &texts.unmeasured),
            ("unchecked", &texts.unchecked),
        ]
        .map(|(name, begins)| {
            format!(
                "\nset \"{name}=\"\nfor /f \"tokens=1* delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /b /l /c:\"{begins}\" intuence-log.txt^\"') do if not defined {name} if %%a lss %until% set \"{name}=%%b\""
            )
        });
        // The last of the lines that name a check not checked, where the first is not the only one (TASKS item 429).
        let other = format!(
            "\nset \"other=\"\nfor /f \"tokens=1* delims=:\" %%a in ('^\"\"%system%\\findstr.exe\" /n /b /l /c:\"{}\" intuence-log.txt^\"') do if %%a lss %until% set \"other=%%b\"",
            texts.unchecked
        );
        for piece in [until.to_owned()].into_iter().chain(parts).chain([other]) {
            once(script, &piece)?;
            rest = rest
                .split_once(piece.as_str())
                .ok_or_else(|| format!("{piece:?} is not in its place"))?
                .1;
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_takes_the_result_from_before_the_last_line() {
        holds_and_catches(
            the_result_is_from_before_the_last_line,
            &[
                (
                    "the last line that begins so",
                    planted("do if not defined result if", "do if"),
                ),
                (
                    "a result after the last line",
                    planted(
                        "if not defined result if %%a lss %until% set",
                        "if not defined result set",
                    ),
                ),
                (
                    "parts after the last line",
                    planted(
                        "if not defined parts if %%a lss %until% set",
                        "if not defined parts set",
                    ),
                ),
                (
                    "a check not checked from after the last line",
                    planted("do if %%a lss %until% set \"other=", "do set \"other="),
                ),
                (
                    "the last line's words at their last place",
                    planted("do if not defined at set", "do set"),
                ),
            ],
        );
    }

    /// TASKS item 428, the check that the HCI Architect asked for most: "nothing is wrong" never stands where the record
    /// says why the system stopped. For a start without a result `start.cmd` says it at one place, once every question for a
    /// reason has gone its own way. Under a result it says it at two, for the program that a person types into, and at each
    /// only where that result asks for nothing itself (TASKS item 444). A line after which the system does not go on, behind
    /// its checks' last line, has rows of its own, without the result. And after Ctrl+C a record with nothing in it is said
    /// to be so.
    fn nothing_is_wrong_only_without_a_reason(script: &str) -> Result<(), String> {
        let stops = texts().stops.all();
        let after = format!(
            "\n:finished\n\"%system%\\findstr.exe\" /l /c:\"kernel: the end\" intuence-log.txt >nul 2>nul || goto early\n\"%system%\\findstr.exe\" /l {} intuence-log.txt >nul 2>nul && set \"after=yes\"\nset \"at=\"\n",
            findstr_words(&stops)
        );
        if !code_of(script).contains(&after) {
            return Err("a stop after the checks' last line is not asked for".into());
        }
        // Before anything of the result is read.
        once(
            segment(script, "\n:finished\n", "\nset \"result=\"\n")?,
            "\nif defined after goto early\n",
        )?;
        for piece in [
            "\necho If you closed it to leave, nothing is wrong.\n",
            "\nif not \"%status%\"==\"0\" exit /b\necho If you closed the window or pressed Ctrl+C to leave, nothing is wrong.\n",
            "\nif not \"%status%\"==\"0\" goto where_it_is\nif \"%asks%\"==\"busy\" goto busy_computer\nif \"%asks%\"==\"begin\" goto begin_again\n",
            "\n:begin_again\nset \"status=1\"\necho If you left at that moment, nothing is wrong.\n",
            "goto begin_again\n",
            "and then it stopped by itself",
            "goto stopped_after\n",
        ] {
            once(script, piece)?;
        }
        if script.matches("nothing is wrong").count() != 3 {
            return Err("\"nothing is wrong\" is not at its three places alone".into());
        }
        let early = once(script, "\n:early\n")?;
        let gone = once(script, "\nif \"%window%\"==\"yes\" goto window_closed\n")?;
        let asked = script
            .get(early..gone)
            .ok_or("the window is asked for before the reasons")?;
        for stop in stops
            .iter()
            .copied()
            .chain([": the timer is wrong", "kernel: too little memory: "])
        {
            if !asked.contains(&format!(" /c:\"{stop}\"")) {
                return Err(format!("{stop:?} is not asked for before the window"));
            }
        }
        for way in [
            "\nif defined after goto stopped_after\n",
            " goto no_nx\n",
            " goto no_memory\n",
            " goto no_kernel\n",
            "\nif not defined interrupted if exist run\\quiet goto quiet\n",
        ] {
            if !asked.contains(way) {
                return Err(format!("{way:?} does not come before the window"));
            }
        }
        for rows in [
            "\n:stopped_early\nif \"%size%\"==\"0\" echo It had not finished, and had written no record yet.\nif not \"%size%\"==\"0\" echo It had not finished. Its record, intuence-log.txt, says how far it came.\nexit /b\n",
            "\n:window_closed\necho(\necho There is no result, because the window closed before it came.\necho If you closed it to leave, nothing is wrong.\necho Ctrl, Alt and Delete can restart the simulated computer, and the window closes.\nif defined changed goto changed_rows\necho If you pressed them, please start it again.\nif \"%size%\"==\"0\" goto closed_unrecorded\necho Did it close by itself, had no new dot come for 2 minutes, or had its page\necho given way to small technical lines? Then please keep intuence-log.txt, which\necho says how far it came, and try again: each start is a new one.\necho If that happens again, please report it. START-HERE.txt says how.\nexit /b\n",
            "\n:closed_unrecorded\nif defined changed goto changed_rows\necho It had written no record yet. If it closed by itself, or had shown nothing\necho for 2 minutes, please start it again: each start is a new one.\necho If that happens again, please report it. START-HERE.txt says how.\nexit /b\n",
            "\n:stopped_after\necho(\necho The System finished its checks, and then it stopped by itself.\necho That is a fault, even if every check passed.\necho What it said last is at the end of its record, intuence-log.txt.\nif defined gaps echo   The end of the record is missing some lines.\nif defined changed goto changed_rows\necho Please keep that file and report it. START-HERE.txt says how.\nexit /b\n",
        ] {
            once(script, rows)?;
        }
        Ok(())
    }

    #[test]
    fn the_windows_file_says_that_nothing_is_wrong_only_where_the_record_has_no_reason() {
        let window = "if \"%window%\"==\"yes\" goto window_closed\n";
        holds_and_catches(
            nothing_is_wrong_only_without_a_reason,
            &[
                (
                    "the window before the reasons",
                    planted(window, "").replacen("\n:early\n", &format!("\n:early\n{window}"), 1),
                ),
                (
                    "the calm row in another ending",
                    planted(
                        "\n:no_record\n",
                        "\n:no_record\necho If you closed it to leave, nothing is wrong.\n",
                    ),
                ),
                (
                    "the calm row under a result that asks for a report",
                    planted("\nif not \"%status%\"==\"0\" exit /b\n", "\n"),
                ),
                (
                    "a new start asked for under such a result",
                    planted("\nif not \"%status%\"==\"0\" goto where_it_is\n", "\n"),
                ),
                (
                    "a stop that hides that lines are missing",
                    planted(
                        "\nif defined gaps echo   The end of the record is missing some lines.\n",
                        "\n",
                    ),
                ),
                (
                    "a result although the system stopped after it",
                    planted("if defined after goto early\n", ""),
                ),
                (
                    "a stop after the checks taken for one before them",
                    planted("if defined after goto stopped_after\n", ""),
                ),
                (
                    "a record that is empty, said to be there",
                    planted(
                        "\nif not \"%size%\"==\"0\" echo It had not finished. Its",
                        "\necho It had not finished. Its",
                    ),
                ),
            ],
        );
    }

    /// Every row on what became of the program that a person types into, on lines that the record lacks, on where the window
    /// can be, and on keys that come too early, in the HCI Architect's words (TASKS item 444). Both start files have each,
    /// letter for letter. The two rows for whoever left while the program ran are apart, in [`LEFT_ROWS`].
    const TYPING_ROWS: [&str; 25] = [
        "If you do not see it, it may be behind other windows or on another desktop.",
        "  The typing program FAILED: it did not start.",
        "  The typing program FAILED: an error ended it.",
        "  The typing program was still running when the window closed.",
        "  The typing program had not started yet.",
        "  The system could not show that the typing program's memory was free again.",
        "  The typing program's memory could not be counted in time.",
        "  The end of the record is missing some lines.",
        "That is the simulated computer's memory, and not yours.",
        "One of them may have said that the typing program failed.",
        "The full record is in intuence-log.txt, in this folder.",
        "The record is in intuence-log.txt, in this folder.",
        "Some of its lines were lost, but the result above is still right.",
        "Some of its lines were lost.",
        "Please keep intuence-log.txt, in this folder, and report it.",
        "Your computer may only have been busy. Please close other programs and start",
        "it again: each start is a new one.",
        "If you left at that moment, nothing is wrong.",
        "Please start it again: each start is a new one.",
        "If this happens twice, please keep intuence-log.txt and report it.",
        "START-HERE.txt says how.",
        "It is running in its own window. To leave, close that window.",
        "What it said last is at the end of its record, intuence-log.txt.",
        "Press no key in it until the typing program comes.",
        "If settings or a list to choose from appear, close that window and start again.",
    ];

    /// The two rows for whoever left while the program ran: `start.sh`'s, and then `start.cmd`'s. `start.sh` knows of
    /// Control+C and does not say them then. `start.cmd` cannot tell it from a window that was closed, so its rows name both.
    const LEFT_ROWS: [[&str; 2]; 2] = [
        [
            "If you closed the window to leave, nothing is wrong. If it closed by itself,",
            "or the program had stopped answering, please report it.",
        ],
        [
            "If you closed the window or pressed Ctrl+C to leave, nothing is wrong.",
            "If it closed by itself, or the program had stopped answering, please report it.",
        ],
    ];

    #[test]
    fn both_start_files_have_the_same_rows_on_the_typing_program() {
        let script = text("start.sh");
        let batch = windows();
        for row in TYPING_ROWS {
            assert!(row.len() <= 79, "{row}");
            assert!(script.contains(&format!("\"{row}\"")), "start.sh: {row}");
            assert!(batch.contains(&format!("echo {row}\n")), "start.cmd: {row}");
        }
        // The two that differ: each file has its own, and not the other's. Whole rows, since one is a part of another.
        let [for_sh, for_cmd] = LEFT_ROWS;
        for row in for_sh.into_iter().chain(for_cmd) {
            assert!(row.len() <= 79, "{row}");
            let in_sh = script.contains(&format!("\"{row}\""));
            assert_eq!(in_sh, for_sh.contains(&row), "start.sh: {row}");
            let in_cmd = batch.contains(&format!("echo {row}\n"));
            assert_eq!(in_cmd, for_cmd.contains(&row), "start.cmd: {row}");
        }
        // And `start.cmd` says nothing else there.
        let rows = segment(&batch, "\n:kept\n", "\n:early\n").unwrap();
        let mut said = 0;
        for line in code_of(rows).lines() {
            let Some((_, row)) = line.split_once("echo ") else {
                continue;
            };
            let known = TYPING_ROWS.contains(&row) || for_cmd.contains(&row);
            assert!(known, "{line}");
            said += 1;
        }
        assert_eq!(said, 25);
        // The window's other three rows stand right under its first one, in this order, and only there.
        let four = [21, 0, 23, 24].map(|row| TYPING_ROWS[row]);
        let together = format!("\necho {}\n", four.join("\necho "));
        assert_eq!(batch.matches(&together).count(), 1);
        for row in four {
            assert_eq!(batch.matches(row).count(), 1, "{row}");
        }
        // The rows behind them name keys too, and each says when: the size can wait, and a pointer that is caught can't.
        let size = [
            "To make it larger or smaller, wait for the typing program. Then press Ctrl, Alt",
            "and the plus or the minus key together.",
        ];
        for row in size {
            assert!(row.len() <= 79, "{row}");
            assert!(script.contains(&format!("\"{row}\"")), "start.sh: {row}");
            let of_gtk = format!("\nif \"%display%\"==\"gtk\" echo {row}\n");
            assert!(batch.contains(&of_gtk), "start.cmd: {row}");
        }
        let pointer = "If not, press Ctrl, Alt and G together, at any time.";
        assert!(batch.contains(&format!("\necho {pointer}\n")));
        assert!(script.contains(&format!(
            "\"{}\"",
            pointer.replace("Ctrl, Alt and G", "$keys")
        )));
        // The page for testers says the one on keys in the same words, broken where its lines end. What to do with a page
        // of the firmware's it says with the cause, and for a window that fills the screen too, so in words of its own.
        let page = in_one_line(include_str!("START-HERE.txt"));
        for words in [
            TYPING_ROWS[23].trim_end_matches('.'),
            "If settings or a list to choose from appear, a key came too early. Close the window then, or leave the \
             full screen as above, and start again: nothing is lost.",
        ] {
            assert_eq!(page.matches(words).count(), 1, "START-HERE.txt: {words}");
        }
    }

    /// A text with one space for each of its line ends and indents.
    fn in_one_line(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// TASKS item 425: whoever presses a Delete key that takes nothing away reads that it is no fault before the page for
    /// testers asks for a report of keys that do nothing. And it says how to bring the window on a Mac right where it speaks
    /// of a window that isn't seen.
    #[test]
    fn the_page_speaks_of_a_delete_key_before_it_asks_for_a_report() {
        let page = text("START-HERE.txt");
        for rows in [
            "\n  Then start again: the next start is a new try.\n  If a Delete key does nothing, that is no fault. To take a letter away, use\n  the key at the end of the row of digits. It may say Backspace or Delete.\n  If your keys do nothing in the typing program, ",
            " or on another desktop.\n     On a Mac, click its icon in the Dock.\n     To see it fill a Mac's screen, ",
        ] {
            assert_eq!(page.matches(rows).count(), 1, "{rows}");
        }
    }

    /// TASKS items 425 and 444: no text in the package tells a person to press Esc once at a page of the firmware's. One
    /// firmware's list goes on by that, and another one's setup page does not: the system never came (2027-01-01). What is
    /// right on both is to close the window and to start again, and that is what each text says.
    #[test]
    fn no_text_tells_of_one_esc_at_a_page_of_the_firmware_s() {
        for name in ["start.sh", "start.cmd", "START-HERE.txt"] {
            let said = in_one_line(&text(name)).to_lowercase();
            for words in ["press esc once", "blue list", "boot devices"] {
                assert!(!said.contains(words), "{name}: {words}");
            }
            assert!(
                said.contains("if settings or a list to choose from appear, "),
                "{name}"
            );
        }
    }

    /// TASKS item 444, `start.cmd`'s side (ADR-0021's Amendment 2, P5): what became of the program that a person types into,
    /// and which lines the record lacks. It is asked for by the numbers of the record's lines alone, from behind the checks'
    /// last one, and only in a start with a window. No text of the record's is kept, so none can reach a row (SF-48). That
    /// a real `cmd.exe` says what it has to is for `cargo xtask package-test` on Windows, by made-up records.
    fn the_typing_program_is_told_of_by_its_lines_numbers(script: &str) -> Result<(), String> {
        let search = |flags: &str, texts: &str| {
            format!("('^\"\"%system%\\findstr.exe\" {flags} {texts} intuence-log.txt^\"') do ")
        };
        let lost = findstr_words(EXAMPLE_LOST);
        let lost = format!(
            "\nset /a until=at >nul\nset \"lost=\"\nset \"gaps=\"\nfor /f \"delims=:\" %%a in {}if %%a lss %until% (set \"lost=yes\") else set \"gaps=yes\"\nif \"%window%\"==\"no\" set \"gaps=\"\nif defined after goto early\n",
            search("/n /b /l", &lost)
        );
        once(&code_of(script), &lost)?;

        let line = |rest: &str| format!("{}{rest}", EXAMPLE_PROGRAM.begins);
        let on = |rest: &str| search("/n /b /l", &format!("/c:\"{}\"", line(rest)));
        // One line of the record that has to be a certain one, and the whole of what is asked for.
        let whole = |rest: &str, number: &str, then: &str| {
            format!(
                "for /f \"tokens=1* delims=:\" %%a in {}if \"%%a\"==\"%{number}%\" if \"%%b\"==\"{}\" set \"{then}\"\n",
                on(rest),
                line(rest)
            )
        };
        let expected = [
            ":kept\nset \"asks=\"\nif \"%window%\"==\"no\" goto where_it_is\nif not defined result goto ends_missing\nset \"reason=\"\nset \"about=\"\n".to_owned(),
            format!(
                "for /f \"delims=:\" %%a in {}if %%a lss %until% (set \"reason=yes\") else set \"about=yes\"\n",
                on("")
            ),
            "set \"ending=\"\nset \"memory=\"\n".to_owned(),
            format!(
                "for /f \"tokens=1* delims=:\" %%a in {}if %%a gtr %until% if not \"%%b\"==\"{}\" if not defined ending (set /a ending=%%a >nul) else if not defined memory set /a memory=%%a >nul\n",
                on(""),
                line(EXAMPLE_PROGRAM.started)
            ),
            "set \"became=\"\n".to_owned(),
            whole(EXAMPLE_PROGRAM.did_not_start, "ending", "became=did_not_start"),
            format!(
                "for /f \"delims=:\" %%a in {}if \"%%a\"==\"%ending%\" set \"became=by_a_fault\"\n",
                on(EXAMPLE_PROGRAM.by_a_fault)
            ),
            "if defined about if not defined ending set \"became=running\"\nif not defined about if not defined reason if not defined gaps set \"became=not_yet\"\nset \"freed=\"\n".to_owned(),
            whole(EXAMPLE_PROGRAM.not_accounted_for, "memory", "freed=memory"),
            whole(EXAMPLE_PROGRAM.not_in_time, "memory", "freed=busy"),
            r#"if "%became%"=="did_not_start" echo   The typing program FAILED: it did not start.
if "%became%"=="did_not_start" set "asks=report"
if "%became%"=="by_a_fault" echo   The typing program FAILED: an error ended it.
if "%became%"=="by_a_fault" set "asks=report"
if "%became%"=="running" echo   The typing program was still running when the window closed.
if "%became%"=="running" set "asks=running"
if "%became%"=="not_yet" echo   The typing program had not started yet.
if "%became%"=="not_yet" set "asks=begin"
if not defined freed goto ends_missing
if "%freed%"=="memory" echo   The system could not show that the typing program's memory was free again.
if "%freed%"=="busy" echo   The typing program's memory could not be counted in time.
if defined asks (set "asks=report") else set "asks=%freed%"
:ends_missing
if not defined gaps goto what_it_asks
echo   The end of the record is missing some lines.
if "%asks%"=="running" set "asks="
if not defined asks if "%status%"=="0" set "asks=gaps"
if not "%asks%"=="gaps" set "asks=report"
:what_it_asks
if defined asks echo(
if "%asks%"=="memory" echo That is the simulated computer's memory, and not yours.
if "%asks%"=="gaps" echo One of them may have said that the typing program failed.
for %%k in (report memory gaps) do if "%asks%"=="%%k" goto report_it
if not "%status%"=="0" goto where_it_is
if "%asks%"=="busy" goto busy_computer
if "%asks%"=="begin" goto begin_again
:where_it_is
if defined lost goto some_lost
echo The full record is in intuence-log.txt, in this folder.
goto if_you_closed
:some_lost
echo The record is in intuence-log.txt, in this folder.
if defined result echo Some of its lines were lost, but the result above is still right.
if not defined result echo Some of its lines were lost.
:if_you_closed
"#
            .to_owned(),
        ]
        .concat();
        let rows = code_of(segment(script, ":kept\n", "\n:early\n")?);
        if rows.starts_with(&expected) {
            return Ok(());
        }
        let differs = rows
            .lines()
            .zip(expected.lines())
            .find(|(is, must)| is != must);
        Err(format!("the first line that is another: {differs:?}"))
    }

    /// The faults here are those of `start.sh`'s own turn, by the same numbers, as far as this file can have them. Each names
    /// the record that shows it to a person, and that record is one of `cargo xtask package-test`'s on Windows.
    #[test]
    fn the_windows_file_tells_what_became_of_the_typing_program() {
        let any = |from: &str, to: &str| windows().replace(from, to);
        holds_and_catches(
            the_typing_program_is_told_of_by_its_lines_numbers,
            &[
                (
                    "1, the rows without a window: it did not start, with --headless",
                    planted("\nif \"%window%\"==\"no\" goto where_it_is\n", "\n"),
                ),
                (
                    "3, the reason before the last line not asked for: its check did not pass",
                    planted(" if not defined reason", ""),
                ),
                (
                    "4, its start taken for its end: started, an error, memory free",
                    planted(
                        " if not \"%%b\"==\"intuence-kernel: alpha: typing program: started\"",
                        "",
                    ),
                ),
                (
                    "5, only some kinds an error: ended by a fault: something new",
                    planted(
                        "typing program: ended by a fault: \"",
                        "typing program: ended by a fault: an error\"",
                    ),
                ),
                (
                    "6, each row its own block: an error, and memory not accounted for",
                    planted(
                        "if defined asks (set \"asks=report\") else set \"asks=%freed%\"",
                        "set \"asks=%freed%\"",
                    ),
                ),
                (
                    "8, the rows without a result: no result, and it did not start",
                    planted("\nif not defined result goto ends_missing\n", "\n"),
                ),
                (
                    "10, the record always full: a notice before the last line",
                    planted("\nif defined lost goto some_lost\n", "\n"),
                ),
                (
                    "11, a missing result called right: the same, without a result",
                    planted("\nif defined result echo Some of", "\necho Some of"),
                ),
                (
                    "12, nobody looks behind the last line: the three good lines, then a notice",
                    planted(" else set \"gaps=yes\"", ""),
                ),
                (
                    "13, one of them, beside a row that asks: an error, then a notice",
                    planted(
                        "if not \"%asks%\"==\"gaps\" set \"asks=report\"",
                        "set \"asks=gaps\"",
                    ),
                ),
                (
                    "14, not started yet, beside a notice: a notice alone",
                    planted(" if not defined gaps set \"became=", " set \"became="),
                ),
                (
                    "16, a notice anywhere in a line: a: before it",
                    planted(
                        " /n /b /l /i /c:\"intuence-kernel: console",
                        " /n /l /i /c:\"intuence-kernel: console",
                    ),
                ),
                (
                    "17, the program's words anywhere in a line: a: before an error",
                    any(
                        " /n /b /l /c:\"intuence-kernel: alpha: typing",
                        " /n /l /c:\"intuence-kernel: alpha: typing",
                    ),
                ),
                (
                    "20, a notice beside a stop without a window: a notice, a panic, --headless",
                    planted("\nif \"%window%\"==\"no\" set \"gaps=\"\n", "\n"),
                ),
                (
                    "23, the words of any line of the program's: an error's before the last line",
                    planted(
                        "if \"%%a\"==\"%ending%\" set \"became=by_a_fault\"",
                        "set \"became=by_a_fault\"",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 385: `start.cmd` has the 95 printable characters of ASCII in one variable, set before either half of a
    /// start without a window goes its way, where delayed expansion is off. As `cmd.exe` reads that line, `%%` is one `%`,
    /// and `set` takes what lies between its first quotation mark and its last: each of the 95 once, the quotation mark
    /// last. `:printable` compares a character with each of them.
    #[test]
    fn the_windows_file_has_the_printable_characters_in_one_variable() {
        let script = windows();
        let lines: Vec<&str> = script
            .lines()
            .filter(|line| line.starts_with("set \"printable="))
            .collect();
        assert_eq!(lines.len(), 1, "{lines:#?}");
        let read = lines[0].replace("%%", "%");
        let value = read
            .strip_prefix("set \"printable=")
            .and_then(|value| value.strip_suffix('"'))
            .expect("its form");
        let printable: String = (b' '..=b'~')
            .map(char::from)
            .filter(|c| *c != '"')
            .chain(['"'])
            .collect();
        assert_eq!(value, printable);
        assert_eq!(value.chars().count(), 95);
        let set = script.find("set \"printable=").expect("its line");
        assert!(
            set < script
                .find("if \"%~1\"==\"--the-machine\"")
                .expect("the halves")
        );
        assert!(script[..set].contains("setlocal EnableExtensions DisableDelayedExpansion\n"));
        assert!(!script[..set].contains("EnableDelayedExpansion\n"));
        assert!(script.contains(
            "(for /l %%j in (0,1,94) do if \"!char!\"==\"!printable:~%%j,1!\" set \"like=!char!\")"
        ));
    }

    /// TASKS items 385 and 392, R4: every value of the record's that `start.cmd` says on a row has been through
    /// `:printable`, or through `:digits` for a figure, in the same part of the file, before it is said. An `echo` into a
    /// file of `run` is no row.
    fn every_said_value_is_filtered(script: &str) -> Result<(), String> {
        let lines: Vec<&str> = script.lines().map(str::trim_start).collect();
        for (at, line) in lines.iter().enumerate() {
            if line.to_lowercase().starts_with("rem ")
                || !line.contains("echo")
                || line.contains(">run\\")
            {
                continue;
            }
            let part_begins = lines[..at]
                .iter()
                .rposition(|before| before.starts_with(':'))
                .unwrap_or(0);
            for inside in line.split('!').skip(1).step_by(2) {
                let name: String = inside
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                let filtered = lines[part_begins..at].iter().any(|before| {
                    before.starts_with(&format!("call :printable {name} "))
                        || before.strip_prefix("call :digits ") == Some(name.as_str())
                });
                if !filtered {
                    return Err(format!("{}: {line}: {name} is said unfiltered", at + 1));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn every_value_of_the_record_s_is_said_in_printable_characters() {
        holds_and_catches(
            every_said_value_is_filtered,
            &[
                (
                    "a check's names",
                    planted("call :printable checks 8191\n", ""),
                ),
                (
                    "a stop's row",
                    planted(
                        "call :printable said 76\nif defined said",
                        "if defined said",
                    ),
                ),
                ("a figure", planted("call :digits need\n", "")),
            ],
        );
    }

    /// The marks of the three parts of `--its-end`'s end of a QEMU that did not quit (TASKS item 399; role 16's B1 and
    /// R1–R3): the check of the number file, the number taken from it, and the end.
    const CHECKED: &str = "rem The number's check (TASKS item 399).\n";
    const TAKEN: &str = "rem The number, taken (TASKS item 399).\n";
    const ENDED: &str = "rem The number, ended (TASKS item 399).\n";

    /// The one line that ends a QEMU.
    const TASKKILL: &str = "\"%system%\\taskkill.exe\" /f /fi \"PID eq !pid!\" /fi \"IMAGENAME eq qemu-system-x86_64.exe\" >nul 2>nul\n";

    /// The number file's check, as it must be, without its comments (role 16's segment A, `csa-t399-qe3-segment-a-
    /// contingency-2026-12-20.md`, 29618ede…, adopted): this start's own file, `taskkill` there, and A1, the file there
    /// and of 1 to 12 bytes by the size the file system gives, before anything reads it. No `findstr` reads it, since
    /// a check of its line's end would refuse either an LF or a CR LF. Each refusal leaves its reason in `run\refused`.
    const NUMBER_CHECK: &str = concat!(
        "if not defined may_end (echo QE1: a file of an earlier start was there)>run\\refused& goto end_none\n",
        "if exist run\\status exit /b\n",
        "if not exist \"%system%\\taskkill.exe\" (echo QE4: the system has no program to end QEMU with)>run\\refused& goto end_none\n",
        "if not exist run\\qemu.pid (echo A1: there is no number file)>run\\refused& goto end_none\n",
        "set \"sized=\"\n",
        "for %%f in (\"run\\qemu.pid\") do if not \"%%~zf\"==\"\" if %%~zf geq 1 if %%~zf leq 12 set \"sized=yes\"\n",
        "if not defined sized (echo A1: the number file is not of 1 to 12 bytes)>run\\refused& goto end_none\n",
    );

    /// The number taken, as it must be, without its comments: A2, into a `pid` and a `more` made empty first (R1), each
    /// line with something in it read as data, with delayed expansion off and neither `eol` nor `delims`; then, in a
    /// block nested in that one (R2), A3, one line, digits alone, 1 to 10 of them, no 0 first; and A4, the file's size
    /// from the number's length to two more, by no arithmetic.
    const NUMBER_TAKEN: &str = concat!(
        "setlocal DisableDelayedExpansion\n",
        "set \"pid=\"\n",
        "set \"more=\"\n",
        "for /f usebackq^ delims^=^ eol^= %%p in (\"run\\qemu.pid\") do if not defined pid (set \"pid=%%p\") else set \"more=yes\"\n",
        "setlocal EnableDelayedExpansion\n",
        "if not defined pid (echo A2: the number file has no line)>run\\refused& goto end_refused\n",
        "if defined more (echo A2: the number file has more than one line)>run\\refused& goto end_refused\n",
        "set \"rest=!pid!\"\n",
        "for %%d in (0 1 2 3 4 5 6 7 8 9) do if defined rest set \"rest=!rest:%%d=!\"\n",
        "if defined rest (echo A3: the number is not digits alone)>run\\refused& goto end_refused\n",
        "if not \"!pid:~10!\"==\"\" (echo A3: the number has more than 10 digits)>run\\refused& goto end_refused\n",
        "if \"!pid:~0,1!\"==\"0\" (echo A3: the number begins with 0)>run\\refused& goto end_refused\n",
        "set \"padded=!pid!###\"\n",
        "for %%f in (\"run\\qemu.pid\") do if not \"!pid:~%%~zf!\"==\"\" (echo A4: the file is shorter than the number)>run\\refused& goto end_refused\n",
        "for %%f in (\"run\\qemu.pid\") do if \"!padded:~%%~zf!\"==\"\" (echo A4: the file has more than the number and its line's end)>run\\refused& goto end_refused\n",
    );

    /// The look whether the file of QEMU's errors that an earlier start left is gone (TASKS item 415).
    const SAID_NEW: &str =
        "set \"said_new=\"\nif not exist run\\qemu-said.txt set \"said_new=yes\"\n";

    /// `part` without its comments.
    fn code_of(part: &str) -> String {
        part.lines()
            .filter(|line| !line.starts_with("rem "))
            .map(|line| format!("{line}\n"))
            .collect()
    }

    /// TASKS item 399, QE1 (`csa-t399-conditions-2026-12-20.md`, a746334a…): the number file, and every flag of an end
    /// of QEMU, is removed before QEMU starts and after a second start is refused; and the other half may end a QEMU
    /// only where none of them is left. The file of QEMU's errors is removed with them, and a variable of its own says
    /// whether it was gone, so that `may_end` stays as it was (TASKS item 415; the Chief Security Architect's point 1,
    /// 2026-12-23).
    fn removed_before_qemu_starts(script: &str) -> Result<(), String> {
        let at = |piece: &str| {
            script
                .find(piece)
                .ok_or_else(|| format!("there is no {piece:?}"))
        };
        let refused = at("9>run\\process call :start")?;
        let removed = at("\ndel /f /q run\\test-disk.img ")?;
        let line = script[removed + 1..].lines().next().unwrap_or_default();
        for flag in [
            "asked",
            "asked-2",
            "watching",
            "qemu.pid",
            "refused",
            "ended",
            "made-quit",
            "ended-nothing",
            "qemu-said.txt",
        ] {
            if !line.contains(&format!(" run\\{flag} ")) {
                return Err(format!("run\\{flag} is not removed before QEMU starts"));
            }
        }
        let may = at(
            "\nset \"may_end=\"\nif not exist run\\qemu.pid if not exist run\\ended if not exist run\\made-quit if not exist run\\ended-nothing set \"may_end=yes\"\n",
        )?;
        let said = at(&format!("\n{SAID_NEW}"))?;
        let pipeline = at("\n.\\start.cmd --its-end %hold%| .\\start.cmd --the-machine\n")?;
        if !(refused < removed && removed < may && may < said && said < pipeline) {
            return Err(
                "the refusal, the removal, its looks and QEMU's start are out of order".into(),
            );
        }
        for name in ["may_end=yes", "said_new=yes"] {
            if script.matches(name).count() != 1 {
                return Err(format!("{name} is set elsewhere too"));
            }
        }
        Ok(())
    }

    #[test]
    fn the_number_file_is_removed_before_qemu_starts() {
        holds_and_catches(
            removed_before_qemu_starts,
            &[
                (
                    "a removal after QEMU's start",
                    planted(" run\\qemu.pid run\\refused", " run\\refused").replacen(
                        ".\\start.cmd --the-machine\n",
                        ".\\start.cmd --the-machine\ndel /f /q run\\qemu.pid 2>nul\n",
                        1,
                    ),
                ),
                (
                    "may_end whatever is left",
                    planted(
                        "if not exist run\\qemu.pid if not exist run\\ended if not exist run\\made-quit if not exist run\\ended-nothing set \"may_end=yes\"\n",
                        "set \"may_end=yes\"\n",
                    ),
                ),
                (
                    "an earlier start's file of errors that is left there",
                    planted(" run\\qemu-said.txt 2>nul\n", " 2>nul\n"),
                ),
                (
                    "said_new whatever is left",
                    planted(
                        "if not exist run\\qemu-said.txt set \"said_new=yes\"\n",
                        "set \"said_new=yes\"\n",
                    ),
                ),
                (
                    "the look before the removal",
                    planted(SAID_NEW, "").replacen(
                        "\ndel /f /q run\\test-disk.img ",
                        &format!("\n{SAID_NEW}del /f /q run\\test-disk.img "),
                        1,
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, QE2: no folder that QEMU gives the guest holds `run`, where the number file is: no shared folder
    /// at all, and every `fat:` drive is `boot`.
    fn guest_folders(script: &str) -> Result<(), String> {
        let code = script.lines().filter(|line| {
            let line = line.trim_start();
            !line.starts_with("rem ") && !line.starts_with('#')
        });
        for line in code {
            if let Some(word) = ["-virtfs", "-fsdev", "smb="]
                .iter()
                .find(|word| line.contains(*word))
            {
                return Err(format!("{word}: {line}"));
            }
            for (at, _) in line.match_indices("fat:") {
                let folder = &line[at + "fat:".len()..];
                if !folder
                    .strip_prefix("rw:")
                    .unwrap_or(folder)
                    .starts_with("boot")
                {
                    return Err(format!("a folder other than boot: {line}"));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn no_guest_folder_holds_run() {
        assert_eq!(guest_folders(&text("start.sh")), Ok(()));
        holds_and_catches(
            guest_folders,
            &[(
                "run as a folder of the guest's",
                planted("file=fat:boot", "file=fat:rw:run"),
            )],
        );
    }

    /// TASKS item 399, QE3 and R1 (`csa-t399-qe3-qe7-answers-2026-12-20.md`, f13545bb…, and role 16's segment A,
    /// 29618ede…): the number file is bounded by its size, then read as data into a `pid` made empty first, and checked
    /// as the variable it is. Neither part has `findstr`, a line-end match, `set /a`, a `for /f` over a command, or the
    /// number expanded with `%`.
    fn checked_then_taken(script: &str) -> Result<(), String> {
        let check = code_of(segment(script, CHECKED, TAKEN)?);
        if check != NUMBER_CHECK {
            return Err(format!("the check is not as it must be:\n{check}"));
        }
        let take = code_of(segment(script, TAKEN, ENDED)?);
        if take != NUMBER_TAKEN {
            return Err(format!("the take is not as it must be:\n{take}"));
        }
        for part in [&check, &take] {
            if let Some(word) = ["findstr", " /x", " /e", "$", "set /a", " in ('", "%pid"]
                .iter()
                .find(|word| part.contains(*word))
            {
                return Err(format!("the number's check has {word:?}"));
            }
        }
        if script.contains("%pid") {
            return Err("the number is expanded with %".into());
        }
        Ok(())
    }

    #[test]
    fn the_number_is_checked_then_taken_as_data() {
        holds_and_catches(
            checked_then_taken,
            &[
                (
                    "a findstr in the check",
                    planted(
                        "if not defined sized (echo",
                        "\"%system%\\findstr.exe\" /r /x /c:\"[123456789][0123456789]*\" run\\qemu.pid >nul 2>nul || goto end_none\nif not defined sized (echo",
                    ),
                ),
                ("the number by %", planted("PID eq !pid!", "PID eq %pid%")),
                (
                    "a pid as it came",
                    planted("set \"pid=\"\nset \"more=\"\n", "set \"more=\"\n"),
                ),
                (
                    "a line hidden behind a semicolon",
                    planted(
                        "for /f usebackq^ delims^=^ eol^= %%p",
                        "for /f \"usebackq delims=\" %%p",
                    ),
                ),
                (
                    "no bound before the read",
                    planted(
                        "for %%f in (\"run\\qemu.pid\") do if not \"%%~zf\"==\"\" if %%~zf geq 1 if %%~zf leq 12 set \"sized=yes\"\n",
                        "",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, R2: the number reaches `taskkill` through no `%`: no `%pid` in the file, no `set "pid=` after an
    /// `endlocal &`, and no `endlocal` at all from its take to its end.
    fn never_through_percent(script: &str) -> Result<(), String> {
        if script.contains("%pid") || script.contains("& set \"pid=") {
            return Err("the number goes through %".into());
        }
        if segment(script, TAKEN, ENDED)?.contains("endlocal") {
            return Err("an endlocal between the number's take and its use".into());
        }
        Ok(())
    }

    #[test]
    fn the_number_never_passes_through_percent() {
        holds_and_catches(
            never_through_percent,
            &[
                (
                    "endlocal & set",
                    planted(
                        "setlocal EnableDelayedExpansion\nif not defined pid",
                        "endlocal & set \"pid=%pid%\"\nsetlocal EnableDelayedExpansion\nif not defined pid",
                    ),
                ),
                (
                    "% in taskkill's line",
                    planted("PID eq !pid!", "PID eq %pid%"),
                ),
            ],
        );
    }

    /// TASKS item 399, R3, now role 16's A3 and A4 (29618ede…): the number taken is checked as the variable it is,
    /// between its take and its end: one line; a copy with its digits taken out must be empty; 1 to 10 characters, and
    /// no 0 first; and the file's size from the number's length to two more. No `set /a` is ever on it, since that reads
    /// its text as an expression.
    fn checked_again(script: &str) -> Result<(), String> {
        let take = segment(script, TAKEN, ENDED)?;
        let mut rest = take
            .split_once(" else set \"more=yes\"\n")
            .ok_or("there is no take")?
            .1;
        for line in [
            "if not defined pid (echo A2: ",
            "if defined more (echo A2: ",
            "set \"rest=!pid!\"\n",
            "for %%d in (0 1 2 3 4 5 6 7 8 9) do if defined rest set \"rest=!rest:%%d=!\"\n",
            "if defined rest (echo A3: ",
            "if not \"!pid:~10!\"==\"\" (echo A3: ",
            "if \"!pid:~0,1!\"==\"0\" (echo A3: ",
            "set \"padded=!pid!###\"\n",
            "for %%f in (\"run\\qemu.pid\") do if not \"!pid:~%%~zf!\"==\"\" (echo A4: ",
            "for %%f in (\"run\\qemu.pid\") do if \"!padded:~%%~zf!\"==\"\" (echo A4: ",
        ] {
            rest = rest
                .split_once(line)
                .ok_or_else(|| format!("there is no {line:?} after the take"))?
                .1;
        }
        if let Some(line) = script
            .lines()
            .find(|line| line.contains("set /a") && line.contains("pid"))
        {
            return Err(format!("set /a on the number: {line}"));
        }
        Ok(())
    }

    #[test]
    fn the_taken_number_is_checked_again() {
        holds_and_catches(
            checked_again,
            &[
                (
                    "set /a on pid",
                    planted(
                        "setlocal EnableDelayedExpansion\nif not defined pid",
                        "set /a pid=pid+0 >nul\nsetlocal EnableDelayedExpansion\nif not defined pid",
                    ),
                ),
                (
                    "no strip of its digits",
                    planted(
                        "for %%d in (0 1 2 3 4 5 6 7 8 9) do if defined rest set \"rest=!rest:%%d=!\"\n",
                        "",
                    ),
                ),
                (
                    "no bound of the file by the number",
                    planted(
                        "for %%f in (\"run\\qemu.pid\") do if \"!padded:~",
                        "rem if \"!padded:~",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399: the check leaves only by `goto end_none`, or where QEMU has written its status meanwhile; the take
    /// only by `goto end_refused`, or on into the end.
    fn named_exits(script: &str) -> Result<(), String> {
        for line in segment(script, CHECKED, TAKEN)?.lines() {
            let goes = line.contains("goto ") && !line.ends_with(" goto end_none");
            let exits = line.contains("exit") && line != "if exist run\\status exit /b";
            if goes || exits {
                return Err(format!("the check leaves by {line}"));
            }
        }
        for line in segment(script, TAKEN, ENDED)?.lines() {
            let goes = line.contains("goto ") && !line.ends_with(" goto end_refused");
            if goes || line.contains("exit") {
                return Err(format!("the take leaves by {line}"));
            }
        }
        Ok(())
    }

    #[test]
    fn the_take_leaves_only_by_its_named_exits() {
        holds_and_catches(
            named_exits,
            &[
                (
                    "a goto out of the take",
                    planted(
                        "not digits alone)>run\\refused& goto end_refused\n",
                        "not digits alone)>run\\refused& goto end_made\n",
                    ),
                ),
                (
                    "an exit from the take",
                    planted("set \"rest=!pid!\"\n", "set \"rest=!pid!\"\nexit /b\n"),
                ),
                (
                    "a goto out of the check",
                    planted(
                        "earlier start was there)>run\\refused& goto end_none\n",
                        "earlier start was there)>run\\refused& goto end_made\n",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, QE4: `taskkill` runs from the system's own folder, which the file sets itself before either half
    /// goes its way, and ends one process, by its number and QEMU's image name, with `/f`; never by `/im` or `/t`.
    fn taskkill_by_number(script: &str) -> Result<(), String> {
        let lines: Vec<&str> = script
            .lines()
            .filter(|line| {
                !line.trim_start().starts_with("rem ") && line.to_lowercase().contains("taskkill")
            })
            .collect();
        let expected = [
            "if not exist \"%system%\\taskkill.exe\" (echo QE4: the system has no program to end QEMU with)>run\\refused& goto end_none",
            TASKKILL.trim_end(),
        ];
        if lines != expected {
            return Err(format!("taskkill's lines: {lines:#?}"));
        }
        let set = script
            .find("\nset \"system=%SystemRoot%\\System32\"\n")
            .ok_or("system is not set")?;
        let halves = script
            .find("if \"%~1\"==\"--the-machine\"")
            .ok_or("there are no halves")?;
        if script.matches("set \"system=").count() != 1 || set > halves {
            return Err("system is set elsewhere, or after the halves go their ways".into());
        }
        Ok(())
    }

    #[test]
    fn taskkill_runs_by_its_full_path_and_number_only() {
        holds_and_catches(
            taskkill_by_number,
            &[
                (
                    "/im",
                    planted(
                        "/fi \"IMAGENAME eq qemu-system-x86_64.exe\"",
                        "/im qemu-system-x86_64.exe",
                    ),
                ),
                (
                    "/t",
                    planted("taskkill.exe\" /f /fi", "taskkill.exe\" /f /t /fi"),
                ),
                (
                    "a bare taskkill",
                    planted("\"%system%\\taskkill.exe\" /f", "taskkill /f"),
                ),
                (
                    "a folder from the environment",
                    planted(
                        "\"%system%\\taskkill.exe\" /f",
                        "\"%windir%\\System32\\taskkill.exe\" /f",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, QE5: QEMU is ended on one path only: after it was told to quit, after the wait for its status, and
    /// after the check, whose first looks are for its status and for `taskkill`; `run\ended`, the attempt, is written
    /// right before.
    fn ended_after_asked_and_the_wait(script: &str) -> Result<(), String> {
        if script.matches(TASKKILL).count() != 1 {
            return Err("taskkill runs on more than one line".into());
        }
        let at = |piece: &str| {
            script
                .find(piece)
                .ok_or_else(|| format!("there is no {piece:?}"))
        };
        let asked = at(":asked\n(echo asked)>run\\%asked%\necho quit\n")?;
        let waited = at(&format!(
            "if %waited% lss {END_WAIT_SECONDS} goto end_wait\n{CHECKED}"
        ))?;
        let looked = at(
            "\nif not defined may_end (echo QE1: a file of an earlier start was there)>run\\refused& goto end_none\nif exist run\\status exit /b\n",
        )?;
        let attempt = at(&format!(
            "{ENDED}(echo !time! !pid!)>run\\ended\n{TASKKILL}"
        ))?;
        if !(asked < waited && waited < looked && looked < attempt) {
            return Err("QEMU is ended out of order".into());
        }
        Ok(())
    }

    #[test]
    fn qemu_is_ended_only_after_asked_and_the_wait() {
        holds_and_catches(
            ended_after_asked_and_the_wait,
            &[
                (
                    "taskkill where a start finished",
                    planted(":finished\n", &format!(":finished\n{TASKKILL}")),
                ),
                (
                    "run\\ended after taskkill",
                    planted(
                        &format!("(echo !time! !pid!)>run\\ended\n{TASKKILL}"),
                        &format!("{TASKKILL}(echo !time! !pid!)>run\\ended\n"),
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, B1 (f13545bb…): an attempt is not a success. `run\made-quit` is written only where QEMU's status
    /// has come within 10 seconds after `taskkill`, never on `taskkill`'s own exit code, and `run\ended-nothing` only
    /// where it has not, or where nothing was ended; each in one place, never both. The first row says the first.
    fn made_quit_only_when_seen(script: &str) -> Result<(), String> {
        let end = segment(script, ENDED, ":end_refused\n")?;
        let expected = format!(
            "{ENDED}(echo !time! !pid!)>run\\ended\n{TASKKILL}set \"waited=0\"\n:end_seen\nif exist run\\status goto end_made\n\"%system%\\ping.exe\" -n 2 127.0.0.1 >nul\nset /a waited+=1 >nul\nif !waited! lss 10 goto end_seen\n(echo C: QEMU wrote no status in the 10 seconds after it was ended)>run\\refused\nendlocal\nendlocal\ngoto end_none\n:end_made\n(echo !time! !pid!)>run\\made-quit\n>&2 echo QEMU did not quit when asked, so after {END_WAIT_SECONDS} seconds the start file made it quit.\nendlocal\nendlocal\nexit /b\n"
        );
        if end != expected {
            return Err(format!("the end is not as it must be:\n{end}"));
        }
        let nothing = ":end_refused\nendlocal\nendlocal\n:end_none\n(echo nothing)>run\\ended-nothing\n>&2 echo QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.\nexit /b\n";
        if !script.ends_with(nothing) {
            return Err("the start file's end is not as it must be".into());
        }
        for flag in [">run\\made-quit", ">run\\ended-nothing"] {
            if script.matches(flag).count() != 1 {
                return Err(format!("{flag} is written in more than one place"));
            }
        }
        Ok(())
    }

    #[test]
    fn made_quit_only_when_qemu_is_seen_to_have_gone() {
        holds_and_catches(
            made_quit_only_when_seen,
            &[
                (
                    "made-quit on taskkill's exit code",
                    planted(
                        TASKKILL,
                        &TASKKILL.replace(" 2>nul\n", " 2>nul && (echo x)>run\\made-quit\n"),
                    ),
                ),
                (
                    "both flags",
                    planted(
                        ":end_made\n",
                        ":end_made\n(echo nothing)>run\\ended-nothing\n",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, the late end (the HCI Architect's answer (a), 114f33c8…): "Stopped." is said in one place, first
    /// in `:early`, where the record has no last line. A start that could not end its QEMU, which only Ctrl+C then ends,
    /// is marked as interrupted and goes on as any other, with no jump of its own: a finished record is said whole,
    /// and an unfinished one never with the quiet ending's rows.
    fn stopped_only_early(script: &str) -> Result<(), String> {
        for piece in [
            "\nif defined may_end if exist run\\made-quit set \"ended=0\"\nif defined may_end if exist run\\ended-nothing set \"interrupted=yes\"\nif defined may_end if exist run\\ended-nothing set \"ended=0\"\n:ended\n",
            "\n:finished\n\"%system%\\findstr.exe\" /l /c:\"kernel: the end\" intuence-log.txt >nul 2>nul || goto early\n",
            "\nif defined interrupted echo(\nif defined interrupted echo Stopped.\n",
            "\nif not defined interrupted if exist run\\quiet goto quiet\n",
        ] {
            if !script.contains(piece) {
                return Err(format!("there is no {piece:?}"));
            }
        }
        let early = script.find("\n:early\n").ok_or("there is no :early")?;
        let stopped = script.find("echo Stopped.").ok_or("there is no Stopped.")?;
        if script.matches("echo Stopped.").count() != 1
            || script[early + 1..stopped]
                .lines()
                .skip(1)
                .any(|line| line.starts_with(':'))
        {
            return Err("Stopped. is said outside :early's first lines".into());
        }
        Ok(())
    }

    #[test]
    fn stopped_never_sits_above_a_result() {
        holds_and_catches(
            stopped_only_early,
            &[
                (
                    "ended-nothing's jump to :early",
                    planted(
                        "if defined may_end if exist run\\ended-nothing set \"ended=0\"\n",
                        "if defined may_end if exist run\\ended-nothing goto early\n",
                    ),
                ),
                (
                    "Stopped. above a result",
                    planted(":finished\n", ":finished\necho Stopped.\n"),
                ),
                (
                    "the quiet rows after Ctrl+C",
                    planted(
                        "if not defined interrupted if exist run\\quiet goto quiet",
                        "if exist run\\quiet goto quiet",
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399, the HCI Architect's check 2: a start whose QEMU the start file made quit is read by its record,
    /// and so never says "QEMU stopped with an error".
    fn made_quit_reads_the_record(script: &str) -> Result<(), String> {
        let at = |piece: &str| {
            script
                .find(piece)
                .ok_or_else(|| format!("there is no {piece:?}"))
        };
        let read = at("\nif defined may_end if exist run\\made-quit set \"ended=0\"\n")?;
        let error = at("\nif \"%ended%\"==\"0\" goto finished\necho(\n")?;
        let rows = at("\necho QEMU stopped with an error.")?;
        if read > error || error > rows {
            return Err("the flag is read after the error's rows".into());
        }
        Ok(())
    }

    #[test]
    fn a_start_whose_qemu_was_made_to_quit_says_no_error() {
        holds_and_catches(
            made_quit_reads_the_record,
            &[(
                "no ended=0 for made-quit",
                planted(
                    "if defined may_end if exist run\\made-quit set \"ended=0\"\n",
                    "",
                ),
            )],
        );
    }

    /// TASKS item 399, the HCI Architect's check 3: the wait and the row that says it take one figure.
    fn one_figure(template: &str) -> Result<(), String> {
        for piece in [
            "if %waited% lss @END_WAIT@ goto end_wait\n",
            "so after @END_WAIT@ seconds the start file made it quit.\n",
        ] {
            if !template.contains(piece) {
                return Err(format!("there is no {piece:?}"));
            }
        }
        Ok(())
    }

    #[test]
    fn the_wait_and_its_row_are_one_figure() {
        let template = include_str!("start.cmd");
        assert_eq!(one_figure(template), Ok(()));
        let copy = template.replacen("so after @END_WAIT@ seconds", "so after 15 seconds", 1);
        assert_ne!(copy, template);
        assert!(
            one_figure(&copy).is_err(),
            "the control missed a figure of its own"
        );
        let script = windows();
        assert!(script.contains(&format!(
            "if %waited% lss {END_WAIT_SECONDS} goto end_wait\n"
        )));
        assert!(script.contains(&format!(
            "so after {END_WAIT_SECONDS} seconds the start file made it quit.\n"
        )));
    }

    /// The two lines by which the half that watches the record leaves once QEMU has ended: its number file, once seen or
    /// long missed, is not there, and the file of its errors can be opened for writing again (TASKS items 400 and 415).
    const GONE: &str = "if defined begun if not exist run\\qemu.pid (2>nul (>>run\\qemu-said.txt set \"gone=yes\"))\nif defined gone exit /b\n";

    /// The wait's count.
    const COUNTED: &str = "set /a waited+=1 >nul\n";

    /// TASKS item 399, the HCI Architect's check 4: the wait looks for QEMU's status each second, so that a QEMU that
    /// Ctrl+C ended is never ended again, nor said to have been made to quit. After Ctrl+C no status comes before this
    /// half has ended, so each second it also looks for QEMU's own end, the last second included (TASKS item 415).
    fn looks_each_second(script: &str) -> Result<(), String> {
        let wait = format!(
            "set \"waited=0\"\n:end_wait\nif exist run\\status exit /b\n\"%system%\\ping.exe\" -n 2 127.0.0.1 >nul\n{COUNTED}{GONE}if %waited% lss {END_WAIT_SECONDS} goto end_wait\n"
        );
        if !script.contains(&wait) {
            return Err("the wait is not as it must be".into());
        }
        Ok(())
    }

    #[test]
    fn the_wait_looks_for_qemu_s_status_each_second() {
        let looked = format!("{COUNTED}{GONE}");
        let back = format!("if %waited% lss {END_WAIT_SECONDS} goto end_wait\n");
        holds_and_catches(
            looks_each_second,
            &[
                (
                    "a wait that does not look",
                    planted(":end_wait\nif exist run\\status exit /b\n", ":end_wait\n"),
                ),
                (
                    "a wait that does not look for QEMU's end",
                    planted(&looked, COUNTED),
                ),
                (
                    "a look for QEMU's end only after the last second",
                    planted(
                        &format!("{looked}{back}"),
                        &format!("{COUNTED}{back}{GONE}"),
                    ),
                ),
                (
                    "an end that QEMU's file of errors does not show",
                    planted(
                        &looked,
                        &looked.replace(
                            "(2>nul (>>run\\qemu-said.txt set \"gone=yes\"))",
                            "set \"gone=yes\"",
                        ),
                    ),
                ),
            ],
        );
    }

    /// TASKS item 399: the machine's half gives QEMU the file for its number; and the end's half, once it has said
    /// `quit`, writes only to files of `run`, to `nul` and to its error output, since its output is QEMU's monitor. The
    /// number file comes before `-monitor stdio -serial file:…`, which `package-test`'s `quiet_record` finds as one.
    fn quiet_after_quit(script: &str) -> Result<(), String> {
        let machine = "\"%qemu%\" %machine% -display none -pidfile run\\qemu.pid -monitor stdio -serial file:intuence-log.txt >nul 2>run\\qemu-said.txt\n";
        if !script.contains(machine) {
            return Err("QEMU is not given the number file".into());
        }
        let after = script
            .split_once("\necho quit\n")
            .ok_or("there is no quit")?
            .1;
        for line in after.lines().filter(|line| !line.starts_with("rem ")) {
            let says = line.starts_with('"') || line.contains("echo");
            let written =
                line.starts_with(">&2 echo ") || line.contains(">nul") || line.contains(">run\\");
            if says && !written {
                return Err(format!("it writes to QEMU's monitor: {line}"));
            }
        }
        Ok(())
    }

    #[test]
    fn the_end_s_half_writes_nothing_to_qemu_after_quit() {
        holds_and_catches(
            quiet_after_quit,
            &[
                (
                    "an echo to the monitor",
                    planted("\necho quit\n", "\necho quit\necho said\n"),
                ),
                ("no number file", planted(" -pidfile run\\qemu.pid", "")),
            ],
        );
    }

    /// The lines by which the half that watches the record takes it that QEMU has begun, before it asks whether QEMU has
    /// ended ([`GONE`]). It has seen this start's number file, by `may_end` (TASKS item 400; the Chief Security
    /// Architect's S1, 2026-12-22). Or it has seen this start's file of QEMU's errors, by `said_new`, in 15 looks
    /// without a number file, and the folder keeps an open file closed to others: `run\process`, which the start holds
    /// open, cannot be opened here (TASKS item 415; that role's points 1 and 2, 2026-12-23).
    const BEGUN: &str = concat!(
        "if defined may_end if exist run\\qemu.pid set \"begun=yes\"\n",
        "if defined may_end if defined said_new if not defined begun if exist run\\qemu-said.txt set /a unseen+=1 >nul\n",
        "if %unseen% geq 15 if not defined begun (2>nul (>>run\\process set \"unheld=yes\"))\n",
        "if %unseen% geq 15 if not defined unheld set \"begun=yes\"\n",
    );

    /// That half's first look at the record.
    const FIRST_LOOK: &str = "\"%system%\\findstr.exe\" /l /c:\"kernel: the end\" intuence-log.txt >nul 2>nul && goto asked\n";

    /// TASKS item 400: after Ctrl+C the machine's half stands at Windows' own question and writes no status until the
    /// other half has ended. So that one leaves, before it looks at the record, once QEMU has begun and has ended
    /// ([`BEGUN`], [`GONE`]); and what it goes by is empty at first and set nowhere else. This holds the text. What
    /// Windows does with it, a start on Windows shows (TASKS item 416).
    fn leaves_once_qemu_has_ended(script: &str) -> Result<(), String> {
        let half = segment(script, "\n:its_end\n", "\n:asked\n")?;
        let lines: Vec<&str> = half
            .lines()
            .filter(|line| !line.starts_with("rem "))
            .collect();
        let begins = format!(
            "\n:its_end\nset \"since=0\"\nset \"quiet=0\"\nset \"size=\"\nset \"begun=\"\nset \"gone=\"\nset \"unseen=0\"\nset \"unheld=\"\nset \"unbegun=0\"\n:its_end_again\nif exist run\\status exit /b\n{BEGUN}{GONE}{FIRST_LOOK}"
        );
        if !lines.join("\n").starts_with(&begins) {
            return Err(format!("the half does not leave as it must:\n{half}"));
        }
        for (name, places) in [
            ("set \"begun=", 3),
            ("set \"gone=", 3),
            ("set \"unseen=", 1),
            ("unseen+=", 1),
            ("set \"unheld=", 2),
        ] {
            let there = script.matches(name).count();
            if there != places {
                return Err(format!("{name} is in {there} places, and not in {places}"));
            }
        }
        Ok(())
    }

    #[test]
    fn the_end_s_half_leaves_once_qemu_has_ended() {
        let leaves = format!("{BEGUN}{GONE}");
        let after = format!("{FIRST_LOOK}{leaves}");
        holds_and_catches(
            leaves_once_qemu_has_ended,
            &[
                (
                    "a number file that never was there",
                    planted(
                        "if defined begun if not exist run\\qemu.pid (",
                        "if not exist run\\qemu.pid (",
                    ),
                ),
                (
                    "a number file that is still there",
                    planted(
                        "if defined begun if not exist run\\qemu.pid (",
                        "if defined begun (",
                    ),
                ),
                (
                    "an error file that QEMU still has open",
                    planted(
                        "(2>nul (>>run\\qemu-said.txt set \"gone=yes\"))",
                        "set \"gone=yes\"",
                    ),
                ),
                (
                    "leaving only after the look for the last line",
                    planted(&leaves, "").replacen(FIRST_LOOK, &after, 1),
                ),
                (
                    "a number file of an earlier start",
                    planted(
                        "if defined may_end if exist run\\qemu.pid set",
                        "if exist run\\qemu.pid set",
                    ),
                ),
                (
                    "no count of the looks without a number file",
                    planted(
                        "if defined may_end if defined said_new if not defined begun if exist run\\qemu-said.txt set /a unseen+=1 >nul\n",
                        "",
                    ),
                ),
                (
                    "a count that begins before QEMU has a file of errors",
                    planted(
                        "if not defined begun if exist run\\qemu-said.txt set /a",
                        "if not defined begun set /a",
                    ),
                ),
                (
                    "a count that an earlier start's file of errors begins",
                    planted(
                        "if defined said_new if not defined begun",
                        "if not defined begun",
                    ),
                ),
                (
                    "a count beside an earlier start's flags",
                    planted(
                        "if defined may_end if defined said_new",
                        "if defined said_new",
                    ),
                ),
                (
                    "a count that is over at its first look",
                    planted("set \"unseen=0\"\n", "set \"unseen=15\"\n"),
                ),
                (
                    "no look whether the folder keeps an open file closed",
                    planted(
                        "if %unseen% geq 15 if not defined unheld set",
                        "if %unseen% geq 15 set",
                    ),
                ),
                (
                    "that look at a file that nobody holds",
                    planted(
                        "(>>run\\process set \"unheld=yes\")",
                        "(>>run\\nobody set \"unheld=yes\")",
                    ),
                ),
                (
                    "that look only once the count has decided",
                    planted(
                        "if %unseen% geq 15 if not defined begun (2>nul (>>run\\process set \"unheld=yes\"))\nif %unseen% geq 15 if not defined unheld set \"begun=yes\"\n",
                        "if %unseen% geq 15 if not defined unheld set \"begun=yes\"\nif %unseen% geq 15 if not defined begun (2>nul (>>run\\process set \"unheld=yes\"))\n",
                    ),
                ),
            ],
        );
    }

    /// The rows of a start beside an earlier start's record that could not be renamed, in both start files (TASKS item
    /// 454, in the HCI Architect's words).
    const OLD_RECORD: [&str; 4] = [
        "The last start's record, intuence-log.txt, could not be renamed to",
        "intuence-log-before.txt. Is one of them locked, or open in another program?",
        "Please unlock or close it, and start this again. If that does not help,",
        "unpack the ZIP file into a new folder and start it there.",
    ];

    /// TASKS item 454: no QEMU starts beside the record of an earlier start, whose result could be told as this one's. The
    /// look is on the line that moves the record, so that `package-test`, which makes a comment of that line's beginning to
    /// keep a record of its own, takes the look out with it. This holds the text of `start.cmd`. `start.sh` is run with a
    /// `mv` that fails, in `tests/start_script.rs`.
    fn no_start_beside_an_old_record(script: &str) -> Result<(), String> {
        let said = OLD_RECORD.map(|row| format!("echo {row}\n")).concat();
        let rows = once(
            script,
            &format!("\n:not_moved\necho(\n{said}goto not_started\n"),
        )?;
        let moved = once(
            script,
            "\nif exist intuence-log.txt move /y intuence-log.txt intuence-log-before.txt >nul& if exist intuence-log.txt goto not_moved\n",
        )?;
        let starts = script
            .find("\"%qemu%\" %machine% ")
            .ok_or("QEMU is never started")?;
        if !(rows < moved && moved < starts) {
            return Err("the look at the old record comes too late".into());
        }
        Ok(())
    }

    #[test]
    fn an_old_record_that_stays_ends_a_start_before_qemu() {
        let look = "& if exist intuence-log.txt goto not_moved\n";
        let last = format!("echo {}\n", OLD_RECORD[3]);
        holds_and_catches(
            no_start_beside_an_old_record,
            &[
                ("no look", planted(look, "\n")),
                (
                    "a look that package-test would leave in",
                    planted(look, "\nif exist intuence-log.txt goto not_moved\n"),
                ),
                (
                    "rows after which the start goes on",
                    planted(&format!("{last}goto not_started\n"), &last),
                ),
            ],
        );
        // The last of these rows also ends another refusal of `start.sh`, so the four are looked for as one call.
        let rows = OLD_RECORD
            .map(|row| format!("\"{row}\""))
            .join(" \\\n        ");
        let call = format!("    stop {rows}\n");
        assert_eq!(text("start.sh").matches(&call).count(), 1, "{call}");
    }

    /// The looks by which a start knows whether its machine's half can go by the watching half's file (TASKS item 415; the
    /// Chief Security Architect's points, 2026-12-24): nothing of an earlier start is left, and the folder keeps an open
    /// file closed to others. The file itself is made once, by the half that holds it.
    const HOLD: &str = concat!(
        "set \"hold=\"\n",
        "if not exist run\\status if not exist run\\watching set \"hold=8>run\\watching \"\n",
        "2>nul (>>run\\process set \"hold=\")\n",
    );

    /// The machine's half, without its comments. It starts no program before it makes the file of QEMU's errors.
    const THE_MACHINE: &str = concat!(
        "\n:the_machine\n",
        "set \"left=\"\n",
        "(if defined hold if exist run\\watching (2>nul (>>run\\watching set \"left=yes\"))) & if not defined left \"%qemu%\" %machine% -display none -pidfile run\\qemu.pid -monitor stdio -serial file:intuence-log.txt >nul 2>run\\qemu-said.txt\n",
        "if defined left (echo 0)>run\\status& exit /b\n",
        "(echo %errorlevel%)>run\\status\n",
        "exit /b\n",
    );

    /// TASKS item 415: the machine's half starts QEMU unless the watching half has begun and has gone, which its file says:
    /// it is there, and can be opened. The look and QEMU's start are one line. Where QEMU is left out, the half writes the
    /// status 0 itself. This holds the text. What Windows does with it, only a start on Windows shows.
    fn starts_qemu_only_while_it_is_watched(script: &str) -> Result<(), String> {
        let removed = once(script, "\ndel /f /q run\\test-disk.img ")?;
        let looked = once(script, &format!("\n{HOLD}"))?;
        let halves = once(
            script,
            "\n.\\start.cmd --its-end %hold%| .\\start.cmd --the-machine\n",
        )?;
        if !(removed < looked && looked < halves) {
            return Err("the removal, the looks and the two halves are out of order".into());
        }
        let half = code_of(segment(script, "\n:the_machine\n", "\n:its_end\n")?);
        if half != THE_MACHINE {
            return Err(format!("the machine's half is not as it must be:\n{half}"));
        }
        for (name, places) in [("set \"hold=", 3), ("set \"left=", 2)] {
            let there = script.matches(name).count();
            if there != places {
                return Err(format!("{name} is in {there} places, and not in {places}"));
            }
        }
        Ok(())
    }

    #[test]
    fn qemu_starts_only_while_the_other_half_is_there() {
        holds_and_catches(
            starts_qemu_only_while_it_is_watched,
            &[
                (
                    "a QEMU that starts whoever has gone",
                    planted("& if not defined left \"%qemu%\"", "& \"%qemu%\""),
                ),
                (
                    "a look on a line before QEMU's",
                    planted(" & if not defined left ", "\nif not defined left "),
                ),
                (
                    "a half that has yet to begin, taken for one that has gone",
                    planted(
                        "(if defined hold if exist run\\watching (",
                        "(if defined hold (",
                    ),
                ),
                (
                    "a look in a start that does not go by the file",
                    planted("(if defined hold if exist", "(if exist"),
                ),
                (
                    "the word on the watching half's question in its place",
                    planted("& if not defined left ", "& if not exist run\\asked "),
                ),
                (
                    "a status that is found, and not the half's own",
                    planted("if defined left (echo 0)>run\\status& exit /b\n", ""),
                ),
                (
                    "a watching half that has no file open",
                    planted("--its-end %hold%|", "--its-end |"),
                ),
                (
                    "an earlier start's file that stays",
                    planted(
                        "if not exist run\\status if not exist run\\watching set",
                        "if not exist run\\status set",
                    ),
                ),
                (
                    "an earlier start's status that stays",
                    planted(
                        "if not exist run\\status if not exist run\\watching set",
                        "if not exist run\\watching set",
                    ),
                ),
                (
                    "a folder that keeps no open file closed",
                    planted("2>nul (>>run\\process set \"hold=\")\n", ""),
                ),
            ],
        );
    }

    /// How each look of the watching half ends: its two bounds, its second, and its way back.
    const BOUNDS: &str = concat!(
        "if defined hold if defined said_new if not exist run\\qemu-said.txt set /a unbegun+=1 >nul\n",
        "if %unbegun% geq 30 echo quit& exit /b\n",
        "if %quiet% geq 120 (echo quiet)>run\\quiet& goto asked\n",
        "\"%system%\\ping.exe\" -n 2 127.0.0.1 >nul\n",
        "goto its_end_again\n",
    );

    /// TASKS item 415: where this start's QEMU has no file of errors after 30 looks, no QEMU has begun. Then the watching
    /// half leaves with no word in `run`, so that nothing is said of a QEMU that did not quit. Each look starts three
    /// programs, and the machine's half starts none before it makes that file ([`THE_MACHINE`]), so the bound grows with
    /// a slow computer. A look that starts fewer needs that thought again, and is refused here. It leaves so only where the
    /// machine's half goes by this one's file: otherwise that half would start a QEMU which nobody watches.
    fn leaves_where_no_qemu_began(script: &str) -> Result<(), String> {
        once(script, "\nset \"unbegun=0\"\n:its_end_again\n")?;
        let look = code_of(segment(script, "\n:its_end_again\n", "\n:asked\n")?);
        if !look.ends_with(BOUNDS) {
            return Err(format!("a look does not end as it must:\n{look}"));
        }
        let programs = look.matches("\"%system%\\").count();
        if programs != 3 {
            return Err(format!("a look starts {programs} programs, and not 3"));
        }
        Ok(())
    }

    #[test]
    fn the_watching_half_leaves_where_no_qemu_has_begun() {
        holds_and_catches(
            leaves_where_no_qemu_began,
            &[
                (
                    "a half that stays",
                    planted("if %unbegun% geq 30 echo quit& exit /b\n", ""),
                ),
                (
                    "a half that leaves a QEMU which has begun",
                    planted(
                        "if defined said_new if not exist run\\qemu-said.txt set /a",
                        "if defined said_new set /a",
                    ),
                ),
                (
                    "a half that leaves where the other does not go by its file",
                    planted("if defined hold if defined said_new", "if defined said_new"),
                ),
                (
                    "a count beside an earlier start's file of errors",
                    planted(
                        "if defined said_new if not exist run\\qemu-said.txt set /a",
                        "if not exist run\\qemu-said.txt set /a",
                    ),
                ),
                (
                    "a count that is over at its first look",
                    planted("set \"unbegun=0\"\n", "set \"unbegun=30\"\n"),
                ),
                (
                    "a half that leaves no word for a QEMU that begins just then",
                    planted("geq 30 echo quit& exit /b\n", "geq 30 exit /b\n"),
                ),
                (
                    "a bound that comes after the quiet's",
                    planted(
                        "if %unbegun% geq 30 echo quit& exit /b\nif %quiet% geq 120 (echo quiet)>run\\quiet& goto asked\n",
                        "if %quiet% geq 120 (echo quiet)>run\\quiet& goto asked\nif %unbegun% geq 30 echo quit& exit /b\n",
                    ),
                ),
                (
                    "a look that does not wait its second",
                    planted(
                        "\"%system%\\ping.exe\" -n 2 127.0.0.1 >nul\ngoto its_end_again\n",
                        "goto its_end_again\n",
                    ),
                ),
                (
                    "a look that starts fewer programs",
                    planted(
                        FIRST_LOOK,
                        "for %%l in (intuence-log.txt) do if %%~zl geq 9999 goto asked\n",
                    ),
                ),
            ],
        );
    }

    /// The name of the watching half's word, which another one takes the place of where an earlier start's word stays.
    const ASKED: &str = "set \"asked=asked\"\nif exist run\\asked set \"asked=asked-2\"\n";

    /// TASKS item 415: a word of an earlier start that could not be removed is never read as this start's. It would take
    /// "Stopped." away from a start that Ctrl+C ended.
    fn an_old_word_is_never_read(script: &str) -> Result<(), String> {
        let removed = once(script, "\ndel /f /q run\\test-disk.img ")?;
        let named = once(script, &format!("\n{ASKED}"))?;
        let read = once(
            script,
            "\nif \"%ended%\"==\"0\" if not exist run\\%asked% set \"interrupted=yes\"\n",
        )?;
        let written = once(script, "\n(echo asked)>run\\%asked%\n")?;
        if !(removed < named && named < read && read < written) {
            return Err("the word's name, its reading and its writing are out of order".into());
        }
        // Twice where the files are removed, and once where its name is chosen.
        let there = code_of(script).matches("run\\asked").count();
        if there != 3 {
            return Err(format!("the word's file is named {there} times, and not 3"));
        }
        Ok(())
    }

    #[test]
    fn the_word_of_an_earlier_start_is_not_this_one_s() {
        holds_and_catches(
            an_old_word_is_never_read,
            &[
                (
                    "one name whatever is left",
                    planted("if exist run\\asked set \"asked=asked-2\"\n", ""),
                ),
                (
                    "a word read by its first name",
                    planted(
                        "if not exist run\\%asked% set",
                        "if not exist run\\asked set",
                    ),
                ),
                (
                    "a word written by its first name",
                    planted("(echo asked)>run\\%asked%", "(echo asked)>run\\asked"),
                ),
            ],
        );
    }

    /// TASKS item 400, in the HCI Architect's words, which the owner approved on 2026-12-22: a start without a window
    /// says what Windows may ask after Ctrl+C, directly after the row that names Ctrl+C and before anything runs.
    fn says_what_windows_may_ask(script: &str) -> Result<(), String> {
        let rows = "\n:without_a_window\necho It is running without a window, and ends when it has finished or has stopped.\necho To leave before, press Ctrl+C.\necho Windows may then ask you to confirm, for example \"Terminate batch job (Y/N)?\".\necho It may ask more than once. Each time, type the letter for Yes and press Enter.\n.\\start.cmd --its-end %hold%| .\\start.cmd --the-machine\n";
        if !script.contains(rows) {
            return Err("the rows on Ctrl+C are not as they must be".into());
        }
        Ok(())
    }

    #[test]
    fn both_texts_say_what_windows_may_ask_after_ctrl_c() {
        holds_and_catches(
            says_what_windows_may_ask,
            &[(
                "no second row",
                planted(
                    "echo It may ask more than once. Each time, type the letter for Yes and press Enter.\n",
                    "",
                ),
            )],
        );
        let rows = "\n  On Windows, to leave such a start before it ends, press Ctrl+C. Windows may\n  then ask you to confirm, for example \"Terminate batch job (Y/N)?\". It may ask\n  more than once. Each time, type the letter for Yes and press Enter.\n\n";
        assert_eq!(text("START-HERE.txt").matches(rows).count(), 1);
    }

    /// TASKS item 400 (the Chief Security Architect's LC2, 2026-12-22): the Windows file waits for a key at one place
    /// alone, its `pause`, on the line that asks for a window, and it asks no question of its own. So a question that
    /// stands in a start without a window after Ctrl+C is Windows'.
    fn waits_for_a_key_at_one_place(script: &str) -> Result<(), String> {
        let script = script.to_ascii_lowercase();
        if script.matches("pause").count() != 1
            || !script.contains("\nif \"%window%\"==\"yes\" echo( & pause\n")
        {
            return Err("`pause` is not at its one place alone".into());
        }
        // `cmd.exe` takes `set/p` for `set /p`.
        let close: String = script
            .chars()
            .filter(|c| !matches!(c, ' ' | '\t'))
            .collect();
        for other in ["set/p", "choice", "timeout"] {
            if close.contains(other) {
                return Err(format!("the file has {other:?}"));
            }
        }
        Ok(())
    }

    #[test]
    fn only_a_start_with_a_window_waits_for_a_key() {
        let ended = "set \"ended=1\"\n";
        holds_and_catches(
            waits_for_a_key_at_one_place,
            &[
                ("a second pause", planted(ended, "set \"ended=1\"\npause\n")),
                (
                    "a pause without a window too",
                    planted("if \"%window%\"==\"yes\" echo( & pause", "echo( & pause"),
                ),
                (
                    "a question of its own",
                    planted(ended, "SET /P \"ended=Stop? \"\n"),
                ),
                (
                    "a choice",
                    planted(ended, "choice /c yn\nset \"ended=1\"\n"),
                ),
                (
                    "a wait that a key ends",
                    planted(ended, "timeout /t 5\nset \"ended=1\"\n"),
                ),
            ],
        );
    }
}
