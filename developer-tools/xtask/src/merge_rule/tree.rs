//! The files under `.github/` (TASKS item 437): each an ordinary file with a plain name and plain
//! text, each workflow plain YAML ([`super::plain`]), each action at a full commit hash that is the
//! same in every place, and each checkout one that fetches the change and nothing else.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::plain::{self, Key, STEP_KEY, Workflow};
use super::{WORKFLOWS, is_commit};
use crate::Result;

/// The folder GitHub reads its workflows, and what they run, from.
pub(super) const GITHUB: &str = ".github";

/// The action that fetches the change.
const CHECKOUT: &str = "actions/checkout";

/// What may stand below a checkout's `with:`. A `ref:` or a `repository:` would fetch something
/// else than the change, and the job would pass on that. The second text brings the history, which
/// the document gate and the merge rule read.
const CHECKOUT_TEXTS: &[&[&str]] = &[
    &["persist-credentials: false"],
    &["persist-credentials: false", "fetch-depth: 0"],
];

/// What stands under `.github/` by one name.
#[derive(Debug, Clone)]
pub(super) struct File {
    /// Its path from the root of the tree.
    pub(super) path: String,
    /// What it holds; or what it is, if it is no ordinary file.
    pub(super) holds: std::result::Result<Vec<u8>, &'static str>,
}

/// The files of the tree in the folder `root`, in the order of their names. No link is followed.
pub(super) fn from_folder(root: &Path) -> Result<Vec<File>> {
    let top = root.join(GITHUB);
    if !fs::symlink_metadata(&top).is_ok_and(|top| top.is_dir()) {
        return Err(format!("{} is no folder", top.display()));
    }
    let mut files = Vec::new();
    add_folder(root, GITHUB, &mut files)?;
    files.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(files)
}

/// Adds the files below `folder` to `files`.
fn add_folder(root: &Path, folder: &str, files: &mut Vec<File>) -> Result {
    let unread = |e: std::io::Error| format!("{folder} cannot be read: {e}");
    for entry in fs::read_dir(root.join(folder)).map_err(unread)? {
        let entry = entry.map_err(unread)?;
        // A name that is not Unicode gets a character that no plain name has.
        let path = format!("{folder}/{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type().map_err(unread)?;
        if kind.is_dir() {
            add_folder(root, &path, files)?;
            continue;
        }
        let holds = holds(&entry.path(), kind).map_err(unread)?;
        files.push(File { path, holds });
    }
    Ok(())
}

/// What stands at `path` below the folder `root`, by that name and not where a link leads.
pub(super) fn one(root: &Path, path: &str) -> Result<File> {
    let at = root.join(path);
    let holds = fs::symlink_metadata(&at)
        .and_then(|found| holds(&at, found.file_type()))
        .map_err(|e| format!("{path} cannot be read: {e}"))?;
    Ok(File {
        path: path.to_string(),
        holds,
    })
}

/// What the file at `at` holds, if `kind`, its own, is an ordinary file; or what it is.
fn holds(
    at: &Path,
    kind: fs::FileType,
) -> std::io::Result<std::result::Result<Vec<u8>, &'static str>> {
    Ok(if kind.is_file() {
        Ok(fs::read(at)?)
    } else if kind.is_symlink() {
        Err("a link")
    } else {
        Err("neither a file nor a folder")
    })
}

/// The workflows among `files` that can be read, each with its path; and what in any of `files` is
/// not as the merge rule takes it.
pub(super) fn read(files: &[File]) -> (Vec<(&str, Workflow<'_>)>, Vec<String>) {
    let mut workflows = Vec::new();
    let mut problems = Vec::new();
    for File { path, holds } in files {
        // A folder `.GitHub` is another one to git, and the same one to a Mac and to Windows.
        if !plain::is_plain_name(path) || !path.starts_with(".github/") {
            problems.push(format!("{path:?} has a name that isn't plain"));
        }
        let text = match holds {
            Ok(bytes) => plain::text(bytes).map_err(|e| format!("{path}: {e}")),
            Err(what) => Err(format!("{path} isn't an ordinary file: it is {what}")),
        };
        let workflow = text.and_then(|text| {
            path.strip_prefix(WORKFLOWS)
                .filter(|rest| rest.starts_with('/'))
                .map(|_| plain::workflow(text).map_err(|e| format!("{path}: {e}")))
                .transpose()
        });
        match workflow {
            Ok(Some(workflow)) => workflows.push((path.as_str(), workflow)),
            Ok(None) => {}
            Err(problem) => problems.push(problem),
        }
    }
    (workflows, problems)
}

/// What in `workflows` fetches something else than it says: an action that is not at a full commit
/// hash, one that stands at two hashes, and a checkout of something else than the change.
///
/// An action's hash is compared with nothing outside the tree. Whoever reads a change to one
/// compares it with the version's tag in the action's own repository.
pub(super) fn action_problems(workflows: &[(&str, Workflow<'_>)]) -> Vec<String> {
    let mut problems = Vec::new();
    // Each action's hash, and where it was read first.
    let mut hashes: BTreeMap<String, (&str, String)> = BTreeMap::new();
    for (path, workflow) in workflows {
        let jobs = workflow.jobs.iter().flat_map(|job| &job.lines);
        for line in workflow.top.iter().chain(jobs) {
            if !line.is("uses") {
                continue;
            }
            let place = format!("{path}, line {}", line.number);
            let Some((name, hash)) = action(line.value) else {
                problems.push(format!(
                    "{place}: `{}` isn't an action at a full commit hash",
                    line.value
                ));
                continue;
            };
            let (first, at) = hashes
                .entry(name.to_ascii_lowercase())
                .or_insert_with(|| (hash, place.clone()));
            if *first != hash {
                problems.push(format!(
                    "`{name}` stands at two hashes: {first} ({at}) and {hash} ({place})"
                ));
            }
        }
        for job in &workflow.jobs {
            for step in job.steps() {
                if let Some(problem) = checkout_problem(&step) {
                    problems.push(format!("{path}: job `{}`: {problem}", job.id));
                }
            }
        }
    }
    problems
}

/// The action's name and its commit, if `value` names an action of a repository at a full one.
fn action(value: &str) -> Option<(&str, &str)> {
    let (name, hash) = value.split_once('@')?;
    let named = plain::is_plain_name(name)
        && name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name.contains('/');
    (named && is_commit(hash)).then_some((name, hash))
}

/// What `step` fetches besides the change, if it is a checkout.
fn checkout_problem(step: &[Key<'_, '_>]) -> Option<String> {
    let uses = step.iter().find(|key| key.line.is("uses"))?;
    let (name, _) = uses.line.value.split_once('@')?;
    if !name.eq_ignore_ascii_case(CHECKOUT) {
        return None;
    }
    let with: Vec<String> = step
        .iter()
        .filter(|key| key.line.is("with"))
        .flat_map(|key| key.below)
        .map(|line| line.written(STEP_KEY + 2))
        .collect();
    if CHECKOUT_TEXTS.iter().any(|text| *text == with) {
        return None;
    }
    let texts: Vec<String> = CHECKOUT_TEXTS
        .iter()
        .map(|text| format!("`{}`", text.join(", ")))
        .collect();
    Some(format!(
        "the checkout in line {} fetches something else than the change: `{}` stands below its \
         `with:`, and may be {}",
        uses.line.number,
        with.join(", "),
        texts.join(" or ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{repo_root, target_dir};

    const ONE: &str = "1111111111111111111111111111111111111111";
    const TWO: &str = "2222222222222222222222222222222222222222";

    /// An ordinary file.
    fn file(path: &str, text: &str) -> File {
        File {
            path: path.to_string(),
            holds: Ok(text.as_bytes().to_vec()),
        }
    }

    /// A workflow file whose one job has these steps.
    fn workflow(name: &str, steps: &str) -> File {
        file(
            &format!("{WORKFLOWS}/{name}.yml"),
            &format!("on: push\njobs:\n  one:\n    runs-on: x\n    steps:\n{steps}"),
        )
    }

    /// The problems of `files`, the actions' too.
    fn problems(files: &[File]) -> Vec<String> {
        let (workflows, mut problems) = read(files);
        problems.extend(action_problems(&workflows));
        problems
    }

    /// The one problem of `files` holds each of `what`.
    fn only(files: &[File], what: &[&str]) {
        let problems = problems(files);
        assert!(
            problems.len() == 1 && what.iter().all(|what| problems[0].contains(what)),
            "not {what:?} alone: {problems:#?}"
        );
    }

    #[test]
    fn today_s_files_are_plain_and_every_workflow_is_read() {
        let files = from_folder(&repo_root()).unwrap();
        assert_eq!(problems(&files), Vec::<String>::new());
        let (workflows, _) = read(&files);
        let named = files
            .iter()
            .filter(|file| file.path.starts_with(".github/workflows/"))
            .count();
        assert!(workflows.len() == named && named > 1, "{named}");
        assert!(workflows.iter().all(|(_, read)| !read.jobs.is_empty()));
    }

    #[test]
    fn what_is_no_ordinary_file_or_has_no_plain_name_is_refused() {
        let script = ".github/ci/a.sh";
        assert!(problems(&[file(script, "x\n")]).is_empty());
        let link = File {
            path: script.to_string(),
            holds: Err("a link"),
        };
        only(&[link], &["isn't an ordinary file", script]);
        for name in [".github/ci/a b.sh", ".GitHub/ci/a.sh"] {
            only(&[file(name, "x\n")], &[name, "has a name that isn't plain"]);
        }
        only(
            &[file(script, "x\ty\n")],
            &[script, "holds a byte that isn't plain text"],
        );
        // A script's lines are its own; a workflow's are plain YAML.
        assert!(problems(&[file(script, "a: b: c\n")]).is_empty());
        only(
            &[file(".github/workflows/a.yml", "a: b: c\n")],
            &["isn't plain YAML"],
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_in_the_folder_is_not_followed() {
        let root = target_dir()
            .join("xtask")
            .join("merge-rule-tests")
            .join(format!("tree-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".github/ci")).unwrap();
        fs::write(root.join(".github/ci/b.sh"), "b\n").unwrap();
        std::os::unix::fs::symlink("b.sh", root.join(".github/ci/a.sh")).unwrap();
        std::os::unix::fs::symlink("ci", root.join(".github/workflows")).unwrap();
        let files = from_folder(&root).unwrap();
        let found: Vec<(&str, bool)> = files
            .iter()
            .map(|file| (file.path.as_str(), file.holds.is_ok()))
            .collect();
        assert_eq!(
            found,
            [
                (".github/ci/a.sh", false),
                (".github/ci/b.sh", true),
                (".github/workflows", false),
            ]
        );
        // The folder itself may be no link either.
        fs::rename(root.join(".github"), root.join("real")).unwrap();
        std::os::unix::fs::symlink("real", root.join(".github")).unwrap();
        assert!(from_folder(&root).unwrap_err().ends_with("is no folder"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_action_stands_at_a_full_hash() {
        for uses in [
            "a/b@v1",
            "a/b@main",
            "a/b",
            "./.github/actions/x",
            "docker://x@sha256:1",
            &format!("a/b@{}", &ONE[1..]),
            &format!("./x/y@{ONE}"),
            &format!("\"a/b@{ONE}\""),
        ] {
            only(
                &[workflow("one", &format!("      - uses: {uses}\n"))],
                &["isn't an action at a full commit hash"],
            );
        }
        assert!(problems(&[workflow("one", &format!("      - uses: a/b/c@{ONE}\n"))]).is_empty());
    }

    #[test]
    fn an_action_stands_at_one_hash_in_every_file() {
        let step = |name: &str, hash: &str| format!("      - uses: {name}@{hash}\n");
        let one = workflow("one", &step("a/b", ONE));
        assert!(problems(&[one.clone(), workflow("two", &step("a/b", ONE))]).is_empty());
        assert!(problems(&[one.clone(), workflow("two", &step("a/c", TWO))]).is_empty());
        for name in ["a/b", "A/b"] {
            only(
                &[one.clone(), workflow("two", &step(name, TWO))],
                &["stands at two hashes", ONE, TWO, "one.yml", "two.yml"],
            );
        }
        // In one file too, and where no step stands.
        let steps = format!("{}{}", step("a/b", ONE), step("a/b", TWO));
        only(&[workflow("one", &steps)], &["stands at two hashes"]);
        let called = format!("on: push\njobs:\n  one:\n    uses: a/b@{TWO}\n");
        only(
            &[one, file(".github/workflows/two.yml", &called)],
            &["stands at two hashes"],
        );
    }

    #[test]
    fn a_checkout_fetches_the_change() {
        let checkout = |with: &str| {
            workflow(
                "one",
                &format!("      - uses: actions/checkout@{ONE} # v1\n{with}"),
            )
        };
        let plain = "        with:\n          persist-credentials: false\n";
        assert!(problems(&[checkout(plain)]).is_empty());
        assert!(problems(&[checkout(&format!("{plain}          fetch-depth: 0\n"))]).is_empty());
        for with in [
            String::new(),
            "        with: {}\n".to_string(),
            "        with:\n          fetch-depth: 0\n".to_string(),
            "        with:\n          persist-credentials: true\n".to_string(),
            format!("{plain}          fetch-depth: 1\n"),
            format!("{plain}          ref: main\n"),
            format!("{plain}          repository: a/b\n"),
            format!("{plain}          path: x\n"),
            format!("{plain}          fetch-depth: 0\n          ref: {TWO}\n"),
        ] {
            only(
                &[checkout(&with)],
                &["job `one`", "fetches something else than the change"],
            );
        }
        // Whatever its capitals, and wherever its `with:` stands.
        let steps =
            format!("      - with:\n          ref: main\n        uses: Actions/Checkout@{ONE}\n");
        only(
            &[workflow("one", &steps)],
            &["fetches something else than the change"],
        );
    }
}
