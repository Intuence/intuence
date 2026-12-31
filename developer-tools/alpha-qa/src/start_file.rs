//! start.sh's own process, in the terminal that the system's `script` makes for a start that
//! fills a Mac's screen, found and checked before one signal goes to it alone (TASKS item 340).
//!
//! The full-screen tests type Control+C in the start's terminal, as a person does, and the
//! terminal sends its signal to start.sh and QEMU together. QEMU ends on it by its own handling,
//! so at the last page those tests cannot tell whether start.sh's own trap works. One test
//! therefore sends SIGINT to start.sh's own process alone. It stands in for a Control+C that QEMU
//! does not act on, which is not what a person's keypress sends.
//!
//! That is the one signal this tool sends to a single process rather than to a process group it
//! started: C4's one exception. The process is never found by its name. Its own word and the
//! process table must agree, and every check of [`identify`] must hold:
//!
//! 1. its word: `run/process`, which start.sh writes with its own process number, holds one
//!    number;
//! 2. the table: `ps -ww` lists every process, in UTC and the C locale;
//! 3. its parent is the tool's own `script`, and it is that `script`'s only child;
//! 4. its command line is exactly the one the tool gave `script`;
//! 5. it is neither `script` nor QEMU, and it has not ended;
//! 6. the noted QEMU is its child.
//!
//! Just before the signal, [`StartFile::interrupt`] reads the process again, and sends SIGINT only
//! if its parent, the time it began and its command line are unchanged and it has not ended
//! (check 7). If any check fails, no signal goes, and the test is not run, with the check and what
//! was seen. Only a [`StartFile`] can be signalled, and only [`identify`] makes one.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use crate::{leftover, system};

/// The command line that the tool gives `script` to run for a start that fills the screen:
/// start.sh's own, as `ps` lists it.
pub const COMMAND: &str = "/bin/sh start.sh --full-screen";

/// The columns read for each process: its number, its parent's, its state, when it began, and
/// its whole command line, which `-ww` keeps from being cut.
const COLUMNS: &str = "pid=,ppid=,stat=,lstart=,command=";

/// Check 1, in words.
pub const WORD: &str = "check 1, its word in run/process";
/// Check 2, in words.
pub const TABLE: &str = "check 2, the process table";
/// Check 3, in words.
pub const PARENT: &str = "check 3, its parent";
/// Check 4, in words.
pub const LINE: &str = "check 4, its command line";
/// Check 5, in words.
pub const ITSELF: &str = "check 5, neither script nor QEMU, and not ended";
/// Check 6, in words.
pub const CHILD: &str = "check 6, QEMU its child";
/// Check 7, in words.
pub const UNCHANGED: &str = "check 7, unchanged at the signal";

/// One process, as one line of `ps -ww -o pid=,ppid=,stat=,lstart=,command=` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its process number.
    pub pid: u32,
    /// Its parent's process number.
    pub parent: u32,
    /// Its state, such as `Ss`: `Z` once it has ended and its parent has not yet read how.
    pub state: String,
    /// When it began: the five words of `lstart` in the C locale, one space between each.
    pub began: String,
    /// Its whole command line.
    pub command: String,
}

impl Row {
    fn ended(&self) -> bool {
        self.state.starts_with('Z')
    }
}

/// Parses one line of `ps -ww -o pid=,ppid=,stat=,lstart=,command=`: two numbers, a state, the
/// five words of the time it began, and the command line, whose own spaces are kept.
#[must_use]
pub fn parse_row(line: &str) -> Option<Row> {
    let (pid, rest) = word(line)?;
    let (parent, rest) = word(rest)?;
    let (state, mut rest) = word(rest)?;
    let mut began = Vec::with_capacity(5);
    for _ in 0..5 {
        let (w, after) = word(rest)?;
        began.push(w);
        rest = after;
    }
    Some(Row {
        pid: pid.parse().ok()?,
        parent: parent.parse().ok()?,
        state: state.to_owned(),
        began: began.join(" "),
        command: rest.trim().to_owned(),
    })
}

/// The first word of `text`, and what follows it.
fn word(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    (end > 0).then(|| text.split_at(end))
}

/// Why no signal went to start.sh's own process: the check that failed, and what was seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsure {
    /// The check, in words: one of [`WORD`] to [`UNCHANGED`].
    pub check: &'static str,
    /// What was seen.
    pub seen: String,
    /// Whether the check reads what the package's own start file does: its word in
    /// `run/process`, or how it lays out its processes. A failure there may be a change in the
    /// start file and not only a limit of this tool, and [`Unsure::words`] says so (the
    /// Founder's condition on TASKS item 340).
    pub package: bool,
}

impl Unsure {
    fn tool(check: &'static str, seen: String) -> Self {
        Self {
            check,
            seen,
            package: false,
        }
    }

    fn package(check: &'static str, seen: String) -> Self {
        Self {
            check,
            seen,
            package: true,
        }
    }

    /// The check and what was seen, in words, and, where the check reads what the start file
    /// does, that the cause may be the start file.
    #[must_use]
    pub fn words(&self) -> String {
        let mut words = format!("{}: {}", self.check, self.seen);
        if self.package {
            words.push_str(". That check reads what the package's start file does, so this may also be a change in the start file, and not only a limit of this tool: look at the package's start.sh too");
        }
        words
    }
}

/// start.sh's own process, as [`identify`] found it. Only such a value can be signalled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartFile {
    row: Row,
}

impl StartFile {
    /// Its process number.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.row.pid
    }

    /// Sends SIGINT, and no other signal, to start.sh's own process alone, once `ps` lists it
    /// again unchanged: the same parent, the same time it began and the same command line, and
    /// not ended (check 7). This is the one signal this tool sends to a single process (C4's
    /// exception). Between that reading and the signal, the process could end and its number be
    /// given to another of this user's processes: checks 3 to 7 make that very unlikely, not
    /// impossible. `kill` refuses a number that names no process, or another user's.
    ///
    /// Gives `Ok(Err(_))` where no signal went: the process changed, or `kill` refused it. Gives
    /// an error where this tool cannot tell whether the signal went (`kill` could not be started,
    /// or did not end within 5 s), which ends the run as any other error of the tool's own in a
    /// watch does: the test is then neither judged nor "not run".
    pub fn interrupt(&self) -> crate::Result<Result<(), Unsure>> {
        let again = match listed(self.row.pid) {
            Ok(again) => again,
            Err(e) => return Ok(Err(Unsure::tool(UNCHANGED, e))),
        };
        if let Err(unsure) = unchanged(&self.row, again.as_ref()) {
            return Ok(Err(unsure));
        }
        // A number without a minus: one process, never a group.
        let pid = self.row.pid;
        sent(
            Command::new("/bin/kill").arg("-INT").arg(pid.to_string()),
            pid,
        )
    }
}

/// Runs `command`, which is [`StartFile::interrupt`]'s `kill -INT` of process `pid` and, in the
/// tests alone, a stand-in for it, with a 5 s limit, and reads how it ended. Status 0: the signal
/// went. Another status: `kill` refused it, so nothing went, which is check 7's "not run". Not
/// started, or not ended within 5 s (then ended by `system::run`): whether the signal went is not
/// known, which is an error of the tool's own and ends the run (the Founder's decision under item
/// 440 on TASKS item 340).
fn sent(command: &mut Command, pid: u32) -> crate::Result<Result<(), Unsure>> {
    let said = system::run(command, Duration::from_secs(5))?;
    match said.status {
        Some(_) if said.ok() => Ok(Ok(())),
        Some(_) => Ok(Err(Unsure::tool(
            UNCHANGED,
            format!(
                "kill -INT {pid} refused it, so no signal went: {}",
                said.err.trim()
            ),
        ))),
        None => crate::error(format!(
            "kill -INT {pid} did not end within 5 s and was ended, so whether start.sh was sent SIGINT is not known"
        )),
    }
}

/// Finds start.sh's own process for the package in `folder`, under the tool's own `script`
/// (process `script`), with the noted QEMU `qemu` as its child, as [`identify`] checks it.
pub fn find(folder: &Path, script: u32, qemu: Option<u32>) -> Result<StartFile, Unsure> {
    let word =
        std::fs::read_to_string(folder.join("run").join("process")).map_err(|e| e.to_string());
    let table = table().map_err(|e| Unsure::tool(TABLE, e))?;
    identify(&table, &word, script, qemu, COMMAND)
}

/// Every process, from `ps -ww -A` in UTC and the C locale. A line that does not read as a
/// process makes the whole table unread: a process missing from it could be one the checks need.
fn table() -> Result<Vec<Row>, String> {
    let out = leftover::ps(&["-ww", "-A"], COLUMNS).map_err(|e| e.0)?;
    let mut rows = Vec::new();
    for line in out.lines().filter(|l| !l.trim().is_empty()) {
        rows.push(
            parse_row(line)
                .ok_or_else(|| format!("ps gave a line this tool cannot read: {:?}", cut(line)))?,
        );
    }
    Ok(rows)
}

/// Process `pid` as `ps -ww -p` lists it now, if it is listed.
fn listed(pid: u32) -> Result<Option<Row>, String> {
    let out = leftover::ps(&["-ww", "-p", &pid.to_string()], COLUMNS).map_err(|e| e.0)?;
    Ok(out.lines().filter_map(parse_row).find(|r| r.pid == pid))
}

/// At most 80 characters of `text`, for the words.
fn cut(text: &str) -> String {
    text.chars().take(80).collect()
}

/// start.sh's own process, from its `word` (the contents of `run/process`, or why it could not be
/// read) and the process `table`, under the tool's own `script`, with the noted `qemu` as its
/// child and `command` as its command line: checks 1 to 6 of the module's list, in that order.
/// Gives the first that fails, with what was seen.
pub fn identify(
    table: &[Row],
    word: &Result<String, String>,
    script: u32,
    qemu: Option<u32>,
    command: &str,
) -> Result<StartFile, Unsure> {
    let text = word
        .as_ref()
        .map_err(|e| Unsure::package(WORD, format!("run/process could not be read: {e}")))?;
    let pid = match text.trim().parse::<u32>() {
        Ok(pid) if pid > 1 => pid,
        _ => {
            return Err(Unsure::package(
                WORD,
                format!("run/process holds {:?}, not one process number", cut(text)),
            ));
        }
    };
    if table.is_empty() {
        return Err(Unsure::tool(TABLE, "ps listed no process".to_owned()));
    }
    if pid == script {
        return Err(Unsure::package(
            ITSELF,
            format!("run/process names process {pid}, which is this tool's own script"),
        ));
    }
    if Some(pid) == qemu {
        return Err(Unsure::package(
            ITSELF,
            format!("run/process names process {pid}, which is the noted QEMU"),
        ));
    }
    let Some(row) = table.iter().find(|r| r.pid == pid) else {
        return Err(Unsure::package(
            PARENT,
            format!("run/process names process {pid}, which ps does not list"),
        ));
    };
    if row.parent != script {
        return Err(Unsure::package(
            PARENT,
            format!(
                "process {pid}, which run/process names, has parent {}, not this tool's script, process {script}",
                row.parent
            ),
        ));
    }
    let children: Vec<u32> = table
        .iter()
        .filter(|r| r.parent == script)
        .map(|r| r.pid)
        .collect();
    if children != [pid] {
        return Err(Unsure::tool(
            PARENT,
            format!(
                "this tool's script, process {script}, has {} children ({children:?}), not one",
                children.len()
            ),
        ));
    }
    if row.command != command {
        return Err(Unsure::package(
            LINE,
            format!(
                "process {pid} runs {:?}, not {command:?}",
                cut(&row.command)
            ),
        ));
    }
    if row.ended() {
        return Err(Unsure::package(
            ITSELF,
            format!("process {pid} has ended (its state is {})", row.state),
        ));
    }
    let Some(qemu) = qemu else {
        return Err(Unsure::tool(
            CHILD,
            "the stand-in noted no QEMU process".to_owned(),
        ));
    };
    match table.iter().find(|r| r.pid == qemu) {
        None => Err(Unsure::package(
            CHILD,
            format!("the noted QEMU, process {qemu}, is not listed"),
        )),
        Some(q) if q.parent != pid => Err(Unsure::package(
            CHILD,
            format!(
                "the noted QEMU, process {qemu}, has parent {}, not process {pid}",
                q.parent
            ),
        )),
        Some(q) if q.ended() => Err(Unsure::package(
            CHILD,
            format!("the noted QEMU, process {qemu}, has ended"),
        )),
        Some(_) => Ok(StartFile { row: row.clone() }),
    }
}

/// Check 7: `now`, the process as listed again just before the signal, is `before` unchanged and
/// not ended.
fn unchanged(before: &Row, now: Option<&Row>) -> Result<(), Unsure> {
    let pid = before.pid;
    match now {
        None => Err(Unsure::tool(
            UNCHANGED,
            format!("process {pid} is no longer listed"),
        )),
        Some(now) if now.ended() => {
            Err(Unsure::tool(UNCHANGED, format!("process {pid} has ended")))
        }
        Some(now)
            if now.parent != before.parent
                || now.began != before.began
                || now.command != before.command =>
        {
            Err(Unsure::tool(
                UNCHANGED,
                format!(
                    "process {pid} changed: parent {} then {}, began {:?} then {:?}, command line {:?} then {:?}",
                    before.parent,
                    now.parent,
                    before.began,
                    now.began,
                    cut(&before.command),
                    cut(&now.command)
                ),
            ))
        }
        Some(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEGAN: &str = "Sun Dec 13 02:06:28 2026";

    fn row(pid: u32, parent: u32, state: &str, command: &str) -> Row {
        Row {
            pid,
            parent,
            state: state.to_owned(),
            began: BEGAN.to_owned(),
            command: command.to_owned(),
        }
    }

    /// A made-up table as a full-screen start has it: the tool, its `script` (400), start.sh
    /// (412), QEMU (430) behind it, and a subshell of start.sh with start.sh's own command line.
    fn table() -> Vec<Row> {
        vec![
            row(1, 0, "Ss", "/sbin/launchd"),
            row(
                399,
                1,
                "S+",
                "target/release/alpha-qa run --package p.zip fullscreen",
            ),
            row(
                400,
                399,
                "S",
                "/usr/bin/script -q /dev/null /bin/sh start.sh --full-screen",
            ),
            row(412, 400, "Ss+", COMMAND),
            row(
                430,
                412,
                "S+",
                "/opt/qemu/bin/qemu-system-x86_64 -name intuence",
            ),
            row(431, 412, "S+", COMMAND),
        ]
    }

    fn found(table: &[Row], word: &str, qemu: Option<u32>) -> Result<u32, Unsure> {
        identify(table, &Ok(word.to_owned()), 400, qemu, COMMAND).map(|s| s.pid())
    }

    fn failed(result: Result<u32, Unsure>) -> (&'static str, bool) {
        let unsure = result.unwrap_err();
        (unsure.check, unsure.package)
    }

    #[test]
    fn a_start_file_is_known_only_by_its_parent_word_and_child() {
        // TASKS item 340: SIGINT goes to start.sh's own process alone only where its word, its
        // parent, its command line and its child all agree.
        let good = table();
        assert_eq!(found(&good, "412\n", Some(430)), Ok(412));
        // Its word: unreadable, or not one number.
        let missing = identify(
            &good,
            &Err("No such file".to_owned()),
            400,
            Some(430),
            COMMAND,
        );
        assert_eq!(failed(missing.map(|s| s.pid())), (WORD, true));
        for word in ["", "abc", "412 413", "-412", "1", "0"] {
            assert_eq!(
                failed(found(&good, word, Some(430))),
                (WORD, true),
                "{word:?}"
            );
        }
        // The table.
        assert_eq!(failed(found(&[], "412", Some(430))), (TABLE, false));
        // Its parent: a subshell of start.sh has its command line and start.sh as its parent; a
        // number ps does not list; two children of script.
        assert_eq!(failed(found(&good, "431", Some(430))), (PARENT, true));
        assert_eq!(failed(found(&good, "777", Some(430))), (PARENT, true));
        let mut two = good.clone();
        two.push(row(413, 400, "S", COMMAND));
        assert_eq!(failed(found(&two, "412", Some(430))), (PARENT, false));
        // Its command line.
        let mut other = good.clone();
        other[3].command = format!("{COMMAND} --headless");
        assert_eq!(failed(found(&other, "412", Some(430))), (LINE, true));
        // Neither script nor QEMU, and not ended.
        assert_eq!(failed(found(&good, "400", Some(430))), (ITSELF, true));
        assert_eq!(failed(found(&good, "430", Some(430))), (ITSELF, true));
        let mut ended = good.clone();
        ended[3].state = "Z".to_owned();
        assert_eq!(failed(found(&ended, "412", Some(430))), (ITSELF, true));
        // QEMU its child: none noted, not listed, another parent, ended.
        assert_eq!(failed(found(&good, "412", None)), (CHILD, false));
        assert_eq!(failed(found(&good, "412", Some(888))), (CHILD, true));
        let mut moved = good.clone();
        moved[4].parent = 1;
        assert_eq!(failed(found(&moved, "412", Some(430))), (CHILD, true));
        let mut gone = good.clone();
        gone[4].state = "Z".to_owned();
        assert_eq!(failed(found(&gone, "412", Some(430))), (CHILD, true));
        // Unchanged at the signal.
        let before = good[3].clone();
        assert_eq!(unchanged(&before, Some(&before)), Ok(()));
        let mut running = before.clone();
        running.state = "R+".to_owned();
        assert_eq!(unchanged(&before, Some(&running)), Ok(()));
        let mut later = before.clone();
        later.began = "Sun Dec 13 02:06:29 2026".to_owned();
        let mut reparented = before.clone();
        reparented.parent = 1;
        let mut renamed = before.clone();
        renamed.command = "/bin/sleep 30".to_owned();
        let mut zombie = before.clone();
        zombie.state = "Z".to_owned();
        for now in [
            None,
            Some(&later),
            Some(&reparented),
            Some(&renamed),
            Some(&zombie),
        ] {
            let unsure = unchanged(&before, now).unwrap_err();
            assert_eq!(
                (unsure.check, unsure.package),
                (UNCHANGED, false),
                "{now:?}"
            );
        }
        // The words point at the start file only where the check reads what it does.
        let package = Unsure::package(WORD, "run/process holds \"abc\"".to_owned());
        assert!(package.words().contains("change in the start file"));
        let tool = Unsure::tool(TABLE, "ps listed no process".to_owned());
        assert_eq!(
            tool.words(),
            "check 2, the process table: ps listed no process"
        );
        // `ps -ww` lines as this Mac gives them: the numbers right-aligned, a day of the month
        // padded with a space, and a command line whose own spaces are kept.
        assert_eq!(
            parse_row(
                "  412   400 Ss+  Sun Dec 13 02:06:28 2026     /bin/sh start.sh --full-screen"
            ),
            Some(row(412, 400, "Ss+", COMMAND))
        );
        assert_eq!(
            parse_row("33558 33557 S+   Thu Dec  3 02:08:03 2026     /bin/echo a  b"),
            Some(Row {
                pid: 33558,
                parent: 33557,
                state: "S+".to_owned(),
                began: "Thu Dec 3 02:08:03 2026".to_owned(),
                command: "/bin/echo a  b".to_owned(),
            })
        );
        assert_eq!(parse_row("412 400"), None);
        assert_eq!(parse_row("412 x Ss Sun Dec 13 02:06:28 2026 /bin/sh"), None);
    }

    #[test]
    fn a_kill_that_hangs_ends_the_run_and_one_that_refuses_sent_nothing() {
        // The Founder's decision under item 440 on TASKS item 340, through the same path as the
        // real `kill -INT`, with stand-ins for it: one that does not end, one that exits 1 as
        // `kill` does for a number that names no process, and one that exits 0.
        let since = std::time::Instant::now();
        let hung = sent(Command::new("/bin/sh").args(["-c", "exec sleep 30"]), 412);
        let waited = since.elapsed();
        let refused = sent(
            Command::new("/bin/sh").args(["-c", "echo 'kill: 412: No such process' >&2; exit 1"]),
            412,
        );
        let went = sent(Command::new("/bin/sh").args(["-c", "exit 0"]), 412);
        // It did not end: whether the signal went is not known. That is an error of the tool's
        // own, which ends the run, so the test is neither "not run" nor judged.
        let error = hung.unwrap_err();
        assert!(
            error
                .0
                .contains("whether start.sh was sent SIGINT is not known"),
            "{error}"
        );
        assert!(
            waited >= Duration::from_secs(5) && waited < Duration::from_secs(15),
            "{waited:?}"
        );
        // It exited 1: nothing went. That is check 7's "not run", which `groups`' verdict gives
        // whatever else the start showed (the_start_file_test_passes_only_where_start_sh_ended_
        // qemu_itself).
        let unsure = refused.unwrap().unwrap_err();
        assert_eq!((unsure.check, unsure.package), (UNCHANGED, false));
        assert!(
            unsure.seen.contains("no signal went") && unsure.seen.contains("No such process"),
            "{}",
            unsure.seen
        );
        // It exited 0: the signal went.
        assert_eq!(went, Ok(Ok(())));
    }

    /// A start file planted in a new folder and run as the tool runs one that fills the screen:
    /// under the system's `script`, in a process group of its own, with its input a pipe kept
    /// open. It writes its own number to `run/process`, starts a stand-in for QEMU behind it,
    /// writes that one's number to `run/child`, and runs `trap` as given, then waits for it. The
    /// stand-in makes the file `ready` once it takes signals, `got-int` if SIGINT ever reaches it,
    /// and `got-term` as it ends on SIGTERM. Gives the start, its folder, start.sh's number, and
    /// the stand-in's, once both are written and it takes signals (5 s at most).
    ///
    /// Its last step is a trap at its end, as start.sh's is. It writes what the shell ends with to
    /// `run/ended`, and takes `run/process` away with one program of the system. start.sh's own
    /// takes it away with `rm`. Where a script stands before `rm`, as development tools can have
    /// one, that script can take longer to begin than the 5 s of the test, right after many new
    /// programs. So this test doesn't ask how long `rm` itself takes (TASKS item 473).
    #[cfg(target_os = "macos")]
    fn planted(trap: &str) -> (system::Started, std::path::PathBuf, u32, u32) {
        let folder = system::temporary("start-file").unwrap();
        std::fs::create_dir(folder.join("run")).unwrap();
        std::fs::write(
            folder.join("start.sh"),
            format!(
                "echo $$ >run/process\n\
                 trap 'echo $? >run/ended; mv run/process run/gone' EXIT\n\
                 {trap}\n\
                 perl -e '$SIG{{INT}} = sub {{ open my $f, \">\", \"got-int\"; exit 3 }}; $SIG{{TERM}} = sub {{ open my $f, \">\", \"got-term\"; exit 0 }}; open my $f, \">\", \"ready\"; sleep 30' &\n\
                 child=$!\n\
                 echo $child >run/child\n\
                 wait $child\n"
            ),
        )
        .unwrap();
        let start = system::Started::spawn(
            Command::new("/usr/bin/script")
                .args(["-q", "/dev/null", "/bin/sh", "start.sh", "--full-screen"])
                .current_dir(&folder)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null()),
        )
        .unwrap();
        let number = |name: &str| {
            std::fs::read_to_string(folder.join("run").join(name))
                .ok()
                .and_then(|t| t.trim().parse::<u32>().ok())
        };
        let ready = || folder.join("ready").exists();
        let since = std::time::Instant::now();
        while (number("process").is_none() || number("child").is_none() || !ready())
            && since.elapsed() < Duration::from_secs(5)
        {
            std::thread::sleep(Duration::from_millis(20));
        }
        let (pid, child) = (number("process").unwrap(), number("child").unwrap());
        assert!(ready(), "the stand-in for QEMU took no signals within 5 s");
        (start, folder, pid, child)
    }

    /// How a planted start stands, by the marks that its shell and the stand-in make.
    #[cfg(target_os = "macos")]
    struct Marks {
        /// What the shell ends with, once its last step has begun.
        ended: Option<String>,
        /// Whether `run/process` is there, which that step takes away.
        process: bool,
        /// Whether the stand-in ended on SIGTERM, as start.sh asks it to.
        asked: bool,
        /// Whether SIGINT reached the stand-in.
        got_int: bool,
    }

    #[cfg(target_os = "macos")]
    impl Marks {
        fn read(folder: &Path) -> Self {
            let there = |name: &str| folder.join(name).exists();
            let ended = std::fs::read_to_string(folder.join("run/ended"));
            Self {
                ended: ended.ok().map(|text| text.trim().to_owned()),
                process: there("run/process"),
                asked: there("got-term"),
                got_int: there("got-int"),
            }
        }

        /// For a test that fails: how far the start had come.
        fn words(&self) -> String {
            let step = match &self.ended {
                None => "had not begun".to_owned(),
                Some(code) => format!("had begun, with {code:?}"),
            };
            format!(
                "its last step {step}; run/process there: {}; its child ended on SIGTERM: {}; SIGINT reached its child: {}",
                self.process, self.asked, self.got_int
            )
        }
    }

    /// Whether process `pid` is gone within `limit`.
    #[cfg(target_os = "macos")]
    fn gone_within(pid: u32, limit: Duration) -> bool {
        let since = std::time::Instant::now();
        while system::alive(pid) && since.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(20));
        }
        !system::alive(pid)
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn a_planted_start_sh_under_script_is_found_and_signalled_alone() {
        // TASKS item 340: start.sh's own process, found through the real checks under the real
        // `script`, is sent SIGINT alone. Its trap ends its child, as start.sh's ends QEMU, and
        // it ends with 0, its last step done; the child never gets SIGINT.
        let working = "trap 'kill $child 2>/dev/null; wait $child; exit 0' INT";
        let (mut start, folder, pid, child) = planted(working);
        let found = find(&folder, start.group, Some(child));
        let sent = found.as_ref().ok().map(StartFile::interrupt);
        let status = start.wait(Duration::from_secs(5)).unwrap();
        let child_gone = gone_within(child, Duration::from_secs(2));
        let marks = Marks::read(&folder);
        let _ = start.end();
        // A start that had not ended could still write to its folder while that is taken away.
        let _ = gone_within(pid, Duration::from_secs(2));
        std::fs::remove_dir_all(&folder).unwrap();
        let how = marks.words();
        assert_eq!(found.map(|f| f.pid()), Ok(pid));
        assert_eq!(sent, Some(Ok(Ok(()))));
        assert_eq!(
            status.and_then(|s| s.code()),
            Some(0),
            "start.sh did not end with 0 within 5 s: {how}"
        );
        assert!(child_gone, "its child runs on: {how}");
        assert!(!marks.got_int, "SIGINT reached its child: {how}");
        assert!(marks.asked, "its child did not end on SIGTERM: {how}");
        assert_eq!(marks.ended.as_deref(), Some("0"), "its last step: {how}");
        assert!(!marks.process, "run/process is still there: {how}");
        // The control: a start file that ignores SIGINT itself is found and signalled the same
        // way, does not end on it, and is ended with its group, as `start.rs` ends a start that
        // did not end when asked. It never came to its last step, nothing runs on, and its child
        // never got SIGINT.
        let (mut start, folder, pid, child) = planted("trap '' INT");
        let found = find(&folder, start.group, Some(child));
        let sent = found.as_ref().ok().map(StartFile::interrupt);
        let stopped = start.wait(Duration::from_secs(2)).unwrap();
        let marks = Marks::read(&folder);
        let _ = start.end();
        let both_gone =
            gone_within(pid, Duration::from_secs(5)) && gone_within(child, Duration::from_secs(5));
        let got_int = folder.join("got-int").exists();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found.map(|f| f.pid()), Ok(pid));
        assert_eq!(sent, Some(Ok(Ok(()))));
        assert_eq!(
            stopped, None,
            "the start file that ignores SIGINT ended on it"
        );
        let how = marks.words();
        assert!(
            marks.ended.is_none() && marks.process && !marks.asked,
            "the control acted on SIGINT: {how}"
        );
        assert!(both_gone, "something of the control runs on");
        assert!(!got_int, "SIGINT reached the control's child");
    }
}
