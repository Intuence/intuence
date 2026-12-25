//! What ran, as the last job's judge sees it (TASKS item 437).
//!
//! The jobs' results say that `check` succeeded, and not that it did its work: a step that is
//! skipped leaves its job green. So the judge, which is built, for a pull request, from the branch
//! merged into, looks at the change's own files: at those under `.github/` as the gate does
//! ([`super::judged_problems`]), and at those that say what `cargo xtask` is ([`super::fixed`]).
//! It reads them by git from the commit that the jobs checked out, and not from the folder, which
//! a step could have changed.
//!
//! `merge-rule.sh` names that commit in `CHECKED`. It is the change's own: a push's last commit; or
//! the commit GitHub made of a pull request, whose parents are the tip the judge was built from and
//! the pull request's last commit, in this order.

use super::fixed;
use super::tree::{self, File};
use super::{Change, Git, PULL_REQUEST, PUSH, is_commit};
use crate::Result;

/// What the judge saw.
#[derive(Debug)]
pub(super) struct Seen {
    /// The commit it looked at.
    pub(super) commit: String,
    /// How many files it holds, and how many of them stand under `.github/`.
    pub(super) files: (usize, usize),
    /// The files a reader looks at that the change touches; or why they cannot be listed.
    pub(super) touched: Result<Vec<String>>,
    /// What in them the merge rule doesn't know.
    pub(super) problems: Vec<String>,
}

/// Looks at the commit `checked`, if it is `change`'s; or says why it cannot.
pub(super) fn look(change: Change<'_>, checked: Option<&str>, git: Git<'_>) -> Result<Seen> {
    let commit = commit(change, checked, git)?;
    let list = git(&["ls-tree", "-r", "-z", "--full-tree", commit])
        .ok_or_else(|| format!("git cannot list the files of {commit}"))?;
    let entries = entries(&list)?;
    let mut github = Vec::new();
    let mut known = Vec::new();
    for entry in &entries {
        if is_github(&entry.path) {
            github.push(entry.file(git)?);
        }
        if fixed::is_known(&entry.path) {
            known.push(entry.file(git)?);
        }
    }
    let (_, mut problems) = super::judged_problems(&github);
    problems.extend(fixed::known_problems(&known));
    let paths = entries.iter().map(|entry| entry.path.as_str());
    problems.extend(fixed::name_problems(paths));
    Ok(Seen {
        commit: commit.to_string(),
        files: (entries.len(), github.len()),
        touched: touched(change.base, commit, git),
        problems,
    })
}

/// `checked`, if it is the commit that `change`'s jobs have to have checked out.
fn commit<'c>(change: Change<'_>, checked: Option<&'c str>, git: Git<'_>) -> Result<&'c str> {
    let checked = checked.ok_or(
        "CHECKED is not set: `merge-rule.sh` names in it the commit that the jobs checked out",
    )?;
    if !is_commit(checked) {
        return Err(format!("CHECKED: {checked:?} is not a commit's full name"));
    }
    match change.event {
        PUSH if checked == change.head => Ok(checked),
        PUSH => Err(format!(
            "CHECKED: {checked} is not the push's last commit, {}",
            change.head
        )),
        PULL_REQUEST => {
            let line = git(&["rev-list", "--parents", "--max-count=1", checked, "--"])
                .ok_or_else(|| format!("CHECKED: git finds no commit {checked}"))?;
            let line = String::from_utf8_lossy(&line).into_owned();
            let names: Vec<&str> = line.split_whitespace().collect();
            if names == [checked, change.base, change.head] {
                return Ok(checked);
            }
            Err(format!(
                "CHECKED: {checked} doesn't merge {} into the tip {:?}: its parents are {:?}. If \
                 somebody pushed while this run started, it is out of date, and the newer run \
                 counts",
                change.head,
                change.base,
                names.get(1..).unwrap_or_default()
            ))
        }
        event => Err(format!("CHECKED: nothing is known of the event {event:?}")),
    }
}

/// One entry of a commit's tree.
#[derive(Debug)]
struct Entry<'a> {
    mode: &'a str,
    object: &'a str,
    /// Its path. What is not UTF-8 in it becomes a character that no plain name has.
    path: String,
}

/// The entries in `list`, the output of `git ls-tree -r -z`.
fn entries(list: &[u8]) -> Result<Vec<Entry<'_>>> {
    const CUT: &str = "git's list of the commit's files is empty or cut short";
    list.strip_suffix(b"\0")
        .ok_or(CUT)?
        .split(|byte| *byte == 0)
        .map(|entry| {
            let tab = entry.iter().position(|byte| *byte == b'\t').ok_or(CUT)?;
            let head = std::str::from_utf8(&entry[..tab]).map_err(|_| CUT)?;
            let [mode, _, object] = head.split(' ').collect::<Vec<_>>()[..] else {
                return Err(CUT.to_string());
            };
            Ok(Entry {
                mode,
                object,
                path: String::from_utf8_lossy(&entry[tab + 1..]).into_owned(),
            })
        })
        .collect()
}

impl Entry<'_> {
    /// The entry with what it holds.
    fn file(&self, git: Git<'_>) -> Result<File> {
        let holds = match self.mode {
            "100644" | "100755" => Ok(git(&["cat-file", "blob", self.object])
                .ok_or_else(|| format!("git cannot read {:?}", self.path))?),
            "120000" => Err("a link"),
            "160000" => Err("a submodule"),
            _ => Err("of a kind that the merge rule doesn't know"),
        };
        Ok(File {
            path: self.path.clone(),
            holds,
        })
    }
}

/// Whether `path` stands under `.github/`, or is that name itself, capitals or not.
fn is_github(path: &str) -> bool {
    path.split('/')
        .next()
        .is_some_and(|first| first.eq_ignore_ascii_case(tree::GITHUB))
}

/// The manifests that say what the package `xtask` is: the root's, and its own.
const MANIFESTS: &[&str] = &["Cargo.toml", "developer-tools/xtask/Cargo.toml"];

/// What the log says of a change that touches none of the files of [`touched`].
const UNTOUCHED: &str = "the change touches nothing under .github/, no file by a name that the \
                         merge rule holds, and neither the root's Cargo.toml nor xtask's";

/// The files that `commit` changes from `base` and that somebody has to read line by line: those
/// under `.github/`, those by one of the four names in `fixed.rs`, and the [`MANIFESTS`].
fn touched(base: &str, commit: &str, git: Git<'_>) -> Result<Vec<String>> {
    if !is_commit(base) {
        return Err("the workflow named no commit to compare with".to_string());
    }
    let list = git(&[
        "diff-tree",
        "-r",
        "-z",
        "--name-only",
        "--no-renames",
        base,
        commit,
        "--",
    ])
    .ok_or_else(|| format!("git cannot compare {base} and {commit}"))?;
    Ok(list
        .split(|byte| *byte == 0)
        .map(String::from_utf8_lossy)
        .filter(|path| {
            is_github(path)
                || fixed::is_named(path)
                || MANIFESTS.iter().any(|own| path.eq_ignore_ascii_case(own))
        })
        .map(std::borrow::Cow::into_owned)
        .collect())
}

/// The lines that say what was `seen`, for the job's log.
pub(super) fn lines(seen: &Seen) -> Vec<String> {
    let (files, github) = seen.files;
    let mut lines = vec![format!(
        "looked at {}: {github} files under .github, {files} names in all",
        seen.commit
    )];
    match &seen.touched {
        Ok(touched) if touched.is_empty() => lines.push(UNTOUCHED.to_string()),
        // In quotation marks, so that a name with a line's end in it stays one line.
        Ok(touched) => lines.extend(
            touched
                .iter()
                .map(|path| format!("the change touches {path:?}: read it line by line")),
        ),
        Err(why) => lines.push(format!(
            "which files the change touches cannot be said: {why}"
        )),
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_that_is_cut_short_is_refused() {
        let whole = b"100644 blob 11\ta b\0" as &[u8];
        let read = entries(whole).unwrap();
        assert_eq!(read.len(), 1);
        assert_eq!(
            (read[0].mode, read[0].object, read[0].path.as_str()),
            ("100644", "11", "a b")
        );
        for list in [
            b"" as &[u8],
            b"100644 blob 11\ta",
            b"100644 blob 11 a\0",
            b"100644 blob\ta\0",
            b"100644 blob 11\ta\0\0",
        ] {
            assert!(entries(list).unwrap_err().contains("cut short"), "{list:?}");
        }
    }

    /// What is no ordinary file is said to be one of the others, and git is not asked for it.
    #[test]
    fn an_entry_of_another_kind_holds_nothing() {
        for (mode, what) in [
            ("120000", "a link"),
            ("160000", "a submodule"),
            ("100664", "of a kind that the merge rule doesn't know"),
        ] {
            let entry = Entry {
                mode,
                object: "11",
                path: "a".to_string(),
            };
            let file = entry
                .file(&|arguments| panic!("git {arguments:?}"))
                .unwrap();
            assert_eq!(file.holds, Err(what));
        }
    }

    #[test]
    fn a_name_beside_the_folder_is_not_under_it() {
        for path in [".github", ".github/a", ".GitHub/a"] {
            assert!(is_github(path), "{path}");
        }
        for path in ["", ".githubs/a", "a/.github/b", "github/a"] {
            assert!(!is_github(path), "{path}");
        }
    }
}
