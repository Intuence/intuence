//! `llvm-profdata merge`, with an unreadable profile left out and named (TASKS item 349).
//!
//! A coverage-instrumented process writes its raw profile as it exits (Clang 23.1.0's
//! "Source-based Code Coverage", read 2026-12-13). A process killed during that write leaves
//! part of a file, and `llvm-profdata merge` fails the whole merge on one unreadable input in its
//! default failure mode, `any` (llvm-profdata's command guide for 23.1.0). On CI that lost a whole
//! run's figures, xtask's and all's, four times by 2026-12-13, each time over one profile whose
//! header did not match its length.
//!
//! [`merge`] runs the merge with the caller's arguments and `--failure-mode=all`, under which
//! the merge fails only when every input is unreadable, and an unreadable input's counts are
//! left out of the result. It then names each profile it left out:
//!
//! - A candidate is a file named by one of the tool's warning lines (`warning: <path>: <reason>`).
//! - A candidate is left out only if `llvm-profdata merge`, in the default mode, cannot read it
//!   alone. A warning about something else in a readable profile names no profile here.
//! - An empty file is not unreadable to the tool: it adds no counts and is not named (seen with
//!   the pinned `llvm-profdata` 23.1.5 on 2026-12-13).
//! - Each one left out is a GitHub warning annotation, `::warning title=coverage::profile left
//!   out as unreadable: <path>: <reason>`, with the path under the repository root, and goes
//!   back to the caller, whose summary says what its figures exclude ([`summary_note`]).
//!
//! - Every merge prints one line, whatever its result ([`merge_line`], [`failure_line`]): how
//!   many profiles were given, merged and left out, so that a clean run shows the merge too.
//!   The profiles given are counted from the arguments by `llvm-profdata merge`'s own options
//!   ([`inputs_given`]).
//!
//! It names no crate, and reads no coverage figure.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{Result, repo_root};

/// The failure mode [`merge`] adds: the merge fails only when every input is unreadable.
const FAILURE_MODE: &str = "--failure-mode=all";

/// The options of `llvm-profdata merge` 23.1.5 (its `--help`, read 2026-12-13) that take a value,
/// with their one-letter forms. Given without `=`, the next argument is the value, never a
/// profile. Any other option is taken to have no value.
const VALUE_OPTIONS: [&str; 21] = [
    "binary-file",
    "convert-sample-profile-layout",
    "debug-info",
    "failure-mode",
    "function",
    "input-files",
    "max-debug-info-correlation-warnings",
    "no-function",
    "num-threads",
    "output",
    "prof-sym-list",
    "profiled-binary",
    "remapping-file",
    "sample-frame-depth-for-cold-context",
    "temporal-profile-max-trace-length",
    "temporal-profile-trace-reservoir-size",
    "weighted-input",
    "o",
    "f",
    "r",
    "j",
];

/// A profile the merge left out, and the tool's reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LeftOut {
    /// The profile, as the tool named it.
    pub(crate) profile: PathBuf,
    /// What the tool said of it, after its path.
    pub(crate) reason: String,
}

/// Runs `<tool> merge <args> --failure-mode=all`, its error output passed on line by line, and
/// gives the profiles it left out, each also written as a warning annotation. `args` are the
/// caller's own, as it ran the merge before (its output, its inputs, any other option); a
/// failure mode among them is refused. A merge that fails, as when every input is unreadable,
/// is an error, as before.
pub(crate) fn merge(tool: &Path, args: &[OsString]) -> Result<Vec<LeftOut>> {
    merge_to(tool, args, &mut io::stdout())
}

/// [`merge`], with its own lines (each annotation and the line of its counts) written to `lines`
/// rather than to standard output, which is where [`merge`] writes them, for GitHub to read the
/// annotations. The tool's own output does not go to `lines`: its error output is passed on to
/// standard error, and its standard output is the process's.
pub(crate) fn merge_to(
    tool: &Path,
    args: &[OsString],
    lines: &mut dyn Write,
) -> Result<Vec<LeftOut>> {
    let mut write = |line: String| {
        writeln!(lines, "{line}").map_err(|e| format!("profile_merge: cannot write its line: {e}"))
    };
    if let Some(mode) = args.iter().find(|arg| sets_failure_mode(arg.as_os_str())) {
        return Err(format!(
            "profile_merge: the caller sets a failure mode ({}); it adds {FAILURE_MODE} itself",
            mode.to_string_lossy()
        ));
    }
    let out = Command::new(tool)
        .arg("merge")
        .args(args)
        .arg(FAILURE_MODE)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run {}: {e}", tool.display()))?;
    let said = String::from_utf8_lossy(&out.stderr);
    eprint!("{said}");
    let given = inputs_given(args);
    if !out.status.success() {
        write(failure_line(&out.status.to_string(), given))?;
        return Err(format!(
            "llvm-profdata merge failed ({}), with every input unreadable or another error: {}",
            out.status,
            said.trim()
        ));
    }
    let mut left_out = Vec::new();
    for candidate in named_profiles(&said) {
        if !readable_alone(tool, &candidate.profile)? {
            write(annotation(&candidate))?;
            left_out.push(candidate);
        }
    }
    write(merge_line(given, left_out.len()))?;
    Ok(left_out)
}

/// How many profiles the arguments give the merge: each argument that is not an option or an
/// option's value, each `--weighted-input`, and each entry of an `--input-files` list (its lines
/// that are not blank). A list that cannot be read gives none; the tool then fails.
pub(crate) fn inputs_given(args: &[OsString]) -> usize {
    let mut given = 0;
    let mut args = args.iter().map(|arg| arg.to_string_lossy());
    while let Some(arg) = args.next() {
        let Some(option) = arg.strip_prefix('-') else {
            given += 1;
            continue;
        };
        let option = option.strip_prefix('-').unwrap_or(option);
        let (name, value) = match option.split_once('=') {
            Some((name, value)) => (name.to_string(), Some(value.to_string())),
            None if VALUE_OPTIONS.contains(&option) => {
                (option.to_string(), args.next().map(|v| v.into_owned()))
            }
            None => continue,
        };
        match (name.as_str(), value) {
            ("weighted-input", Some(_)) => given += 1,
            ("input-files" | "f", Some(list)) => {
                given += fs::read_to_string(&list).map_or(0, |text| {
                    text.lines().filter(|line| !line.trim().is_empty()).count()
                });
            }
            _ => {}
        }
    }
    given
}

/// `n` profiles, in words.
fn counted(n: usize) -> String {
    if n == 1 {
        "1 profile".to_string()
    } else {
        format!("{n} profiles")
    }
}

/// The line every merge that succeeds prints.
pub(crate) fn merge_line(given: usize, left_out: usize) -> String {
    format!(
        "profile merge: {} merged, {left_out} left out as unreadable, of {} given",
        counted(given.saturating_sub(left_out)),
        counted(given)
    )
}

/// The line a merge that fails prints, before its error goes back to the caller.
pub(crate) fn failure_line(status: &str, given: usize) -> String {
    format!(
        "profile merge: failed ({status}), with every input unreadable or another error, of {} given",
        counted(given)
    )
}

/// Whether `arg` sets llvm-profdata's failure mode, in either of the forms its options take.
fn sets_failure_mode(arg: &OsStr) -> bool {
    let arg = arg.to_string_lossy();
    arg.trim_start_matches('-').starts_with("failure-mode") && arg.starts_with('-')
}

/// The files named by the tool's warning lines (`warning: <path>: <reason>`), each once, in the
/// order first named, with the reason first given. A path that is not a file is no profile.
fn named_profiles(said: &str) -> Vec<LeftOut> {
    let mut named: Vec<LeftOut> = Vec::new();
    for line in said.lines() {
        let Some(rest) = line.trim_end().strip_prefix("warning: ") else {
            continue;
        };
        let Some((path, reason)) = rest.split_once(": ") else {
            continue;
        };
        let profile = PathBuf::from(path);
        if profile.is_file() && !named.iter().any(|n| n.profile == profile) {
            named.push(LeftOut {
                profile,
                reason: reason.to_string(),
            });
        }
    }
    named
}

/// Whether the tool, in its default mode, reads `profile` alone. Its output goes to a file of
/// its own, named for this process and this call, and is removed.
fn readable_alone(tool: &Path, profile: &Path) -> Result<bool> {
    static CALLS: AtomicU64 = AtomicU64::new(0);
    let dir = crate::target_dir().join("xtask").join("profile-merge");
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let scratch = dir.join(format!("alone-{}-{call}.profdata", std::process::id()));
    let status = Command::new(tool)
        .arg("merge")
        .arg("-o")
        .arg(&scratch)
        .arg(profile)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("cannot run {}: {e}", tool.display()))?;
    let _ = fs::remove_file(&scratch);
    Ok(status.success())
}

/// The warning annotation for a profile left out, its path under the repository root.
pub(crate) fn annotation(left: &LeftOut) -> String {
    format!(
        "::warning title=coverage::{}",
        escaped(&format!(
            "profile left out as unreadable: {}: {}",
            shown(&left.profile),
            left.reason
        ))
    )
}

/// What a crate's figures exclude, for its line in the summary; nothing when none was left out.
pub(crate) fn summary_note(left_out: &[LeftOut]) -> Option<String> {
    let names: Vec<String> = left_out.iter().map(|left| shown(&left.profile)).collect();
    match names.len() {
        0 => None,
        1 => Some(format!(
            "its figures exclude 1 profile, left out as unreadable: {}",
            names[0]
        )),
        n => Some(format!(
            "its figures exclude {n} profiles, left out as unreadable: {}",
            names.join(", ")
        )),
    }
}

/// `path` under the repository root, with `/` between its parts, or as it is if outside it.
fn shown(path: &Path) -> String {
    let root = repo_root();
    path.strip_prefix(&root).map_or_else(
        |_| path.display().to_string(),
        |under| {
            under
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        },
    )
}

/// `text` as a workflow command's message must carry it: `%`, carriage return and line feed
/// escaped, so that no part of it is read as another command.
fn escaped(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

#[cfg(test)]
mod tests;
