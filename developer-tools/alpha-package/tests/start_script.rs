//! `start.sh` run as a person runs it, with a small program in QEMU's place (TASKS item 253, P3).
//!
//! The package here is whole but tiny, and the program in QEMU's place writes down what it was
//! given. So every way a start can end before a machine runs is tried in a moment, in every shell
//! of this host that a person's `sh` may be. `cargo xtask package-test` starts the real one.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use alpha_package::contents::{self, Parts};
use alpha_package::launcher::{
    FAULT_WIDTH, FIRMWARE_LAYOUT, PROCESSOR_NEEDS, Program, Stops, TESTED, Texts,
};
use alpha_package::manifest::{self, Identity};
use alpha_package::zip::Entry;

const LAST_LINE: &str = "kernel: the end";
const RESULT: &str = "kernel: RESULT: ";
const PASSED: &str = "all 84 checks passed.";
const EXPECTED: &str = "as expected here.";
const PARTS: &str = "kernel: did not work: ";
const VERDICT: &str = "kernel: verdict: ";
const LATE: &str = "came late (";
/// How the line begins that says what became of the test picture, and what follows where somebody ended it from the keyboard
/// (TASKS item 425).
const PICTURE: &str = "kernel: picture: ";
const TAKEN_BACK: &str = "taken back";
const UNMEASURED: &str = "kernel: not measured: ";
/// How each line begins that names a check with nothing to test (TASKS item 430).
const EMPTY: &str = "kernel: nothing to test: ";
const UNCHECKED: &str = "kernel: not checked: ";
/// What follows that for the keyboard's check, in whose every try keys came (TASKS item 429).
const KEYS_CAME: &str = "keyboard (keys kept coming)";
/// How the result ends then, where nothing else is wrong, and how one ends that asks for a report.
const AGAIN: &str = "Please start it again.";
const REPORT: &str = "Please report it.";
/// The end of the system's line that refuses its timer, as the package has it.
const TIMER_WRONG: &str = ": APIC timer is wrong";
/// Two lines in which the system refused its timer, each from a real record: QA's start, held back from QEMU's first
/// moment (`QA_REPORT_ALPHA_4.md`), and GitHub's macOS runner (job 144864700068, 2026-12-04). Each is 147 bytes, under
/// the 160 at which the system's console splits a line (TASKS item 269).
const REFUSED: [&str; 2] = [
    "intuence-kernel: 50 ticks in 785928 us, not 50 in 500000 (median gap 18820 us, longest 21928 us, period 1502945 ppm, run 1 of 4): APIC timer is wrong",
    "intuence-kernel: 50 ticks in 980434 us, not 50 in 500000 (median gap 17043 us, longest 50668 us, period 1000798 ppm, run 3 of 4): APIC timer is wrong",
];
/// What the terminal says of a start that the system's refused timer ended, in place of [`UNFINISHED`] (TASKS item 269).
const REFUSED_ROWS: &str = "\
It ended before The System had finished. Its record,
intuence-log.txt, says \"APIC timer is wrong\".
That can happen when your computer is slow or has too much else to do.
Close other programs and try again: each start is a new one.
If it happens again, please keep intuence-log.txt and report it.
START-HERE.txt says how.
";
/// How the system's line begins that says, last, that it had too little memory for its checks (TASKS item 264).
const TOO_LITTLE: &str = "intuence-kernel: too little memory: ";
/// What stands between that line's two figures where the system stopped before it knew what it had for its checks, and
/// where it knew (TASKS item 424).
const TOO_LITTLE_AT_MOST: &str = " MiB at most, and the checks need ";
const TOO_LITTLE_FREE: &str = " MiB free as the checks began, and they need ";
/// The rows of a start that ended with too little memory before the system knew what it had for its checks, with its
/// record's two figures (TASKS item 424).
fn at_most_rows(most: &str, need: &str) -> String {
    format!(
        "It ended before The System had finished. Its record,\n\
         intuence-log.txt, says it had too little memory: it could use {most} MiB at most,\n\
         where its checks need {need} MiB.\n"
    )
}
/// The same where it knew.
fn free_rows(free: &str, need: &str) -> String {
    format!(
        "It ended before The System had finished. Its record,\n\
         intuence-log.txt, says it had too little memory: {free} MiB free as its checks\n\
         began, where they need {need} MiB.\n"
    )
}
/// The same where the record's line has neither form.
const BARE_ROWS: &str = "\
It ended before The System had finished. Its record,
intuence-log.txt, says it had too little memory.
";
/// The rows after those where the start file gave the memory it came with.
const ENOUGH_ROWS: &str = "\
The start file gave it 512 MiB, which should be enough. Please keep
intuence-log.txt and report it, with your QEMU's version, 9.0.4.
START-HERE.txt says how.
";
/// The rows where the start file was changed to give `mib` MiB.
fn given_rows(mib: u32) -> String {
    format!(
        "It was started with {mib} MiB. The start file gives it 512 MiB: start it again\n\
         from the start file, unchanged.\n"
    )
}
/// The rows of a start whose loader could not get memory, by its own line `said` (TASKS item 424).
fn loader_memory_rows(said: &str) -> String {
    format!(
        "It ended before The System had started: its loader could not\n\
         get the memory it needs. Its record, intuence-log.txt, says:\n\
         \x20 {said}\n"
    )
}
/// The two lines that the loader writes under a refusal where it stays, as `boot/uefi/src/ending.rs` has them (TASKS items
/// 373 and 428).
const CLOSES: [&str; 2] = [
    "This start has stopped, for the reason above. Nothing more will happen here.",
    "Close this window, or leave full screen. The start file then says what to do.",
];
/// The line that it writes there where it goes back to the firmware, with its apostrophe as a word of a shell's in single
/// quotation marks has it: so [`writes`] and [`halts_after`] take it.
const GOES_BACK: &str =
    r"This start has stopped, for the reason above. The firmware'\''s own lines follow.";
/// The rows of a start whose loader found no kernel that it can use (TASKS item 428).
const NO_KERNEL_ROWS: &str = "\
It ended before The System had started: its loader found no
kernel that it can use. Unpack the ZIP file again.
If it ends so again, please report it. START-HERE.txt says how.
";
/// The rows of a start that its loader ended for a reason without rows of its own, by its own line `said` (TASKS item 428).
fn loader_refused_rows(said: &str) -> String {
    format!(
        "It ended before The System had started: its loader could not go\n\
         on. Its record, intuence-log.txt, says:\n\
         \x20 {said}\n\
         Please keep intuence-log.txt and report it, with your QEMU's version, 9.0.4.\n\
         START-HERE.txt says how.\n"
    )
}
/// The rows of a start without a window in whose record nothing of the system's or its loader's had come (TASKS item 424).
const NEVER_STARTED_ROWS: &str = "\
It ended before The System had started: QEMU's firmware never
started it. Nothing new came for 2 minutes, so the start file ended it.
";
/// The same where nothing at all had come.
const NO_RECORD_ROWS: &str = "\
It ended before The System had finished: it wrote no record in
2 minutes, so the start file ended it.
";
/// The lines after which the system or its loader never goes on, in the kernel's and the loader's own words (TASKS
/// item 338).
const STOPS: Stops = Stops {
    refused: "intuence-kernel: boot refused",
    baseline: ": CPU baseline failed",
    loader_baseline: "; the kernel is not started",
    isolation: "intuence-kernel: supervisor protection from user pages is not in force",
    isolation_incomplete: ": supervisor isolation from user pages incomplete",
    isolation_features: &["SMEP", "SMAP"],
    panic: "intuence-kernel: panic:",
    exception: "intuence-kernel: rsp ",
    exception_named: "intuence-kernel: exception ",
    halted: &[BOOT_FLOW],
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
/// The rows under the checks not measured: one with what a shell or `cmd.exe` would read otherwise.
const UNMEASURED_ROWS: [&str; 2] = [
    "It could not be measured.",
    "It's 100% not passed: $(no) & <none>.",
];
/// The rows under the keyboard's check where the result asks for a new start, with the same (TASKS item 429).
const AGAIN_ROWS: [&str; 2] = [
    "If you pressed keys, that's no fault. Please start it again, and",
    "press 0% of them: $(no) & <none>.",
];
/// The rows under it of a start without a window, whatever the result asks for.
const NO_PERSON_ROWS: &str = "\
\x20   This start has no window, so nobody can have pressed a key.
    That is a fault. Please keep intuence-log.txt and report it.
    START-HERE.txt says how.
";

/// What the record says of the program that a person types into, behind its last line about the checks (TASKS item 444).
const PROGRAM: Program = Program {
    begins: "kernel: typing: ",
    started: "started",
    did_not_start: "did not start",
    by_a_fault: "ended by a fault: ",
    not_accounted_for: "its memory could not be fully accounted for",
    not_in_time: "its memory could not be counted in time",
};
/// The console's two notices that lines of the record were lost, as the package has them. One has an apostrophe.
const LOST: [&str; 2] = [
    "kernel: console: some lines were lost here",
    "kernel: console: the loader's UART stopped taking bytes",
];
/// The three lines about the program in a start in which it ended well, as `printf` takes them. A start with a window has
/// them behind [`LAST_LINE`], or rows of its own say what they lack.
macro_rules! ended_well {
    () => {
        "kernel: typing: started\\r\\nkernel: typing: ended by itself\\r\\nkernel: typing: all its memory is free again\\r\\n"
    };
}
const ENDED_WELL: &str = ended_well!();
/// The same lines, for [`writes`].
const ENDED_WELL_LINES: [&str; 3] = [
    "kernel: typing: started",
    "kernel: typing: ended by itself",
    "kernel: typing: all its memory is free again",
];

/// What the program in QEMU's place does when it is told to start a machine.
const FINISHES: &str = concat!(
    "printf 'a: first\\r\\nkernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\nkernel: the end\\r\\n",
    ended_well!(),
    "' >intuence-log.txt; exec sleep 60"
);
/// What a start says of that record.
const ITS_RESULT: &str =
    "\n  8 of 9 checks passed. 1 FAILED, as expected here.\n  FAILED: speculation controls\n";

/// An unpacked package in a folder of its own, removed with this, and a QEMU beside it.
struct Tester {
    root: PathBuf,
    shell: &'static str,
}

impl Drop for Tester {
    fn drop(&mut self) {
        let _ = Command::new("chmod")
            .arg("-R")
            .arg("u+w")
            .arg(&self.root)
            .status();
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// How a start ended: its status, and all it said.
#[derive(Debug)]
struct Ended {
    status: Option<i32>,
    said: String,
}

impl Ended {
    fn new(output: &Output) -> Self {
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        Self {
            status: output.status.code(),
            said: text(&output.stdout) + &text(&output.stderr),
        }
    }

    /// Fails unless it refused to start, with each of `words`.
    fn refused(&self, words: &[&str]) {
        assert_eq!(self.status, Some(1), "{}", self.said);
        assert!(
            self.said.ends_with("The System was not started.\n"),
            "{}",
            self.said
        );
        self.said_all(words);
    }

    fn said_all(&self, words: &[&str]) {
        for word in words {
            assert!(
                self.said.contains(word),
                "{word:?} is missing: {}",
                self.said
            );
        }
    }
}

impl Tester {
    /// A tester whose package's folder has a space, a comma and a letter outside ASCII.
    fn new(name: &str, shell: &'static str) -> Tester {
        let shell_name = shell.replace('/', "-");
        let root = std::env::temp_dir().join(format!(
            "alpha-package-{name}{shell_name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let tester = Tester { root, shell };
        fs::create_dir_all(tester.folder()).expect("a folder to test in");
        unpack(&contents::files(&parts()), &tester.folder());
        tester.has_qemu(FINISHES, "none\ncocoa");
        tester.has_firmware(
            "60-plain.json",
            "code, 1.fd",
            &list("code, 1.fd", "split", ""),
        );
        tester
    }

    fn folder(&self) -> PathBuf {
        self.root.join("Päckchen, neu")
    }

    /// Where QEMU is.
    fn qemu(&self) -> PathBuf {
        self.root.join("prefix/bin/qemu-system-x86_64")
    }

    fn lists(&self) -> PathBuf {
        self.root.join("prefix/share/qemu/firmware")
    }

    /// A QEMU that writes each word it is given on a line of `given`, and then does `starts`.
    fn has_qemu(&self, starts: &str, displays: &str) {
        self.has_qemu_of("9.0.4 (Debian 1:9.0.4)", starts, displays);
    }

    /// The same, of QEMU's `version`, as `--version` says it.
    fn has_qemu_of(&self, version: &str, starts: &str, displays: &str) {
        let script = format!(
            "#!/bin/sh\ncase $1:${{2:-}} in\n--version:*) echo 'QEMU emulator version {version}'; exit ;;\n-display:help) echo 'Available display backend types:'; echo '{displays}'; exit ;;\nesac\nfor word in \"$@\"; do printf '%s\\n' \"$word\"; done >'{}'\n{starts}\n",
            self.root.join("given").display()
        );
        write(&self.qemu(), script.as_bytes(), 0o755);
    }

    /// Where the program in QEMU's place writes its number.
    fn pid(&self) -> PathBuf {
        self.root.join("pid")
    }

    /// Starts it, and waits for it to end by itself, which must be within `within`. The program in QEMU's place must
    /// have ended with it, and its file of who runs from the folder too (TASKS item 338).
    fn ends_by_itself(&self, options: &[&str], within: Duration) -> Ended {
        let said = self.root.join("said");
        let file = fs::File::create(&said).expect("a file");
        let mut start = self
            .command(options)
            .stdout(file.try_clone().expect("a file"))
            .stderr(file)
            .spawn()
            .expect("a shell");
        let began = Instant::now();
        let status = loop {
            if let Some(status) = start.try_wait().expect("its end") {
                break status;
            }
            if began.elapsed() > within {
                let told = self.in_vain(
                    &format!("it had not ended by itself after {} s", within.as_secs()),
                    &format!("{options:?}, to end by itself"),
                    began,
                    &fs::read_to_string(&said).unwrap_or_default(),
                    start.id(),
                );
                let _ = start.kill();
                let _ = start.wait();
                let left = self.machine_runs();
                panic!("{told}Its machine ran: {left}");
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        let said = String::from_utf8_lossy(&fs::read(&said).expect("its words")).into_owned();
        assert!(
            !self.machine_runs(),
            "{}: the machine was left running: {said}",
            self.shell
        );
        for name in ["run/process", "run/machine"] {
            assert!(!self.folder().join(name).exists(), "{name}: {said}");
        }
        Ended {
            status: status.code(),
            said,
        }
    }

    /// What a test says whose wait for a start was in vain (TASKS item 475): which start it was, how long the test
    /// waited, what the start file had `said` by then, and the processes from `root` on at this moment. It ends nothing,
    /// so it has to come before whatever does.
    fn in_vain(&self, what: &str, which: &str, since: Instant, said: &str, root: u32) -> String {
        let waited = since.elapsed().as_secs_f64();
        let table = Command::new("ps")
            .args(["-A", "-o", "pid=", "-o", "ppid="])
            .args(["-o", "stat=", "-o", "etime=", "-o", "comm="])
            .output();
        let processes = match &table {
            Ok(table) if table.status.success() => {
                processes_from(root, &String::from_utf8_lossy(&table.stdout))
            }
            _ => "  ps gave no list\n".to_owned(),
        };
        format!(
            "{what}.\n\
             The start: {}, {which}. The test had waited {waited:.1} s.\n\
             It had printed:\n{said}\n\
             Its processes, each with its number, its parent's, its state, its age and its name:\n{processes}",
            self.shell
        )
    }

    /// Whether the program in QEMU's place is still there. A signal also reaches one that is ending, or that has ended
    /// and was not collected yet, so for a moment this can say yes to a program that no longer runs.
    fn machine_is_there(&self) -> bool {
        let machine = fs::read_to_string(self.pid()).unwrap_or_default();
        !machine.trim().is_empty() && signal("-0", machine.trim())
    }

    /// The same, and one that is there is ended here.
    fn machine_runs(&self) -> bool {
        let runs = self.machine_is_there();
        if runs {
            let machine = fs::read_to_string(self.pid()).unwrap_or_default();
            signal("-KILL", machine.trim());
        }
        runs
    }

    /// A firmware list called `name`, `text` with `@ROOT@` for the folder of its files.
    fn has_firmware(&self, name: &str, code: &str, text: &str) {
        let files = self.root.join("firmware");
        // Its own name, so that a test can tell which one was copied.
        write(&files.join(code), code.as_bytes(), 0o444);
        write(&files.join("variables.fd"), b"variables", 0o444);
        let text = text.replace("@ROOT@", files.to_str().expect("UTF-8"));
        write(&self.lists().join(name), text.as_bytes(), 0o644);
    }

    /// Changes `from` to `to` in the script, and its line in the manifest with it.
    fn script_says(&self, from: &str, to: &str) {
        let path = self.folder().join("start.sh");
        let before = fs::read(&path).expect("the script");
        let text = String::from_utf8(before.clone()).expect("UTF-8");
        assert!(text.contains(from), "{from}");
        let after = text.replace(from, to);
        fs::write(&path, &after).expect("the script");
        let manifest = self.folder().join(manifest::NAME);
        let lines = fs::read_to_string(&manifest).expect("the manifest");
        let sums = [before.as_slice(), after.as_bytes()].map(manifest::sha256);
        assert!(lines.contains(&sums[0]));
        fs::write(manifest, lines.replace(&sums[0], &sums[1])).expect("the manifest");
    }

    /// The same, where the script has `from` in exactly one place (TASKS item 338): a change that is nowhere, or in two
    /// places, fails here, and never starts a machine as it was.
    fn script_says_once(&self, from: &str, to: &str) {
        let text = fs::read_to_string(self.folder().join("start.sh")).expect("the script");
        assert_eq!(text.matches(from).count(), 1, "{from}");
        self.script_says(from, to);
    }

    /// Whatever this host is: a PC with Linux, whose KVM and processor are two files here, which
    /// this makes the script read. Neither is there yet.
    fn is_a_linux_pc(&self) -> LinuxPc {
        let pc = LinuxPc {
            kvm: self.root.join("kvm"),
            processor: self.root.join("cpuinfo"),
        };
        let uname = self.qemu().with_file_name("uname");
        write(&uname, b"#!/bin/sh\necho 'Linux x86_64'\n", 0o755);
        self.script_says("/dev/kvm", pc.kvm.to_str().expect("UTF-8"));
        self.script_says("/proc/cpuinfo", pc.processor.to_str().expect("UTF-8"));
        pc
    }

    /// The command that starts the package, in an environment that has nothing of this host's but
    /// the system's own programs.
    fn command(&self, options: &[&str]) -> Command {
        self.command_in(&self.folder(), options)
    }

    /// The same, for a package in `folder`.
    fn command_in(&self, folder: &Path, options: &[&str]) -> Command {
        let mut command = Command::new(self.shell);
        command
            .arg(folder.join("start.sh"))
            .args(options)
            .current_dir("/")
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env(
                "PATH",
                format!(
                    "{}:/usr/bin:/bin:/usr/sbin:/sbin",
                    self.qemu().parent().expect("a folder").display()
                ),
            )
            .stdin(Stdio::null());
        command
    }

    fn starts(&self, options: &[&str]) -> Ended {
        Ended::new(&self.command(options).output().expect("a shell"))
    }

    /// The words QEMU was given, or none if it was not started.
    fn given(&self) -> Vec<String> {
        fs::read_to_string(self.root.join("given"))
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    fn file(&self, name: &str) -> Vec<u8> {
        fs::read(self.folder().join(name)).unwrap_or_default()
    }

    /// Everything in the package's folder, by its name there, as an earlier start left it: its records, and what its
    /// machine wrote. Nothing of it is what a start would put there.
    fn an_earlier_start(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        for name in [
            "intuence-log.txt",
            "intuence-log-before.txt",
            "run/test-disk.img",
            "run/firmware-variables.fd",
            "run/firmware-code.fd",
            "run/qemu-said.txt",
        ] {
            let bytes = format!("an earlier start's {name}");
            write(&self.folder().join(name), bytes.as_bytes(), 0o644);
        }
        self.everything()
    }

    fn everything(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        let mut folders = vec![self.folder()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).expect("a folder") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    found.insert(path.clone(), fs::read(&path).expect("a file"));
                }
            }
        }
        found
    }
}

/// `word` in single quotes, so that a shell that reads a line gets it back whole: one of its own ends the quotes,
/// stands behind a backslash, and begins them again.
fn in_quotes(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// A start in a terminal of its own, as a person has one: what is typed there reaches the start as input or as a
/// signal, and what it says is what the person sees. `script` makes the terminal, which macOS and Linux have.
struct Terminal<'a> {
    tester: &'a Tester,
    script: Child,
    said: PathBuf,
    /// The start's options, and the way in which the test stops it, for a wait that was in vain.
    options: String,
    way: Option<String>,
}

/// `root` and all processes that come from it, by a table with a number, a parent's number, a state, an age and a program
/// on each line. A line for each of them, with the program's name alone: no folder of a person's, and no arguments, since
/// the log of a red run can get into a public text.
fn processes_from(root: u32, table: &str) -> String {
    let mut rows = Vec::new();
    for line in table.lines() {
        let mut words = line.split_whitespace();
        let mut number = || words.next()?.parse::<u32>().ok();
        let (Some(process), Some(parent)) = (number(), number()) else {
            continue;
        };
        let (Some(state), Some(age)) = (words.next(), words.next()) else {
            continue;
        };
        let program = words.collect::<Vec<_>>().join(" ");
        let name = program.rsplit('/').next().unwrap_or_default();
        let row = format!("  {process} {parent} {state} {age} {name}\n");
        rows.push((process, parent, row));
    }
    let mut own = vec![root];
    let mut at = 0;
    while let Some(&of) = own.get(at) {
        for (process, parent, _) in &rows {
            if *parent == of && !own.contains(process) {
                own.push(*process);
            }
        }
        at += 1;
    }
    rows.retain(|(process, ..)| own.contains(process));
    if rows.is_empty() {
        return "  none\n".to_owned();
    }
    rows.into_iter().map(|(.., row)| row).collect()
}

impl<'a> Terminal<'a> {
    fn runs(tester: &'a Tester, start: &Command) -> Self {
        let mut script = Command::new("/usr/bin/script");
        script.env_clear();
        for (name, value) in start.get_envs() {
            script.env(name, value.expect("a value"));
        }
        let words = std::iter::once(start.get_program()).chain(start.get_args());
        if cfg!(target_os = "macos") {
            script.args(["-q", "/dev/null"]).args(words);
        } else {
            let quoted = words.map(|word| in_quotes(word.to_str().expect("UTF-8")));
            // No shell between `script` and the start, which would get Ctrl+C too.
            let line = format!("exec {}", quoted.collect::<Vec<_>>().join(" "));
            script.args(["-q", "-e", "-c", &line, "/dev/null"]);
        }
        let said = tester.root.join("terminal");
        let script = script
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(fs::File::create(&said).expect("a file"))
            .spawn()
            .expect("a terminal");
        Self {
            tester,
            script,
            said,
            options: "options not told".to_owned(),
            way: None,
        }
    }

    /// [`Tester::in_vain`] of this start, for `what` that didn't come within 30 s.
    fn in_vain(&self, what: &str, since: Instant) -> String {
        let way = self.way.as_deref().unwrap_or("a way not told");
        let which = format!("{}, to be stopped by {way}", self.options);
        let what = format!("{what} within 30 s");
        let root = self.script.id();
        self.tester
            .in_vain(&what, &which, since, &self.said(), root)
    }

    /// One with a shell between the terminal and the start, as a person has one, so that the terminal outlives the
    /// start. Without it the terminal goes when the start ends, and takes a machine that was left running with it: a
    /// test would then miss that machine (TASKS item 424). The shell catches what is typed and does nothing with it. It
    /// does not ignore it, since what it starts would then ignore it too.
    fn shelled(tester: &'a Tester, options: &[&str]) -> Self {
        let start = tester.command(options);
        let mut between = Command::new("/bin/sh");
        between
            .args([
                "-c",
                "trap : INT QUIT; \"$0\" \"$@\"; printf '\\nended: %s\\n' $?; read -r enter",
            ])
            .arg(start.get_program())
            .args(start.get_args());
        for (name, value) in start.get_envs() {
            between.env(name, value.expect("a value"));
        }
        Self::runs(tester, &between).with(options)
    }

    /// One that waits for Enter, with everything said that comes before it.
    fn waits(tester: &'a Tester, options: &[&str]) -> Self {
        Self::runs(tester, &tester.command(options))
            .with(options)
            .asks()
    }

    /// This one, with its options told.
    fn with(mut self, options: &[&str]) -> Self {
        self.options = format!("{options:?}");
        self
    }

    /// This one, once it waits for Enter.
    fn asks(self) -> Self {
        let since = Instant::now();
        let asked = comes(|| self.said().ends_with("press Control+C.\n"));
        assert!(
            asked,
            "{}",
            self.in_vain("the question did not happen", since)
        );
        self
    }

    fn said(&self) -> String {
        let said = fs::read(&self.said).unwrap_or_default();
        String::from_utf8_lossy(&said).replace('\r', "")
    }

    fn types(&mut self, keys: &str) {
        let input = self.script.stdin.as_mut().expect("its input");
        input.write_all(keys.as_bytes()).expect("its input");
    }

    /// Holds Control+C down for three seconds, or until the start has ended.
    fn holds(&mut self) {
        for _ in 0..60 {
            if self.said().contains("\nended: ") {
                break;
            }
            self.types("\x03");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Sends `name` to the start itself, and not to what it started.
    fn gets(&self, name: &str) {
        let start = self.tester.file("run/process");
        let start = String::from_utf8(start).expect("its number");
        assert!(signal(&format!("-{name}"), start.trim()));
    }

    /// How it ended, which must be soon.
    fn ends(mut self) -> Ended {
        let since = Instant::now();
        for _ in 0..300 {
            if let Some(status) = self.script.try_wait().expect("its end") {
                return Ended {
                    status: status.code(),
                    said: self.said(),
                };
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let told = self.in_vain("it did not end", since);
        let _ = self.script.kill();
        panic!("{told}");
    }

    /// How the start in a terminal of [`Terminal::shelled`] ended, which must be soon, and whether its machine still
    /// ran then. Both are looked at while the terminal is open, and only then does the shell in it get its Enter.
    fn ends_while_open(self) -> (Ended, bool) {
        self.ends_while_open_after(Duration::ZERO)
    }

    /// The same, where what the start ran may take `patience` to go once the start has ended. Nothing is ended in that
    /// time: a program that was really left would otherwise be taken for one that went.
    fn ends_while_open_after(mut self, patience: Duration) -> (Ended, bool) {
        let ended = |said: String| {
            let (said, status) = said.rsplit_once("\nended: ")?;
            let status = status.strip_suffix('\n')?.parse().ok()?;
            Some(Ended {
                status: Some(status),
                said: said.to_string(),
            })
        };
        let since = Instant::now();
        for _ in 0..300 {
            if let Some(ended) = ended(self.said()) {
                let since = Instant::now();
                while since.elapsed() < patience && self.tester.machine_is_there() {
                    std::thread::sleep(Duration::from_millis(100));
                }
                let left = self.tester.machine_runs();
                self.types("\n");
                self.ends();
                return (ended, left);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        // Before the machine and the terminal are ended.
        let told = self.in_vain("it did not end", since);
        let left = self.tester.machine_runs();
        let _ = self.script.kill();
        panic!("{told}Its machine ran: {left}");
    }
}

/// On Linux `script` gives its words to a shell as one line. Each has to get there whole, also one with a quote in it,
/// as [`Terminal::shelled`] has one: without that the line falls apart, and no start begins (TASKS item 424).
#[test]
fn a_shell_gets_each_word_in_quotes_whole() {
    let words = [r"it's one \n word, \", "", r#"'"$0"' $? #"#];
    let line = words.map(in_quotes).join(" ");
    let line = format!("for word in {line}; do printf '<%s>\\n' \"$word\"; done");
    let whole = words.map(|word| format!("<{word}>\n")).concat();
    for shell in shells() {
        let output = Command::new(shell).args(["-c", &line]).output();
        let told = String::from_utf8(output.expect("a shell").stdout).expect("UTF-8");
        assert_eq!(told, whole, "{shell}: {line}");
    }
}

/// The ways to stop a start: Control+C, the same twice, Control+Backslash, a terminal's window that closes, and a
/// program that ends it.
const WAYS: [&str; 5] = ["\x03", "\x03\x03", "\x1c", "HUP", "TERM"];

/// One more, for the test of it alone: Control+C held down.
const HELD: &str = "held";

/// Stops a start with `options` in the way `how`, once its machine runs, in a terminal that outlives it. Nothing may be
/// left running, and its file of who runs from the folder must be gone.
fn stopped(tester: &Tester, options: &[&str], how: &str) -> Ended {
    stopped_after(tester, options, how, Duration::ZERO)
}

/// How long a program that a start only asked something may take to go, once that start has ended (TASKS item 455). On
/// GitHub's Linux it was now and then still there, after Control+Backslash. That it was busy with the dump that this
/// key asks for is a guess.
///
/// It is for no start that began a machine: such a start says that its machine is gone, so it has to be. And it is over
/// long before the program of [`takes_a_minute`] ends by itself, also where the start took all of the 30 s that it has
/// to end. So one that is really left is still there then.
const TO_GO: Duration = Duration::from_secs(10);

/// [`stopped`], where what the start ran may take `patience` to go.
fn stopped_after(tester: &Tester, options: &[&str], how: &str, patience: Duration) -> Ended {
    let _ = fs::remove_file(tester.pid());
    let mut terminal = Terminal::shelled(tester, options);
    terminal.way = Some(format!("{how:?}"));
    if options.contains(&"--full-screen") {
        terminal = terminal.asks();
        terminal.types("\n");
    }
    let since = Instant::now();
    let began = comes(|| fs::read_to_string(tester.pid()).is_ok_and(|pid| pid.ends_with('\n')));
    assert!(
        began,
        "{}",
        terminal.in_vain("the machine's start did not happen", since)
    );
    match how {
        "HUP" | "TERM" => terminal.gets(how),
        HELD => terminal.holds(),
        keys => terminal.types(keys),
    }
    let (ended, left) = terminal.ends_while_open_after(patience);
    assert!(
        !left,
        "{}, {options:?}, {how:?}: the machine was left running {} s after the start's end: {}",
        tester.shell,
        patience.as_secs(),
        ended.said
    );
    for name in ["run/process", "run/machine"] {
        assert!(
            !tester.folder().join(name).exists(),
            "{}, {options:?}: {name}",
            tester.shell
        );
    }
    no_row_of_the_shell_s(&ended);
    ended
}

/// Fails where a shell said on the terminal how a program behind it ended, as bash does: with the start file's name, the
/// number of a line of it, and the words of the start (TASKS item 443).
fn no_row_of_the_shell_s(ended: &Ended) {
    assert!(!ended.said.contains(": line "), "{}", ended.said);
}

/// What the program in QEMU's place does in a start that somebody stops: it has `finished`; it is `slow`, and writes the
/// last of its record only when it is asked to end, a second later; it is `early`, at its first checks; the system has
/// stopped for a `reason` that its record says; or it has finished and is `loud`, and ends with words and an error of
/// its own when it is asked to end.
fn machine(tester: &Tester, how: &str) -> String {
    let record = "printf 'a: first\\r\\nkernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\n' >intuence-log.txt";
    let end = concat!(
        "printf 'kernel: the end\\r\\n",
        ended_well!(),
        "' >>intuence-log.txt"
    );
    let number = format!("echo $$ >'{}'", tester.pid().display());
    // A minute, as the others: one that a failed test leaves behind ends by itself.
    let runs = "i=0; while [ $i -lt 600 ]; do i=$((i + 1)); sleep 0.1; done";
    match how {
        "finished" => format!("{record}; {end}; {number}; exec sleep 60"),
        "slow" => format!(
            "{record}; ends() {{ sleep 1; {end}; exit 0; }}; trap ends TERM; {number}; {runs}"
        ),
        "early" => format!("{record}; {number}; exec sleep 60"),
        "reason" => {
            let last = format!("{TOO_LITTLE}50{TOO_LITTLE_AT_MOST}104 MiB");
            halts_after(&["a: first", NO_REGION, &last], &tester.pid())
        }
        "loud" => format!(
            "{record}; {end}; ends() {{ echo 'terminating on signal 15' >&2; exit 1; }}; trap ends TERM; {number}; {runs}"
        ),
        other => panic!("no machine {other}"),
    }
}

/// The two files of [`Tester::is_a_linux_pc`].
struct LinuxPc {
    kvm: PathBuf,
    processor: PathBuf,
}

impl LinuxPc {
    /// Its processor has `flags`, by Linux's names.
    fn has(&self, flags: &str) {
        let text = format!("processor\t: 0\nflags\t\t: vme {flags} ht\n");
        write(&self.processor, text.as_bytes(), 0o644);
    }

    /// Everybody may use KVM, and the processor has what the system needs.
    fn lends_its_processor(&self) {
        self.has(&PROCESSOR_NEEDS.map(|(_, linux)| linux).join(" "));
        write(&self.kvm, b"", 0o600);
    }
}

fn write(path: &Path, bytes: &[u8], mode: u32) {
    fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
    let _ = fs::remove_file(path);
    fs::write(path, bytes).expect("a file");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
}

/// Puts `files` in `folder`, each over the one of its name that is there.
fn unpack(files: &[Entry], folder: &Path) {
    for file in files {
        let mode = if file.executable { 0o755 } else { 0o644 };
        write(&folder.join(&file.name), &file.bytes, mode);
    }
}

fn parts() -> Parts {
    let file = |name: &str, bytes: &[u8]| Entry {
        name: name.into(),
        bytes: bytes.into(),
        executable: false,
    };
    Parts {
        identity: Identity {
            release: "The System 1.2.3, build 0".into(),
            commit: "0123456789abcdef".into(),
            compiler: "rustc 9".into(),
        },
        texts: Texts {
            name: "The System".into(),
            version: "Alpha 1 (1.2.3-alpha.1)".into(),
            snapshot: ", a development snapshot".into(),
            label: contents::Label::Unmarked,
            limits: vec!["Never use it for $(real) data.".into()],
            result: RESULT.into(),
            passed: PASSED.into(),
            expected: EXPECTED.into(),
            parts: PARTS.into(),
            verdict: VERDICT.into(),
            last_line: LAST_LINE.into(),
            late: LATE.into(),
            picture: PICTURE.into(),
            taken_back: TAKEN_BACK.into(),
            timer_wrong: TIMER_WRONG.into(),
            too_little: TOO_LITTLE.into(),
            too_little_at_most: TOO_LITTLE_AT_MOST.into(),
            too_little_free: TOO_LITTLE_FREE.into(),
            unmeasured: UNMEASURED.into(),
            unmeasured_text: UNMEASURED_ROWS.map(String::from).to_vec(),
            empty: EMPTY.into(),
            unchecked: UNCHECKED.into(),
            keys_came: KEYS_CAME.into(),
            again: AGAIN.into(),
            report: REPORT.into(),
            again_text: AGAIN_ROWS.map(String::from).to_vec(),
            program: PROGRAM,
            lost: &LOST,
            stops: STOPS,
        },
        boot: vec![file("EFI/BOOT/BOOTX64.EFI", b"loader")],
        test_disk: b"disk".into(),
        network: vec![file("initramfs.tar", b"tar")],
        licences: vec![file("LICENSE-MIT", b"mit")],
        lock: String::new(),
    }
}

/// [`parts`] of another build: another commit, another version, and other bytes in each file that a build makes.
fn parts_of_another_build() -> Parts {
    let mut parts = parts();
    parts.identity.release = "The System 1.2.4, build 0".into();
    parts.identity.commit = "fedcba9876543210".into();
    parts.texts.version = "Alpha 1 (1.2.4-alpha.1)".into();
    parts.test_disk.push(b'2');
    for file in parts.boot.iter_mut().chain(&mut parts.network) {
        file.bytes.push(b'2');
    }
    parts
}

/// A firmware list in the form QEMU's are, for `code` in `@ROOT@`.
fn list(code: &str, mode: &str, features: &str) -> String {
    format!(
        r#"{{
    "description": "UEFI firmware for x86_64",
    "interface-types": [ "uefi" ],
    "mapping": {{
        "device": "flash",
        "mode": "{mode}",
        "executable": {{
            "filename": "@ROOT@/{code}",
            "format": "raw"
        }},
        "nvram-template": {{
            "format" : "raw",
            "filename" : "@ROOT@/variables.fd"
        }}
    }},
    "targets": [ {{ "architecture": "x86_64", "machines": [ "pc-i440fx-*", "pc-q35-*" ] }} ],
    "features": [ "acpi-s3", {features} "verbose-dynamic" ]
}}
"#
    )
}

/// Every shell of this host that can be a person's `sh`.
fn shells() -> Vec<&'static str> {
    ["/bin/sh", "/bin/dash", "/bin/bash"]
        .into_iter()
        .filter(|shell| Path::new(shell).exists())
        .collect()
}

fn in_each_shell(name: &str, test: impl Fn(&Tester)) {
    for shell in shells() {
        test(&Tester::new(name, shell));
    }
}

/// Where in `words` an option's value is.
fn value<'a>(words: &'a [String], option: &str, starts: &str) -> &'a str {
    words
        .windows(2)
        .find(|pair| pair[0] == option && pair[1].starts_with(starts))
        .map_or("", |pair| &pair[1])
}

#[test]
fn a_start_without_a_window_ends_by_itself_and_says_how() {
    in_each_shell("headless", |tester| {
        let ended = tester.starts(&["--headless", "--software"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&[
            "The System, Alpha 1 (1.2.3-alpha.1), a development snapshot\n",
            "  * Never use it for $(real) data.\n",
            &format!("QEMU: 9.0.4. The System was tested with {TESTED}.\n"),
            "Processor: QEMU's software processor,\nwhich is much slower than your computer's own.\n",
            "\nIt is running without a window, and ends when it has finished or has stopped.\nTo leave before, press Ctrl+C. If nothing happens, press it again.\n",
            &format!("{ITS_RESULT}The full record is in "),
        ]);
        // Nobody is told where to look for a window that isn't there, nor of keys that nobody can press in it.
        for words in [
            "behind other windows",
            "Press no key",
            "a list to choose from",
        ] {
            assert!(!ended.said.contains(words), "{words}: {}", ended.said);
        }
        let given = tester.given();
        assert_eq!(value(&given, "-name", ""), "The System");
        assert_eq!(value(&given, "-display", ""), "none");
        assert_eq!(value(&given, "-serial", ""), "file:intuence-log.txt");
        assert_eq!(value(&given, "-cpu", ""), "max");
        // QEMU gets a copy of its firmware's code, and only reads it. So it isn't told where that file lies, which can
        // hold the person's name (TASKS item 390).
        assert_eq!(
            value(&given, "-drive", "if=pflash,format=raw,readonly=on,"),
            "if=pflash,format=raw,readonly=on,file=run/firmware-code.fd"
        );
        assert_eq!(tester.file("run/firmware-code.fd"), b"code, 1.fd");
        // What the machine writes is a copy, which it can write to whatever the first one's mode is.
        assert_eq!(tester.file("run/firmware-variables.fd"), b"variables");
        assert_eq!(tester.file("run/test-disk.img"), b"disk");
        // QEMU's template was there, so that is what was copied, and the start file says so in run/, by its name
        // (TASKS item 389).
        assert_eq!(
            tester.file("run/firmware-variables-from.txt"),
            b"QEMU's own template, variables.fd\n"
        );
        for name in ["firmware-variables.fd", "test-disk.img"] {
            let copy = fs::metadata(tester.folder().join("run").join(name)).expect("the copy");
            assert_ne!(copy.permissions().mode() & 0o200, 0, "{name}");
        }
        assert!(!tester.folder().join("run/process").exists());
        // The next start keeps this record.
        let first = tester.file("intuence-log.txt");
        assert_eq!(tester.starts(&["--headless"]).status, Some(0));
        assert_eq!(tester.file("intuence-log-before.txt"), first);
    });
}

/// TASKS item 389, choice 2b: a QEMU whose list names a template it does not have, as QEMU 11.2's does, gets the
/// package's one store, QEMU 11.1.3's own template, for a code file of the one length it carries a store for. Each start
/// copies it afresh: what the machine wrote to the copy is gone at the next start, and the package's own store is never
/// written to.
#[test]
fn a_qemu_without_a_template_gets_the_package_s_store() {
    in_each_shell("no-template", |tester| {
        let files = tester.root.join("firmware");
        fs::remove_file(files.join("variables.fd")).expect("the template");
        let (code, store) = FIRMWARE_LAYOUT;
        let length = usize::try_from(code).expect("a length");
        write(&files.join("code, 1.fd"), &vec![0x5A; length], 0o444);
        let name = format!("firmware-variables/{}", contents::empty_store(store));
        let packaged = tester.file(&name);
        assert_eq!(packaged.len(), usize::try_from(store).unwrap());
        assert!(packaged.iter().any(|&b| b != 0xFF), "the store is erased");
        for start in ["first", "second"] {
            let ended = tester.starts(&["--headless", "--software"]);
            assert_eq!(ended.status, Some(0), "{start}: {}", ended.said);
            assert_eq!(
                tester.file("run/firmware-variables.fd"),
                packaged,
                "{start}"
            );
            assert_eq!(
                tester.file("run/firmware-variables-from.txt"),
                format!("{name}\n").into_bytes()
            );
            // What a machine writes to its copy, which the next start must not find.
            fs::write(
                tester.folder().join("run/firmware-variables.fd"),
                b"written by the machine",
            )
            .expect("the copy");
            assert_eq!(tester.file(&name), packaged, "{name} was written to");
        }
        let given = tester.given();
        assert_eq!(
            value(&given, "-drive", "if=pflash,format=raw,readonly=on,"),
            "if=pflash,format=raw,readonly=on,file=run/firmware-code.fd"
        );
        assert_eq!(tester.file("run/firmware-code.fd"), vec![0x5A; length]);
    });
}

/// TASKS item 389, choice 2b: a code file of any length but the one the package carries a store for is refused, in the
/// HCI Architect's words (`t389-2b-size-refusal-2.md`) with its length and QEMU's version, and the machine is not
/// started: the README's 1 and 2 MB layouts, one block short of the 4 MB one, one block over, one byte over, and a file
/// of four bytes.
#[test]
fn a_code_file_of_another_length_is_refused_with_its_length() {
    in_each_shell("other-length", |tester| {
        let files = tester.root.join("firmware");
        fs::remove_file(files.join("variables.fd")).expect("the template");
        let four_mb = usize::try_from(FIRMWARE_LAYOUT.0).unwrap();
        for length in [
            917_504,
            1_966_080,
            four_mb - 4096,
            four_mb + 4096,
            four_mb + 1,
            4,
        ] {
            write(&files.join("code, 1.fd"), &vec![0x5A; length], 0o444);
            let ended = tester.starts(&["--headless", "--software"]);
            assert_eq!(ended.status, Some(1), "{length}: {}", ended.said);
            let rows = format!(
                "\nQEMU's UEFI firmware for x86-64 is here, but not the file for its settings.\nThis folder has one of its own, but only for firmware of {four_mb} bytes,\nand yours is {length} bytes. Please get QEMU the way START-HERE.txt says.\nIf yours came that way, please report it, with your QEMU's version, 9.0.4.\nSTART-HERE.txt says how.\n\nThe System was not started.\n"
            );
            assert!(ended.said.ends_with(&rows), "{length}: {}", ended.said);
            assert_eq!(tester.given(), [""; 0], "{length}: QEMU was started");
            assert!(!tester.folder().join("run/firmware-variables.fd").exists());
        }
    });
}

/// TASKS item 389, the coordinating session's condition: what a start copied for the firmware's variables is named in
/// run/ by its name alone, never its path, since a path can hold the person's own name and a report is public. The
/// firmware here lies in a folder like a person's home, and nothing of that folder's path is in the file: neither with
/// QEMU's template, nor with the package's empty store where the template is gone.
#[test]
fn what_was_copied_is_named_and_never_by_its_path() {
    in_each_shell("named", |tester| {
        let home = tester.root.join("home").join("a-person").join("qemu");
        let code = usize::try_from(FIRMWARE_LAYOUT.0).expect("a length");
        write(&home.join("code, 1.fd"), &vec![0x5A; code], 0o444);
        write(&home.join("variables.fd"), b"variables", 0o444);
        // Named to come before the other list, as QEMU's documents say lists are read.
        let listed =
            list("code, 1.fd", "split", "").replace("@ROOT@", home.to_str().expect("UTF-8"));
        write(
            &tester.lists().join("10-home.json"),
            listed.as_bytes(),
            0o644,
        );
        let mut said = Vec::new();
        for (how, expected) in [
            ("with its template", "QEMU's own template, variables.fd\n"),
            ("without it", "firmware-variables/528k.fd\n"),
        ] {
            if how == "without it" {
                fs::remove_file(home.join("variables.fd")).expect("the template");
            }
            let ended = tester.starts(&["--headless", "--software"]);
            assert_eq!(ended.status, Some(0), "{how}: {}", ended.said);
            // It is that folder's firmware, and no word that QEMU is given names the folder (TASKS item 390).
            assert_eq!(tester.file("run/firmware-code.fd"), vec![0x5A; code]);
            let given = tester.given();
            assert!(
                !given.iter().any(|word| word.contains("a-person")),
                "{given:?}"
            );
            let named =
                String::from_utf8(tester.file("run/firmware-variables-from.txt")).expect("UTF-8");
            assert_eq!(named, expected, "{how}");
            said.push(named);
        }
        for named in said {
            for path in [
                "a-person",
                "/home",
                "/Users",
                "C:\\",
                tester.root.to_str().expect("UTF-8"),
            ] {
                assert!(!named.contains(path), "{named:?} has {path:?}");
            }
            assert!(
                !named.starts_with('/') && !named.contains('\\'),
                "{named:?}"
            );
        }
    });
}

#[test]
fn a_start_with_a_window_takes_the_one_qemu_has() {
    let mac = "To see it fill your screen, close that window and start it again,\nwith --full-screen after start.sh.\nIt keeps its shape, so a wider screen, such as 16:9, shows black bands\nat the sides.\nPlease do not click its green button: it does not make the page larger,\nand it hides the window's buttons.\n";
    let gtk = "To make it larger or smaller, wait for the typing program. Then press Ctrl, Alt\nand the plus or the minus key together.\n";
    let back = [
        "Your mouse pointer can leave the window, whatever its title says.\nIf not, press Control, Option and G together, at any time.\n",
        "Your mouse pointer can leave the window, whatever its title says.\nIf not, press Ctrl, Alt and G together, at any time.\n",
    ];
    for (displays, window, size, keys) in [
        (
            "none\ncurses\ncocoa\ndbus",
            "cocoa,show-cursor=on",
            mac,
            back[0],
        ),
        ("none\ngtk\nsdl\negl-headless", "gtk", gtk, back[1]),
        ("sdl\nnone", "sdl,show-cursor=on", "", back[1]),
    ] {
        let tester = Tester::new("window", "/bin/sh");
        tester.has_qemu(&FINISHES.replace("; exec sleep 60", ""), displays);
        let ended = tester.starts(&[]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&[
            "\nIt is running in its own window. To leave, close that window.\nIf you do not see it, it may be behind other windows or on another desktop.\nPress no key in it until the typing program comes.\nIf settings or a list to choose from appear, close that window and start again.\n",
            "checked itself and finished",
        ]);
        assert_eq!(value(&tester.given(), "-display", ""), window);
        for (words, told) in [(mac, size), (gtk, size), (back[0], keys), (back[1], keys)] {
            assert_eq!(ended.said.contains(words), words == told, "{}", ended.said);
        }
    }
    let tester = Tester::new("no-window", "/bin/sh");
    tester.has_qemu(FINISHES, "none\ngtk-of-another-kind\ncurses");
    let words = ["no window of its own", "sh start.sh --headless"];
    tester.starts(&[]).refused(&words);
    assert_eq!(tester.given(), [""; 0]);
}

/// What QEMU is given for the machine in every start, a word on a line, behind the processor's own words and before
/// the window's.
const MACHINE: &str = "\
-nodefaults
-no-user-config
-no-reboot
-name
The System
-m
512M
-smp
2
-object
memory-backend-ram,id=onuma0,size=256M
-object
memory-backend-ram,id=onuma1,size=256M
-numa
node,nodeid=0,memdev=onuma0
-numa
node,nodeid=1,memdev=onuma1
-numa
dist,src=0,dst=1,val=21
-drive
if=pflash,format=raw,readonly=on,file=run/firmware-code.fd
-drive
if=pflash,format=raw,file=run/firmware-variables.fd
-device
intel-iommu,intremap=on,eim=on
-drive
if=none,id=nvme0,format=raw,file=run/test-disk.img
-device
nvme,serial=TESTDISK0001,drive=nvme0
-netdev
user,id=net0,restrict=on,tftp=net
-device
virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on
-drive
if=none,id=boot,format=raw,readonly=on,file=fat:boot
-device
virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0
-vga
std
-device
qemu-xhci,id=usb
-device
usb-tablet,bus=usb.0
-device
i8042
";
const SOFTWARE: &str = "-machine\nq35,i8042=off\n-cpu\nmax\n";
const KVM: &str = "-machine\nq35,i8042=off,accel=kvm,kernel-irqchip=split\n-cpu\nhost\n";

/// Every start, with every word that QEMU gets. `--full-screen` adds two settings to a Mac's window and changes no
/// other start.
#[test]
fn each_start_gives_qemu_these_words_and_no_other() {
    const FILLED: &str = "cocoa,show-cursor=on,zoom-to-fit=on,full-screen=on";
    for (options, pc, displays, processor, window) in [
        (&[][..], false, "cocoa", SOFTWARE, "cocoa,show-cursor=on"),
        (
            &["--software"],
            false,
            "cocoa",
            SOFTWARE,
            "cocoa,show-cursor=on",
        ),
        (&["--headless"], false, "cocoa", SOFTWARE, "none"),
        (
            &["--headless", "--software"],
            false,
            "cocoa",
            SOFTWARE,
            "none",
        ),
        (&["--full-screen"], false, "cocoa", SOFTWARE, FILLED),
        (
            &["--full-screen", "--software"],
            false,
            "cocoa",
            SOFTWARE,
            FILLED,
        ),
        (
            &["--software", "--full-screen"],
            false,
            "cocoa",
            SOFTWARE,
            FILLED,
        ),
        (&[], true, "gtk", KVM, "gtk"),
        (&["--software"], true, "gtk", SOFTWARE, "gtk"),
        (&["--headless"], true, "gtk", KVM, "none"),
        (&[], true, "sdl", KVM, "sdl,show-cursor=on"),
    ] {
        let tester = Tester::new("words", "/bin/sh");
        tester.has_qemu(&FINISHES.replace("; exec sleep 60", ""), displays);
        if pc {
            tester.is_a_linux_pc().lends_its_processor();
        }
        let ended = if options.contains(&"--full-screen") {
            let mut terminal = Terminal::waits(&tester, options);
            terminal.types("\n");
            terminal.ends()
        } else {
            tester.starts(options)
        };
        assert_eq!(ended.status, Some(0), "{options:?}: {}", ended.said);
        let expected = format!(
            "{processor}{MACHINE}-display\n{window}\n-monitor\nnone\n-serial\nfile:intuence-log.txt\n"
        );
        let given = fs::read_to_string(tester.root.join("given")).expect("its words");
        assert_eq!(given, expected, "{options:?} with {displays}");
    }
}

/// What a start that fills the screen says before it does, as the last thing in the terminal while it waits.
const LEAVE: &str = "
In full screen, a Mac hides the window's buttons.
To leave, press Command+Tab to come back to this window, and then Control+C.
Once it fills your screen, press no key until the typing program comes.
If settings or a list to choose from appear, leave as above and start again.
Press Enter, and it fills your screen. To stop now, press Control+C.
";
const NOT_STARTED: &str = "\nStopped. The System was not started.\n";
/// How the rows begin of a start whose window is gone before a result came, and of one that its person stopped in a
/// window: who only wanted to leave hears first that nothing is wrong (TASKS item 428). The first one's third row is for
/// whoever pressed Ctrl, Alt and Delete (TASKS item 425).
const CLOSED: &str = "\
There is no result, because the window closed before it came.
If you closed it to leave, nothing is wrong.
Ctrl, Alt and Delete can restart the simulated computer, and the window closes.
";
const LEFT: &str = "\
Stopped.
There is no result, because you left before it came.
If you only wanted to leave, nothing is wrong.
";
/// The rest of each, and of each where nothing had come into the record. All of it is advice, which a start file that was
/// changed does not give: the row on what to do after those keys too.
const CLOSED_ROWS: &str = "\
If you pressed them, please start it again.
Did it close by itself, had no new dot come for 2 minutes, or had its page
given way to small technical lines? Then please keep intuence-log.txt, which
says how far it came, and try again: each start is a new one.
If that happens again, please report it. START-HERE.txt says how.
";
const LEFT_ROWS: &str = "\
Had no new dot come for 2 minutes, or had its page given way to small
technical lines? Then please keep intuence-log.txt, which says how far it
came, and try again: each start is a new one.
If that happens again, please report it. START-HERE.txt says how.
";
const CLOSED_UNRECORDED_ROWS: &str = "\
If you pressed them, please start it again.
It had written no record yet. If it closed by itself, or had shown nothing
for 2 minutes, please start it again: each start is a new one.
If that happens again, please report it. START-HERE.txt says how.
";
const LEFT_UNRECORDED_ROWS: &str = "\
It had written no record yet. If it had shown nothing for 2 minutes,
please start it again: each start is a new one.
If that happens again, please report it. START-HERE.txt says how.
";
/// The rows of a system that stopped after its checks had finished, and what to do then (TASKS item 428).
const STOPPED_AFTER: &str = "\
The System finished its checks, and then it stopped by itself.
That is a fault, even if every check passed.
What it said last is at the end of its record, intuence-log.txt.
";
const STOPPED_AFTER_ROWS: &str = "Please keep that file and report it. START-HERE.txt says how.\n";
/// What the terminal says under its first line where a machine without a window ended by itself before the system had
/// finished, and the record gives no reason.
const UNFINISHED: &str = "\
Did it end by itself, had no new dot come for 2 minutes, or had its page given
way to small technical lines? Then please keep intuence-log.txt, which says how
far it came, and try again: each start is a new one.
";

/// The screen hides Terminal's window, so a person has to have read how to leave. The lines come first, then the wait
/// for Enter, and only then what is the machine's: until then nothing of an earlier start has changed.
#[test]
fn a_full_screen_waits_for_enter_before_anything_is_touched() {
    in_each_shell("full-screen", |tester| {
        let mut before = tester.an_earlier_start();
        tester.has_qemu(&FINISHES.replace("; exec sleep 60", ""), "none\ncocoa");
        let mut terminal = Terminal::waits(tester, &["--full-screen"]);
        assert!(terminal.said().ends_with(LEAVE), "{}", terminal.said());
        std::thread::sleep(Duration::from_secs(1));
        assert_eq!(tester.given(), [""; 0], "QEMU was started without Enter");
        // The start's own number is there for as long as the start is.
        let mut now = tester.everything();
        assert!(now.remove(&tester.folder().join("run/process")).is_some());
        assert_eq!(now, before);

        terminal.types("\n");
        let ended = terminal.ends();
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        assert_ne!(tester.given(), [""; 0]);
        assert!(
            ended
                .said
                .contains(&format!("{ITS_RESULT}The full record is in ")),
            "{}",
            ended.said
        );
        // The record of the earlier start is kept, as in any start.
        assert_eq!(
            before.remove(&tester.folder().join("intuence-log.txt")),
            Some(tester.file("intuence-log-before.txt"))
        );
        // Nothing that is about a window with a title and a frame, and nothing twice.
        for words in [
            "its own window",
            "behind other windows",
            "close that window",
            "pointer",
            "green button",
        ] {
            assert!(!ended.said.contains(words), "{words}: {}", ended.said);
        }
        assert_eq!(ended.said.matches("Control+C").count(), 2, "{}", ended.said);
    });
}

/// Control+C and Control+Backslash, a word and Enter, the end of the input, with or without a word before it, a window
/// that closes and a program that ends it. Each leaves everything as it was.
#[test]
fn a_full_screen_that_is_stopped_before_enter_leaves_everything_as_it_was() {
    in_each_shell("stopped-before", |tester| {
        let before = tester.an_earlier_start();
        for how in [
            "\x03",
            "\x1c",
            "no\n",
            "yes\n\n",
            "\x04",
            "yes\x04\x04",
            "HUP",
            "TERM",
        ] {
            let mut terminal = Terminal::waits(tester, &["--full-screen"]);
            match how {
                "HUP" | "TERM" => terminal.gets(how),
                keys => terminal.types(keys),
            }
            let ended = terminal.ends();
            assert_eq!(ended.status, Some(130), "{how:?}: {}", ended.said);
            assert!(ended.said.ends_with(NOT_STARTED), "{how:?}: {}", ended.said);
            assert_eq!(tester.given(), [""; 0], "{how:?}: QEMU was started");
            assert_eq!(tester.everything(), before, "{how:?}");
        }
    });
}

/// A start that was stopped at `place`, before its machine ran, in the way `how`: 130 never comes without "Stopped."
/// (TASKS item 428). It blames nothing that the stop itself cut short.
fn was_not_started(tester: &Tester, ended: &Ended, place: &str, how: &str) {
    let what = format!("{}, {place}, {how:?}: {}", tester.shell, ended.said);
    assert_eq!(ended.status, Some(130), "{what}");
    assert!(ended.said.ends_with(NOT_STARTED), "{what}");
    for never in ["damaged", "which version"] {
        assert!(!ended.said.contains(never), "{what}");
    }
    assert_eq!(tester.given(), [""; 0], "QEMU was started: {what}");
    assert!(!tester.folder().join("run/process").exists(), "{what}");
}

/// A program that writes its number, as [`stopped`] waits for it, and then takes a minute.
fn takes_a_minute(tester: &Tester) -> String {
    let pid = tester.pid();
    format!("#!/bin/sh\necho $$ >'{}'\nexec sleep 60\n", pid.display())
}

/// Before it has the folder for itself: its file of who runs from there is not written yet.
#[test]
fn a_start_that_is_stopped_while_its_files_are_checked_says_so() {
    in_each_shell("stopped-checking", |tester| {
        let checks = tester.qemu().with_file_name("shasum");
        write(&checks, takes_a_minute(tester).as_bytes(), 0o755);
        for keys in ["\x03", "\x1c"] {
            let ended = stopped_after(tester, &["--headless"], keys, TO_GO);
            was_not_started(tester, &ended, "the check of the files", keys);
        }
    });
}

/// Once it has the folder for itself. A shell acts on a signal only when the program that it waits for has ended, so the
/// program in QEMU's place sends the two that no key sends, and then says its version.
#[test]
fn a_start_that_is_stopped_while_qemu_says_its_version_says_so() {
    in_each_shell("stopped-asking", |tester| {
        write(&tester.qemu(), takes_a_minute(tester).as_bytes(), 0o755);
        for keys in ["\x03", "\x1c"] {
            let ended = stopped_after(tester, &["--headless"], keys, TO_GO);
            was_not_started(tester, &ended, "QEMU's version", keys);
        }
        for name in ["HUP", "TERM"] {
            let sends = format!(
                "#!/bin/sh\nkill -{name} \"$(cat run/process)\"\necho 'QEMU emulator version 9.0.4'\n"
            );
            write(&tester.qemu(), sends.as_bytes(), 0o755);
            let ended = tester.starts(&["--headless"]);
            was_not_started(tester, &ended, "QEMU's version", name);
        }
    });
}

/// The last moment before the machine, without a window, in one, and after Enter for a full screen. Each start goes on
/// that far although the one before it was stopped there.
#[test]
fn a_start_that_is_stopped_right_before_its_machine_says_so() {
    in_each_shell("stopped-last", |tester| {
        tester.script_says_once(
            "# The machine. Every file of it is named from this folder.\n",
            "kill -TERM $$\n",
        );
        for options in [&["--headless"][..], &[], &["--full-screen"]] {
            let mut terminal = Terminal::shelled(tester, options);
            if options.contains(&"--full-screen") {
                terminal = terminal.asks();
                terminal.types("\n");
            }
            let (ended, left) = terminal.ends_while_open();
            assert!(!left, "{options:?}: {}", ended.said);
            was_not_started(
                tester,
                &ended,
                &format!("right before the machine, {options:?}"),
                "TERM",
            );
        }
    });
}

/// Nobody can press Enter where the input is no terminal, whatever is in it. And where the output is none, nobody sees
/// how to leave.
#[test]
fn a_full_screen_without_a_terminal_is_refused() {
    const REFUSED: &str =
        "\nPlease start this in Terminal: --full-screen waits until you press Enter there.\n";
    in_each_shell("no-terminal", |tester| {
        let before = tester.an_earlier_start();
        let enter = tester.root.join("enter");
        write(&enter, b"\n\n", 0o644);
        for input in [
            Stdio::null(),
            fs::File::open(&enter).expect("a file").into(),
        ] {
            let output = tester.command(&["--full-screen"]).stdin(input).output();
            let ended = Ended::new(&output.expect("a shell"));
            ended.refused(&[REFUSED]);
            assert!(!ended.said.contains("Press Enter,"), "{}", ended.said);
            assert_eq!(tester.given(), [""; 0], "QEMU was started");
            assert_eq!(tester.everything(), before);
        }
        let seen = tester.root.join("seen");
        let start = tester.command(&["--full-screen"]);
        let mut unseen = Command::new("/bin/sh");
        unseen
            .args(["-c", "exec \"$@\" >\"$0\""])
            .arg(&seen)
            .arg(start.get_program())
            .args(start.get_args());
        for (name, value) in start.get_envs() {
            unseen.env(name, value.expect("a value"));
        }
        let mut terminal = Terminal::runs(tester, &unseen);
        terminal.types("\n");
        let status = terminal.ends().status;
        let said = fs::read_to_string(&seen).expect("what it said");
        Ended { status, said }.refused(&[REFUSED]);
        assert_eq!(tester.given(), [""; 0], "QEMU was started");
        assert_eq!(tester.everything(), before);
    });
}

/// Once the screen is filled, Control+C in the terminal does what closing the window does: the machine ends, and its
/// result is told of if it had finished, and what to do with its record if it had not. A window that closes and a
/// program that ends the start do the same. So does Control+Backslash, which a shell keeps from what runs behind it.
#[test]
fn a_full_screen_that_is_stopped_ends_the_machine_and_tells_of_its_result() {
    in_each_shell("stopped-after", |tester| {
        for how in WAYS {
            tells_of_its_result(tester, &["--full-screen"], "cocoa", how);
        }
    });
}

/// That a start with `options` and QEMU's window `display`, stopped in the way `how`, tells of its result where the
/// system had finished, or finished as it was asked to end, and says what to do with its record where it had not.
fn tells_of_its_result(tester: &Tester, options: &[&str], display: &str, how: &str) {
    let told = format!("{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n");
    let left = format!("\n{LEFT}{LEFT_ROWS}");
    for (does, status, rows, never) in [
        ("finished", 0, &told, "Stopped."),
        ("slow", 0, &told, "Stopped."),
        ("early", 130, &left, "checked itself"),
    ] {
        tester.has_qemu(&machine(tester, does), display);
        let ended = stopped(tester, options, how);
        let case = format!("{options:?}, {display}, {how:?}, {does}: {}", ended.said);
        assert_eq!(ended.status, Some(status), "{case}");
        assert!(ended.said.ends_with(rows), "{case}");
        assert!(!ended.said.contains(never), "{case}");
    }
}

/// TASKS item 424: in a window too, Control+C in the terminal does what closing the window does, and so do the other
/// ways to stop it, in each window that QEMU can have. Until then the start file died of it, without a row.
#[test]
fn a_start_in_a_window_that_is_stopped_ends_the_machine_and_tells_of_its_result() {
    in_each_shell_at_once("window-stopped", |tester| {
        std::thread::scope(|scope| {
            for display in ["cocoa", "gtk", "sdl"] {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("window-stopped-{display}"), tester.shell);
                    for how in WAYS {
                        tells_of_its_result(&tester, &[], display, how);
                    }
                });
            }
        });
    });
}

/// TASKS item 424: a start in a window that is stopped after the system ended for a reason says that reason, as a full
/// screen does. And what QEMU says and returns because it was asked to end is no error of the start's.
#[test]
fn a_window_that_is_stopped_says_the_reason_and_never_blames_qemu() {
    in_each_shell_at_once("window-reason", |tester| {
        tester.has_qemu(&machine(tester, "reason"), "cocoa");
        let ended = stopped(tester, &[], "\x03");
        assert_eq!(ended.status, Some(130), "{}", ended.said);
        let rows = format!("\nStopped.\n{}{ENOUGH_ROWS}", at_most_rows("50", "104"));
        assert!(
            ended.said.ends_with(&rows),
            "its reason is not said: {}",
            ended.said
        );
        for never in ["There is no result", "nothing is wrong"] {
            assert!(!ended.said.contains(never), "{never}: {}", ended.said);
        }

        tester.has_qemu(&machine(tester, "loud"), "cocoa");
        let ended = stopped(tester, &[], "\x03");
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        // It was asked, and said so.
        assert_eq!(
            tester.file("run/qemu-said.txt"),
            b"terminating on signal 15\n"
        );
        let told = format!("{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n");
        assert!(ended.said.ends_with(&told), "{}", ended.said);
        for never in ["terminating", "QEMU stopped with an error", "Stopped."] {
            assert!(!ended.said.contains(never), "{never}: {}", ended.said);
        }
    });
}

/// TASKS item 424: without a window each way ends the machine too. Control+Backslash did not: the start file died of it,
/// and QEMU, which a shell keeps it from, ran on without a parent.
#[test]
fn a_start_without_a_window_that_is_stopped_leaves_nothing_running() {
    in_each_shell_at_once("headless-stopped", |tester| {
        tester.has_qemu(&machine(tester, "early"), "none");
        for how in WAYS {
            let ended = stopped(tester, &["--headless"], how);
            assert_eq!(ended.status, Some(130), "{how:?}: {}", ended.said);
            let rows = "\nStopped.\nIt had not finished. Its record, intuence-log.txt, says how far it came.\n";
            assert!(ended.said.ends_with(rows), "{how:?}: {}", ended.said);
        }
    });
}

/// TASKS item 443: zsh is a Mac's own shell, and somebody types `zsh start.sh`. It keeps names for itself that `sh` does
/// not. `status` is one, and a start died of it, without a window with its QEMU left running. So each kind of end is
/// tried with zsh here. A host that has no zsh tries nothing.
#[test]
fn a_start_by_zsh_ends_as_any_other() {
    const ZSH: &str = "/bin/zsh";
    if !Path::new(ZSH).exists() {
        println!("not tried: this host has no {ZSH}");
        return;
    }
    let tester = &Tester::new("by-zsh", ZSH);
    let told = format!("{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n");
    let ended = tester.ends_by_itself(&["--headless"], Duration::from_secs(20));
    assert_eq!(ended.status, Some(0), "{}", ended.said);
    assert!(ended.said.ends_with(&told), "{}", ended.said);

    for how in WAYS {
        tells_of_its_result(tester, &[], "cocoa", how);
        tester.has_qemu(&machine(tester, "early"), "none");
        let ended = stopped(tester, &["--headless"], how);
        assert_eq!(ended.status, Some(130), "{how:?}: {}", ended.said);
        ended.said_all(&["\nStopped.\nIt had not finished. "]);
    }

    tester.has_qemu("echo 'no such thing' >&2; exit 1", "cocoa");
    for options in [&["--headless"][..], &[]] {
        let ended = tester.starts(options);
        assert_eq!(ended.status, Some(1), "{options:?}: {}", ended.said);
        ended.said_all(&["\nQEMU stopped with an error. It said:\nno such thing\n"]);
    }
    tester
        .starts(&["--no-such-option"])
        .refused(&["It does not know the option \"--no-such-option\"."]);
}

/// The row of a start that made its QEMU quit, where QEMU did not act on being asked.
const MADE_IT_QUIT: &str =
    "\nQEMU did not quit when asked, so after 15 seconds the start file made it quit.\n";

/// The rows where nobody can say that the QEMU with the number `machine` has ended.
fn may_still_run_rows(machine: &str) -> String {
    format!(
        "\n\
         QEMU may still be running: the start file could not make sure that it ended.\n\
         If you see its window, close it. If it stays, or you see none, nothing is\n\
         urgent: QEMU ends at the latest when you restart your computer.\n\
         It ran as process {machine}. Another program can have that number by now, so\n\
         do not end that process unless you know what it is.\n"
    )
}

/// What the program in QEMU's place does where it ignores every signal that it can: `first`, its number, and a minute.
fn deaf(tester: &Tester, first: &str) -> String {
    format!(
        "trap '' HUP INT QUIT TERM; {first}; echo $$ >'{}'; i=0; while [ $i -lt 60 ]; do i=$((i + 1)); sleep 1; done",
        tester.pid().display()
    )
}

/// TASKS item 443: a QEMU that does not act on being asked to end is made to quit, in a window, in a full screen and
/// without a window, for each way to stop a start. Until then no key got the person out. The result still comes, if
/// there is one.
#[test]
fn a_qemu_that_does_not_end_when_asked_is_made_to_quit() {
    let finished = concat!(
        "printf 'a: first\\r\\nkernel: RESULT: all 84 checks passed.\\r\\nkernel: the end\\r\\n",
        ended_well!(),
        "' >intuence-log.txt"
    );
    in_each_shell_at_once("deaf", |tester| {
        std::thread::scope(|scope| {
            for (name, options, display) in [
                ("window", &[][..], "gtk"),
                ("full", &["--full-screen"][..], "cocoa"),
                ("none", &["--headless"][..], "none"),
            ] {
                for (number, how) in WAYS.into_iter().enumerate() {
                    scope.spawn(move || {
                        let tester = Tester::new(&format!("deaf-{name}-{number}"), tester.shell);
                        tester.has_qemu(&deaf(&tester, ": >intuence-log.txt"), display);
                        let ended = stopped(&tester, options, how);
                        assert_eq!(ended.status, Some(130), "{name}, {how:?}: {}", ended.said);
                        ended.said_all(&[&format!("{MADE_IT_QUIT}\nStopped.\n")]);
                    });
                }
            }
            for (name, options) in [("told", &[][..]), ("told-none", &["--headless"][..])] {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("deaf-{name}"), tester.shell);
                    tester.has_qemu(&deaf(&tester, finished), "gtk");
                    // Without a window the start file asks QEMU to end by itself, once the system has finished.
                    let ended = if name == "told" {
                        stopped(&tester, options, "\x03")
                    } else {
                        tester.ends_by_itself(options, Duration::from_secs(40))
                    };
                    assert_eq!(ended.status, Some(0), "{name}: {}", ended.said);
                    ended.said_all(&[MADE_IT_QUIT, "Its result:\n  all 84 checks passed.\n"]);
                    assert!(!ended.said.contains("Stopped."), "{name}: {}", ended.said);
                    no_row_of_the_shell_s(&ended);
                });
            }
        });
    });
}

/// TASKS item 443: where `ps` cannot say whose the number is, or shows another program, the start file ends nothing. It
/// still ends itself after both its waits, of 25 seconds in all, says that QEMU may still run, and leaves the number for
/// the next start.
#[test]
fn a_qemu_that_cannot_be_looked_at_is_left_and_the_start_still_ends() {
    in_each_shell_at_once("deaf-unseen", |tester| {
        std::thread::scope(|scope| {
            for (kind, looks) in [("silent", "exit 1"), ("other", "echo 'sleep 60'")] {
                for options in [&[][..], &["--headless"][..]] {
                    scope.spawn(move || {
                        let name = format!("deaf-{kind}-{}", options.len());
                        let tester = Tester::new(&name, tester.shell);
                        let ps = format!("#!/bin/sh\n{looks}\n");
                        write(&tester.qemu().with_file_name("ps"), ps.as_bytes(), 0o755);
                        let record = "printf 'a: first\\r\\n' >intuence-log.txt";
                        tester.has_qemu(&deaf(&tester, record), "gtk");
                        let mut start = tester
                            .command(options)
                            .stdout(Stdio::piped())
                            .stderr(Stdio::piped())
                            .spawn()
                            .expect("a shell");
                        wait_for("the machine's start", || {
                            fs::read_to_string(tester.pid()).is_ok_and(|pid| pid.ends_with('\n'))
                        });
                        let machine = fs::read_to_string(tester.pid()).expect("its number");
                        let began = Instant::now();
                        assert!(signal("-TERM", &start.id().to_string()));
                        while start.try_wait().expect("its end").is_none() {
                            if began.elapsed() > Duration::from_secs(40) {
                                let _ = start.kill();
                                let _ = signal("-KILL", machine.trim());
                                panic!("{name}: it did not end within 40 s");
                            }
                            std::thread::sleep(Duration::from_millis(100));
                        }
                        let ended = Ended::new(&start.wait_with_output().expect("its words"));
                        let runs = signal("-0", machine.trim());
                        let kept = tester.file("run/machine");
                        let _ = signal("-KILL", machine.trim());
                        assert!(
                            runs,
                            "{name}: the start ended a program that it did not know"
                        );
                        assert_eq!(kept, machine.as_bytes(), "{name}");
                        assert_eq!(ended.status, Some(130), "{name}: {}", ended.said);
                        let rows = may_still_run_rows(machine.trim());
                        ended.said_all(&[&format!("{rows}\nStopped.\n")]);
                        assert!(
                            !ended.said.contains("made it quit"),
                            "{name}: {}",
                            ended.said
                        );
                        no_row_of_the_shell_s(&ended);
                    });
                }
            }
        });
    });
}

/// TASKS item 443: who holds Control+C down still gets the result. Each further one would end the start file's `sleep`
/// and its `ps` too, and use up within the three seconds all the time that QEMU has to end. The program in QEMU's place
/// takes eight seconds for that, and writes the last of its record only then.
#[test]
fn held_keys_do_not_use_up_the_time_that_the_machine_has_to_end() {
    let told = &format!("{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n");
    in_each_shell_at_once("held", |tester| {
        std::thread::scope(|scope| {
            for options in [&[][..], &["--headless"][..]] {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("held-{}", options.len()), tester.shell);
                    let slow = machine(&tester, "slow");
                    let slower = slow.replace("{ sleep 1; ", "{ trap '' TERM; sleep 8; ");
                    assert_ne!(slow, slower);
                    tester.has_qemu(&slower, "gtk");
                    let ended = stopped(&tester, options, HELD);
                    let unsure = "QEMU may still be running";
                    assert!(!ended.said.contains(unsure), "{options:?}: {}", ended.said);
                    assert_eq!(ended.status, Some(0), "{options:?}: {}", ended.said);
                    assert!(ended.said.ends_with(told), "{options:?}: {}", ended.said);
                });
            }
        });
    });
}

/// Who presses Control+C once more, or Control+Backslash, while the result is read from the record, still gets it, in a
/// full screen and in a window. They come from an `awk` of the test's own, which the start file uses there. It sends
/// them as a terminal does, to every program of the start and not to its shell alone: the shell would go on in any case,
/// and the programs that read the record for it would not (TASKS item 424).
#[test]
fn a_second_control_c_does_not_take_the_result_away() {
    in_each_shell("twice-stopped", |tester| {
        let pid = tester.pid();
        let sent = tester.root.join("sent");
        let (pid_path, sent_path) = (pid.display(), sent.display());
        write(
            &tester.qemu().with_file_name("awk"),
            format!("#!/bin/sh\n[ ! -f '{pid_path}' ] || {{ echo sent >>'{sent_path}'; for how in INT QUIT; do kill -$how 0; done; }}\nexec /usr/bin/awk \"$@\"\n").as_bytes(),
            0o755,
        );
        tester.has_qemu(&machine(tester, "finished"), "none\ncocoa");
        for options in [&["--full-screen"][..], &[]] {
            let _ = fs::remove_file(&sent);
            let ended = stopped(tester, options, "\x03");
            assert!(sent.exists(), "{options:?}: no second one was sent");
            assert_eq!(ended.status, Some(0), "{options:?}: {}", ended.said);
            let told =
                format!("{ITS_RESULT}The full record is in intuence-log.txt, in this folder.\n");
            assert!(ended.said.ends_with(&told), "{options:?}: {}", ended.said);
        }
    });
}

/// A machine that ends by itself is told of as in any start with a window.
#[test]
fn a_full_screen_whose_machine_ends_by_itself_is_told_of() {
    in_each_shell("ends-itself", |tester| {
        for (machine, status, words) in [
            (
                "echo 'no such thing' >&2; exit 1",
                1,
                "\nQEMU stopped with an error. It said:\nno such thing\n",
            ),
            (
                "echo early >intuence-log.txt",
                1,
                &format!("\n{CLOSED}{CLOSED_ROWS}"),
            ),
            (
                &format!(
                    "printf 'a: first\\r\\n{}\\r\\n' >intuence-log.txt",
                    REFUSED[0]
                ),
                1,
                &format!("\n{REFUSED_ROWS}"),
            ),
        ] {
            tester.has_qemu(machine, "cocoa");
            let mut terminal = Terminal::waits(tester, &["--full-screen"]);
            terminal.types("\n");
            let ended = terminal.ends();
            assert_eq!(ended.status, Some(status), "{}", ended.said);
            ended.said_all(&[words]);
            assert!(!ended.said.contains("Stopped"), "{}", ended.said);
        }
    });
}

/// Where no screen can be filled, one sentence says so and nothing is started: without a window, in a window that is not
/// the Mac's, and in either order. It is the window that counts and not the system: a Mac can have a QEMU with another.
#[test]
fn a_screen_that_cannot_be_filled_is_refused_before_anything_is_started() {
    let both =
        "\nPlease leave one out: --full-screen fills the screen,\nand --headless has no window.\n";
    let other = "\nPlease start this without --full-screen, which has been tried only in QEMU's\nown window on a Mac.\n";
    let none = "\nThis QEMU has no window of its own.\n";
    in_each_shell("not-filled", |tester| {
        let before = tester.an_earlier_start();
        for (options, displays, words) in [
            (&["--full-screen", "--headless"][..], "cocoa", both),
            (&["--headless", "--full-screen"], "cocoa", both),
            (&["--headless", "--software", "--full-screen"], "gtk", both),
            (&["--full-screen"], "gtk", other),
            (&["--full-screen"], "sdl", other),
            (&["--full-screen", "--software"], "none\ngtk\nsdl", other),
            (&["--full-screen"], "none", none),
        ] {
            tester.has_qemu(FINISHES, displays);
            let ended = tester.starts(options);
            ended.refused(&[words]);
            assert!(!ended.said.contains("Usage:"), "{}", ended.said);
            assert!(!ended.said.contains("Press Enter"), "{}", ended.said);
            // The options are looked at first: no other check has said anything.
            assert_eq!(
                words == both,
                ended.said.starts_with(both),
                "{}",
                ended.said
            );
            assert_eq!(tester.given(), [""; 0], "{options:?}: QEMU was started");
            assert_eq!(tester.everything(), before, "{options:?}");
        }
        // And before the package itself: a damaged one is not spoken of.
        write(&tester.folder().join("LICENSE-MIT"), b"other", 0o644);
        let ended = tester.starts(&["--headless", "--full-screen"]);
        assert!(ended.said.starts_with(both), "{}", ended.said);
        assert!(!ended.said.contains("damaged"), "{}", ended.said);
    });
}

#[test]
fn a_damaged_package_is_not_started() {
    in_each_shell("damaged", |tester| {
        let names: Vec<String> = contents::files(&parts())
            .into_iter()
            .map(|file| file.name)
            .collect();
        for name in &names {
            let path = tester.folder().join(name);
            let good = fs::read(&path).expect("the file");
            let mut bad = good.clone();
            // The script's last byte ends a comment of nothing, and the manifest's a name.
            match name.as_str() {
                "start.sh" => bad.extend_from_slice(b"# one more line\n"),
                "MANIFEST.txt" => {
                    let last = bad.len() - 2;
                    bad[last] ^= 1;
                }
                _ => bad[0] ^= 1,
            }
            fs::write(&path, &bad).expect("the file");
            let ended = tester.starts(&["--headless"]);
            ended.refused(&["missing or damaged"]);
            if name != "MANIFEST.txt" {
                ended.said_all(&[&format!("{name}: FAILED")]);
            }
            fs::write(&path, good).expect("the file");
        }
        fs::remove_file(tester.folder().join("LICENSE-MIT")).expect("the file");
        tester.starts(&["--headless"]).refused(&["LICENSE-MIT"]);
        fs::remove_file(tester.folder().join("MANIFEST.txt")).expect("the file");
        let words = ["Unpack the whole ZIP file first"];
        tester.starts(&["--headless"]).refused(&words);
        assert_eq!(tester.given(), [""; 0]);
    });
}

/// TASKS item 393: two builds of one alpha, unpacked in one place, are two folders, each whole, and each starts. The
/// commit in the folders' names is all that keeps them apart.
#[test]
fn two_builds_unpacked_in_one_place_are_two_folders_and_each_starts() {
    in_each_shell("two-builds", |tester| {
        let place = tester.root.join("one place");
        let builds = [parts(), parts_of_another_build()].map(|parts| {
            let name = contents::folder(
                "The System",
                "alpha-1",
                &parts.identity.commit,
                parts.texts.label,
            );
            let files = contents::files(&parts);
            unpack(&files, &place.join(&name));
            (parts, place.join(name), files)
        });
        assert_eq!(fs::read_dir(&place).expect("the place").count(), 2);
        for (parts, folder, _) in &builds {
            let mut start = tester.command_in(folder, &["--headless"]);
            let ended = Ended::new(&start.output().expect("a shell"));
            assert_eq!(ended.status, Some(0), "{}", ended.said);
            let title = format!("The System, {}, a", parts.texts.version);
            ended.said_all(&[&title, ITS_RESULT]);
        }
        // Neither start changed a file of either package.
        for (_, folder, files) in &builds {
            for file in files {
                let there = fs::read(folder.join(&file.name)).expect(&file.name);
                assert!(there == file.bytes, "{} in {folder:?}", file.name);
            }
        }
    });
}

/// TASKS item 393: a build unpacked over another's folder, where one file of the first stayed, is not started,
/// whichever file that differs between them it is, and the refusal names that file and no other. Where the file that
/// stayed is `MANIFEST.txt`, the list is the first build's: the start file compares files with the list and never the
/// list itself, so the refusal names every other file that differs.
#[test]
fn one_file_left_from_another_build_is_not_started() {
    let first = contents::files(&parts());
    let second = contents::files(&parts_of_another_build());
    let mut differ = Vec::new();
    for (left, new) in first.iter().zip(&second) {
        assert_eq!(left.name, new.name);
        if left.bytes != new.bytes {
            differ.push(left);
        }
    }
    let names: Vec<&str> = differ.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(
        names,
        [
            manifest::NAME,
            "START-HERE.txt",
            "start.cmd",
            "start.sh",
            "boot/EFI/BOOT/BOOTX64.EFI",
            "test-disk.img",
            "net/initramfs.tar",
        ]
    );
    in_each_shell("left-over", |tester| {
        for &left in &differ {
            unpack(&second, &tester.folder());
            unpack(std::slice::from_ref(left), &tester.folder());
            let ended = tester.starts(&["--headless"]);
            ended.refused(&["missing or damaged"]);
            let named: Vec<&str> = ended
                .said
                .lines()
                .filter_map(|line| line.trim().strip_suffix(": FAILED"))
                .collect();
            let expected = if left.name == manifest::NAME {
                names[1..].to_vec()
            } else {
                vec![left.name.as_str()]
            };
            assert_eq!(named, expected, "{} stayed: {}", left.name, ended.said);
        }
        assert_eq!(tester.given(), [""; 0]);
        // The second build whole, in the same folder, starts.
        unpack(&second, &tester.folder());
        let ended = tester.starts(&["--headless"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
    });
}

#[test]
fn what_is_missing_is_named() {
    in_each_shell("missing", |tester| {
        tester
            .starts(&["--fast"])
            .refused(&["Usage: ", "\"--fast\""]);
        tester.starts(&["--headless", "x"]).refused(&["\"x\""]);

        // This host may have a QEMU and a firmware of its own: the script is told of neither.
        let folders = "/opt/homebrew/bin /usr/local/bin /opt/local/bin";
        tester.script_says(folders, "/nowhere/bin");
        tester.script_says(" /usr/share/qemu/firmware", " /nowhere/usr");
        tester.script_says("/etc/qemu/firmware", "/nowhere/etc");
        let mut command = tester.command(&["--headless"]);
        let without = command
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("a shell");
        if !Path::new("/usr/bin/qemu-system-x86_64").exists() {
            Ended::new(&without).refused(&["It needs QEMU", "/nowhere/bin"]);
        }
        fs::remove_dir_all(tester.lists()).expect("the lists");
        let words = ["not its UEFI firmware", "/nowhere/usr", "/nowhere/etc"];
        tester.starts(&["--headless"]).refused(&words);
        assert_eq!(tester.given(), [""; 0]);
    });
}

/// QEMU 8.2.2, which Ubuntu 24.04 has, can start the system through KVM alone.
#[test]
fn an_older_qemu_is_not_started_with_its_software_processor() {
    in_each_shell("older", |tester| {
        let qemu = fs::read_to_string(tester.qemu()).expect("the stand-in for QEMU");
        write(
            &tester.qemu(),
            qemu.replace("9.0.4", "8.2.2").as_bytes(),
            0o755,
        );
        let always = ["Your QEMU is 8.2.2.", "no x2APIC", "QEMU 9.0."];
        let refused = |options: &[&str], words: &[&str]| {
            let ended = tester.starts(options);
            ended.refused(&always);
            ended.said_all(words);
            assert_eq!(tester.given(), [""; 0]);
        };
        let pc = tester.is_a_linux_pc();
        let flags = PROCESSOR_NEEDS.map(|(_, linux)| linux).join(" ");

        pc.has(&flags);
        refused(&["--headless"], &["\nPlease get a newer QEMU.\n"]);
        write(&pc.kvm, b"", 0o000);
        refused(&["--headless"], &["through KVM", "an administrator"]);
        write(&pc.kvm, b"", 0o600);
        let without = ["start this without --software"];
        refused(&["--headless", "--software"], &without);
        pc.has(&flags.replace(" avx2 ", " "));
        let lacks = ["needs: avx2.", "\nPlease get a newer QEMU.\n"];
        refused(&["--headless"], &lacks);

        pc.lends_its_processor();
        let ended = tester.starts(&["--headless"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&["own, through KVM.", "checked itself and finished"]);
        let given = tester.given();
        let machine = value(&given, "-machine", "");
        assert!(machine.contains(",accel=kvm,"), "{machine}");
    });
}

/// With a window or without one, the result is the last page's own sentence, which says whether a failure is
/// expected, and under it stand the names of the checks that failed. The start file itself judges nothing: where
/// the record has no such sentence, it says what the checks came to, and no more. Its status is 0 for the two results
/// that ask for nothing, and 1 for any other and for none (TASKS item 428).
#[test]
fn the_result_is_the_last_pages_own_sentence() {
    in_each_shell("results", |tester| {
        tester.is_a_linux_pc().lends_its_processor();
        for (verdict, result, says) in [
            (
                "84 of 84 proofs passed",
                "all 84 checks passed.",
                "all 84 checks passed.",
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed, but the picture FAILED. Please report it.",
                "all 84 checks passed, but the picture FAILED. Please report it.",
            ),
            (
                "degraded: 82 of 84 proofs passed; failed: remapped I/O APIC, speculation controls",
                "82 of 84 checks passed. 2 FAILED, as expected here.",
                "82 of 84 checks passed. 2 FAILED, as expected here.\n  FAILED: remapped I/O APIC, speculation controls",
            ),
            (
                "degraded: 82 of 83 proofs passed; 1 did not run; failed: NVMe (no storage)",
                "82 of 84 checks passed. 1 FAILED, 1 did not run. Please report it.",
                "82 of 84 checks passed. 1 FAILED, 1 did not run. Please report it.\n  FAILED: NVMe (no storage)",
            ),
            (
                "degraded: 80 of 80 proofs passed; 4 did not run",
                "80 of 84 checks passed. 4 did not run. Please report it.",
                "80 of 84 checks passed. 4 did not run. Please report it.",
            ),
            (
                "degraded: 83 of 84 proofs passed; failed: speculation controls",
                "",
                "degraded: 83 of 84 checks passed; failed: speculation controls",
            ),
            ("84 of 84 proofs passed", "", "84 of 84 checks passed"),
        ] {
            let good = [
                "all 84 checks passed.",
                "82 of 84 checks passed. 2 FAILED, as expected here.",
            ];
            let status = i32::from(!good.contains(&result));
            let record = if result.is_empty() {
                format!("{VERDICT}{verdict}")
            } else {
                format!("{VERDICT}{verdict}\\r\\n{RESULT}{result}")
            };
            let finishes = format!(
                "printf 'a: first\\r\\n{record}\\r\\n{LAST_LINE}\\r\\n{ENDED_WELL}' >intuence-log.txt"
            );
            tester.has_qemu(&finishes, "gtk");
            for options in [&[][..], &["--software"], &["--headless"]] {
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(status), "{}", ended.said);
                ended.said_all(&[&format!(
                    " finished. Its result:\n  {says}\nThe full record is in "
                )]);
                // A window that is gone after its result has that result.
                assert!(!ended.said.contains("There is no result"), "{}", ended.said);
            }
        }
    });
}

/// What a start says of a timer that came late.
const SAYS: &str =
    "  Your computer was probably busy or slow, so some checks took longer.\n  That is no fault.\n";

/// The parts that did not work have a line under the checks that failed, and a late timer is called no fault only under
/// the two results that say that nothing is wrong: never under one that asks for a report, never under one that is cut
/// or mixed with another line, and never where the record has none.
#[test]
fn a_late_timer_is_no_excuse_for_what_is_to_be_reported() {
    in_each_shell("parts", |tester| {
        let one = "degraded: 83 of 84 proofs passed; failed: speculation controls";
        let expected = "83 of 84 checks passed. 1 FAILED, as expected here.";
        let report = "83 of 84 checks passed. 1 FAILED. Please report it.";
        let failed = "  FAILED: speculation controls\n";
        for (verdict, result, parts, says) in [
            (one, expected, "", format!("  {expected}\n{failed}{SAYS}")),
            (one, report, "", format!("  {report}\n{failed}")),
            (
                one,
                report,
                "disk, picture",
                format!("  {report}\n{failed}  Did not work, or was not tested: disk, picture\n"),
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed.",
                "",
                format!("  all 84 checks passed.\n{SAYS}"),
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed, but a part was not tested. Please report it.",
                "network",
                "  all 84 checks passed, but a part was not tested. Please report it.\n  Did not work, or was not tested: network\n".into(),
            ),
            (
                one,
                "",
                "",
                "  degraded: 83 of 84 checks passed; failed: speculation controls\n".into(),
            ),
            ("84 of 84 proofs passed", "", "", "  84 of 84 checks passed\n".into()),
            (
                one,
                "83 of 84 checks passed. 1 FAILED, as exp",
                "",
                format!("  83 of 84 checks passed. 1 FAILED, as exp\n{failed}"),
            ),
            (
                one,
                "83 of 84 checks passed.",
                "",
                format!("  83 of 84 checks passed.\n{failed}"),
            ),
            (
                one,
                "83 of 84 checks passed. 1 FAILED, as expected here. Processor 1 started",
                "",
                format!("  83 of 84 checks passed. 1 FAILED, as expected here. Processor 1 started\n{failed}"),
            ),
            (
                "84 of 84 proofs passed",
                "all 84 checks passed. all 84 checks passed.",
                "",
                "  all 84 checks passed. all 84 checks passed.\n".into(),
            ),
        ] {
            let mut record = format!("kernel: 50 came late (1 s)\\r\\n{VERDICT}{verdict}\\r\\n");
            for (begins, rest) in [(RESULT, result), (PARTS, parts)] {
                if !rest.is_empty() {
                    record += &format!("{begins}{rest}\\r\\n");
                }
            }
            let finishes =
                format!("printf '{record}{LAST_LINE}\\r\\n{ENDED_WELL}' >intuence-log.txt");
            tester.has_qemu(&finishes, "gtk");
            for options in [&[][..], &["--headless"]] {
                let ended = tester.starts(options);
                // The two results under which it is no fault are the two that are good.
                let status = i32::from(!says.ends_with(SAYS));
                assert_eq!(ended.status, Some(status), "{}", ended.said);
                ended.said_all(&[&format!(
                    " finished. Its result:\n{says}The full record is in "
                )]);
            }
        }
    });
}

/// What a start says of a test picture that somebody ended from the keyboard, in the HCI Architect's words (TASKS item 425).
const ENDED_EARLY: &str =
    "  The test picture was ended early from the keyboard. That is no fault.\n";

/// TASKS item 425: whoever ended the test picture from the keyboard reads that this is no fault, under the two results that
/// say that nothing is wrong and under no other, and only in a start with a window. The record's line counts as a whole, and
/// before the checks' last line. It changes no status. Somebody who closes the window while the typing program runs never
/// sees the last page, which says the same: this is where they read it.
#[test]
fn a_picture_that_somebody_ended_is_no_fault_under_a_good_result_alone() {
    let line = format!("{PICTURE}{TAKEN_BACK}");
    let line = line.as_str();
    let (longer, inside) = (format!("{line} by a program"), format!("a: {line}"));
    let (shorter, another) = (format!("{PICTURE}taken"), format!("{PICTURE}worked"));
    let late = "kernel: 50 came late (1 s)";
    let as_expected = (
        [
            "kernel: verdict: degraded: 83 of 84 proofs passed; failed: speculation controls",
            "kernel: RESULT: 83 of 84 checks passed. 1 FAILED, as expected here.",
        ],
        "  83 of 84 checks passed. 1 FAILED, as expected here.\n  FAILED: speculation controls\n",
    );
    let [started, _, free] = ENDED_WELL_LINES;
    let well = ENDED_WELL_LINES.to_vec();
    let with_the_row = || (0, format!("{ENDED_EARLY}{FULL_RECORD}"));
    let without_it = || (0, FULL_RECORD.to_string());
    // The lines before the result's, that result, the lines behind the checks' last one, and how a start with a window ends.
    let cases = [
        (vec![line], ALL_PASSED, well.clone(), with_the_row()),
        (vec![line], as_expected, well.clone(), with_the_row()),
        // Behind the row on a busy computer, if both come.
        (
            vec![late, line],
            ALL_PASSED,
            well.clone(),
            (0, format!("{SAYS}{ENDED_EARLY}{FULL_RECORD}")),
        ),
        (
            vec![line],
            ONE_FAILED,
            well.clone(),
            (1, FULL_RECORD.to_string()),
        ),
        // More text behind it, or before it, a part of it, and another end of the picture's.
        (
            vec![longer.as_str()],
            ALL_PASSED,
            well.clone(),
            without_it(),
        ),
        (
            vec![inside.as_str()],
            ALL_PASSED,
            well.clone(),
            without_it(),
        ),
        (
            vec![shorter.as_str()],
            ALL_PASSED,
            well.clone(),
            without_it(),
        ),
        (
            vec![another.as_str()],
            ALL_PASSED,
            well.clone(),
            without_it(),
        ),
        // Only behind the checks' last line, where a program can write it.
        (
            vec![],
            ALL_PASSED,
            [&[line][..], &well[..]].concat(),
            without_it(),
        ),
        // The window was closed while the program ran.
        (
            vec![line],
            ALL_PASSED,
            vec![started],
            (
                0,
                format!("{ENDED_EARLY}{STILL_RUNNING}\n{FULL_RECORD}{IF_YOU_CLOSED_IT}"),
            ),
        ),
        // What went wrong behind the result asks for a report all the same.
        (
            vec![line],
            ALL_PASSED,
            vec![started, A_FAULT, free],
            (1, format!("{ENDED_EARLY}{AN_ERROR_ENDED_IT}\n{REPORT_IT}")),
        ),
    ];
    in_each_shell_at_once("picture", |tester| {
        for (before, (record, result), behind, (status, rows)) in &cases {
            let lines = [&before[..], &record[..], &[LAST_LINE], &behind[..]].concat();
            let end = format!("{result}{rows}");
            ends_with(tester, &[], &lines, (*status, &end));
            // Without a window nobody can have pressed a key. The start ends with its result's own status, and says nothing
            // of the picture.
            let slow = if before.contains(&late) { SAYS } else { "" };
            let own = i32::from(*result == ONE_FAILED.1);
            let end = format!("{result}{slow}{FULL_RECORD}");
            ends_with(tester, &["--headless"], &lines, (own, &end));
        }
    });
}

/// The checks that could not be measured are named after the parts that did not work, with the rows under them as they
/// are, and a late timer is not called a busy or slow computer under them: their result asks for a report (TASKS item
/// 278).
#[test]
fn the_checks_not_measured_are_named_under_the_result() {
    in_each_shell("unmeasured", |tester| {
        let verdict = "degraded: 82 of 84 proofs passed; not measured: wait timing; failed: speculation controls";
        let result = "82 of 84 checks passed. 1 FAILED, 1 not measured. Please report it.";
        let rows: String = UNMEASURED_ROWS
            .iter()
            .map(|row| format!("    {row}\n"))
            .collect();
        for (parts, said_parts) in [
            ("", String::new()),
            ("disk", "  Did not work, or was not tested: disk\n".into()),
        ] {
            let mut record = format!(
                "kernel: 50 came late (1 s)\\r\\n{VERDICT}{verdict}\\r\\n{RESULT}{result}\\r\\n"
            );
            if !parts.is_empty() {
                record += &format!("{PARTS}{parts}\\r\\n");
            }
            record += &format!("{UNMEASURED}wait timing\\r\\n");
            let finishes = format!("printf '{record}{LAST_LINE}\\r\\n' >intuence-log.txt");
            tester.has_qemu(&finishes, "gtk");
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            ended.said_all(&[&format!(
                " finished. Its result:\n  {result}\n  FAILED: speculation controls\n{said_parts}  NOT MEASURED: wait timing\n{rows}The full record is in "
            )]);
        }
    });
}

/// TASKS item 430: each check that had nothing to test has a row of its own with its reason, in the record's order, behind
/// the failed ones. Where the result calls them expected the start gives 0, and a late timer is told of; where one of them
/// was not, it gives 1. A line of a program's behind the system's last one has no row, whatever it says.
#[test]
fn the_checks_with_nothing_to_test_are_named_with_their_reasons() {
    let guard = "IBPB at each change of process (no such guard here)";
    let yet = |check: &str| format!("{check} (not in this package yet)");
    let five = [
        guard.to_owned(),
        yet("i8042"),
        yet("keyboard"),
        yet("sealed image"),
        yet("program from its file"),
    ];
    let six = [&five[..], &["IOMMU (something it needs is missing)".into()]].concat();
    let expected = "78 of 84 checks passed. 1 FAILED and 5 had nothing to test, as expected here.";
    let alone = "83 of 84 checks passed. 1 had nothing to test, as expected here.";
    let report = "77 of 84 checks passed. 1 FAILED, 6 had nothing to test (5 of them expected here). Please report it.";
    let failed = "; failed: speculation controls";
    let cases = [
        // What the verdict says that failed, the result, the checks, and the status.
        (failed, expected, &five[..], 0),
        ("", alone, &five[..1], 0),
        (failed, report, &six[..], 1),
        // No such check: no such row.
        ("", PASSED, &[], 0),
    ];
    in_each_shell("empty", |tester| {
        for (failed, result, checks, status) in cases {
            let lines: String = checks
                .iter()
                .map(|check| format!("{EMPTY}{check}\\r\\n"))
                .collect();
            let finishes = format!(
                "printf 'kernel: 50 came late (1 s)\\r\\n{VERDICT}78 of 84 proofs passed; nothing to test: x{failed}\\r\\n{RESULT}{result}\\r\\n{lines}{LAST_LINE}\\r\\n{EMPTY}a check of a program\\r\\n{ENDED_WELL}' >intuence-log.txt"
            );
            tester.has_qemu(&finishes, "gtk");
            let mut rows: String = checks
                .iter()
                .map(|check| format!("  Nothing to test: {check}\n"))
                .collect();
            if !failed.is_empty() {
                rows = format!("  FAILED: speculation controls\n{rows}");
            }
            if status == 0 {
                rows += SAYS;
            }
            for options in [&[][..], &["--headless"]] {
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(status), "{}", ended.said);
                ended.said_all(&[&format!(
                    " finished. Its result:\n  {result}\n{rows}The full record is in "
                )]);
            }
        }
    });
}

/// TASKS item 429: each check that could not check what it is for has a row of its own with its reason, in the record's
/// order. Under the keyboard's, because keys kept coming, stands what to do. With a window that is to start again, only
/// where the result asks for it. Without one nobody can have pressed a key: the result's row asks for a report then,
/// and so do the rows under the check, also where the result did so by itself. No such start gives 0, and no late timer
/// is called a busy or slow computer under one.
#[test]
fn the_checks_not_checked_are_named_with_what_to_do() {
    let network = "network card (not QEMU's own network)";
    let again_rows: String = AGAIN_ROWS
        .iter()
        .map(|row| format!("    {row}\n"))
        .collect();
    let row = |check: &str| format!("  Not checked: {check}\n");
    let keyboard = row(KEYS_CAME);
    let no_person = format!("{keyboard}{NO_PERSON_ROWS}");
    let another = "keyboard (another reason)";
    let cases = [
        // The checks not checked, how the result ends, and the rows with a window and without one.
        (
            vec![KEYS_CAME],
            AGAIN,
            format!("{keyboard}{again_rows}"),
            no_person.clone(),
        ),
        (vec![KEYS_CAME], REPORT, keyboard.clone(), no_person.clone()),
        (vec![network], REPORT, row(network), row(network)),
        (
            vec![KEYS_CAME, network],
            REPORT,
            format!("{keyboard}{}", row(network)),
            format!("{no_person}{}", row(network)),
        ),
        (
            vec![network, KEYS_CAME],
            REPORT,
            format!("{}{keyboard}", row(network)),
            format!("{}{no_person}", row(network)),
        ),
        // Another reason than keys: no row under it.
        (vec![another], REPORT, row(another), row(another)),
    ];
    in_each_shell("unchecked", |tester| {
        for (checks, ends, with_a_window, without_one) in &cases {
            let count = checks.len();
            let said =
                format!("80 of 84 checks passed. 1 FAILED (expected here), {count} not checked.");
            // The record's text stands in a shell's single quotation marks.
            let lines: String = checks
                .iter()
                .map(|check| format!("{UNCHECKED}{}\\r\\n", check.replace('\'', r"'\''")))
                .collect();
            let finishes = format!(
                "printf 'kernel: 50 came late (1 s)\\r\\n{VERDICT}degraded: 80 of 84 proofs passed; not checked: x; failed: speculation controls\\r\\n{RESULT}{said} {ends}\\r\\n{PARTS}disk\\r\\n{UNMEASURED}wait timing\\r\\n{lines}{LAST_LINE}\\r\\n{ENDED_WELL}' >intuence-log.txt"
            );
            tester.has_qemu(&finishes, "gtk");
            for (options, ends, rows) in [
                (&[][..], *ends, with_a_window),
                (&["--headless"][..], REPORT, without_one),
            ] {
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(1), "{}", ended.said);
                let unmeasured: String = UNMEASURED_ROWS
                    .iter()
                    .map(|row| format!("    {row}\n"))
                    .collect();
                ended.said_all(&[&format!(
                    " finished. Its result:\n  {said} {ends}\n  FAILED: speculation controls\n  Did not work, or was not tested: disk\n  NOT MEASURED: wait timing\n{unmeasured}{rows}The full record is in "
                )]);
            }
        }
    });
}

/// A start that finished as expected, whose record has the kernel's words for a late timer, ends with one line
/// about it, after the result. No other start does.
#[test]
fn a_busy_or_slow_computer_is_told_of() {
    in_each_shell("late", |tester| {
        let at_once = FINISHES.replace("; exec sleep 60", "");
        for (runs, line, says, status) in [
            (at_once.as_str(), "kernel: 50 came late (1 s)", true, 0),
            (&at_once, "kernel: 50 came", false, 0),
            ("", "kernel: 50 came late (1 s)", false, 1),
        ] {
            let runs = format!("{runs}\necho '{line}' >>intuence-log.txt");
            tester.has_qemu(&runs, "gtk");
            let ended = tester.starts(&[]);
            assert_eq!(ended.status, Some(status), "{}", ended.said);
            let after = format!("{ITS_RESULT}{SAYS}The full record is in ");
            assert_eq!(ended.said.contains(&after), says, "{}", ended.said);
            assert_eq!(ended.said.contains("probably"), says, "{}", ended.said);
        }
    });
}

/// A start that the system's refused timer ended says so, and that a slow computer can be the reason, in place
/// of the rows for any start that ended early; in a window, without one and in a full screen that was stopped. A record
/// without the words, or with them cut, has those rows as before (TASKS item 269).
#[test]
fn a_refused_timer_is_told_of_in_place_of_the_rows_for_a_start_that_ended_early() {
    let record = |line: &str| format!("printf 'a: first\\r\\n{line}\\r\\n' >intuence-log.txt");
    let cut = REFUSED[0].trim_end_matches(" wrong");
    let other = "intuence-kernel: APIC timer: run 1: 64 reads";
    in_each_shell("refused", |tester| {
        for (line, refused) in [
            (REFUSED[0], true),
            (REFUSED[1], true),
            (cut, false),
            (other, false),
        ] {
            for options in [&[][..], &["--headless"]] {
                tester.has_qemu(&record(line), "gtk");
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(1), "{}", ended.said);
                let rows = if refused {
                    format!("\n{REFUSED_ROWS}")
                } else if options.is_empty() {
                    format!("\n{CLOSED}{CLOSED_ROWS}")
                } else {
                    format!("\nIt ended before The System had finished.\n{UNFINISHED}")
                };
                assert!(ended.said.ends_with(&rows), "{line}: {}", ended.said);
                for words in ["small technical lines", "nothing is wrong"] {
                    let there = ended.said.contains(words);
                    assert_eq!(there, rows.contains(words), "{words}: {}", ended.said);
                }
                assert_eq!(
                    ended.said.contains("slow or has too much else to do"),
                    refused,
                    "{}",
                    ended.said
                );
                assert!(!ended.said.contains("probably"), "{}", ended.said);
            }
        }
        // Stopped in a full screen, after the system had refused its timer.
        let pid = tester.root.join("pid");
        let _ = fs::remove_file(&pid);
        let number = format!("echo $$ >'{}'", pid.display());
        tester.has_qemu(
            &format!("{}; {number}; exec sleep 60", record(REFUSED[1])),
            "cocoa",
        );
        let mut terminal = Terminal::waits(tester, &["--full-screen"]);
        terminal.types("\n");
        wait_for("the machine's start", || {
            fs::read_to_string(&pid).is_ok_and(|pid| pid.ends_with('\n'))
        });
        terminal.types("\x03");
        let ended = terminal.ends();
        assert_eq!(ended.status, Some(130), "{}", ended.said);
        assert!(
            ended.said.ends_with(&format!("\nStopped.\n{REFUSED_ROWS}")),
            "{}",
            ended.said
        );
    });
}

#[test]
fn an_administrator_is_refused() {
    in_each_shell("root", |tester| {
        let id = tester.root.join("prefix/bin/id");
        write(&id, b"#!/bin/sh\necho 0\n", 0o755);
        tester.starts(&["--headless"]).refused(&["without sudo"]);
        assert!(!tester.folder().join("run").exists());
        assert_eq!(tester.given(), [""; 0]);
    });
}

/// As on a Mac whose owner did not let Terminal read the folder: the files are there.
#[test]
fn files_that_cannot_be_read_are_not_called_damaged() {
    in_each_shell("unread", |tester| {
        let manifest = tester.folder().join(manifest::NAME);
        let mode = fs::Permissions::from_mode(0o000);
        fs::set_permissions(manifest, mode).expect("its mode");
        let ended = tester.starts(&["--headless"]);
        ended.refused(&["cannot be read", "to your home folder"]);
        assert!(!ended.said.contains("damaged"), "{}", ended.said);
    });
}

#[test]
fn a_folder_that_cannot_be_written_is_refused() {
    in_each_shell("read-only", |tester| {
        let mode = |mode| fs::Permissions::from_mode(mode);
        fs::set_permissions(tester.folder(), mode(0o555)).expect("its mode");
        // An administrator writes there whatever its mode is.
        if fs::write(tester.folder().join("x"), b"").is_err() {
            tester
                .starts(&["--headless"])
                .refused(&["cannot be written to"]);
            assert_eq!(tester.given(), [""; 0]);
        }
    });
}

#[test]
fn the_firmware_is_the_one_that_qemus_lists_put_first() {
    // Each of these comes before the good one by its name, and is not for this machine.
    let good = list("1.fd", "split", "");
    let unfit = [
        ("10-keys.json", list("2.fd", "split", "\"enrolled-keys\",")),
        ("11-smm.json", list("2.fd", "split", "\"requires-smm\",")),
        ("12-one-file.json", list("2.fd", "combined", "")),
        ("13-memory.json", good.replace("\"flash\"", "\"memory\"")),
        (
            "14-arm.json",
            good.replace("x86_64", "aarch64").replace("/1.fd", "/2.fd"),
        ),
        (
            "15-pc.json",
            good.replace("pc-q35-*", "pc-i440fx-*")
                .replace("/1.fd", "/2.fd"),
        ),
        (
            "16-bios.json",
            good.replace("\"uefi\"", "\"bios\"")
                .replace("/1.fd", "/2.fd"),
        ),
        (
            "17-qcow2.json",
            good.replace("raw", "qcow2").replace("/1.fd", "/2.fd"),
        ),
        ("18-gone.json", good.replace("/1.fd", "/gone.fd")),
        ("19-escaped.json", good.replace("/1.fd", "/\\u0032.fd")),
        ("20-empty.json", String::new()),
        ("21-no-list.json", "words".into()),
        ("60-plain.json", good.clone()),
        ("70-later.json", list("2.fd", "split", "")),
    ];
    in_each_shell("firmware", |tester| {
        tester.has_firmware("60-plain.json", "2.fd", "");
        for (name, text) in &unfit {
            tester.has_firmware(name, "1.fd", text);
        }
        let used = || {
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(0), "{}", ended.said);
            String::from_utf8(tester.file("run/firmware-code.fd")).expect("UTF-8")
        };
        assert_eq!(used(), "1.fd");
        // The person's own lists go before QEMU's of the same name, and an empty one hides it.
        let own = tester.root.join("home/.config/qemu/firmware");
        write(&own.join("60-plain.json"), b"", 0o644);
        assert_eq!(used(), "2.fd");
        let files = tester.root.join("firmware");
        let text = good.replace("@ROOT@", files.to_str().expect("UTF-8"));
        write(&own.join("05-mine.json"), text.as_bytes(), 0o644);
        assert_eq!(used(), "1.fd");
    });
}

#[test]
fn a_qemu_that_fails_is_told_of_with_the_versions_tested() {
    in_each_shell("fails", |tester| {
        let tested = format!("tested with QEMU {TESTED}. Yours is 9.0.4.");
        for options in [&["--headless"][..], &[]] {
            tester.has_qemu("echo 'qemu: no such property' >&2; exit 1", "gtk");
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            ended.said_all(&[
                "QEMU stopped with an error",
                "qemu: no such property",
                &tested,
            ]);
            tester.has_qemu("echo \"qemu: Unknown protocol 'fat'\" >&2; exit 1", "gtk");
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            ended.said_all(&[
                "cannot show a folder as a disk",
                "Unknown protocol",
                &tested,
            ]);
        }
    });
}

#[test]
fn a_start_that_ended_early_is_not_called_finished() {
    in_each_shell("early", |tester| {
        tester.has_qemu("echo 'kernel: result: none' >intuence-log.txt", "gtk");
        let ended_early = format!("\nIt ended before The System had finished.\n{UNFINISHED}");
        let closed = format!("\n{CLOSED}{CLOSED_ROWS}");
        for (options, rows) in [(&["--headless"][..], ended_early), (&[], closed)] {
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            assert!(ended.said.ends_with(&rows), "{}", ended.said);
            assert!(!ended.said.contains("checked itself"), "{}", ended.said);
        }
    });
}

/// TASKS item 428: a window that closed before anything came into the record, and one that its person stopped then. The
/// rows say so and ask nobody to keep a record that has nothing in it. Where the start file gives other memory than it
/// came with, they speak of that alone.
#[test]
fn a_window_that_left_no_record_says_so() {
    in_each_shell("unrecorded", |tester| {
        for changed in [false, true] {
            let (closed, left) = if changed {
                tester.script_says_once("    -m 512M \\\n", "    -m 48M \\\n");
                (given_rows(48), given_rows(48))
            } else {
                (CLOSED_UNRECORDED_ROWS.into(), LEFT_UNRECORDED_ROWS.into())
            };
            // A record without a byte, and none at all.
            for does in [": >intuence-log.txt", ":"] {
                tester.has_qemu(does, "gtk");
                let ended = tester.starts(&[]);
                assert_eq!(ended.status, Some(1), "{does}: {}", ended.said);
                let rows = format!("\n\n{CLOSED}{closed}");
                assert!(ended.said.ends_with(&rows), "{does}: {}", ended.said);
            }
            tester.has_qemu(&writes_nothing(&tester.pid()), "gtk");
            let ended = stopped(tester, &[], "\x03");
            assert_eq!(ended.status, Some(130), "{}", ended.said);
            let rows = format!("\n{LEFT}{left}");
            assert!(ended.said.ends_with(&rows), "{}", ended.said);
        }
    });
}

/// TASKS item 428, the check that the HCI Architect asked for most: "nothing is wrong" never stands where the record says
/// why the system stopped. Each line after which the system or its loader does not go on is in the record of a window that
/// is gone. Behind the checks' last line, the same line is a fault that came after them, and there is no result either.
#[test]
fn a_window_that_is_gone_says_the_record_s_reason_and_never_that_nothing_is_wrong() {
    in_each_shell_at_once("reasons", |tester| {
        for line in STOPS.all().into_iter().chain([TIMER_WRONG, TOO_LITTLE]) {
            tester.has_qemu(&writes(&["a: first", line]), "gtk");
            let ended = tester.starts(&[]);
            assert_eq!(ended.status, Some(1), "{line}: {}", ended.said);
            for never in ["nothing is wrong", "There is no result", "Its result:"] {
                assert!(
                    !ended.said.contains(never),
                    "{line}: {never}: {}",
                    ended.said
                );
            }
        }
        for line in STOPS.all() {
            tester.has_qemu(&writes(&["a: first", LAST_LINE, line]), "gtk");
            let ended = tester.starts(&[]);
            assert_eq!(ended.status, Some(1), "{line}: {}", ended.said);
            let rows = format!("\n\n{STOPPED_AFTER}{STOPPED_AFTER_ROWS}");
            assert!(ended.said.ends_with(&rows), "{line}: {}", ended.said);
        }
    });
}

/// TASKS item 428: a system that stopped after its checks has no result, however good the one in its record is: in a window
/// that is gone, in one that its person stopped, and without one. The rows say neither that result nor the stop's own
/// line, which can have what the person typed. Where the start file gives other memory, they say that in place of asking
/// for a report.
#[test]
fn a_system_that_stopped_after_its_checks_has_no_result() {
    let lines = [
        "a: first",
        "kernel: verdict: 84 of 84 proofs passed",
        "kernel: RESULT: all 84 checks passed.",
        LAST_LINE,
        "intuence-kernel: panic: panicked at framekernel/src/x.rs:10:5:",
        "boom",
    ];
    in_each_shell_at_once("after-checks", |tester| {
        for changed in [false, true] {
            let last = if changed {
                tester.script_says_once("    -m 512M \\\n", "    -m 48M \\\n");
                given_rows(48)
            } else {
                STOPPED_AFTER_ROWS.into()
            };
            let mut starts = Vec::new();
            tester.has_qemu(&writes(&lines), "gtk");
            starts.push(tester.starts(&[]));
            starts.push(tester.starts(&["--headless"]));
            tester.has_qemu(&halts_after(&lines, &tester.pid()), "gtk");
            starts.push(stopped(tester, &[], "\x03"));
            for ended in starts {
                assert_eq!(ended.status, Some(1), "{}", ended.said);
                let rows = format!("\n{STOPPED_AFTER}{last}");
                assert!(ended.said.ends_with(&rows), "{}", ended.said);
                for never in ["Its result:", "checks passed", "boom", "nothing is wrong"] {
                    assert!(!ended.said.contains(never), "{never}: {}", ended.said);
                }
            }
        }
    });
}

/// TASKS item 428: the result, and each part under it, is the first line of the record that begins so, before the checks'
/// last line. What stands after that line can be a program's in the machine, which can write a better result than the
/// system's, or a worse one.
#[test]
fn what_stands_after_the_checks_last_line_is_none_of_the_result() {
    let good = [
        "kernel: verdict: 84 of 84 proofs passed",
        "kernel: RESULT: all 84 checks passed.",
    ];
    let bad = [
        "kernel: verdict: degraded: 83 of 84 proofs passed; failed: speculation controls",
        "kernel: RESULT: 83 of 84 checks passed. 1 FAILED. Please report it.",
        "kernel: did not work: disk",
        "kernel: not measured: wait timing",
        "kernel: not checked: keyboard (keys kept coming)",
    ];
    let cases = [
        (
            [&good[..], &bad[..2], &[LAST_LINE], &bad].concat(),
            0,
            "  all 84 checks passed.\n",
        ),
        (
            [&bad[..2], &good, &[LAST_LINE], &good].concat(),
            1,
            "  83 of 84 checks passed. 1 FAILED. Please report it.\n  FAILED: speculation controls\n",
        ),
        (
            [&good[..1], &[LAST_LINE], &good, &bad].concat(),
            1,
            "  84 of 84 checks passed\n",
        ),
    ];
    in_each_shell("after-last", |tester| {
        for (lines, status, says) in &cases {
            let lines = [&lines[..], &ENDED_WELL_LINES].concat();
            tester.has_qemu(&writes(&lines), "gtk");
            for options in [&[][..], &["--headless"]] {
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(*status), "{lines:?}: {}", ended.said);
                let rows = format!(" finished. Its result:\n{says}The full record is in ");
                assert!(ended.said.contains(&rows), "{lines:?}: {}", ended.said);
            }
        }
    });
}

/// The record of a start whose every check passed, up to the last line about them, and what a start says of that result.
const ALL_PASSED: ([&str; 2], &str) = (
    [
        "kernel: verdict: 84 of 84 proofs passed",
        "kernel: RESULT: all 84 checks passed.",
    ],
    "  all 84 checks passed.\n",
);
/// The same where one failed and the result asks for a report.
const ONE_FAILED: ([&str; 2], &str) = (
    [
        "kernel: verdict: degraded: 83 of 84 proofs passed; failed: speculation controls",
        "kernel: RESULT: 83 of 84 checks passed. 1 FAILED. Please report it.",
    ],
    "  83 of 84 checks passed. 1 FAILED. Please report it.\n  FAILED: speculation controls\n",
);
/// How such a start ends where nothing more is to be said.
const FULL_RECORD: &str = "The full record is in intuence-log.txt, in this folder.\n";
/// The rows on the typing program, and what stands under them, in the HCI Architect's words (TASKS item 444).
const DID_NOT_START: &str = "  The typing program FAILED: it did not start.\n";
const AN_ERROR_ENDED_IT: &str = "  The typing program FAILED: an error ended it.\n";
const NOT_STARTED_YET: &str = "  The typing program had not started yet.\n";
const STILL_RUNNING: &str = "  The typing program was still running when the window closed.\n";
const NOT_SHOWN_FREE: &str =
    "  The system could not show that the typing program's memory was free again.\n";
const NOT_COUNTED: &str = "  The typing program's memory could not be counted in time.\n";
const END_IS_MISSING: &str = "  The end of the record is missing some lines.\n";
const REPORT_IT: &str = "\
Please keep intuence-log.txt, in this folder, and report it.
START-HERE.txt says how.
";
const START_IT_AGAIN: &str = "\
If you left at that moment, nothing is wrong.
Please start it again: each start is a new one.
If this happens twice, please keep intuence-log.txt and report it.
START-HERE.txt says how.
";
const IF_YOU_CLOSED_IT: &str = "\
If you closed the window to leave, nothing is wrong. If it closed by itself,
or the program had stopped answering, please report it.
START-HERE.txt says how.
";
const NOT_YOUR_MEMORY: &str = "That is the simulated computer's memory, and not yours.\n";
const ONLY_BUSY: &str = "\
Your computer may only have been busy. Please close other programs and start
it again: each start is a new one.
If this happens twice, please keep intuence-log.txt and report it.
START-HERE.txt says how.
";
const ONE_OF_THEM: &str = "One of them may have said that the typing program failed.\n";
/// Where the record's lines were lost before the checks' last line, in place of [`FULL_RECORD`].
const SOME_WERE_LOST: &str = "\
The record is in intuence-log.txt, in this folder.
Some of its lines were lost, but the result above is still right.
";
/// The console's notices, whole, as they stand in a record.
const NOTICES: [&str; 2] = [
    "kernel: console: some lines were lost here: the UART fell behind",
    "kernel: console: the loader's UART stopped taking bytes; serial output there off",
];
/// A line in which an error ended the program, and one on each of its memory's three ends.
const A_FAULT: &str = "kernel: typing: ended by a fault: an error of its own";
const NOT_ACCOUNTED_FOR: &str = "kernel: typing: its memory could not be fully accounted for";
const NOT_IN_TIME: &str = "kernel: typing: its memory could not be counted in time";
/// An error whose kind has whatever a shell or one of its tools takes for more than text. The kernel writes none.
const A_FAULT_OF_SIGNS: &str =
    r#"kernel: typing: ended by a fault: %s %d \c \n "&|<>!*?[a] $(echo x) `echo y` 'z'"#;

/// Starts whatever `lines` make of a record, with a window or without one, and fails unless it ends with `status` and
/// says `end` last of all, right behind its result's heading. So a row too many fails it, as one too few does.
fn ends_with(tester: &Tester, options: &[&str], lines: &[&str], (status, end): (i32, &str)) {
    tester.has_qemu(&writes(lines), "gtk");
    let ended = tester.starts(options);
    let what = format!("{options:?}, {lines:?}: {}", ended.said);
    assert_eq!(ended.status, Some(status), "{what}");
    let all = format!(" finished. Its result:\n{end}");
    assert!(ended.said.ends_with(&all), "{what}\nnot: {end}");
}

/// TASKS item 444 (ADR-0021's Amendment 2, P5): each end of the program that a person types into has its row and its
/// block, in a start with a window, and only what asks for something changes the status. Without a window the start file
/// has ended the machine at the checks' last line, so nothing behind it is told of.
#[test]
fn each_end_of_the_typing_program_has_its_row_and_what_to_do() {
    let [started, ended, free] = ENDED_WELL_LINES;
    let report = |rows: &str| (1, format!("{rows}\n{REPORT_IT}"));
    let nothing = || (0, FULL_RECORD.to_string());
    let cases: Vec<(Vec<&str>, (i32, String))> = vec![
        (vec![started, ended, free], nothing()),
        (vec!["kernel: typing: did not start"], report(DID_NOT_START)),
        (vec![started, A_FAULT, free], report(AN_ERROR_ENDED_IT)),
        // A kind that a later system brings is an error too, and is not said.
        (
            vec![started, "kernel: typing: ended by a fault: something new"],
            report(AN_ERROR_ENDED_IT),
        ),
        (vec![], (1, format!("{NOT_STARTED_YET}\n{START_IT_AGAIN}"))),
        (
            vec![started],
            (
                0,
                format!("{STILL_RUNNING}\n{FULL_RECORD}{IF_YOU_CLOSED_IT}"),
            ),
        ),
        (vec![started, "kernel: typing: taken back"], nothing()),
        // The keys came before its first instruction, so it never started.
        (vec!["kernel: typing: taken back"], nothing()),
        (
            vec![started, "kernel: typing: gave the screen back"],
            nothing(),
        ),
        (
            vec![started, ended, NOT_ACCOUNTED_FOR],
            (1, format!("{NOT_SHOWN_FREE}\n{NOT_YOUR_MEMORY}{REPORT_IT}")),
        ),
        (
            vec![started, ended, NOT_IN_TIME],
            (1, format!("{NOT_COUNTED}\n{NOT_YOUR_MEMORY}{ONLY_BUSY}")),
        ),
        // Two rows, and one block under them.
        (
            vec![started, A_FAULT, NOT_ACCOUNTED_FOR],
            report(&format!("{AN_ERROR_ENDED_IT}{NOT_SHOWN_FREE}")),
        ),
        (
            vec![started, A_FAULT, NOT_IN_TIME],
            report(&format!("{AN_ERROR_ENDED_IT}{NOT_COUNTED}")),
        ),
        // The words elsewhere in a line, or in a line that isn't the program's, say nothing.
        (
            vec![
                "a: kernel: typing: did not start",
                "kernel: did not start",
                started,
                ended,
                free,
            ],
            nothing(),
        ),
        // The kernel writes that it started before it writes how it ended, however soon that comes (P5). These two have
        // the other order, and the start says the same: no row rests on that promise.
        (vec![A_FAULT, started, free], report(AN_ERROR_ENDED_IT)),
        (
            vec![ended, started, NOT_ACCOUNTED_FOR],
            (1, format!("{NOT_SHOWN_FREE}\n{NOT_YOUR_MEMORY}{REPORT_IT}")),
        ),
        // Of an error the start reads the line's beginning alone, since a kind stands behind it. That beginning says
        // nothing elsewhere in a line either. The words above can't show it: they have to be all that is left.
        (
            vec![
                "a: kernel: typing: ended by a fault: an error of its own",
                started,
                ended,
                free,
            ],
            nothing(),
        ),
        // No sign in the kind takes away what stands behind that line, or adds to it.
        (
            vec![started, A_FAULT_OF_SIGNS, NOT_ACCOUNTED_FOR],
            report(&format!("{AN_ERROR_ENDED_IT}{NOT_SHOWN_FREE}")),
        ),
    ];
    in_each_shell_at_once("typing", |tester| {
        let (record, result) = ALL_PASSED;
        for (behind, (status, rows)) in &cases {
            let lines = [&record[..], &[LAST_LINE], behind].concat();
            let end = format!("{result}{rows}");
            ends_with(tester, &[], &lines, (*status, &end));
            let end = format!("{result}{FULL_RECORD}");
            ends_with(tester, &["--headless"], &lines, (0, &end));
        }
        // Where a line before the last one says why it isn't started, that is no fault, and the result has it.
        for why in [
            "kernel: typing: not started, because its check did not pass",
            "kernel: typing: not on this screen: 1920x1080",
        ] {
            let lines = [&record[..], &[why, LAST_LINE]].concat();
            let end = format!("{result}{FULL_RECORD}");
            ends_with(tester, &[], &lines, (0, &end));
        }
        // An error's words before the last line are no end of the program, which hadn't been started there.
        let lines = [&record[..], &[A_FAULT, LAST_LINE], &ENDED_WELL_LINES].concat();
        let end = format!("{result}{FULL_RECORD}");
        ends_with(tester, &[], &lines, (0, &end));
    });
}

/// TASKS item 444: under a result that asks for a report itself, nobody is told that nothing is wrong, or asked to start
/// again. A row that asks for a report too brings its block once. A start whose record has no result has no such row.
#[test]
fn a_result_that_asks_for_a_report_is_the_one_that_asks() {
    let [started, ended, _] = ENDED_WELL_LINES;
    in_each_shell_at_once("asks", |tester| {
        let (record, result) = ONE_FAILED;
        for (behind, rows) in [
            (&[started][..], format!("{STILL_RUNNING}\n{FULL_RECORD}")),
            (&[][..], format!("{NOT_STARTED_YET}\n{FULL_RECORD}")),
            (
                &[started, ended, NOT_IN_TIME][..],
                format!("{NOT_COUNTED}\n{FULL_RECORD}"),
            ),
            (
                &["kernel: typing: did not start"][..],
                format!("{DID_NOT_START}\n{REPORT_IT}"),
            ),
            (&ENDED_WELL_LINES[..], FULL_RECORD.to_string()),
        ] {
            let lines = [&record[..], &[LAST_LINE], behind].concat();
            ends_with(tester, &[], &lines, (1, &format!("{result}{rows}")));
        }
        let no_result = [ALL_PASSED.0[0], LAST_LINE, "kernel: typing: did not start"];
        let end = format!("  84 of 84 checks passed\n{FULL_RECORD}");
        ends_with(tester, &[], &no_result, (1, &end));
    });
}

/// TASKS item 444: whoever pressed Control+C while the program ran knows that it ran, so no row tells of it. A window
/// that is gone while it ran is told of ([`each_end_of_the_typing_program_has_its_row_and_what_to_do`]). That the program
/// never came they may not know, since on a Mac's full screen this is the only way out. So that row stays, and nobody is
/// asked to start again. The status is the result's own both times.
#[test]
fn whoever_stops_the_start_is_not_told_that_the_program_was_running() {
    in_each_shell_at_once("left", |tester| {
        let (record, result) = ALL_PASSED;
        for (behind, rows) in [
            (&ENDED_WELL_LINES[..1], FULL_RECORD.to_string()),
            (&[][..], format!("{NOT_STARTED_YET}\n{FULL_RECORD}")),
        ] {
            let lines = [&record[..], &[LAST_LINE], behind].concat();
            tester.has_qemu(&halts_after(&lines, &tester.pid()), "gtk");
            let ended = stopped(tester, &[], "\x03");
            assert_eq!(ended.status, Some(0), "{behind:?}: {}", ended.said);
            let end = format!(" finished. Its result:\n{result}{rows}");
            assert!(ended.said.ends_with(&end), "{behind:?}: {}", ended.said);
        }
    });
}

/// TASKS item 444: the system's console says where lines of the record were lost, in one of two notices. Before the
/// checks' last line the result is right all the same. Behind it, one of the missing lines may be the one on a fault, so
/// the start asks for a report, once, and nothing says that all is well.
#[test]
fn lines_that_the_record_lacks_are_told_of() {
    let [started, ended, free] = ENDED_WELL_LINES;
    let net = format!("{END_IS_MISSING}\n{ONE_OF_THEM}{REPORT_IT}");
    let both = |row: &str| format!("{row}{END_IS_MISSING}\n{REPORT_IT}");
    in_each_shell_at_once("lost", |tester| {
        let (record, result) = ALL_PASSED;
        for notice in NOTICES {
            let before = [&record[..], &[notice, LAST_LINE]].concat();
            let after = [&record[..], &[LAST_LINE]].concat();
            let good = format!("{result}{SOME_WERE_LOST}");
            let run = [&before[..], &ENDED_WELL_LINES].concat();
            ends_with(tester, &[], &run, (0, &good));
            ends_with(tester, &["--headless"], &run, (0, &good));
            // The program's own block has the same two rows in it.
            let run = [&before[..], &[started]].concat();
            let end = format!("{result}{STILL_RUNNING}\n{SOME_WERE_LOST}{IF_YOU_CLOSED_IT}");
            ends_with(tester, &[], &run, (0, &end));
            // Without a result there is none to call right.
            let run = [&[record[0], notice, LAST_LINE][..], &ENDED_WELL_LINES].concat();
            let end = "  84 of 84 checks passed\nThe record is in intuence-log.txt, in this folder.\nSome of its lines were lost.\n";
            ends_with(tester, &[], &run, (1, end));

            for (behind, rows) in [
                (&[started, ended, free, notice][..], net.clone()),
                (&[started, notice, ended, free][..], net.clone()),
                (&[started, A_FAULT, notice][..], both(AN_ERROR_ENDED_IT)),
                (
                    &[started, ended, NOT_IN_TIME, notice][..],
                    both(NOT_COUNTED),
                ),
                (&[started, notice][..], format!("{STILL_RUNNING}{net}")),
                // Its line can be the one that is missing, so nobody is told that it had not started.
                (&[notice][..], net.clone()),
            ] {
                let run = [&after[..], behind].concat();
                ends_with(tester, &[], &run, (1, &format!("{result}{rows}")));
                let end = format!("{result}{FULL_RECORD}");
                ends_with(tester, &["--headless"], &run, (0, &end));
            }
            // In both places: the second form alone.
            let run = [&before[..], &ENDED_WELL_LINES, &[notice]].concat();
            ends_with(tester, &[], &run, (1, &format!("{result}{net}")));
            // A check that failed comes first, and the block stands once. One that was expected to fail asks for nothing.
            let (record, result) = ONE_FAILED;
            let run = [&record[..], &[LAST_LINE], &ENDED_WELL_LINES, &[notice]].concat();
            let end = format!("{result}{}", both(""));
            ends_with(tester, &[], &run, (1, &end));
            let run = [
                "kernel: verdict: degraded: 83 of 84 proofs passed; failed: speculation controls",
                "kernel: RESULT: 83 of 84 checks passed. 1 FAILED, as expected here.",
                LAST_LINE,
                started,
                ended,
                free,
                notice,
            ];
            let end = format!(
                "  83 of 84 checks passed. 1 FAILED, as expected here.\n  FAILED: speculation controls\n{net}"
            );
            ends_with(tester, &[], &run, (1, &end));

            // A stop of the system comes first too, with its own words around the row. Without a window it is all that
            // counts behind the last line, so there the row doesn't come.
            let stop = "intuence-kernel: panic: panicked at framekernel/src/x.rs:10:5:";
            tester.has_qemu(
                &writes(&[&after[..], &[started, notice, stop]].concat()),
                "gtk",
            );
            for (options, row) in [(&[][..], END_IS_MISSING), (&["--headless"][..], "")] {
                let ended = tester.starts(options);
                let what = format!("{options:?}, {notice}: {}", ended.said);
                assert_eq!(ended.status, Some(1), "{what}");
                let rows = format!("\n\n{STOPPED_AFTER}{row}{STOPPED_AFTER_ROWS}");
                assert!(ended.said.ends_with(&rows), "{what}");
            }

            // A start that ended before its checks did says what it says today.
            tester.has_qemu(&writes(&["a: first", notice]), "gtk");
            let ended = tester.starts(&[]);
            assert_eq!(ended.status, Some(1), "{notice}: {}", ended.said);
            for never in ["the result above", "missing some lines", "were lost"] {
                assert!(!ended.said.contains(never), "{never}: {}", ended.said);
            }
        }
        // A notice that isn't the console's own line is none.
        let run = [
            &record[..],
            &["a: kernel: console: some lines were lost here", LAST_LINE],
            &ENDED_WELL_LINES,
            &["a: kernel: console: some lines were lost here"],
        ]
        .concat();
        ends_with(tester, &[], &run, (0, &format!("{result}{FULL_RECORD}")));
    });
}

/// Waits until `done`, for a generous time. Gives whether it came.
fn comes(mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..300 {
        if done() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

/// Waits until `done`, and fails after a generous time.
fn wait_for(what: &str, done: impl Fn() -> bool) {
    assert!(comes(done), "{what} did not happen within 30 s");
}

/// What a wait in vain tells of a start's processes: its own alone, by their names (TASKS item 475).
#[test]
fn a_wait_in_vain_names_the_start_s_own_processes_alone() {
    let table = "\
   10     1 Ss       05:00 /usr/bin/script
   11    10 S+       05:00 /bin/sh
    7     1 S     01:02:03 /folder of/a person/another one
   14    12 Z+       00:01 (sleep)
   12    11 S+       04:59 /folder of/a person/my QEMU/qemu-system-x86_64
   13     7 S        00:02 /bin/ps
 no line of a process
";
    let own = "  10 1 Ss 05:00 script\n  11 10 S+ 05:00 sh\n  14 12 Z+ 00:01 (sleep)\n  12 11 S+ 04:59 qemu-system-x86_64\n";
    assert_eq!(processes_from(10, table), own);
    assert_eq!(processes_from(13, table), "  13 7 S 00:02 ps\n");
    assert_eq!(processes_from(99, table), "  none\n");
}

/// Whether `signal` could be sent to the process `pid`.
fn signal(signal: &str, pid: &str) -> bool {
    let sent = Command::new("kill").args([signal, pid]).output();
    sent.expect("kill").status.success()
}

/// The program in QEMU's place becomes `sleep` here, so nothing shows it as a QEMU, and the start file that still runs is
/// what refuses the second start.
#[test]
fn a_second_start_is_refused_and_a_stopped_one_leaves_nothing_running() {
    in_each_shell("twice", |tester| {
        let pid = tester.root.join("pid");
        let runs = format!("echo $$ >'{}'; exec sleep 60", pid.display());
        tester.has_qemu(&runs, "none");
        let running = tester
            .command(&["--headless"])
            .stdout(Stdio::piped())
            .spawn();
        let running = running.expect("a shell");
        wait_for("the machine's start", || {
            fs::read_to_string(&pid).is_ok_and(|pid| pid.ends_with('\n'))
        });
        let started = running.id().to_string();
        let words = ["already running from this folder", started.as_str()];
        tester.starts(&["--headless"]).refused(&words);

        let machine = fs::read_to_string(&pid).expect("its number");
        assert!(signal("-0", machine.trim()));
        assert!(signal("-TERM", &started));
        let ended = Ended::new(&running.wait_with_output().expect("its end"));
        assert_eq!(ended.status, Some(130), "{}", ended.said);
        ended.said_all(&["Stopped."]);
        assert!(
            !signal("-0", machine.trim()),
            "the machine is still running"
        );

        // A number that an earlier start left behind, of no process, stops nobody.
        write(
            &tester.folder().join("run/process"),
            machine.as_bytes(),
            0o644,
        );
        tester.has_qemu(FINISHES, "none");
        assert_eq!(tester.starts(&["--headless"]).status, Some(0));
    });
}

/// TASKS item 443: a QEMU that ended with an error and without a word, as one does that something else ended, is said
/// not to have told why. One that wrote an empty row has said something. And no shell adds a row of its own.
#[test]
fn a_qemu_that_did_not_say_why_is_told_of_as_one() {
    in_each_shell_at_once("no-words", |tester| {
        for options in [&["--headless"][..], &[]] {
            for (does, says) in [
                ("exit 1", ", and did not say why.\n"),
                ("kill -KILL $$", ", and did not say why.\n"),
                ("echo >&2; exit 1", ". It said:\n\n"),
            ] {
                tester.has_qemu(does, "gtk");
                let ended = tester.starts(options);
                assert_eq!(ended.status, Some(1), "{does}: {}", ended.said);
                let rows = format!(
                    "\nQEMU stopped with an error{says}\nThe System was tested with QEMU {TESTED}. Yours is 9.0.4.\n"
                );
                assert!(ended.said.ends_with(&rows), "{does}: {}", ended.said);
                no_row_of_the_shell_s(&ended);
            }
        }
    });
}

/// TASKS item 443: the two rows for a start file that was changed to give other memory come after an error of QEMU's
/// too, which can refuse such a start. They say MiB, whichever letter stood behind the number. Where the start file
/// cannot tell how much it gives, and where it gives what it came with, they do not come.
#[test]
fn a_changed_memory_is_said_in_mib_after_an_error_too() {
    in_each_shell_at_once("given", |tester| {
        std::thread::scope(|scope| {
            for (gives, mib) in [
                ("48M", Some(48)),
                ("1G", Some(1024)),
                ("2g", Some(2048)),
                ("96", Some(96)),
                ("512", None),
                ("0", None),
                ("lots", None),
                ("1M5", None),
                ("G1", None),
            ] {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("given-{gives}"), tester.shell);
                    tester.script_says_once("    -m 512M \\\n", &format!("    -m {gives} \\\n"));
                    let rows = mib.map_or_else(String::new, given_rows);
                    for options in [&["--headless"][..], &[]] {
                        tester.has_qemu("echo 'no such memory' >&2; exit 1", "gtk");
                        let ended = tester.starts(options);
                        assert_eq!(ended.status, Some(1), "{gives}: {}", ended.said);
                        let end = format!(
                            "\nno such memory\n\nThe System was tested with QEMU {TESTED}. Yours is 9.0.4.\n{rows}"
                        );
                        assert!(ended.said.ends_with(&end), "{gives}: {}", ended.said);

                        tester.has_qemu(&writes(&["a: first"]), "gtk");
                        let ended = tester.starts(options);
                        assert_eq!(ended.status, Some(1), "{gives}: {}", ended.said);
                        assert!(ended.said.ends_with(&rows), "{gives}: {}", ended.said);
                        let said = ended.said.contains("It was started with");
                        assert_eq!(said, mib.is_some(), "{gives}: {}", ended.said);
                    }
                });
            }
        });
    });
}

/// The end of a start that found an earlier one's QEMU, `machine`, still running (TASKS item 424).
fn still_runs_rows(machine: &str) -> String {
    format!(
        "\n\
         An earlier start still runs, from this folder or from a copy of it: QEMU, as\n\
         process {machine}.\n\
         If you see its window, close it. If you see none, type this line here,\n\
         and press Enter. It ends that QEMU and nothing else:\n\
         \x20 kill {machine}\n\
         Then start this again.\n\
         \n\
         The System was not started.\n"
    )
}

/// The same where nothing can say what the process `machine` is.
fn may_run_rows(machine: &str) -> String {
    format!(
        "\n\
         An earlier start may still run, from this folder or from a copy of it, as\n\
         process {machine}.\n\
         The start file cannot see what that is: it may be another program of yours.\n\
         If an earlier start's window is still open, close it, and start this again.\n\
         If you see none, do not end that process unless you know what it is.\n\
         You can unpack the ZIP file into a new folder and start it there.\n\
         \n\
         The System was not started.\n"
    )
}

/// Kills a start with `options` once its machine runs, which goes on without it, and gives the machine's number. The
/// program in QEMU's place stays one to its end here, a minute later, so that `ps` shows its name and its words as it
/// does a real one's.
fn left_behind(tester: &Tester, options: &[&str]) -> String {
    let _ = fs::remove_file(tester.pid());
    tester.has_qemu(
        &format!(
            "printf 'a: first\\r\\n' >intuence-log.txt; echo $$ >'{}'; i=0; while [ $i -lt 600 ]; do i=$((i + 1)); sleep 0.1; done",
            tester.pid().display()
        ),
        "none\ncocoa",
    );
    let mut start = tester
        .command(options)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("a shell");
    wait_for("the machine's start", || {
        fs::read_to_string(tester.pid()).is_ok_and(|pid| pid.ends_with('\n'))
    });
    start.kill().expect("a signal");
    start.wait().expect("its end");
    let machine = fs::read_to_string(tester.pid()).expect("its number");
    assert!(
        signal("-0", machine.trim()),
        "the machine ended with its start"
    );
    assert_eq!(tester.file("run/machine"), machine.as_bytes());
    machine.trim().to_string()
}

/// A second start beside `machine` is refused with exactly `rows` at its end. It starts no QEMU, changes nothing in the
/// folder, and leaves the machine running.
fn leaves_alone(tester: &Tester, machine: &str, rows: &str) {
    let _ = fs::remove_file(tester.root.join("given"));
    let before = tester.everything();
    let ended = tester.starts(&["--headless"]);
    ended.refused(&[]);
    assert!(ended.said.ends_with(rows), "{}", ended.said);
    assert!(!ended.said.contains("already running"), "{}", ended.said);
    assert!(tester.given().is_empty(), "QEMU was started again");
    assert!(tester.everything() == before, "the folder was changed");
    assert!(signal("-0", machine), "the machine was ended");
}

/// TASKS item 424: a start file that was killed leaves its QEMU running, without a window and in one. The next start
/// names that QEMU and starts none beside it, also where another program has got the old start file's number by now.
/// Once the QEMU has ended, a start goes on, and its number is gone with it.
#[test]
fn a_machine_that_outlived_its_start_is_named_and_gets_no_other_beside_it() {
    in_each_shell_at_once("outlived", |tester| {
        for options in [&["--headless"][..], &[]] {
            let machine = left_behind(tester, options);
            let rows = still_runs_rows(&machine);
            leaves_alone(tester, &machine, &rows);
            // This test's own number, of a program that lives.
            write(
                &tester.folder().join("run/process"),
                format!("{}\n", std::process::id()).as_bytes(),
                0o644,
            );
            leaves_alone(tester, &machine, &rows);
            fs::remove_file(tester.folder().join("run/process")).expect("the file");
            // A copy of the folder that has that QEMU's number: its words are the same, so the rows speak of both.
            let copy = Tester::new("outlived-copy", tester.shell);
            let number = format!("{machine}\n");
            write(&copy.folder().join("run/machine"), number.as_bytes(), 0o644);
            leaves_alone(&copy, &machine, &rows);
            assert!(tester.machine_runs());
            wait_for("the machine's end", || !signal("-0", &machine));

            tester.has_qemu(FINISHES, "none\ncocoa");
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(0), "{}", ended.said);
            ended.said_all(&[ITS_RESULT]);
            assert!(!tester.folder().join("run/machine").exists());
        }
        // A window's machine that ends by itself.
        tester.has_qemu(&writes(&["a: first"]), "cocoa");
        let ended = tester.starts(&[]);
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        assert!(!tester.folder().join("run/machine").exists());
    });
}

/// TASKS item 424: where `ps` cannot say what the living number is, the start is refused too, and nobody is told to end
/// that process.
#[test]
fn a_process_that_cannot_be_looked_at_is_never_to_be_ended() {
    in_each_shell_at_once("unseen", |tester| {
        write(
            &tester.qemu().with_file_name("ps"),
            b"#!/bin/sh\nexit 1\n",
            0o755,
        );
        let machine = left_behind(tester, &["--headless"]);
        let rows = may_run_rows(&machine);
        assert!(!rows.contains("kill"));
        leaves_alone(tester, &machine, &rows);
        assert!(tester.machine_runs());
    });
}

/// TASKS item 424: a number in `run/machine` that is another program's by now, a person's own QEMU among them, or no
/// process's, or no number at all, stops no start, and the start ends no such program.
#[test]
fn a_number_that_is_not_this_folder_s_qemu_stops_no_start() {
    in_each_shell_at_once("stranger", |tester| {
        let number = tester.folder().join("run/machine");
        let goes_on = |left: &str| {
            write(&number, left.as_bytes(), 0o644);
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(0), "{left:?}: {}", ended.said);
            ended.said_all(&[ITS_RESULT]);
            assert!(!number.exists(), "{left:?}");
        };
        let own = tester.root.join("own/qemu-system-x86_64");
        write(
            &own,
            b"i=0; while [ $i -lt 600 ]; do i=$((i + 1)); sleep 0.1; done\n",
            0o644,
        );
        let mut sleep = Command::new("sleep");
        sleep.arg("60");
        let mut own_qemu = Command::new("/bin/sh");
        own_qemu.arg(&own).args(["-drive", "file=own.img"]);
        for mut stranger in [sleep, own_qemu] {
            let mut stranger = stranger.spawn().expect("a program");
            goes_on(&format!("{}\n", stranger.id()));
            assert!(
                stranger.try_wait().expect("its state").is_none(),
                "the start ended another program"
            );
            let _ = stranger.kill();
            let _ = stranger.wait();
        }
        let mut gone = Command::new("true").spawn().expect("a program");
        let dead = gone.id().to_string();
        gone.wait().expect("its end");
        for left in [
            format!("{dead}\n").as_str(),
            dead.as_str(),
            "",
            "0\n",
            "-1\n",
            "12 34\n",
            "abc\n",
            "99999999999\n",
        ] {
            goes_on(left);
        }
    });
}

/// TASKS item 424: where the machine's number cannot be written, no machine is started, and the rows speak of the folder and
/// not of an error of QEMU's.
#[test]
fn a_start_that_cannot_write_its_machine_s_number_starts_none() {
    in_each_shell("no-number", |tester| {
        fs::create_dir_all(tester.folder().join("run/machine")).expect("a folder in its place");
        for options in [&["--headless"][..], &[]] {
            let ended = tester.starts(options);
            ended.refused(&["could not be copied into run/.\nIs the disk full?\n"]);
            assert!(!ended.said.contains("QEMU stopped"), "{}", ended.said);
            assert!(tester.given().is_empty(), "QEMU was started");
        }
    });
}

/// What a start says beside an earlier start's record that could not be renamed (TASKS item 454).
const OLD_RECORD_ROWS: &str = "
The last start's record, intuence-log.txt, could not be renamed to
intuence-log-before.txt. Is one of them locked, or open in another program?
Please unlock or close it, and start this again. If that does not help,
unpack the ZIP file into a new folder and start it there.

The System was not started.
";

/// TASKS item 454: where the record of an earlier start cannot be renamed, no machine is started, and that start's result
/// is not told as this one's. The earlier start here has finished. `mv` is a program that fails, and then one that says it
/// has done its work and has done nothing; each says in which language it was started. Last it is the system's own, and a
/// folder in the way makes it fail. The program in QEMU's place leaves the record as it is, as QEMU has to leave a locked
/// one. The start without a window comes first: with nothing to stop it, it tells the old result without anybody's help.
#[test]
fn a_record_that_cannot_be_renamed_is_never_told_as_this_start_s() {
    in_each_shell("old-record", |tester| {
        tester.starts(&["--headless"]).said_all(&[ITS_RESULT]);
        let old = tester.file("intuence-log.txt");
        assert!(!old.is_empty());
        tester.has_qemu("exec sleep 60", "none\ncocoa");
        fs::remove_file(tester.root.join("given")).expect("what QEMU was given");
        let refuses = |does: &str, mv_says: &str| {
            for options in [&["--headless"][..], &[]] {
                let ended = tester.starts(options);
                let start = format!("mv does {does:?}, {options:?}: {}", ended.said);
                assert!(
                    !ended.said.contains(ITS_RESULT),
                    "the old result is told: {start}"
                );
                assert_eq!(ended.status, Some(1), "{start}");
                ended.said_all(&[OLD_RECORD_ROWS, mv_says]);
                assert!(tester.given().is_empty(), "QEMU was started: {start}");
                assert_eq!(tester.file("intuence-log.txt"), old, "{start}");
            }
        };
        let mv = tester.qemu().with_file_name("mv");
        for does in ["exit 1", "exit 0"] {
            let text = format!("#!/bin/sh\necho \"mv in ${{LC_ALL:-no language}}\" >&2\n{does}\n");
            write(&mv, text.as_bytes(), 0o755);
            refuses(does, "mv in C\n");
        }
        fs::remove_file(&mv).expect("the program in mv's place");
        let before = tester.folder().join("intuence-log-before.txt");
        let in_the_way = before.join("intuence-log.txt");
        fs::create_dir_all(&in_the_way).expect("a folder in the way");
        fs::write(in_the_way.join("a file"), "so that it is not empty").expect("a file");
        refuses("what the system's does", "mv: ");
    });
}

/// The start file is asked to end in the moment after the machine's start, which a second's sleep
/// makes long here, before it can end the machine: without a window, in one, and in a full screen.
#[test]
fn a_signal_right_after_the_machine_s_start_leaves_nothing_running() {
    in_each_shell("at-once", |tester| {
        let pid = tester.pid();
        tester.has_qemu(
            &format!(
                "echo $$ >'{}'; kill -TERM $PPID; exec sleep 60",
                pid.display()
            ),
            "none\ncocoa",
        );
        tester.script_says("    machine=$!\n", "    machine=$!\n    sleep 1\n");
        for options in [&["--headless"][..], &[], &["--full-screen"]] {
            let _ = fs::remove_file(&pid);
            let mut terminal = Terminal::shelled(tester, options);
            if options.contains(&"--full-screen") {
                terminal = terminal.asks();
                terminal.types("\n");
            }
            let (ended, left) = terminal.ends_while_open();
            assert!(pid.exists(), "{options:?}: {}", ended.said);
            assert!(!left, "{}, {options:?}: {}", tester.shell, ended.said);
            assert_eq!(ended.status, Some(130), "{options:?}: {}", ended.said);
            ended.said_all(&["\nStopped.\n"]);
        }
    });
}

#[test]
fn the_file_starts_from_any_folder() {
    let tester = Tester::new("dragged", "/bin/sh");
    let mut command = Command::new("/bin/sh");
    let as_before = tester.command(&[]);
    command.env_clear().current_dir("/");
    command
        .arg(tester.folder().join("start.sh"))
        .arg("--headless");
    for (name, value) in as_before.get_envs() {
        command.env(name, value.expect("a value"));
    }
    let ended = Ended::new(&command.output().expect("the file can be started"));
    assert_eq!(ended.status, Some(0), "{}", ended.said);
    ended.said_all(&["checked itself and finished"]);
}

/// `lines` as words of a shell, each behind a space and whole, also one that has an apostrophe.
fn shell_words(lines: &[&str]) -> String {
    let word = |line: &&str| format!(" '{}'", line.replace('\'', r"'\''"));
    lines.iter().map(word).collect()
}

/// What a program in QEMU's place does as a system that writes `lines` and then ends.
fn writes(lines: &[&str]) -> String {
    format!("printf '%s\\r\\n'{} >intuence-log.txt", shell_words(lines))
}

/// A start that ended with too little memory for the system's checks says so with the record's figures, in place of the
/// rows for any start that ended early and of those for the check or the memory map that failed for it, in a window and
/// without one. The rows say how early it stopped: before the system knew what it had for its checks, or after (TASKS
/// item 424). The line written as the checks begin, which a start that still passes has too, changes nothing alone.
///
/// Where the start file was changed to give the machine less memory, and the manifest with it, the rows say how much it
/// was started with (TASKS item 264). Where it gave what it came with, they say that this should be enough and ask for
/// a report: that is said for too little memory alone, and never for a memory map that the system could not use.
#[test]
fn too_little_memory_is_told_of_in_place_of_the_rows_for_a_start_that_ended_early() {
    let heap = "intuence-kernel: boot refused: kernel heap failed; the kernel stops rather than run without it (ADR-0013)";
    let begins = "intuence-kernel: memory: too little for the checks: 79 MiB free as they begin, and they need 104 MiB";
    let objects = "intuence-kernel: boot refused: memory objects failed; the kernel stops rather than run without it (ADR-0013)";
    let at_most = format!("{TOO_LITTLE}50{TOO_LITTLE_AT_MOST}104 MiB");
    let free = format!("{TOO_LITTLE}79{TOO_LITTLE_FREE}104 MiB");
    let (at_most, free) = (at_most.as_str(), free.as_str());
    let (map_rows, most_rows) = (unusable_rows("9.0.4"), at_most_rows("50", "104"));
    let free_rows = free_rows("79", "104");
    let any = format!("It ended before The System had finished.\n{UNFINISHED}");
    let closed = format!("{CLOSED}{CLOSED_ROWS}");
    let cases: [(&[&str], u32, String, &[&str]); 9] = [
        (
            &["a: first", NO_REGION, at_most],
            512,
            format!("{most_rows}{ENOUGH_ROWS}"),
            &["what its loader", "Did it end"],
        ),
        (
            &["a: first", NO_REGION, at_most],
            64,
            format!("{most_rows}{}", given_rows(64)),
            &["what its loader", "Did it end", "report it"],
        ),
        (
            &["a: first", heap, at_most],
            512,
            format!("{most_rows}{ENOUGH_ROWS}"),
            &["what failed", "Did it end"],
        ),
        (
            &["a: first", heap, at_most],
            64,
            format!("{most_rows}{}", given_rows(64)),
            &["what failed", "Did it end", "report it"],
        ),
        (
            &["a: first", begins, objects, free],
            512,
            format!("{free_rows}{ENOUGH_ROWS}"),
            &["what failed", "Did it end"],
        ),
        (
            &["a: first", begins, objects, free],
            96,
            format!("{free_rows}{}", given_rows(96)),
            &["what failed", "Did it end", "report it"],
        ),
        (
            &["a: first", NO_REGION],
            512,
            map_rows.clone(),
            &[
                "too little memory",
                "It was started with",
                "should be enough",
            ],
        ),
        (
            &["a: first", NO_REGION],
            256,
            format!("{}{}", what_happened(&map_rows), given_rows(256)),
            &["too little memory", "should be enough", "report it"],
        ),
        (
            &["a: first", begins],
            512,
            any.clone(),
            &["too little memory", "should be enough"],
        ),
    ];
    let memory = |mib: u32| format!("    -m {mib}M \\\n");
    in_each_shell("too-little", |tester| {
        for (lines, mib, rows, never) in &cases {
            if *mib != 512 {
                tester.script_says_once(&memory(512), &memory(*mib));
            }
            tester.has_qemu(&writes(lines), "gtk");
            for options in [&[][..], &["--headless"]] {
                // Without a reason in the record, a window that is gone has rows of its own.
                let gone = options.is_empty() && *rows == any;
                let rows = if gone { &closed } else { rows };
                let ended = tester.starts(options);
                let case = format!("{lines:?}, {mib} MiB, {options:?}: {}", ended.said);
                assert_eq!(ended.status, Some(1), "{case}");
                assert!(ended.said.ends_with(&format!("\n{rows}")), "{case}");
                assert_eq!(ended.said.contains("nothing is wrong"), gone, "{case}");
                for never in *never {
                    assert!(!ended.said.contains(never), "{never}: {case}");
                }
                let words = tester.given();
                assert_eq!(value(&words, "-m", ""), format!("{mib}M"), "{words:?}");
            }
            if *mib != 512 {
                tester.script_says_once(&memory(*mib), &memory(512));
            }
        }
        // A start file whose own memory was taken out says neither how much it gave nor that it was enough.
        tester.script_says_once(&memory(512), "");
        tester.has_qemu(&writes(&["a: first", NO_REGION, at_most]), "gtk");
        let ended = tester.starts(&["--headless"]);
        let rows = format!("\n{most_rows}");
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
    });
}

/// TASKS item 424: the figures come from the record's first line on too little memory, and only where that line is one
/// that the system writes: each figure of 1 to 4 digits, and the second with its unit. Any other line is said without
/// figures, and never with one that is cut, missing or taken from a later line.
#[test]
fn the_figures_of_too_little_memory_are_the_first_line_s_and_only_where_it_is_whole() {
    let at_most = |most: &str, need: &str| format!("{most}{TOO_LITTLE_AT_MOST}{need}");
    let whole = at_most("50", "104 MiB");
    let bare = BARE_ROWS.to_string();
    let cases = [
        (at_most("9999", "9999 MiB"), at_most_rows("9999", "9999")),
        (
            format!("9999{TOO_LITTLE_FREE}9999 MiB"),
            free_rows("9999", "9999"),
        ),
        (at_most("0", "104 MiB"), at_most_rows("0", "104")),
        (at_most("12345", "104 MiB"), bare.clone()),
        (at_most("50", "10400 MiB"), bare.clone()),
        (at_most("", "104 MiB"), bare.clone()),
        // A letter, and no digit.
        (at_most("5O", "104 MiB"), bare.clone()),
        (at_most("50", "104 KiB"), bare.clone()),
        ("50 MiB here, 104 MiB there".into(), bare.clone()),
        (
            format!("50 MiB here, 104 MiB there\\r\\n{TOO_LITTLE}{whole}"),
            bare,
        ),
        (format!("{whole}; more"), at_most_rows("50", "104")),
    ];
    in_each_shell("figures", |tester| {
        for (rest, rows) in &cases {
            let lines = format!("a: first\\r\\n{NO_REGION}\\r\\n{TOO_LITTLE}{rest}\\r\\n");
            tester.has_qemu(&format!("printf '{lines}' >intuence-log.txt"), "none");
            let ended = tester.starts(&["--headless"]);
            assert_eq!(ended.status, Some(1), "{rest}: {}", ended.said);
            let rows = format!("\n{rows}{ENOUGH_ROWS}");
            assert!(ended.said.ends_with(&rows), "{rest}: {}", ended.said);
            assert!(!ended.said.contains("what its loader"), "{}", ended.said);
        }
    });
}

/// TASKS item 424: a start without a window whose loader could not get memory says so with the loader's own line, in place
/// of the rows for a record that went quiet. Only a line of the loader's that says it ended the start is one: a file that
/// could not be read for another reason is none, and neither is the line after which the loader goes on, though it can hold
/// the firmware's same word. A record with nothing at all has rows of its own. The loader's closing line stands under the
/// lines on memory too, and they still have the rows on memory (TASKS item 428).
#[test]
fn a_loader_without_memory_is_told_of_by_its_own_line_and_no_other() {
    let read = r"cannot read \EFI\INTUENCE\KERNEL.VNBF: EFI_OUT_OF_RESOURCES";
    let not_found = r"intuence-boot: cannot read \EFI\INTUENCE\KERNEL.VNBF: EFI_NOT_FOUND";
    let goes_on = "intuence-boot: no program: EFI_OUT_OF_RESOURCES: no memory for its page hashes: cannot allocate 1 pages";
    let quiet = |last: &str| {
        format!(
            "It ended before The System had finished: nothing new came in its\n\
             record, intuence-log.txt, for 2 minutes, so the start file ended it.\n\
             The last line it wrote there was:\n\
             \x20 {last}\n\
             Please keep intuence-log.txt, which says how far it came, and try again:\n\
             each start is a new one.\n\
             If it happens again, please report it. START-HERE.txt says how.\n"
        )
    };
    let loader = |said: &str| format!("{}{ENOUGH_ROWS}", loader_memory_rows(said));
    let long = format!("cannot allocate {} pages for the kernel", "1".repeat(80));
    let cases: Vec<(&str, Vec<String>, String)> = vec![
        (
            "pages",
            vec![
                "intuence-boot: cannot allocate 1738 pages for the kernel".into(),
                CLOSES[0].into(),
            ],
            loader("cannot allocate 1738 pages for the kernel"),
        ),
        (
            "read",
            vec![format!("intuence-boot: {read}"), CLOSES[0].into()],
            loader(read),
        ),
        (
            "long",
            vec![format!("intuence-boot: {long}"), CLOSES[0].into()],
            loader(&format!("{}...", &long[..FAULT_WIDTH - 3])),
        ),
        ("not-found", vec![not_found.into()], quiet(not_found)),
        (
            "goes-on",
            vec![goes_on.into()],
            quiet(&format!("{}...", &goes_on[..FAULT_WIDTH - 3])),
        ),
    ];
    in_each_shell_at_once("loader-memory", |tester| {
        std::thread::scope(|scope| {
            for (name, lines, rows) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("loader-{name}"), tester.shell);
                    tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
                    let mut all = vec!["BdsDxe: loading Boot0001", "intuence-boot: firmware"];
                    all.extend(lines.iter().map(String::as_str));
                    all.push("BdsDxe: failed to start Boot0001");
                    tester.has_qemu(&halts_after(&all, &tester.pid()), "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert_eq!(ended.status, Some(1), "{name}: {}", ended.said);
                    let rows = format!("\n\n{rows}");
                    assert!(ended.said.ends_with(&rows), "{name}: {}", ended.said);
                });
            }
        });
        tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
        tester.has_qemu(&writes_nothing(&tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        let rows = format!(
            "\n\n{NO_RECORD_ROWS}\
             Please try again: each start is a new one.\n\
             If it happens again, please report it, with your QEMU's version, 9.0.4.\n\
             START-HERE.txt says how.\n"
        );
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
        // A start whose record has such a line of the loader's, and which finished, gives its result alone.
        tester.has_qemu(&FINISHES.replace("a: first", goes_on), "none");
        let ended = tester.starts(&["--headless"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&[ITS_RESULT]);
        assert!(
            !ended.said.contains("its loader could not"),
            "{}",
            ended.said
        );
    });
}

/// TASKS item 424: where the start file was changed to give other memory, every ending without a result says what
/// happened, and then only how much it was started with and to start it again unchanged. Nobody is asked to report a
/// package that was changed, or to try anything else. A start with a result is told of as any other.
#[test]
fn a_changed_start_file_is_what_every_ending_without_a_result_speaks_of() {
    let line = |text: &str| text.to_string();
    let cases: Vec<(&str, Vec<String>, String)> = vec![
        ("nothing", vec![], NO_RECORD_ROWS.into()),
        (
            "firmware",
            vec![line("BdsDxe: failed to load Boot0002: Not Found")],
            NEVER_STARTED_ROWS.into(),
        ),
        (
            "quiet",
            vec![line("intuence-kernel: begins: memory objects")],
            line(
                "It ended before The System had finished: nothing new came in its\nrecord, intuence-log.txt, for 2 minutes, so the start file ended it.\nThe last line it wrote there was:\n  intuence-kernel: begins: memory objects\n",
            ),
        ),
        (
            "loader-memory",
            vec![line(
                "intuence-boot: cannot allocate 1738 pages for the kernel",
            )],
            loader_memory_rows("cannot allocate 1738 pages for the kernel"),
        ),
        (
            "timer",
            vec![
                line(REFUSED[0]),
                line(
                    "intuence-kernel: boot refused: APIC timer failed; the kernel stops rather than run without it (ADR-0013)",
                ),
            ],
            line(
                "It ended before The System had finished. Its record,\nintuence-log.txt, says \"APIC timer is wrong\".\nThat can happen when your computer is slow or has too much else to do.\n",
            ),
        ),
        ("below", vec![line(BELOW)], BELOW_ROWS.into()),
        (
            "unisolated",
            vec![line(UNISOLATED)],
            what_happened(UNISOLATED_ROWS),
        ),
        (
            "panic",
            vec![
                line("intuence-kernel: panic: panicked at framekernel/src/x.rs:10:5:"),
                line("boom"),
            ],
            what_happened(&fault_rows("panic: boom (at framekernel/src/x.rs:10:5)")),
        ),
        (
            "halted",
            vec![line(BOOT_FLOW)],
            what_happened(&fault_rows("the kernel did not start on the boot flow")),
        ),
        (
            "map",
            vec![line(NO_REGION)],
            what_happened(&unusable_rows("9.0.4")),
        ),
        (
            "rejected",
            vec![line("intuence-boot: kernel rejected: bad signature")],
            line(
                "It ended before The System had started: its loader found no\nkernel that it can use.\n",
            ),
        ),
        (
            "loader-refused",
            vec![
                line("intuence-boot: cannot place the kernel"),
                line(CLOSES[0]),
            ],
            what_happened(&loader_refused_rows("cannot place the kernel")),
        ),
        (
            "loader-panic",
            vec![
                line("intuence-boot: panic: panicked at boot/uefi/src/main.rs:1:2:"),
                line("boom"),
            ],
            line(
                "It ended before The System had started: its loader stopped on an\nerror in its own code. Its record, intuence-log.txt, says:\n  panic: boom (at boot/uefi/src/main.rs:1:2)\n",
            ),
        ),
    ];
    let changed = |tester: &Tester| {
        tester.script_says_once("    -m 512M \\\n", "    -m 48M \\\n");
    };
    in_each_shell_at_once("changed", |tester| {
        std::thread::scope(|scope| {
            for (name, lines, rows) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("changed-{name}"), tester.shell);
                    tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
                    changed(&tester);
                    let lines: String = lines
                        .iter()
                        .map(|line| format!("printf '%s\\r\\n' '{line}'; "))
                        .collect();
                    let machine = format!(
                        "{{ :; {lines}}} >intuence-log.txt; echo $$ >'{}'; exec sleep 600",
                        tester.pid().display()
                    );
                    tester.has_qemu(&machine, "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert_eq!(ended.status, Some(1), "{name}: {}", ended.said);
                    let end = format!("\n\n{rows}{}", given_rows(48));
                    assert!(ended.said.ends_with(&end), "{name}: {}", ended.said);
                    for never in ["report it", "Please", "Unpack", "--software"] {
                        assert!(!rows.contains(never), "{name}: {never}: {rows}");
                    }
                });
            }
        });
        // A window that closed, a machine that ended by itself without one, and Control and C in a window.
        changed(tester);
        tester.has_qemu(&writes(&["a: first"]), "gtk");
        let early = "It ended before The System had finished.\n";
        for (options, says) in [(&[][..], CLOSED), (&["--headless"], early)] {
            let ended = tester.starts(options);
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            let rows = format!("\n\n{says}{}", given_rows(48));
            assert!(ended.said.ends_with(&rows), "{options:?}: {}", ended.said);
        }
        tester.has_qemu(&machine(tester, "early"), "gtk");
        let ended = stopped(tester, &[], "\x03");
        let rows = format!("\n{LEFT}{}", given_rows(48));
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
        // With a result, nothing of it is said.
        tester.has_qemu(FINISHES, "none");
        let ended = tester.starts(&["--headless"]);
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        ended.said_all(&[ITS_RESULT]);
        assert!(
            !ended.said.contains("It was started with"),
            "{}",
            ended.said
        );
    });
}

/// What a program in QEMU's place does as a kernel that writes `lines` and then halts, as the system does where it
/// stops early: it goes on running, as QEMU does (TASKS item 338). Its number is in `pid`.
fn halts_after(lines: &[&str], pid: &Path) -> String {
    format!(
        "printf '%s\\r\\n'{} >intuence-log.txt; echo $$ >'{}'; exec sleep 600",
        shell_words(lines),
        pid.display()
    )
}

/// The same, of a machine into whose record nothing ever comes.
fn writes_nothing(pid: &Path) -> String {
    format!(
        ": >intuence-log.txt; echo $$ >'{}'; exec sleep 600",
        pid.display()
    )
}

/// Runs `test` in each shell, and each of them at once.
fn in_each_shell_at_once(name: &str, test: impl Fn(&Tester) + Sync) {
    std::thread::scope(|scope| {
        for shell in shells() {
            let test = &test;
            scope.spawn(move || test(&Tester::new(name, shell)));
        }
    });
}

/// The system's line that refuses a processor below its baseline, as the kernel writes it.
const BELOW: &str = "intuence-kernel: this CPU is below the x86-64-v3 baseline Intuence Operating System requires (CLAUDE.md \u{a7}14); missing: AVX2 FMA: CPU baseline failed";
/// The loader's line that refuses such a processor before it starts the system (TASKS item 22).
const LOADER_BELOW: &str = "intuence-boot: this processor is below the x86-64-v3 baseline Intuence Operating System requires; missing: AVX2 FMA; the kernel is not started";
/// Their rows, the same for each, before the ones for the processor it was given.
const BELOW_ROWS: &str = "\
It ended before The System had finished. Its record,
intuence-log.txt, says the processor it was given lacks what
The System needs: AVX2 FMA.
";
/// The system's stop where it cannot keep itself from user pages, as the kernel writes it (TASKS item 374).
const UNISOLATED: &str =
    "intuence-kernel: supervisor protection from user pages is not in force: user isolation failed";
/// The line before that stop, with SMEP's and SMAP's values as the kernel writes them.
fn incomplete(smep: bool, smap: bool) -> String {
    format!(
        "intuence-kernel: SMEP {smep}, SMAP {smap}: supervisor isolation from user pages incomplete"
    )
}
/// The rows for QEMU's software processor where it lacks `lacks`, each name after a space (TASKS item 374).
fn lacking_rows(lacks: &str) -> String {
    format!(
        "It ended before The System had finished. Its record,\n\
         intuence-log.txt, says the processor it was given lacks what\n\
         The System needs:{lacks}.\n\
         It was given QEMU's software processor, which should have all that\n\
         The System needs. Please keep intuence-log.txt and report it,\n\
         with your QEMU's version, 9.0.4. START-HERE.txt says how.\n"
    )
}
/// The rows for user isolation that failed where the processor has what it needs (TASKS item 374).
const UNISOLATED_ROWS: &str = "\
It ended before The System had finished. Its record,
intuence-log.txt, says what failed that it cannot go on without:
user isolation.
So it stopped. Please keep intuence-log.txt and report it.
START-HERE.txt says how.
";
/// A memory map that the system could not use, as the kernel writes it.
const NO_REGION: &str =
    "intuence-kernel: no usable region can hold the 1234-page frame bitmap and table pool";
/// The rows of a start that ended on [`NO_REGION`], a line of [`Stops::unusable`], with this QEMU's `version`.
fn unusable_rows(version: &str) -> String {
    unusable_rows_saying(
        version,
        "no usable region can hold the 1234-page frame bitmap and table pool",
    )
}
/// `rows` up to what to do, which begins with "Please keep" on a row of its own or behind a sentence.
fn what_happened(rows: &str) -> String {
    let (before, _) = rows.split_once("Please keep").expect("what to do");
    format!("{}\n", before.trim_end())
}
/// The rows of a start that ended on a line of [`Stops::unusable`] that the row says as `said`, with this QEMU's
/// `version`.
fn unusable_rows_saying(version: &str, said: &str) -> String {
    format!(
        "It ended before The System had finished: it could not use\n\
         what its loader handed it. Its record, intuence-log.txt, says:\n\
         \x20 {said}\n\
         Please keep intuence-log.txt and report it, with your QEMU's version, {version}.\n\
         START-HERE.txt says how.\n"
    )
}
/// The kernel's line where it did not start on its boot flow, as `framekernel/src/kernel.rs` writes it (TASKS item
/// 378).
const BOOT_FLOW: &str = "intuence-kernel: the kernel did not start on the boot flow";
/// The kernel's line where its loader did not apply its relocations, as `framekernel/src/report.rs` writes it (TASKS
/// item 378).
const RELOCATIONS: &str = "intuence-kernel: invalid image: relocations not applied";
/// The rows that a fault of the system's own brings, around what it said.
fn fault_rows(said: &str) -> String {
    format!(
        "It ended before The System had finished: it stopped on an error\n\
         in its own code. Its record, intuence-log.txt, says:\n\
         \x20 {said}\n\
         Please keep intuence-log.txt and report it. START-HERE.txt says how.\n"
    )
}

/// TASKS item 338: a start without a window ends by itself a few seconds after a line after which neither the system
/// nor its loader goes on, though QEMU goes on running, and says why: each of the lines, with the rows it brings. The
/// loader's is followed by the firmware's own lines, one a second, as a firmware goes on.
#[test]
fn a_start_without_a_window_ends_by_itself_where_the_system_stops_and_says_why() {
    let refused = "intuence-kernel: boot refused: kernel heap, TLB shootdown failed; the kernel stops rather than run without them (ADR-0013)";
    let at_most = format!("{TOO_LITTLE}50{TOO_LITTLE_AT_MOST}104 MiB");
    let memory = format!("{TOO_LITTLE}79{TOO_LITTLE_FREE}104 MiB");
    let timer = "intuence-kernel: boot refused: APIC timer failed; the kernel stops rather than run without it (ADR-0013)";
    let breakpoint =
        "intuence-kernel: exception 3 (#BP breakpoint) at rip image +0x1f20, error code 0x0";
    let page_fault =
        "intuence-kernel: exception 14 (#PF page fault) at rip image +0x2000, error code 0x2";
    let (no_smap, no_smep, neither, both) = (
        incomplete(true, false),
        incomplete(false, true),
        incomplete(false, false),
        incomplete(true, true),
    );
    let violated =
        "intuence-kernel: page protection violated: a user page read from the kernel: Read";
    let long = format!("intuence-boot: cannot place {}", "1".repeat(80));
    let cases: Vec<(&str, Vec<&str>, String)> = vec![
        (
            "below",
            vec!["a: first", BELOW],
            lacking_rows(" AVX2 FMA"),
        ),
        (
            "loader-below",
            vec!["intuence-boot: firmware", LOADER_BELOW, "BdsDxe: failed to start Boot0001"],
            lacking_rows(" AVX2 FMA"),
        ),
        // TASKS item 374: the processor's rows, naming what the line before the stop names as false.
        ("no-smap", vec!["a: first", no_smap.as_str(), UNISOLATED], lacking_rows(" SMAP")),
        ("no-smep", vec!["a: first", no_smep.as_str(), UNISOLATED], lacking_rows(" SMEP")),
        ("neither", vec!["a: first", neither.as_str(), UNISOLATED], lacking_rows(" SMEP SMAP")),
        // A test of the protection that failed with both features there, the stop alone, and a line that names no
        // feature as false: the rows of a check that failed.
        ("violated", vec!["a: first", violated, UNISOLATED], UNISOLATED_ROWS.into()),
        ("unisolated", vec!["a: first", UNISOLATED], UNISOLATED_ROWS.into()),
        ("both-true", vec!["a: first", both.as_str(), UNISOLATED], UNISOLATED_ROWS.into()),
        (
            "refused",
            vec!["a: first", refused],
            UNISOLATED_ROWS.replace("user isolation", "kernel heap, TLB shootdown"),
        ),
        (
            "memory",
            vec!["a: first", "intuence-kernel: boot refused: memory objects failed; the kernel stops rather than run without it (ADR-0013)", memory.as_str()],
            format!("{}{ENOUGH_ROWS}", free_rows("79", "104")),
        ),
        // TASKS item 424: too little memory that the system met before its checks, at the memory map.
        (
            "memory-early",
            vec!["a: first", NO_REGION, at_most.as_str()],
            format!("{}{ENOUGH_ROWS}", at_most_rows("50", "104")),
        ),
        (
            "timer",
            vec!["a: first", REFUSED[0], timer],
            REFUSED_ROWS.into(),
        ),
        (
            "panic",
            vec![
                "a: first",
                "intuence-kernel: panic: panicked at framekernel/src/x.rs:10:5:",
                "index out of bounds: the len is 3 but the index is 7",
                "intuence-kernel: backtrace: image +0x1f20, image +0x2000",
            ],
            fault_rows("panic: index out of bounds: the len is 3 but the index is 7 (at framekern..."),
        ),
        (
            "exception",
            vec![
                breakpoint,
                "intuence-kernel: breakpoint handled; resuming",
                page_fault,
                "intuence-kernel: rsp image +0x3000 rflags 0x2 cs 0x8 rax 0 rbx 0 rcx 0 rdx 0",
            ],
            fault_rows("exception 14 (#PF page fault) at rip image +0x2000, error code 0x2"),
        ),
        ("unusable", vec!["a: first", NO_REGION], unusable_rows("9.0.4")),
        // TASKS item 378: the kernel's two halts that wrote no stop line before. Relocations that the loader did not
        // apply have the rows of what the loader handed it; a kernel off its boot flow, a fault's rows with its line.
        (
            "relocations",
            vec!["a: first", RELOCATIONS],
            unusable_rows_saying("9.0.4", "invalid image: relocations not applied"),
        ),
        (
            "boot-flow",
            vec!["a: first", BOOT_FLOW],
            fault_rows("the kernel did not start on the boot flow"),
        ),
        (
            "loader-panic",
            vec![
                "intuence-boot: firmware",
                "intuence-boot: panic: panicked at boot/uefi/src/main.rs:1:2:",
                "boom",
            ],
            "It ended before The System had started: its loader stopped on an\nerror in its own code. Its record, intuence-log.txt, says:\n  panic: boom (at boot/uefi/src/main.rs:1:2)\nPlease keep intuence-log.txt and report it. START-HERE.txt says how.\n".into(),
        ),
        // TASKS item 428: every other refusal of the loader's has its closing line under it, and ends by that. A processor
        // without NX has the processor's rows, and a kernel that it cannot use says to unpack the ZIP file again. For any
        // other, the rows quote its last own line, whether the loader stays or goes back to the firmware, and also where no
        // start file has ever heard of the reason.
        (
            "no-nx",
            vec!["intuence-boot: firmware", "intuence-boot: the processor has no NX bit", CLOSES[0], CLOSES[1]],
            lacking_rows(" NX"),
        ),
        (
            "no-kernel",
            vec!["intuence-boot: firmware", r"intuence-boot: no Framekernel image at \EFI\INTUENCE\KERNEL.VNBF", CLOSES[0], CLOSES[1]],
            NO_KERNEL_ROWS.into(),
        ),
        (
            "short-kernel",
            vec!["intuence-boot: firmware", "intuence-boot: the kernel file cannot be used: Short", CLOSES[0], CLOSES[1]],
            NO_KERNEL_ROWS.into(),
        ),
        (
            "unread",
            vec!["intuence-boot: firmware", r"intuence-boot: cannot read \EFI\INTUENCE\KERNEL.VNBF: EFI_DEVICE_ERROR", CLOSES[0], CLOSES[1]],
            loader_refused_rows(r"cannot read \EFI\INTUENCE\KERNEL.VNBF: EFI_DEVICE_ERROR"),
        ),
        (
            "not-placed",
            vec!["intuence-boot: firmware", "intuence-boot: cannot place the kernel: NotWritable(4096)", CLOSES[0], CLOSES[1]],
            loader_refused_rows("cannot place the kernel: NotWritable(4096)"),
        ),
        (
            "unheard-of",
            vec!["intuence-boot: firmware", "intuence-boot: a reason that nobody has written yet", GOES_BACK, "BdsDxe: failed to start Boot0001"],
            loader_refused_rows("a reason that nobody has written yet"),
        ),
        (
            "long-refusal",
            vec![long.as_str(), CLOSES[0], CLOSES[1]],
            loader_refused_rows(&format!("cannot place {}...", "1".repeat(FAULT_WIDTH - 3 - 13))),
        ),
    ];
    in_each_shell_at_once("stops", |tester| {
        std::thread::scope(|scope| {
            for (name, lines, rows) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("stop-{name}"), tester.shell);
                    tester.has_qemu(&halts_after(lines, &tester.pid()), "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert_eq!(ended.status, Some(1), "{name}: {}", ended.said);
                    assert!(
                        ended.said.ends_with(&format!("\n{rows}")),
                        "{name}: {}",
                        ended.said
                    );
                    assert!(!ended.said.contains("checked itself"), "{}", ended.said);
                });
            }
            // The loader refused the kernel, and the firmware goes on, writing a line a second.
            scope.spawn(move || {
                let tester = Tester::new("stop-rejected", tester.shell);
                let pid = tester.pid();
                tester.has_qemu(
                    &format!(
                        "printf 'intuence-boot: kernel rejected: bad signature\\r\\n' >intuence-log.txt; echo $$ >'{}'; while :; do printf 'BdsDxe: failed to start Boot0001\\r\\n' >>intuence-log.txt; sleep 1; done",
                        pid.display()
                    ),
                    "none",
                );
                let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                assert_eq!(ended.status, Some(1), "{}", ended.said);
                let rows = format!("\n{NO_KERNEL_ROWS}");
                assert!(ended.said.ends_with(&rows), "{}", ended.said);
            });
        });
    });
}

/// The Founder session's condition 4, as it ruled: a fault's row has its words and then its place, from the line
/// after it unless that line is the system's or the loader's own, on one row of ASCII cut to 76 characters with
/// "...". A long place, long words, words of two lines, and no words at all.
#[test]
fn a_fault_s_row_is_its_words_and_then_its_place_on_one_row() {
    let place = "panicked at framekernel/src/x.rs:10:5:";
    let long_place = "panicked at framekernel/src/a/very/long/path/that/goes/on/and/on/to/a/deep/file.rs:1234:56:";
    let cases: [(&str, &[&str], &str); 5] = [
        (
            "long-place",
            &[long_place, "short words"],
            "panic: short words (at framekernel/src/a/very/long/path/that/goes/on/and/...",
        ),
        (
            "long-words",
            &[
                place,
                "a very long message that keeps going and going well past the end of a row of seventy-six",
            ],
            "panic: a very long message that keeps going and going well past the end o...",
        ),
        (
            "two-lines",
            &[place, "first line of two", "second line of two"],
            "panic: first line of two (at framekernel/src/x.rs:10:5)",
        ),
        (
            "no-words",
            &[place],
            "panic: panicked at framekernel/src/x.rs:10:5",
        ),
        (
            "own-line-next",
            &[place, "intuence-kernel: backtrace: image +0x1f20"],
            "panic: panicked at framekernel/src/x.rs:10:5",
        ),
    ];
    in_each_shell_at_once("faults", |tester| {
        std::thread::scope(|scope| {
            for (name, said, row) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("fault-{name}"), tester.shell);
                    let mut lines = vec!["a: first".to_string()];
                    lines.push(format!("intuence-kernel: panic: {}", said[0]));
                    lines.extend(said[1..].iter().map(|line| (*line).to_string()));
                    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
                    tester.has_qemu(&halts_after(&lines, &tester.pid()), "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert!(
                        ended.said.ends_with(&format!("\n{}", fault_rows(row))),
                        "{name}: {}",
                        ended.said
                    );
                    assert!(row.is_ascii() && row.len() <= FAULT_WIDTH, "{row}");
                    assert_eq!(row.len() == FAULT_WIDTH, row.ends_with("..."), "{row}");
                });
            }
        });
    });
}

/// A start without a window whose record has not grown for the start file's bound is stuck, and ends by itself with
/// its rows. One whose record grows more often than that goes on to its result. The bound is made 3 seconds here.
#[test]
fn a_start_whose_record_stays_the_same_ends_by_itself() {
    in_each_shell_at_once("quiet", |tester| {
        tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
        tester.has_qemu(&halts_after(&["a: first"], &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        let rows = format!(
            "\n{NEVER_STARTED_ROWS}\
             Please try again: each start is a new one.\n\
             If it happens again, please keep intuence-log.txt and report it, with your\n\
             QEMU's version, 9.0.4. START-HERE.txt says how.\n"
        );
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
        // TASKS item 424's starts with little memory say why this row names no memory: the firmware's lines are the
        // same for any reason.
        assert!(!ended.said.contains("memory"), "{}", ended.said);
        // A line every 2 seconds, for 8, and then the result.
        let pid = tester.pid();
        tester.has_qemu(
            &format!(
                ": >intuence-log.txt; echo $$ >'{}'; for line in 1 2 3 4; do printf 'a: %s\\r\\n' $line >>intuence-log.txt; sleep 2; done; printf 'kernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\nkernel: the end\\r\\n' >>intuence-log.txt; exec sleep 600",
                pid.display()
            ),
            "none",
        );
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(30));
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        assert!(ended.said.contains(ITS_RESULT), "{}", ended.said);
    });
}

/// TASKS item 374: where nothing new came in the record for the bound, the rows say the last line of the system's or
/// its loader's own that the record has, whole with its first word, two spaces in, as printable ASCII and cut to 76
/// characters with "...". Another program's lines after it, such as the firmware's, are not that line.
#[test]
fn a_start_that_went_quiet_says_the_last_line_its_system_wrote() {
    let long = format!("intuence-kernel: begins: \u{1b}[2J{}", "x".repeat(60));
    let cut = format!("  intuence-kernel: begins: ?[2J{}...", "x".repeat(44));
    let cases: Vec<(&str, Vec<&str>, &str)> = vec![
        (
            "kernel",
            vec![
                "intuence-boot: firmware",
                "intuence-kernel: begins: memory objects",
                "BdsDxe: loading Boot0001",
            ],
            "  intuence-kernel: begins: memory objects",
        ),
        (
            "loader",
            vec!["a: first", "intuence-boot: loading the kernel"],
            "  intuence-boot: loading the kernel",
        ),
        ("long", vec!["a: first", long.as_str()], cut.as_str()),
        // A refusal whose closing line never came: only that line says that the loader does not go on (TASKS item 428).
        (
            "unclosed",
            vec![
                "intuence-boot: firmware",
                "intuence-boot: cannot read the kernel: NOT_FOUND",
            ],
            "  intuence-boot: cannot read the kernel: NOT_FOUND",
        ),
    ];
    in_each_shell_at_once("quiet-last", |tester| {
        std::thread::scope(|scope| {
            for (name, lines, last) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("quiet-{name}"), tester.shell);
                    tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
                    tester.has_qemu(&halts_after(lines, &tester.pid()), "none");
                    let ended = tester
                        .ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                    assert_eq!(ended.status, Some(1), "{name}: {}", ended.said);
                    let rows = format!(
                        "\nIt ended before The System had finished: nothing new came in its\n\
                         record, intuence-log.txt, for 2 minutes, so the start file ended it.\n\
                         The last line it wrote there was:\n\
                         {last}\n\
                         Please keep intuence-log.txt, which says how far it came, and try again:\n\
                         each start is a new one.\n\
                         If it happens again, please report it. START-HERE.txt says how.\n"
                    );
                    assert!(ended.said.ends_with(&rows), "{name}: {}", ended.said);
                });
            }
        });
    });
}

/// Bytes that a terminal would act on, or that are no printable ASCII, as a program in the machine may write them (SF-47,
/// role 16's list): ESC with a CSI and with an OSC sequence, which a BEL ends; ESC alone; DEL; a CR inside a line; a NUL;
/// a byte that is no UTF-8; and C1's CSI, as the byte 0x9B and as U+009B. The CR stands right before the NUL: a filter
/// that drops a line's CR before it has replaced the bytes can lose it there.
const ACTS: &[u8] = b"\x1b[2J\x1b]0;t\x07\x1b\x7f\r\0\xff\x9b\xc2\x9b";

/// `bytes` as a start may say them: each one that is no printable ASCII is a "?".
fn shown(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| match byte {
            b' '..=b'~' => char::from(byte),
            _ => '?',
        })
        .collect()
}

/// `text`, with [`ACTS`] in the place of each "@".
fn acting(text: &str) -> Vec<u8> {
    text.split('@')
        .map(str::as_bytes)
        .collect::<Vec<_>>()
        .join(ACTS)
}

/// Asserts that all that the last start of `tester` said, on both of its outputs, is printable ASCII and line ends.
fn said_only_printable_ascii(tester: &Tester, what: &str) {
    let said = fs::read(tester.root.join("said")).expect("its words");
    let wrong: Vec<u8> = said
        .iter()
        .copied()
        .filter(|byte| !matches!(byte, b'\n' | b' '..=b'~'))
        .collect();
    assert!(
        wrong.is_empty(),
        "{}: {what}: the terminal got the bytes {wrong:x?}: {}",
        tester.shell,
        shown(&said)
    );
}

/// SF-47, HT1 and HT3: a program in the machine can write any byte to the record, and can cause lines among QEMU's words.
/// Whatever part of either a start says, the terminal gets printable ASCII alone, with a "?" for each other byte, and the
/// rest of the line is still said. The bytes are in each kind of line that a start quotes, and on both outputs of the
/// program in QEMU's place, with and without a window. The record itself keeps every byte.
#[test]
fn whatever_the_machine_writes_is_printable_ascii_in_the_terminal() {
    let result = format!(
        "{VERDICT}degraded: 8 of 9 proofs passed; failed: @\r\n{RESULT}8 of 9 checks @\r\n{EMPTY}@\r\n{EMPTY}b @\r\n{PARTS}@\r\n{UNMEASURED}@\r\n{UNCHECKED}@\r\n{LAST_LINE}\r\n"
    );
    let too_little = format!("{TOO_LITTLE}@\r\n");
    // The record, and the rows that say the part of it with the bytes.
    let cases: [(&str, &str, &str); 11] = [
        (
            "refusal",
            "intuence-boot: cannot place @\r\nThis start has stopped, for the reason above. Nothing more will happen here.\r\n",
            "says:\n  cannot place @\n",
        ),
        (
            "words",
            "intuence-kernel: panic: panicked at x.rs:1:2:\r\nlost @.\r\n",
            "  panic: lost @. (at x.rs:1:2)\n",
        ),
        (
            "place",
            "intuence-kernel: panic: panicked at @.rs:1:2:\r\n",
            "  panic: panicked at @.rs:1:2\n",
        ),
        (
            "exception",
            "intuence-kernel: exception 14 @ at\r\nintuence-kernel: rsp 0x0\r\n",
            "  exception 14 @ at\n",
        ),
        (
            "map",
            "intuence-kernel: no usable region can hold @ pages\r\n",
            "  no usable region can hold @ pages\n",
        ),
        (
            "check",
            "intuence-kernel: boot refused: heap @ failed; the rest\r\n",
            "without:\nheap @.\n",
        ),
        (
            "isolation",
            "intuence-kernel: supervisor protection from user pages is not in force: user @ failed\r\n",
            "without:\nuser @.\n",
        ),
        (
            "processor",
            "intuence-kernel: below; missing: AVX2 @ FMA: CPU baseline failed\r\n",
            "needs: AVX2 @ FMA.\n",
        ),
        (
            "loader",
            "intuence-boot: cannot allocate @ pages\r\n",
            "  cannot allocate @ pages\n",
        ),
        ("memory", &too_little, BARE_ROWS),
        (
            "result",
            &result,
            "\n  8 of 9 checks @\n  FAILED: @\n  Nothing to test: @\n  Nothing to test: b @\n  Did not work, or was not tested: @\n  NOT MEASURED: @\n    It could not be measured.\n    It's 100% not passed: $(no) & <none>.\n  Not checked: @\n",
        ),
    ];
    in_each_shell_at_once("bytes", |tester| {
        std::thread::scope(|scope| {
            for (name, record, rows) in &cases {
                scope.spawn(move || {
                    let tester = Tester::new(&format!("bytes-{name}"), tester.shell);
                    let record = acting(record);
                    write(&tester.root.join("record"), &record, 0o644);
                    write(&tester.root.join("acts"), &acting("qemu: @\n"), 0o644);
                    tester.has_qemu(
                        &format!(
                            "cat '{root}/record' >intuence-log.txt; cat '{root}/acts'; cat '{root}/acts' >&2; exit 0",
                            root = tester.root.display()
                        ),
                        "none\ncocoa",
                    );
                    let rows = rows.replace('@', &shown(ACTS));
                    for options in [&["--headless", "--software"][..], &["--software"]] {
                        let what = format!("{name}, {options:?}");
                        let ended = tester.ends_by_itself(options, Duration::from_secs(30));
                        said_only_printable_ascii(&tester, &what);
                        assert!(ended.said.contains(&rows), "{what}: {}", ended.said);
                        // The program in QEMU's place wrote on both outputs, and none of it is QEMU's failure.
                        assert!(!ended.said.contains("qemu: "), "{what}: {}", ended.said);
                        assert_eq!(tester.file("intuence-log.txt"), record, "{what}");
                    }
                });
            }
        });
    });
}

/// SF-47: the same for the last line of a start that went quiet, whose row a program in the machine can choose.
#[test]
fn a_quiet_start_s_last_line_is_printable_ascii_in_the_terminal() {
    in_each_shell_at_once("quiet-bytes", |tester| {
        tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
        let record = acting("intuence-kernel: begins: @ objects\r\n");
        write(&tester.root.join("record"), &record, 0o644);
        tester.has_qemu(
            &format!(
                "cat '{}' >intuence-log.txt; echo $$ >'{}'; exec sleep 600",
                tester.root.join("record").display(),
                tester.pid().display()
            ),
            "none",
        );
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
        said_only_printable_ascii(tester, "quiet");
        let row = format!("\n  intuence-kernel: begins: {} objects\n", shown(ACTS));
        assert!(ended.said.contains(&row), "{}", ended.said);
    });
}

/// SF-47 and TASKS item 390: where QEMU fails, its own words are said through the same filter, from both of its outputs,
/// and the person's home folder in them is "~". They are said whatever the record has, since nothing in them can act.
#[test]
fn the_words_of_a_qemu_that_failed_are_printable_ascii_without_the_home_folder() {
    in_each_shell_at_once("failed-bytes", |tester| {
        let home = tester.root.join("home");
        let words = format!("qemu: {0}/a @: no, {0}/b\n", home.display());
        write(&tester.root.join("acts"), &acting(&words), 0o644);
        tester.has_qemu(
            &format!(
                "echo 'intuence-kernel: begins' >intuence-log.txt; cat '{root}/acts'; cat '{root}/acts' >&2; exit 1",
                root = tester.root.display()
            ),
            "none\ncocoa",
        );
        let row = format!("qemu: ~/a {}: no, ~/b\n", shown(ACTS));
        for options in [&["--headless", "--software"][..], &["--software"]] {
            let ended = tester.ends_by_itself(options, Duration::from_secs(30));
            assert_eq!(ended.status, Some(1), "{options:?}: {}", ended.said);
            said_only_printable_ascii(tester, "failed");
            assert!(
                ended.said.contains(&format!("It said:\n{row}{row}")),
                "{options:?}: {}",
                ended.said
            );
        }
    });
}

/// The Founder session's condition on TASKS item 374: the last line the rows quote is only text to the start file. A
/// line with the special characters of `sh` and of `cmd.exe` is said as it is, and a longer one with quotes as cut by
/// the rows' rule. Neither makes a file in the folder, and neither runs a program: one for each letter, first in
/// `PATH`, must not run. `cargo xtask package-test` holds `start.cmd` to the same on Windows.
#[test]
fn a_quoted_last_line_is_only_text() {
    let whole = "intuence-kernel: a & b | c < d > e ^ f % g ! h";
    let long = "intuence-kernel: a & b | c < d > e ^ f % g ! h, and \"on\": i & j | k < l > m ^ n % o ! p, past the cut: \"q\" & r | s < t > u ^ v % w ! x";
    let cut = format!("{}...", &long[..FAULT_WIDTH - 3]);
    in_each_shell_at_once("quiet-text", |tester| {
        tester.script_says_once("[ $quiet -lt 120 ]", "[ $quiet -lt 3 ]");
        let marks = tester.root.join("marks");
        fs::create_dir_all(&marks).expect("a folder");
        for letter in 'a'..='z' {
            let mark = marks.join(letter.to_string());
            write(
                &tester.qemu().with_file_name(letter.to_string()),
                format!("#!/bin/sh\n: >'{}'\n", mark.display()).as_bytes(),
                0o755,
            );
        }
        for (written, said) in [(whole, whole), (long, cut.as_str())] {
            let before = tester.everything();
            tester.has_qemu(
                &halts_after(&["intuence-boot: firmware", written], &tester.pid()),
                "none",
            );
            let ended =
                tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
            assert_eq!(ended.status, Some(1), "{}", ended.said);
            let rows = format!("The last line it wrote there was:\n  {said}\nPlease keep ");
            assert!(
                ended.said.contains(&rows),
                "{}: {}",
                tester.shell,
                ended.said
            );
            let ran: Vec<_> = fs::read_dir(&marks)
                .expect("a folder")
                .map(|entry| entry.expect("an entry").file_name())
                .collect();
            assert!(
                ran.is_empty(),
                "{}: it ran {ran:?}: {}",
                tester.shell,
                ended.said
            );
            for path in tester
                .everything()
                .keys()
                .filter(|path| !before.contains_key(*path))
            {
                let name = path.strip_prefix(tester.folder()).expect("in the folder");
                assert!(
                    name.starts_with("run")
                        || name == Path::new("intuence-log.txt")
                        || name == Path::new("intuence-log-before.txt"),
                    "{}: it made {}: {}",
                    tester.shell,
                    name.display(),
                    ended.said
                );
            }
        }
    });
}

/// The frame allocator's normal line begins as its two refusals do, and ends no start (the Founder session's
/// condition on TASKS item 338's stop lines).
#[test]
fn the_frame_allocator_s_normal_line_ends_no_start() {
    in_each_shell_at_once("frames", |tester| {
        let pid = tester.pid();
        tester.has_qemu(
            &format!(
                "printf 'a: first\\r\\nintuence-kernel: frame allocator: 61204 free frames (239 MiB), bitmap of 1 pages at 0x1000\\r\\n' >intuence-log.txt; echo $$ >'{}'; sleep 6; printf 'kernel: verdict: degraded: 8 of 9 proofs passed; failed: speculation controls\\r\\nkernel: RESULT: 8 of 9 checks passed. 1 FAILED, as expected here.\\r\\nkernel: the end\\r\\n' >>intuence-log.txt; exec sleep 600",
                pid.display()
            ),
            "none",
        );
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(30));
        assert_eq!(ended.status, Some(0), "{}", ended.said);
        assert!(ended.said.contains(ITS_RESULT), "{}", ended.said);
    });
}

/// QEMU's version in a row is the person's own QEMU's (the Founder session's condition 2): two QEMUs that say other
/// versions, each in its row. Where the start file gives other memory than it came with, the memory map's row says
/// so, as TASKS item 264's does.
#[test]
fn a_row_has_this_qemu_s_version_and_the_memory_the_start_file_gave() {
    in_each_shell_at_once("versions", |tester| {
        for version in ["9.0.4", "10.2.1"] {
            let below = lacking_rows(" AVX2 FMA").replace("9.0.4", version);
            for (lines, rows) in [([BELOW], below), ([NO_REGION], unusable_rows(version))] {
                tester.has_qemu_of(version, &halts_after(&lines, &tester.pid()), "none");
                let ended =
                    tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
                assert!(
                    ended.said.ends_with(&format!("\n{rows}")),
                    "{version}: {}",
                    ended.said
                );
            }
        }
        tester.script_says_once("    -m 512M \\\n", "    -m 96M \\\n");
        tester.has_qemu(&halts_after(&[NO_REGION], &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless", "--software"], Duration::from_secs(20));
        let rows = unusable_rows("9.0.4");
        let rows = format!("\n{}{}", what_happened(&rows), given_rows(96));
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
    });
}

/// Under KVM the processor's rows say to start it again with QEMU's software processor.
#[test]
fn a_processor_below_the_baseline_under_kvm_is_told_to_try_the_software_one() {
    in_each_shell_at_once("below-kvm", |tester| {
        tester.is_a_linux_pc().lends_its_processor();
        tester.has_qemu(&halts_after(&[BELOW], &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless"], Duration::from_secs(20));
        assert!(
            ended
                .said
                .contains("Processor: this computer's own, through KVM."),
            "{}",
            ended.said
        );
        let rows = format!(
            "\n{BELOW_ROWS}That is your computer's own processor, through KVM. Start it again as before,\nwith --software after start.sh. If that ends so too, please keep\nintuence-log.txt and report it. START-HERE.txt says how.\n"
        );
        assert!(ended.said.ends_with(&rows), "{}", ended.said);
    });
}

/// TASKS item 374: a processor that KVM lends without SMAP is told to try the software one, as one below the baseline
/// is.
#[test]
fn a_processor_without_smap_under_kvm_is_told_to_try_the_software_one() {
    in_each_shell_at_once("unisolated-kvm", |tester| {
        tester.is_a_linux_pc().lends_its_processor();
        let lines = [incomplete(true, false), UNISOLATED.to_string()];
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        tester.has_qemu(&halts_after(&lines, &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless"], Duration::from_secs(20));
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        let rows = "\nIt ended before The System had finished. Its record,\nintuence-log.txt, says the processor it was given lacks what\nThe System needs: SMAP.\nThat is your computer's own processor, through KVM. Start it again as before,\nwith --software after start.sh. If that ends so too, please keep\nintuence-log.txt and report it. START-HERE.txt says how.\n";
        assert!(ended.said.ends_with(rows), "{}", ended.said);
    });
}

/// TASKS item 428: so is one that KVM lends without NX, which `start.sh` does not look for before it takes KVM, and which
/// the loader refuses.
#[test]
fn a_processor_without_nx_under_kvm_is_told_to_try_the_software_one() {
    in_each_shell_at_once("no-nx-kvm", |tester| {
        tester.is_a_linux_pc().lends_its_processor();
        let lines = ["intuence-boot: the processor has no NX bit", CLOSES[0]];
        tester.has_qemu(&halts_after(&lines, &tester.pid()), "none");
        let ended = tester.ends_by_itself(&["--headless"], Duration::from_secs(20));
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        let rows = "\nIt ended before The System had finished. Its record,\nintuence-log.txt, says the processor it was given lacks what\nThe System needs: NX.\nThat is your computer's own processor, through KVM. Start it again as before,\nwith --software after start.sh. If that ends so too, please keep\nintuence-log.txt and report it. START-HERE.txt says how.\n";
        assert!(ended.said.ends_with(rows), "{}", ended.said);
    });
}

/// In a window, the start file never ends the machine, whatever its record says (TASKS item 338, the window's
/// lifecycle as it was). Once the person closes the window, the same rows come as without one.
#[test]
fn a_start_in_a_window_is_never_ended_by_the_start_file() {
    in_each_shell_at_once("window-unended", |tester| {
        let pid = tester.pid();
        // A machine that the person closes: QEMU then ends as it does when its window is closed.
        let lines: String = ["a: first", BELOW]
            .iter()
            .map(|line| format!(" '{line}'"))
            .collect();
        tester.has_qemu(
            &format!(
                "printf '%s\\r\\n'{lines} >intuence-log.txt; echo $$ >'{}'; trap 'exit 0' TERM; while :; do sleep 1; done",
                pid.display()
            ),
            "gtk",
        );
        let said = tester.root.join("said");
        let file = fs::File::create(&said).expect("a file");
        let mut start = tester
            .command(&["--software"])
            .stdout(file.try_clone().expect("a file"))
            .stderr(file)
            .spawn()
            .expect("a shell");
        wait_for("the machine's start", || {
            fs::read_to_string(&pid).is_ok_and(|pid| pid.ends_with('\n'))
        });
        std::thread::sleep(Duration::from_secs(8));
        let machine = fs::read_to_string(&pid).expect("its number");
        assert!(
            signal("-0", machine.trim()),
            "the start file ended a window's machine"
        );
        assert!(
            start.try_wait().expect("its state").is_none(),
            "the start file ended"
        );
        assert!(signal("-TERM", machine.trim()));
        let status = start.wait().expect("its end");
        let said = fs::read_to_string(&said).expect("its words");
        assert_eq!(status.code(), Some(1), "{said}");
        let rows = format!("\n{}", lacking_rows(" AVX2 FMA"));
        assert!(said.ends_with(&rows), "{said}");
    });
}

/// Ctrl+C in a start without a window, as in a full screen: "Stopped.", and then the reason if the record has one,
/// with 130 (TASKS item 338).
#[test]
fn ctrl_c_without_a_window_says_why_if_the_record_does() {
    let memory = format!("{TOO_LITTLE}79{TOO_LITTLE_FREE}104 MiB");
    let too_little = format!("\nStopped.\n{}{ENOUGH_ROWS}", free_rows("79", "104"));
    in_each_shell_at_once("ctrl-c", |tester| {
        let pid = tester.pid();
        for (does, rows) in [
            (
                halts_after(&["a: first", memory.as_str()], &pid),
                too_little.as_str(),
            ),
            (
                halts_after(&["a: first"], &pid),
                "\nStopped.\nIt had not finished. Its record, intuence-log.txt, says how far it came.\n",
            ),
            (
                writes_nothing(&pid),
                "\nStopped.\nIt had not finished, and had written no record yet.\n",
            ),
        ] {
            let _ = fs::remove_file(&pid);
            tester.has_qemu(&does, "none");
            let running = tester
                .command(&["--headless", "--software"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("a shell");
            wait_for("the machine's start", || {
                fs::read_to_string(tester.pid()).is_ok_and(|pid| pid.ends_with('\n'))
            });
            assert!(signal("-TERM", &running.id().to_string()));
            let ended = Ended::new(&running.wait_with_output().expect("its end"));
            assert_eq!(ended.status, Some(130), "{}", ended.said);
            assert!(ended.said.ends_with(rows), "{}", ended.said);
            assert!(!tester.machine_runs(), "the machine was left running");
        }
    });
}

/// What somebody types in the tests on typed words: run as a command, it leaves a file beside the package's folder.
const TYPED: &str = "touch ../typed";
/// Its two halves, for somebody who types on while the start ends. Each has the word that the history is searched for.
const HALVES: [&str; 2] = ["touch ../typed", "-on ../typed"];
/// What a shell says as it waits for a command.
const PROMPT: &str = "READY> ";

/// A shell that waits for commands, as a person has one, in a terminal of its own. Its settings and its history lie in
/// the tester's folder, so nobody's own are read or written.
struct AtPrompt<'a> {
    terminal: Terminal<'a>,
}

/// The shells that a person may type into, of those that this computer has. A Mac's own is zsh.
fn shells_to_type_into() -> Vec<&'static str> {
    ["/bin/bash", "/bin/zsh", "/bin/dash"]
        .into_iter()
        .filter(|shell| Path::new(shell).exists())
        .collect()
}

impl<'a> AtPrompt<'a> {
    fn new(tester: &'a Tester, shell: &str) -> Self {
        let settings = tester.root.join("settings");
        let rows = format!(
            "cd {}\nPS1='{PROMPT}'\nHISTFILE={}\nHISTSIZE=100\nSAVEHIST=100\n",
            in_quotes(tester.folder().to_str().expect("UTF-8")),
            in_quotes(tester.root.join("history").to_str().expect("UTF-8")),
        );
        // zsh finds its file by its folder, and dash by a variable.
        for name in [".zshrc", "settings"] {
            write(&settings.join(name), rows.as_bytes(), 0o644);
        }
        let file = settings.join("settings");
        let mut command = Command::new(shell);
        if shell.ends_with("/bash") {
            command.args(["--noprofile", "--rcfile"]).arg(&file);
        }
        command.arg("-i");
        for (name, value) in tester.command(&[]).get_envs() {
            command.env(name, value.expect("a value"));
        }
        command
            .env("ZDOTDIR", &settings)
            .env("ENV", &file)
            .env("TERM", "dumb")
            .env("BASH_SILENCE_DEPRECATION_WARNING", "1");
        let mut terminal = Terminal::runs(tester, &command);
        terminal.options = format!("typed at the prompt of {shell}");
        let at = Self { terminal };
        at.waits_for("the first prompt", |said| said.contains(PROMPT));
        at.is_quiet();
        at
    }

    fn waits_for(&self, what: &str, done: impl Fn(&str) -> bool) {
        let since = Instant::now();
        let came = comes(|| done(&self.terminal.said()));
        assert!(came, "{}", self.terminal.in_vain(what, since));
    }

    /// Waits until the terminal has shown nothing new for a second.
    fn is_quiet(&self) {
        let (mut shown, mut since) = (self.terminal.said().len(), Instant::now());
        while since.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(50));
            let now = self.terminal.said().len();
            if now != shown {
                (shown, since) = (now, Instant::now());
            }
        }
    }

    /// The terminal's settings, as the shell's own `stty` gives them for a program that it starts.
    fn settings(&mut self, name: &str) -> String {
        let file = self.terminal.tester.root.join(name);
        self.terminal.types(&format!("stty -g >../{name}\n"));
        let read = || fs::read_to_string(&file).unwrap_or_default();
        self.waits_for("the terminal's settings", |_| read().ends_with('\n'));
        self.is_quiet();
        read()
    }

    /// Ends the shell, which then writes its history: that history.
    fn ends(mut self) -> String {
        let history = self.terminal.tester.root.join("history");
        self.terminal.types("exit\n");
        self.terminal.ends();
        fs::read_to_string(history).unwrap_or_default()
    }
}

/// How a shell asks the terminal to mark text that is pasted. zsh writes it right behind each prompt.
const MARK_WHAT_IS_PASTED: &str = "\x1b[?2004h";

/// What somebody typed that stands behind the last prompt in `said`, which nobody has taken. Of what a shell writes there
/// by itself, the one sequence above is left out, once and right behind the prompt. Whatever else stands there is told.
fn waits_behind_the_prompt(said: &str) -> &str {
    let behind = said.rsplit_once(PROMPT).map_or("", |(_, behind)| behind);
    behind.strip_prefix(MARK_WHAT_IS_PASTED).unwrap_or(behind)
}

#[test]
fn only_the_shells_own_sequence_is_left_out_behind_a_prompt() {
    for (behind, waits) in [
        ("", ""),
        ("\x1b[?2004h", ""),
        ("x", "x"),
        ("\x1b[?2004hx", "x"),
        ("\x1b[?2004h ", " "),
        ("x\x1b[?2004h", "x\x1b[?2004h"),
        ("\x1b[?2004h\x1b[?2004h", "\x1b[?2004h"),
        ("\x1b[?2004l", "\x1b[?2004l"),
    ] {
        let said = format!("{PROMPT}x\nthe result\n{PROMPT}{behind}");
        assert_eq!(waits_behind_the_prompt(&said), waits, "{behind:?}");
    }
}

/// What is left of what somebody typed, once a start has ended.
#[derive(Debug)]
struct Left {
    /// The typed line ran.
    ran: bool,
    /// What stands behind the last prompt.
    waits: String,
    history: String,
    /// The terminal's settings before the start and behind it.
    settings: [String; 2],
    said: String,
}

impl Left {
    /// Fails unless nothing of what was typed reached the shell, and the terminal is as it was.
    fn is_nothing(&self, case: &str) {
        assert!(!self.ran, "{case}: the typed line ran: {}", self.said);
        assert_eq!(
            self.waits, "",
            "{case}: it waits at the prompt: {}",
            self.said
        );
        assert!(
            !self.history.contains("typed"),
            "{case}: it stands in the history: {}",
            self.history
        );
        assert_eq!(
            self.settings[0], self.settings[1],
            "{case}: the terminal is left changed"
        );
    }
}

/// Starts the package with `options` at the prompt of `shell`, as a person does, lets `types` type while it runs, and
/// waits until the start has said `last` and the prompt is back.
fn typed_during(
    tester: &Tester,
    shell: &str,
    options: &str,
    types: impl Fn(&mut AtPrompt<'_>),
    last: &str,
) -> Left {
    for name in ["checking", "running", "gone", "typed", "before", "behind"] {
        let _ = fs::remove_file(tester.root.join(name));
    }
    let mut at = AtPrompt::new(tester, shell);
    let before = at.settings("before");
    let from = at.terminal.said().len();
    at.terminal
        .types(&format!("{} start.sh{options}\n", tester.shell));
    types(&mut at);
    at.waits_for("the prompt behind the start", |said| {
        said.get(from..)
            .and_then(|said| said.rsplit_once(last))
            .is_some_and(|(_, behind)| behind.contains(PROMPT))
    });
    at.is_quiet();
    let said = at.terminal.said();
    let waits = waits_behind_the_prompt(&said).to_owned();
    let ran = tester.root.join("typed").exists();
    // Whatever waits there is taken away, so that the next line is one of its own.
    at.terminal.types("\x15");
    let behind = at.settings("behind");
    Left {
        ran,
        waits,
        history: at.ends(),
        settings: [before, behind],
        said,
    }
}

/// Waits for the moment in a start that a program in place of another one marks.
fn comes_to(at: &AtPrompt<'_>, moment: &str) {
    let mark = at.terminal.tester.root.join(moment);
    at.waits_for(moment, |_| mark.exists());
}

/// A check of the files that takes a second and then ends with `status`, and a machine that finishes after a second. Both
/// mark their moments.
fn takes_its_time(tester: &Tester, status: i32) {
    let mark = |moment: &str| {
        let file = tester.root.join(moment);
        format!(": >{}", in_quotes(file.to_str().expect("UTF-8")))
    };
    let checks = format!("#!/bin/sh\n{}\nsleep 1\nexit {status}\n", mark("checking"));
    let runs = format!(
        "{}; sleep 1; {}; {}",
        mark("running"),
        FINISHES.replace("; exec sleep 60", ""),
        mark("gone")
    );
    write(
        &tester.qemu().with_file_name("shasum"),
        checks.as_bytes(),
        0o755,
    );
    tester.has_qemu(&runs, "none\ncocoa");
}

/// What the start says last in the tests on typed words.
const ITS_LAST: &str = "The full record is in intuence-log.txt, in this folder.\n";

/// TASKS item 444: what somebody types into the terminal during a start is thrown away, whichever moment it is, with
/// Enter and without, in each shell that somebody may have. The last case is the control: once the start has ended, one
/// letter that is typed at the prompt is seen where it waits, and the same line runs and stands in the history.
#[test]
fn what_is_typed_during_a_start_is_no_command() {
    let line = &format!("{TYPED}\n");
    std::thread::scope(|scope| {
        for shell in shells_to_type_into() {
            for with in shells() {
                scope.spawn(move || {
                    let name = format!("typed{}", shell.replace('/', "-"));
                    let tester = &Tester::new(&name, with);
                    takes_its_time(tester, 0);
                    let left = |when: &str, options, types: &dyn Fn(&mut AtPrompt<'_>)| {
                        let left = typed_during(tester, shell, options, types, ITS_LAST);
                        left.is_nothing(&format!("{shell}, {with}{options}, {when}"));
                    };
                    left("while the files are checked", "", &|at| {
                        comes_to(at, "checking");
                        at.terminal.types(line);
                    });
                    for options in ["", " --headless"] {
                        left("while the machine runs", options, &|at| {
                            comes_to(at, "running");
                            at.terminal.types(line);
                        });
                    }
                    left("without Enter", "", &|at| {
                        comes_to(at, "running");
                        at.terminal.types(TYPED);
                    });
                    for words in [line.as_str(), TYPED] {
                        left("behind a full screen", " --full-screen", &|at| {
                            at.waits_for("the question", |said| said.contains(LEAVE));
                            at.terminal.types("\n");
                            comes_to(at, "running");
                            at.terminal.types(words);
                        });
                    }
                    left("as the machine ends", "", &|at| {
                        comes_to(at, "gone");
                        at.terminal.types(line);
                    });
                    // The second one comes while the start waits for a quiet second. Without that wait it would be over
                    // by then, and the shell would have it.
                    left("in two halves", "", &|at| {
                        comes_to(at, "running");
                        at.terminal.types(HALVES[0]);
                        comes_to(at, "gone");
                        std::thread::sleep(Duration::from_millis(600));
                        at.terminal.types(&format!("{}\n", HALVES[1]));
                    });

                    let mut at = AtPrompt::new(tester, shell);
                    at.terminal.types(&format!("{with} start.sh\n"));
                    at.waits_for("the prompt behind the start", |said| {
                        said.rsplit_once(ITS_LAST)
                            .is_some_and(|(_, behind)| behind.contains(PROMPT))
                    });
                    at.is_quiet();
                    at.terminal.types("x");
                    at.is_quiet();
                    let said = at.terminal.said();
                    assert_eq!(waits_behind_the_prompt(&said), "x", "{shell}: {said}");
                    // Taken away again, so that the line is one of its own.
                    at.terminal.types("\x15");
                    at.terminal.types(line);
                    at.waits_for("the typed line's file", |_| {
                        tester.root.join("typed").exists()
                    });
                    at.is_quiet();
                    let history = at.ends();
                    // dash keeps none.
                    if !shell.ends_with("/dash") {
                        assert!(history.contains(TYPED), "{shell}: {history}");
                    }
                });
            }
        }
    });
}

/// The same for a start without a result: one that ends before its machine runs, with its file of who runs from the folder
/// written and before that, one whose window closes too early, and one that is stopped.
///
/// And one whose window is closed behind a stop of the system, before its checks' last line and after it, or behind a
/// refusal of the loader, and one whose QEMU ends with an error. There the second half of the line comes while the start
/// waits for a quiet second. Without that wait the start would be over by then: what its end throws away once more is
/// only what has come before.
#[test]
fn what_is_typed_in_a_start_that_ends_early_is_no_command() {
    const REFUSED: &str = "\nThe System was not started.\n";
    const PANIC: &str = "intuence-kernel: panic: panicked at framekernel/src/x.rs:10:5:";
    std::thread::scope(|scope| {
        for shell in shells_to_type_into() {
            scope.spawn(move || {
                let name = format!("typed-early{}", shell.replace('/', "-"));
                let tester = &Tester::new(&name, "/bin/sh");
                let line = &format!("{TYPED}\n");
                let while_checking: &dyn Fn(&mut AtPrompt<'_>) = &|at| {
                    comes_to(at, "checking");
                    at.terminal.types(line);
                };

                takes_its_time(tester, 1);
                typed_during(tester, shell, "", while_checking, REFUSED)
                    .is_nothing(&format!("{shell}, a damaged file"));

                takes_its_time(tester, 0);
                tester.has_qemu(FINISHES, "none");
                typed_during(tester, shell, "", while_checking, REFUSED)
                    .is_nothing(&format!("{shell}, no window"));

                let running = tester.root.join("running");
                let running = in_quotes(running.to_str().expect("UTF-8"));
                for words in [line.as_str(), TYPED] {
                    let runs =
                        format!("printf 'a: first\\r\\n' >intuence-log.txt; : >{running}; sleep 1");
                    tester.has_qemu(&runs, "none\ncocoa");
                    let while_running: &dyn Fn(&mut AtPrompt<'_>) = &|at| {
                        comes_to(at, "running");
                        at.terminal.types(words);
                    };
                    typed_during(tester, shell, "", while_running, CLOSED)
                        .is_nothing(&format!("{shell}, {words:?}, closed too early"));

                    // The key comes a second after the machine, so that the start file waits for it by then.
                    tester.has_qemu(&format!(": >{running}; exec sleep 60"), "none\ncocoa");
                    let stops: &dyn Fn(&mut AtPrompt<'_>) = &|at| {
                        comes_to(at, "running");
                        std::thread::sleep(Duration::from_secs(1));
                        at.terminal.types("\x03");
                        at.terminal.types(words);
                    };
                    typed_during(tester, shell, "", stops, "\nStopped.\n")
                        .is_nothing(&format!("{shell}, {words:?}, stopped"));
                }

                let gone = tester.root.join("gone");
                let gone = in_quotes(gone.to_str().expect("UTF-8"));
                for (what, lines, then, says) in [
                    (
                        "behind a stop",
                        &["a: first", PANIC][..],
                        "",
                        "had finished: it stopped on an error\n",
                    ),
                    (
                        "behind a stop after the checks",
                        &["a: first", LAST_LINE, PANIC],
                        "",
                        STOPPED_AFTER_ROWS,
                    ),
                    (
                        "behind the loader's refusal",
                        &["intuence-boot: a reason", CLOSES[0], CLOSES[1]],
                        "",
                        "had started: its loader could not go\n",
                    ),
                    (
                        "behind QEMU's error",
                        &[],
                        "; echo 'no such thing' >&2; exit 1",
                        "\nQEMU stopped with an error. It said:\nno such thing\n",
                    ),
                ] {
                    let record = writes(lines);
                    let runs = format!("{record}; : >{running}; sleep 1; : >{gone}{then}");
                    tester.has_qemu(&runs, "none\ncocoa");
                    let in_halves: &dyn Fn(&mut AtPrompt<'_>) = &|at| {
                        comes_to(at, "running");
                        at.terminal.types(HALVES[0]);
                        comes_to(at, "gone");
                        std::thread::sleep(Duration::from_millis(600));
                        at.terminal.types(&format!("{}\n", HALVES[1]));
                    };
                    typed_during(tester, shell, "", in_halves, says)
                        .is_nothing(&format!("{shell}, {what}"));
                }
            });
        }
    });
}

/// Throwing it away never holds a start up: not for a key that is held down, nor for Ctrl+Z, nor behind the shell, nor
/// where the input is no terminal and never ends.
#[test]
fn throwing_away_what_is_typed_holds_no_start_up() {
    std::thread::scope(|scope| {
        for shell in shells_to_type_into() {
            scope.spawn(move || {
                let name = format!("typed-held{}", shell.replace('/', "-"));
                let tester = &Tester::new(&name, "/bin/sh");
                takes_its_time(tester, 0);
                // Until the result is there, or half a minute has gone.
                let holds: &dyn Fn(&mut AtPrompt<'_>) = &|at| {
                    comes_to(at, "running");
                    for _ in 0..600 {
                        if at.terminal.said().contains(ITS_LAST) {
                            break;
                        }
                        at.terminal.types("x");
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    assert!(
                        at.terminal.said().contains(ITS_LAST),
                        "{shell}: a held key holds the start up"
                    );
                };
                let left = typed_during(tester, shell, "", holds, ITS_LAST);
                assert_eq!(left.settings[0], left.settings[1], "{shell}, a held key");

                let suspends: &dyn Fn(&mut AtPrompt<'_>) = &|at| {
                    comes_to(at, "gone");
                    std::thread::sleep(Duration::from_millis(400));
                    at.terminal.types("\x1a");
                };
                typed_during(tester, shell, "", suspends, ITS_LAST)
                    .is_nothing(&format!("{shell}, Ctrl+Z"));

                // The shell shows its prompt at once, and once more for the empty line behind the start's end.
                let mut at = AtPrompt::new(tester, shell);
                at.terminal.types("/bin/sh start.sh --headless &\n");
                at.waits_for("the result of a start behind the shell", |said| {
                    said.contains(ITS_LAST)
                });
                at.terminal.types("\n");
                at.is_quiet();
                at.ends();
            });
        }
        scope.spawn(|| {
            let tester = &Tester::new("typed-pipe", "/bin/sh");
            takes_its_time(tester, 0);
            // Nobody writes into it, and nobody closes it.
            let mut start = tester
                .command(&["--headless"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .expect("a shell");
            let input = start.stdin.take();
            let ended = comes(|| start.try_wait().is_ok_and(|status| status.is_some()));
            let _ = start.kill();
            drop(input);
            assert!(ended, "an input that is no terminal holds the start up");
        });
    });
}

/// Only what is typed after the full screen's question answers it: an Enter from before doesn't fill the screen, and a
/// line from before doesn't stop the start. Behind it Ctrl+C stops the start at once, as before.
#[test]
fn the_full_screens_question_is_answered_only_after_it() {
    in_each_shell_at_once("typed-question", |tester| {
        takes_its_time(tester, 0);
        for early in ["\n", "no\n"] {
            for name in ["checking", "running", "given"] {
                let _ = fs::remove_file(tester.root.join(name));
            }
            let mut terminal = Terminal::runs(tester, &tester.command(&["--full-screen"]))
                .with(&["--full-screen"]);
            wait_for("the check of the files", || {
                tester.root.join("checking").exists()
            });
            terminal.types(early);
            let mut terminal = terminal.asks();
            std::thread::sleep(Duration::from_secs(1));
            let said = terminal.said();
            assert!(said.ends_with(LEAVE), "{early:?}: {said}");
            assert_eq!(tester.given(), [""; 0], "{early:?}: QEMU was started");
            terminal.types("\n");
            let ended = terminal.ends();
            assert_eq!(ended.status, Some(0), "{early:?}: {}", ended.said);
        }
        // As soon as the question stands there, and more than once, since the moment is short.
        for _ in 0..5 {
            let _ = fs::remove_file(tester.root.join("given"));
            let mut terminal = Terminal::runs(tester, &tester.command(&["--full-screen"]))
                .with(&["--full-screen"]);
            let since = Instant::now();
            while !terminal.said().ends_with(LEAVE) {
                assert!(
                    since.elapsed() < Duration::from_secs(30),
                    "{}",
                    terminal.in_vain("the question did not happen", since)
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            terminal.types("\x03");
            let ended = terminal.ends();
            assert_eq!(ended.status, Some(130), "{}", ended.said);
            assert!(ended.said.ends_with(NOT_STARTED), "{}", ended.said);
            assert_eq!(tester.given(), [""; 0], "QEMU was started");
        }
    });
}
