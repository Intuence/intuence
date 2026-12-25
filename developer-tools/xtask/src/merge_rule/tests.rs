use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::*;
use crate::target_dir;

const BASE: &str = "1111111111111111111111111111111111111111";
const HEAD: &str = "2222222222222222222222222222222222222222";
const OTHER: &str = "3333333333333333333333333333333333333333";

/// A pull request into `main`.
const PULL: Change<'static> = Change {
    event: PULL_REQUEST,
    into: MAIN,
    base: BASE,
    head: HEAD,
};

/// `git diff-tree --raw -z`'s output for these files: the modes, the status and the path.
fn raw(files: &[(&str, &str, &str)]) -> Vec<u8> {
    files
        .iter()
        .flat_map(|(modes, status, path)| {
            format!(":{modes} {BASE} {HEAD} {status}\0{path}\0").into_bytes()
        })
        .collect()
}

/// What `kind` says of `change` when git answers with these merge bases and this list.
fn told(change: Change<'_>, bases: Option<&str>, list: Option<&[u8]>) -> Kind {
    kind(change, &|arguments| match arguments.first() {
        Some(&"merge-base") => bases.map(|text| text.as_bytes().to_vec()),
        Some(&"diff-tree") => list.map(<[u8]>::to_vec),
        _ => panic!("git {arguments:?}"),
    })
}

/// What `kind` says of a pull request that changes these files.
fn files(files: &[(&str, &str, &str)]) -> Kind {
    told(PULL, Some(&format!("{BASE}\n")), Some(&raw(files)))
}

fn code(why: &str) -> Kind {
    Kind::Code(why.to_string())
}

#[test]
fn item_430_s_files_are_documents() {
    assert_eq!(
        files(&[
            ("100644 100644", "M", "docs/engineering/TASKS.md"),
            ("100644 100644", "M", "docs/requirements/adr-0005.md"),
            ("100644 100644", "M", "PROGRESS.md"),
            ("100644 100644", "M", "assets/badges/requirements-done.svg"),
            ("000000 100644", "A", "docs/a new name.md"),
            ("100644 000000", "D", "docs/old.md"),
            ("100644 100644", "M", "README.md"),
            ("100644 100644", "M", "CLAUDE.md"),
            ("000000 100644", "A", "docs/a/b/c.md"),
        ]),
        Kind::Documents(9)
    );
}

#[test]
fn one_file_of_another_kind_is_code() {
    for path in [
        "framekernel/src/sched.rs",
        ".github/workflows/ci.yml",
        "docs/x.md/y.rs",
        "docs/x.md.rs",
        "docs/x.MD",
        "docs/xmd",
        "assets/branding/mark.svg",
        "docs/assets/badges/requirements-done.svg",
        "CODEOWNERS",
    ] {
        assert_eq!(
            files(&[
                ("100644 100644", "M", "docs/engineering/TASKS.md"),
                ("100644 100644", "M", path),
            ]),
            code(&format!("{path} is neither a document nor under {SITE}"))
        );
    }
}

#[test]
fn markdown_outside_the_root_and_docs_is_code() {
    // TASKS item 343: Markdown elsewhere lies among code that a job skipped for documents may read,
    // or is the workflow's own. Each one's control is the same name where a document stands.
    for (path, control) in [
        ("supply-chain/NOTICE.md", "docs/supply-chain/NOTICE.md"),
        (
            ".github/pull_request_template.md",
            "docs/pull_request_template.md",
        ),
        (".github/ISSUE_TEMPLATE/x.md", "docs/ISSUE_TEMPLATE/x.md"),
        ("developer-tools/alpha-qa/README.md", "README.md"),
        (
            "boot/uefi/trust/README.md",
            "docs/boot/uefi/trust/README.md",
        ),
        ("a/docs/x.md", "docs/x.md"),
        ("docs2/x.md", "docs/x.md"),
        ("xdocs/x.md", "docs/x.md"),
    ] {
        let refused = code(&format!("{path} is neither a document nor under {SITE}"));
        assert_eq!(files(&[("100644 100644", "M", path)]), refused);
        assert_eq!(
            files(&[
                ("100644 100644", "M", "docs/engineering/TASKS.md"),
                ("100644 100644", "M", path),
            ]),
            refused
        );
        assert_eq!(
            files(&[("100644 100644", "M", control)]),
            Kind::Documents(1)
        );
    }
}

#[test]
fn a_document_s_name_on_another_kind_of_file_is_code() {
    for (modes, mode) in [
        ("000000 120000", "120000"),
        ("000000 160000", "160000"),
        ("100644 100755", "100755"),
        ("100755 100644", "100755"),
    ] {
        assert_eq!(
            files(&[(modes, "M", "docs/x.md")]),
            code(&format!("docs/x.md is not a plain file (mode {mode})"))
        );
    }
}

#[test]
fn a_change_of_no_file_is_code() {
    assert_eq!(files(&[]), code("no file changed"));
}

/// TASKS item 358: the public index's files alone are a kind of their own, its README included.
#[test]
fn the_public_index_s_files_alone_are_their_own_kind() {
    assert_eq!(
        files(&[
            (
                "100644 100644",
                "M",
                "developer-tools/public-index/build.py"
            ),
            (
                "100644 100644",
                "M",
                "developer-tools/public-index/files.json"
            ),
            (
                "100644 100644",
                "M",
                "developer-tools/public-index/README.md"
            ),
            (
                "100644 100644",
                "M",
                "developer-tools/public-index/test_build.py"
            ),
            (
                "000000 100644",
                "A",
                "developer-tools/public-index/a/new.css"
            ),
            (
                "100644 000000",
                "D",
                "developer-tools/public-index/old.html"
            ),
        ]),
        Kind::Site(6)
    );
    // Names beside the folder, and the folder's name as a file's.
    for path in [
        "developer-tools/public-index",
        "developer-tools/public-index2/build.py",
        "developer-tools/public-index.py",
        "developer-tools/public-indexes/x",
        "a/developer-tools/public-index/build.py",
        "developer-tools/xtask/src/merge_rule.rs",
        ".github/workflows/public-index.yml",
    ] {
        assert_eq!(
            files(&[("100644 100644", "M", path)]),
            code(&format!("{path} is neither a document nor under {SITE}"))
        );
    }
    // An executable or a link in the folder is code, as in `docs/`.
    for (modes, mode) in [("000000 120000", "120000"), ("100644 100755", "100755")] {
        assert_eq!(
            files(&[(modes, "M", "developer-tools/public-index/build.py")]),
            code(&format!(
                "developer-tools/public-index/build.py is not a plain file (mode {mode})"
            ))
        );
    }
}

/// The brief's three cases: the folder with one other file, with a workflow file, and with a
/// document, each code, whichever comes first.
#[test]
fn the_public_index_with_anything_else_is_code() {
    let site = (
        "100644 100644",
        "M",
        "developer-tools/public-index/build.py",
    );
    for other in [
        "framekernel/src/sched.rs",
        ".github/workflows/ci.yml",
        ".github/workflows/public-index.yml",
    ] {
        let refused = code(&format!("{other} is neither a document nor under {SITE}"));
        let other = ("100644 100644", "M", other);
        assert_eq!(files(&[site, other]), refused);
        assert_eq!(files(&[other, site]), refused);
    }
    let document = ("100644 100644", "M", "docs/engineering/TASKS.md");
    assert_eq!(
        files(&[site, document]),
        code(&format!(
            "developer-tools/public-index/build.py and docs/engineering/TASKS.md: a document and a file under {SITE}, so code"
        ))
    );
    assert_eq!(
        files(&[document, site]),
        code(&format!(
            "docs/engineering/TASKS.md and developer-tools/public-index/build.py: a document and a file under {SITE}, so code"
        ))
    );
    // A rename out of the folder, or into it, is judged by both names (`--no-renames`).
    assert_eq!(
        files(&[
            (
                "100644 000000",
                "D",
                "developer-tools/public-index/build.py"
            ),
            ("000000 100644", "A", "developer-tools/build.py"),
        ]),
        code(&format!(
            "developer-tools/build.py is neither a document nor under {SITE}"
        ))
    );
}

#[test]
fn a_list_that_cannot_be_read_is_code() {
    let whole = raw(&[
        ("100644 100644", "M", "docs/a.md"),
        ("100644 100644", "M", "docs/b.md"),
    ]);
    let bases = format!("{BASE}\n");
    let list = |list: &[u8]| told(PULL, Some(&bases), Some(list));
    assert_eq!(list(&whole), Kind::Documents(2));
    // Cut anywhere: inside a path, before one, and at a path's end without its NUL.
    let cut = "git's list of the changed files is cut short";
    for end in [whole.len() - 1, whole.len() - 4, whole.len() - 10] {
        assert_eq!(list(&whole[..end]), code(cut), "cut at {end}");
    }
    let second = whole.iter().rposition(|byte| *byte == b':').unwrap();
    let entry_alone = second + whole[second..].iter().position(|byte| *byte == 0).unwrap() + 1;
    assert_eq!(list(&whole[..entry_alone]), code(cut));
    // Not a path git writes, and a line it does not.
    let mut bytes = whole.clone();
    bytes[second - 3] = 0xff;
    assert_eq!(list(&bytes), code("a changed file's path is not UTF-8"));
    assert_eq!(
        list(b"100644 M\0docs/a.md\0"),
        code("git's line `100644 M` cannot be read")
    );
    assert_eq!(
        files(&[("100644 120000", "T", "docs/x.md")]),
        code("docs/x.md: git's status `T`")
    );
    // Git refused.
    assert_eq!(
        told(PULL, Some(&bases), None),
        code(&format!(
            "git could not list the files changed from {BASE} to {HEAD}"
        ))
    );
}

#[test]
fn a_change_into_another_branch_is_code() {
    let documents = raw(&[("100644 100644", "M", "docs/a.md")]);
    let into = |into| {
        told(
            Change { into, ..PULL },
            Some(&format!("{BASE}\n")),
            Some(&documents),
        )
    };
    assert_eq!(into(MAIN), Kind::Documents(1));
    for other in ["land/batch-15", "Main", "refs/heads/main", ""] {
        assert_eq!(
            into(other),
            code(&format!("the change goes to `{other}`, not to `main`"))
        );
    }
}

#[test]
fn what_the_workflow_cannot_name_is_code() {
    let documents = raw(&[("100644 100644", "M", "docs/a.md")]);
    let of = |change| told(change, Some(&format!("{BASE}\n")), Some(&documents));
    assert_eq!(
        of(Change { base: "", ..PULL }),
        code("the workflow named no commit to compare with")
    );
    let not_hexadecimal = HEAD.replace('2', "G");
    for name in ["main", "--output=x", &BASE[1..], &not_hexadecimal] {
        let why = code(&format!("`{name}` is not a commit's full name"));
        assert_eq!(of(Change { base: name, ..PULL }), why);
        assert_eq!(of(Change { head: name, ..PULL }), why);
    }
    assert_eq!(
        of(Change {
            event: "workflow_dispatch",
            ..PULL
        }),
        code("the event is `workflow_dispatch`, not `pull_request` or `push`")
    );
}

#[test]
fn a_change_without_one_merge_base_is_code() {
    let documents = raw(&[("100644 100644", "M", "docs/a.md")]);
    let bases = |bases: Option<&str>| told(PULL, bases, Some(&documents));
    assert_eq!(
        bases(None),
        code(&format!("git found no merge base of {BASE} and {HEAD}"))
    );
    assert_eq!(bases(Some("")), code("0 merge bases, not one"));
    assert_eq!(
        bases(Some(&format!("{BASE}\n{OTHER}\n"))),
        code("2 merge bases, not one")
    );
    // A pull request's merge base is not the tip it is compared with, once `main` has moved on.
    assert_eq!(bases(Some(&format!("{OTHER}\n"))), Kind::Documents(1));
}

#[test]
fn a_push_is_compared_with_an_ancestor_only() {
    let documents = raw(&[("100644 100644", "M", "docs/a.md")]);
    let push = Change {
        event: PUSH,
        ..PULL
    };
    assert_eq!(
        told(push, Some(&format!("{BASE}\n")), Some(&documents)),
        Kind::Documents(1)
    );
    assert_eq!(
        told(push, Some(&format!("{OTHER}\n")), Some(&documents)),
        code(&format!(
            "{BASE}, whose run passed, is not an ancestor of {HEAD}"
        ))
    );
}

/// A repository of one test's own, under the target directory.
struct Repository(PathBuf);

impl Repository {
    fn new(name: &str) -> Self {
        let dir = target_dir()
            .join("xtask")
            .join("merge-rule-tests")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let repository = Self(dir);
        repository.git(&["init", "--quiet"]);
        repository
    }

    fn git(&self, arguments: &[&str]) -> String {
        let settings = [
            "user.name=xtask test",
            "user.email=xtask@example.invalid",
            "commit.gpgsign=false",
            "init.defaultBranch=main",
        ];
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(settings.iter().flat_map(|setting| ["-c", setting]))
            .args(arguments)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {arguments:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Commits everything as it is, and gives the commit.
    fn commit(&self) -> String {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", "a commit"]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn kind(&self, event: &str, base: &str, head: &str) -> Kind {
        let change = Change {
            event,
            into: MAIN,
            base,
            head,
        };
        kind(change, &|arguments| documents::git(&self.0, arguments))
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Text long enough for git to see a rename.
const LONG: &str = "fn main() {\n    one();\n    two();\n    three();\n    four();\n}\n";

#[test]
fn a_renamed_file_is_judged_by_both_its_names() {
    let repository = Repository::new("rename");
    repository.write("src/a.rs", LONG);
    repository.write("README.md", "# One\n");
    let before = repository.commit();
    repository.git(&["mv", "src/a.rs", "a.md"]);
    let after = repository.commit();
    // The move is a rename to git, with the setting that looks for one.
    repository.git(&["config", "diff.renames", "true"]);
    let shown = repository.git(&["diff", "--name-status", &before, &after]);
    assert!(shown.starts_with("R100"), "{shown}");
    assert_eq!(
        repository.kind(PULL_REQUEST, &before, &after),
        code(&format!("src/a.rs is neither a document nor under {SITE}"))
    );
}

#[test]
fn a_pull_request_is_judged_by_its_own_changes() {
    let repository = Repository::new("pull-request");
    repository.write("src/a.rs", LONG);
    repository.write("docs/a.md", "# A\n");
    let start = repository.commit();
    // Documents on a branch, while `main` gains code.
    repository.git(&["switch", "--quiet", "-c", "records"]);
    repository.write("docs/a.md", "# A, and more\n");
    repository.write("docs/b.md", "# B\n");
    let head = repository.commit();
    repository.git(&["switch", "--quiet", "--detach", &start]);
    repository.write("src/a.rs", "fn main() {}\n");
    let tip = repository.commit();
    assert_eq!(
        repository.kind(PULL_REQUEST, &tip, &head),
        Kind::Documents(2)
    );
    // The same branch with `main`'s code merged into it is documents still, and code of its own
    // makes it code.
    repository.git(&["switch", "--quiet", "records"]);
    repository.git(&["merge", "--quiet", "-m", "main", &tip]);
    let merged = repository.git(&["rev-parse", "HEAD"]);
    assert_eq!(
        repository.kind(PULL_REQUEST, &tip, &merged),
        Kind::Documents(2)
    );
    repository.write("src/b.rs", LONG);
    let with_code = repository.commit();
    assert_eq!(
        repository.kind(PULL_REQUEST, &tip, &with_code),
        code(&format!("src/b.rs is neither a document nor under {SITE}"))
    );
}

/// TASKS item 358 in a real repository: a pull request of the public index's files alone, its
/// README included, is their kind; with `main`'s code merged in, it still is; with a document of
/// its own, or a file moved out of the folder, it is code.
#[test]
fn a_pull_request_of_the_public_index_alone_is_its_kind() {
    let repository = Repository::new("site");
    repository.write("src/a.rs", LONG);
    repository.write("developer-tools/public-index/build.py", LONG);
    let start = repository.commit();
    repository.git(&["switch", "--quiet", "-c", "index"]);
    repository.write("developer-tools/public-index/build.py", "print()\n");
    repository.write("developer-tools/public-index/README.md", "# The index\n");
    let head = repository.commit();
    repository.git(&["switch", "--quiet", "--detach", &start]);
    repository.write("src/a.rs", "fn main() {}\n");
    let tip = repository.commit();
    assert_eq!(repository.kind(PULL_REQUEST, &tip, &head), Kind::Site(2));
    repository.git(&["switch", "--quiet", "index"]);
    repository.git(&["merge", "--quiet", "-m", "main", &tip]);
    let merged = repository.git(&["rev-parse", "HEAD"]);
    assert_eq!(repository.kind(PULL_REQUEST, &tip, &merged), Kind::Site(2));
    repository.write("docs/a.md", "# A\n");
    let with_document = repository.commit();
    assert_eq!(
        repository.kind(PULL_REQUEST, &tip, &with_document),
        code(&format!(
            "developer-tools/public-index/README.md and docs/a.md: a document and a file under {SITE}, so code"
        ))
    );
    repository.git(&["switch", "--quiet", "--detach", &merged]);
    repository.git(&["mv", "developer-tools/public-index/build.py", "build.py"]);
    let moved = repository.commit();
    assert_eq!(
        repository.kind(PULL_REQUEST, &tip, &moved),
        code(&format!("build.py is neither a document nor under {SITE}"))
    );
}

#[test]
fn a_push_after_code_that_never_passed_is_code() {
    let repository = Repository::new("push");
    repository.write("src/a.rs", LONG);
    let passed = repository.commit();
    // Code whose run was cancelled, or replaced while it waited, and then documents.
    repository.write("src/a.rs", "fn main() {}\n");
    let replaced = repository.commit();
    repository.write("docs/a.md", "# A\n");
    let documents = repository.commit();
    assert_eq!(
        repository.kind(PUSH, &replaced, &documents),
        Kind::Documents(1)
    );
    assert_eq!(
        repository.kind(PUSH, &passed, &documents),
        code(&format!("src/a.rs is neither a document nor under {SITE}"))
    );
}

// ------------------------------------------------------------------ the verdict

/// GitHub's `toJSON(needs)` with every job of `JOBS` at `success`, but those given.
fn needs(changed: &[(&str, &str)]) -> String {
    let jobs: Vec<String> = JOBS
        .iter()
        .filter(|(job, _)| *job != LAST)
        .map(|(job, _)| {
            let result = changed
                .iter()
                .find(|(name, _)| name == job)
                .map_or("success", |(_, result)| *result);
            format!("  \"{job}\": {{\n    \"result\": \"{result}\",\n    \"outputs\": {{}}\n  }}")
        })
        .collect();
    format!("{{\n{}\n}}", jobs.join(",\n"))
}

/// Why a change of `kind` is refused with every job at `success` but those given.
fn refused(kind: &Kind, changed: &[(&str, &str)]) -> Vec<String> {
    refusals(kind, &results(&needs(changed)).unwrap())
}

#[test]
fn code_passes_only_when_every_job_did() {
    let code = code("a reason");
    assert!(refused(&code, &[]).is_empty());
    for result in [
        "skipped",
        "failure",
        "cancelled",
        "timed_out",
        "Success",
        "",
    ] {
        for job in ["changes", "check", "fuzz", "aml-oracle", "kani"] {
            assert_eq!(
                refused(&code, &[(job, result)]),
                [format!("job `{job}`: {result}")]
            );
        }
    }
}

/// Those given, and then every job a change of `kind` does not run, skipped.
fn skipped_for<'a>(kind: &Kind, changed: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut all = changed.to_vec();
    all.extend(
        JOBS.iter()
            .filter(|(_, runs)| !runs.on(kind))
            .map(|(job, _)| (*job, "skipped")),
    );
    all
}

/// Every job a documents-only change skips, skipped, and then those given.
fn skipped_but<'a>(changed: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    skipped_for(&Kind::Documents(1), changed)
}

/// The jobs that run on code alone.
fn code_alone() -> usize {
    JOBS.iter()
        .filter(|(_, runs)| *runs == Runs::UnlessShort)
        .count()
}

#[test]
fn documents_pass_with_the_other_jobs_skipped() {
    let documents = Kind::Documents(1);
    assert!(refused(&documents, &skipped_but(&[])).is_empty());
    // A job that ran and passed is no harm.
    assert!(refused(&documents, &[]).is_empty());
    // The same results are not a pass for code: each job that runs on code alone is refused.
    assert_eq!(
        refused(&code("a reason"), &skipped_but(&[])).len(),
        code_alone()
    );
}

#[test]
fn documents_need_check_and_a_job_that_failed_is_never_a_skipped_one() {
    let documents = Kind::Documents(1);
    for (job, result) in [
        ("check", "skipped"),
        ("check", "failure"),
        ("changes", "skipped"),
        ("kani", "failure"),
        ("kani", "cancelled"),
        ("kani", "neutral"),
    ] {
        assert_eq!(
            refused(&documents, &skipped_but(&[(job, result)])),
            [format!("job `{job}`: {result}")]
        );
    }
}

/// What `LEAVING` holds, written a second time, so that one more there fails these tests
/// (TASKS item 457).
const MAY_BE_GONE: &[&str] = &["images-on-macos"];

#[test]
fn results_that_name_too_little_are_refused() {
    // Every job of the list but the last and those that may be gone, in its order (TASKS item 314).
    let every: Vec<String> = JOBS
        .iter()
        .filter(|(job, _)| *job != LAST && !MAY_BE_GONE.contains(job))
        .map(|(job, _)| format!("job `{job}` has no result"))
        .collect();
    assert_eq!(every.len(), JOBS.len() - 1 - MAY_BE_GONE.len());
    for kind in [Kind::Documents(1), Kind::Site(1), code("a reason")] {
        assert_eq!(refusals(&kind, &results("{}").unwrap()), every);
    }
    for (text, why) in [
        ("", "the jobs' results cannot be read"),
        ("[]", "the jobs' results are not an object"),
        ("{\"check\": {}}", "job `check` has no result"),
        (
            "{\"check\": {\"result\": true}}",
            "job `check` has no result",
        ),
        (&needs(&[])[..40], "the jobs' results cannot be read"),
    ] {
        let error = results(text).unwrap_err();
        assert!(error.starts_with(why), "{text:?}: {error}");
    }
}

/// Every result `needs` gives for a change of `kind`: each job it runs at `success`, and each it
/// does not at `skipped`. Then `added` with its result, and without `dropped`.
fn results_for(kind: &Kind, added: Option<(&str, &str)>, dropped: &str) -> Vec<(String, String)> {
    let all = needs(&skipped_for(kind, &[]));
    let mut all: Vec<(String, String)> = results(&all)
        .unwrap()
        .into_iter()
        .filter(|(job, _)| job != dropped)
        .collect();
    if let Some((job, result)) = added {
        all.push((job.to_string(), result.to_string()));
    }
    all
}

/// TASKS item 314 (finding C287-C3): a job the list holds with no result is refused, for code
/// and for documents. The finding's case is `fuzz`, dropped from `ci.yml` and from a pull
/// request's own list: the tip's list still holds it. The control: with every result, both
/// kinds pass. A job about to leave may have none, and no other (TASKS item 457).
#[test]
fn every_job_the_list_holds_must_have_a_result() {
    for kind in [code("a reason"), Kind::Documents(1), Kind::Site(1)] {
        assert!(refusals(&kind, &results_for(&kind, None, "")).is_empty());
        let mut may_be_gone = Vec::new();
        for (job, _) in JOBS.iter().filter(|(job, _)| *job != LAST) {
            let refused = refusals(&kind, &results_for(&kind, None, job));
            if refused.is_empty() {
                may_be_gone.push(*job);
                continue;
            }
            assert_eq!(refused, [format!("job `{job}` has no result")], "{kind:?}");
        }
        assert_eq!(may_be_gone, MAY_BE_GONE, "{kind:?}");
    }
}

/// TASKS item 457: a job that is about to leave is still in the list, and is taken out of both at
/// once. A name that stayed in `LEAVING` alone would let a later job of that name be missing unseen.
#[test]
fn a_job_about_to_leave_is_still_in_the_list() {
    for job in LEAVING {
        assert!(JOBS.iter().any(|(listed, _)| listed == job), "{job}");
    }
}

/// TASKS item 457: which jobs are missing, and which of these may be. It is asked with a list of
/// its own, so it holds when `LEAVING` is empty too.
#[test]
fn a_job_is_missed_unless_it_is_about_to_leave() {
    let code = code("a reason");
    let all = results_for(&code, None, "");
    let without = |gone: &[&str]| -> Vec<(String, String)> {
        let there = all.iter().filter(|(job, _)| !gone.contains(&job.as_str()));
        there.cloned().collect()
    };
    // What is gone, what may be, and then what is found of each.
    let cases: &[[&[&str]; 4]] = &[
        [&[], &["fuzz"], &[], &[]],
        [&["fuzz"], &["fuzz"], &["fuzz"], &[]],
        [&["fuzz"], &[], &[], &["fuzz"]],
        [&["kani", "fuzz"], &["fuzz"], &["fuzz"], &["kani"]],
        // What the list doesn't hold isn't missed, whatever `leaving` says.
        [&[], &["another"], &[], &[]],
    ];
    for [gone, leaving, may, lost] in cases {
        let found = without_result(&without(gone), leaving);
        assert_eq!(found, (may.to_vec(), lost.to_vec()), "{gone:?}");
    }
    // The gate asks of the last job too, which has no result of its own.
    assert_eq!(missing(|job| job != LAST, &[]), (Vec::new(), vec![LAST]));
}

/// TASKS item 457: the comparison with a Mac may be gone from the results, from `ci.yml` and from
/// the last job's `needs`, all at once and alone. While it is there it has to succeed, and the
/// last job has to need it. This test goes with the job.
#[test]
fn the_comparison_with_a_mac_may_leave_and_nothing_else_with_it() {
    const JOB: &str = "images-on-macos";
    let code = code("a reason");
    for result in ["skipped", "failure", "cancelled", ""] {
        assert_eq!(
            refused(&code, &[(JOB, result)]),
            [format!("job `{JOB}`: {result}")]
        );
    }
    let mut results = results_for(&code, None, JOB);
    assert!(refusals(&code, &results).is_empty());
    results.retain(|(job, _)| job != "kani");
    assert_eq!(refusals(&code, &results), ["job `kani` has no result"]);

    let needed = "      - images-on-macos\n";
    only(
        &edited(&[(needed, "")]),
        "must need `images-on-macos` once, and does 0 times",
    );
    let text = ci();
    let from = text.find("\n  images-on-macos:\n").unwrap();
    let to = from + 1 + text[from + 1..].find("\n  kani:\n").unwrap();
    let without = format!("{}{}", &text[..from], &text[to..]);
    let held = |text: &str| files_problems(&[forms::file(CI, text)]);
    // The last job still needs it, though it's gone.
    only(
        &held(&without),
        "doesn't name every other job of the file once",
    );
    let without = without.replace(needed, "");
    assert_eq!(workflow_problems(&without, &[]), Vec::<String>::new());
    assert_eq!(held(&without), Vec::<String>::new());
    let without = without.replace("      - kani\n", "");
    only(
        &workflow_problems(&without, &[]),
        "must need `kani` once, and does 0 times",
    );
}

/// A job the list does not hold, as a pull request that adds one has, is judged by its result
/// (TASKS item 314, decision 1): `success` passes, anything else is refused, and `skipped` passes
/// for documents only. A renamed job is refused by one line, which names its old name alone.
#[test]
fn a_job_the_list_does_not_hold_is_judged_by_its_result() {
    const NEW: &str = "a-new-job";
    assert!(!JOBS.iter().any(|(job, _)| *job == NEW));
    let code = code("a reason");
    let documents = Kind::Documents(1);
    let site = Kind::Site(1);
    for kind in [&code, &documents, &site] {
        assert!(refusals(kind, &results_for(kind, Some((NEW, "success")), "")).is_empty());
        assert_eq!(
            refusals(kind, &results_for(kind, Some((NEW, "failure")), "")),
            [format!("job `{NEW}`: failure")]
        );
        assert_eq!(
            refusals(kind, &results_for(kind, Some((NEW, "success")), "fuzz")),
            ["job `fuzz` has no result"],
            "{kind:?}: `fuzz` renamed"
        );
    }
    assert!(
        refusals(
            &documents,
            &results_for(&documents, Some((NEW, "skipped")), "")
        )
        .is_empty()
    );
    for kind in [&code, &site] {
        assert_eq!(
            refusals(kind, &results_for(kind, Some((NEW, "skipped")), "")),
            [format!("job `{NEW}`: skipped")]
        );
    }
}

/// TASKS item 358, owed since its landing (the Founder session, owner item 440): `changes` that
/// failed, or was cancelled, is refused on the two short kinds as on code. It is the job every
/// kind runs (`Runs::Always`), and these cases pin that.
#[test]
fn changes_that_failed_or_was_cancelled_is_refused_on_the_short_kinds() {
    for kind in [Kind::Documents(1), Kind::Site(1)] {
        for result in ["failure", "cancelled"] {
            assert_eq!(
                refused(&kind, &skipped_for(&kind, &[("changes", result)])),
                [format!("job `changes`: {result}")],
                "{kind:?}"
            );
        }
    }
}

/// The line `merge-rule` writes of a change's kind counts its files in words that agree: "1
/// file", and "N files" for more. Runs of K1 and of pull request 467 wrote "1 files".
#[test]
fn the_kind_line_counts_its_files_in_words_that_agree() {
    assert_eq!(
        kind_line(&Kind::Documents(1)),
        "xtask: merge-rule: documents only: 1 file, each item 430's"
    );
    assert_eq!(
        kind_line(&Kind::Documents(9)),
        "xtask: merge-rule: documents only: 9 files, each item 430's"
    );
    assert_eq!(
        kind_line(&Kind::Site(1)),
        format!("xtask: merge-rule: the public index's files only: 1 file, each under {SITE}")
    );
    assert_eq!(
        kind_line(&Kind::Site(2)),
        format!("xtask: merge-rule: the public index's files only: 2 files, each under {SITE}")
    );
    assert_eq!(
        kind_line(&code("no file changed")),
        "xtask: merge-rule: code: no file changed"
    );
}

/// TASKS item 358: the public index's files alone pass with `changes` and `site`, every other job
/// skipped; `site` must have succeeded, and no job that failed passes.
#[test]
fn the_public_index_passes_with_site_alone() {
    let site = Kind::Site(1);
    assert!(refused(&site, &skipped_for(&site, &[])).is_empty());
    // `check` and the code jobs that ran and passed are no harm.
    assert!(refused(&site, &[]).is_empty());
    for (job, result) in [
        (SITE_JOB, "skipped"),
        (SITE_JOB, "failure"),
        (SITE_JOB, "cancelled"),
        ("changes", "skipped"),
        ("check", "failure"),
        ("kani", "failure"),
        ("kani", "cancelled"),
    ] {
        assert_eq!(
            refused(&site, &skipped_for(&site, &[(job, result)])),
            [format!("job `{job}`: {result}")]
        );
    }
    // The site's results are not a pass for documents, which need `check`, nor for code.
    assert_eq!(
        refused(&Kind::Documents(1), &skipped_for(&site, &[])),
        ["job `check`: skipped"]
    );
    assert_eq!(
        refused(&code("a reason"), &skipped_for(&site, &[])).len(),
        code_alone() + 1
    );
}

/// `site` may be skipped on any other kind, and passes there if it ran and succeeded: on the pull
/// request that adds it, it runs on code (SITE_CONDITION). A failure is refused on every kind.
#[test]
fn site_is_skipped_on_any_other_kind_and_never_fails() {
    for kind in [code("a reason"), Kind::Documents(1)] {
        assert!(refused(&kind, &skipped_for(&kind, &[(SITE_JOB, "skipped")])).is_empty());
        assert!(refused(&kind, &skipped_for(&kind, &[(SITE_JOB, "success")])).is_empty());
        assert_eq!(
            refused(&kind, &skipped_for(&kind, &[(SITE_JOB, "failure")])),
            [format!("job `{SITE_JOB}`: failure")]
        );
    }
}

#[test]
fn the_command_takes_four_values() {
    for arguments in [
        &["kind"][..],
        &["kind", PULL_REQUEST, MAIN, BASE],
        &["judge", PULL_REQUEST, MAIN, BASE, HEAD],
        &["kind", PULL_REQUEST, MAIN, BASE, HEAD, "more"],
    ] {
        assert!(run(arguments).unwrap_err().starts_with("merge-rule: give"));
    }
}

// ------------------------------------------------------------------ the workflow

fn ci() -> String {
    fs::read_to_string(repo_root().join(CI)).unwrap()
}

/// What is wrong with `ci.yml` once each `from`, found once, is `to`.
fn edited(edits: &[(&str, &str)]) -> Vec<String> {
    let mut text = ci();
    for (from, to) in edits {
        assert_eq!(text.matches(from).count(), 1, "{from:?}");
        text = text.replace(from, to);
    }
    workflow_problems(&text, &[])
}

/// The one problem that holds `what`.
fn only(problems: &[String], what: &str) {
    assert!(
        problems.len() == 1 && problems[0].contains(what),
        "not {what:?} alone: {problems:#?}"
    );
}

const NEW_JOB: &str = "\n  deny:\n    name: cargo-deny\n    needs: changes\n    if: ${{ needs.changes.outputs.documents != 'true' }}\n    runs-on: ubuntu-24.04\n    steps:\n      - run: true\n";
const CHECK_JOB: &str = "\n  check:\n    name: cargo xtask check\n";

#[test]
fn ci_is_as_the_list_says() {
    assert_eq!(workflow_problems(&ci(), &[]), Vec::<String>::new());
    assert_eq!(gate(), Ok(()));
}

#[test]
fn a_new_job_must_be_listed_even_if_the_last_job_needs_it() {
    let before_check = format!("{NEW_JOB}{CHECK_JOB}");
    only(
        &edited(&[
            (CHECK_JOB, &before_check),
            ("      - aml-oracle\n", "      - aml-oracle\n      - deny\n"),
        ]),
        "job `deny` is not in JOBS",
    );
    // A listed job that is gone.
    let text = ci();
    let from = text.find("\n  coverage:\n").unwrap();
    let to = from + 1 + text[from + 1..].find("\n  supply-chain:\n").unwrap();
    let without = format!("{}{}", &text[..from], &text[to..]);
    only(&workflow_problems(&without, &[]), "no job `coverage`");
}

#[test]
fn a_job_written_another_way_is_refused_and_not_passed_over() {
    let mut cases: Vec<(&str, String)> = [
        ("a quoted name", "\n  \"deny\":\n    name: x\n"),
        ("a job in braces", "\n  deny: {runs-on: ubuntu-24.04}\n"),
        ("a merge key", "\n  <<: *more\n"),
        ("an anchor", "\n  deny: &deny\n    name: x\n"),
        ("a complex key", "\n  ? deny\n  : {}\n"),
        ("one space", "\n deny:\n    name: x\n"),
        ("three spaces", "\n   deny:\n    name: x\n"),
        ("a tab", "\n\tdeny:\n"),
        ("a job twice", "\n  fuzz:\n    name: x\n"),
        ("a key twice", "\n  deny:\n    if: a\n    if: b\n"),
        ("a second section", "\njobs:\n  deny:\n    name: x\n"),
        ("a quoted section", "\n\"jobs\":\n  deny:\n    name: x\n"),
        ("a merged key", "\n  deny:\n    <<: *more\n"),
    ]
    .map(|(what, job)| (what, format!("{job}{CHECK_JOB}")))
    .into();
    cases.push(("jobs in braces", String::new()));
    for (what, job) in cases {
        let problems = if job.is_empty() {
            edited(&[("\njobs:\n", "\njobs: {}\n")])
        } else {
            edited(&[(CHECK_JOB, &job)])
        };
        assert!(
            problems.len() == 1 && problems[0].contains("cannot be read plainly"),
            "{what}: {problems:#?}"
        );
    }
}

#[test]
fn the_last_job_needs_every_other_one() {
    only(
        &edited(&[("      - kani\n", "")]),
        "must need `kani` once, and does 0 times",
    );
    only(
        &edited(&[("      - kani\n", "      - kani\n      - kani\n")]),
        "must need `kani` once, and does 2 times",
    );
}

#[test]
fn the_last_job_always_runs_and_obeys_its_steps() {
    for condition in ["${{ !cancelled() }}", "${{ success() }}", "always()"] {
        only(
            &edited(&[(
                "    if: ${{ always() }}\n",
                &format!("    if: {condition}\n"),
            )]),
            "must have the condition `${{ always() }}`",
        );
    }
    only(
        &edited(&[("    if: ${{ always() }}\n", "")]),
        "must have the condition `${{ always() }}`",
    );
    let step = "      - name: Every job's result, judged\n";
    for key in ["if: false", "continue-on-error: true"] {
        only(
            &edited(&[(step, &format!("{step}        {key}\n"))]),
            &format!("must run and obey every step, and has `{key}`"),
        );
    }
    let judge = "        run: bash .github/ci/merge-rule.sh verdict\n";
    only(
        &edited(&[(
            judge,
            "        run: bash .github/ci/merge-rule.sh verdict || true\n",
        )]),
        "must hold `run: bash .github/ci/merge-rule.sh verdict` once, and does 0 times",
    );
}

#[test]
fn a_job_is_skipped_for_the_short_kinds_only() {
    let name = "    name: VNBF's two parsers compared (vnbf-nversion --full)\n    needs: changes\n";
    let condition = format!("    if: {}\n", CONDITIONS[0]);
    let held = format!("{name}{condition}");
    only(
        &edited(&[(&held, &name.replace("    needs: changes\n", &condition))]),
        "job `vnbf-nversion` does not need `changes`",
    );
    for other in [
        "",
        "    if: false\n",
        "    if: ${{ needs.changes.outputs.documents == 'false' && github.actor != 'x' }}\n",
        // The condition before TASKS item 358: the job would run on the public index's files.
        "    if: ${{ needs.changes.outputs.documents != 'true' }}\n",
    ] {
        only(
            &edited(&[(&held, &format!("{name}{other}"))]),
            "job `vnbf-nversion` must have one of these conditions, as a job that runs on code alone",
        );
    }
}

/// `check` waits for `changes`, and is skipped for the public index's files alone; `changes` runs
/// on every change and waits for nothing.
#[test]
fn check_is_skipped_for_the_public_index_alone() {
    let held = format!("{CHECK_JOB}    needs: changes\n    if: {CHECK_CONDITION}\n");
    only(
        &edited(&[(&held, &format!("{CHECK_JOB}    if: {CHECK_CONDITION}\n"))]),
        "job `check` does not need `changes`",
    );
    for other in [
        String::new(),
        "    if: ${{ needs.changes.outputs.site == 'false' }}\n".to_string(),
        format!("    if: {}\n", CONDITIONS[0]),
    ] {
        only(
            &edited(&[(&held, &format!("{CHECK_JOB}    needs: changes\n{other}"))]),
            "job `check` must have one of these conditions, as a job that runs on every change but the public index's files alone",
        );
    }
    let changes = "    name: documents or code\n";
    only(
        &edited(&[(changes, &format!("{changes}    needs: check\n"))]),
        "job `changes` runs on every change",
    );
}

/// The `site` job: its condition, and the steps SITE_STEPS lists, one each, in order, with nothing
/// added, dropped or made to pass when it fails.
#[test]
fn the_site_job_runs_its_list_in_order() {
    let text = ci();
    let whole = {
        let from = text.find(&format!("\n  {SITE_JOB}:\n")).unwrap();
        let to = from + 1 + text[from + 1..].find("\n  # Decision item 275").unwrap();
        text[from..to].to_string()
    };
    assert_eq!(text.matches(&whole).count(), 1);
    // What is wrong with `ci.yml` once each `from`, found once in the `site` job, is `to`.
    let site_edited = |edits: &[(&str, &str)]| {
        let mut job = whole.clone();
        for (from, to) in edits {
            assert_eq!(job.matches(from).count(), 1, "{from:?}");
            job = job.replace(from, to);
        }
        workflow_problems(&text.replace(&whole, &job), &[])
    };
    // The condition as the plan first wrote it is refused, with its reason in SITE_CONDITION.
    for other in [
        "${{ needs.changes.outputs.site == 'true' }}",
        "${{ always() }}",
        CHECK_CONDITION,
    ] {
        only(
            &site_edited(&[(
                &format!("    if: {SITE_CONDITION}\n"),
                &format!("    if: {other}\n"),
            )]),
            "job `site` must have one of these conditions, as a job that runs on the public index's files alone",
        );
    }
    let step = |run: &str| {
        let line = format!("        run: {run}\n");
        let at = whole.find(&line).unwrap();
        let start = whole[..at].rfind("      - name:").unwrap();
        whole[start..at + line.len()].to_string()
    };
    let steps = "job `site` must run these, one step each, in order, and nothing else";
    for run in SITE_STEPS
        .iter()
        .chain([&SITE_BEFORE, &SITE_AFTER])
        .copied()
    {
        // A step dropped.
        only(&site_edited(&[(&step(run), "")]), steps);
        // The same step written over lines that GitHub runs as one script.
        only(
            &site_edited(&[(
                &format!("        run: {run}\n"),
                &format!("        run: |\n          {run}\n"),
            )]),
            steps,
        );
    }
    // Two steps swapped, and one added.
    let (document, vet) = (step(SITE_STEPS[1]), step(SITE_STEPS[2]));
    only(
        &site_edited(&[(&format!("{document}{vet}"), &format!("{vet}{document}"))]),
        steps,
    );
    only(
        &site_edited(&[(&vet, &format!("{vet}      - run: true\n"))]),
        steps,
    );
    // A step that may not run, or may fail and pass.
    for key in ["if: false", "continue-on-error: true"] {
        only(
            &site_edited(&[(&vet, &format!("{vet}        {key}\n"))]),
            &format!("job `site` must run and obey every step, and has `{key}`"),
        );
    }
    // A second action, and the history the document gate reads.
    only(
        &site_edited(&[(&vet, &format!("{vet}      - uses: ./.github/actions/x\n"))]),
        "job `site` must use one action, the checkout",
    );
    only(
        &site_edited(&[("          fetch-depth: 0\n", "")]),
        "job `site` must hold `fetch-depth: 0` once, and does 0 times",
    );
    // The job gone, `changes` without its answer, and the last job without `site`.
    only(
        &workflow_problems(&text.replace(&whole, "\n"), &[]),
        "no job `site`, which JOBS lists",
    );
    only(
        &edited(&[("      site: ${{ steps.kind.outputs.site }}\n", "")]),
        "job `changes` must hold `site: ${{ steps.kind.outputs.site }}` once, and does 0 times",
    );
    only(
        &edited(&[("      - check\n      - site\n", "      - check\n")]),
        "must need `site` once, and does 0 times",
    );
}

/// The product-name gate in `site` is given the set `check` gives it, each gate the plan found
/// reading the folder stands in the list, and the change's own tests stand behind them all.
#[test]
fn the_site_job_s_gates_are_check_s() {
    assert!(SITE_STEPS[0].ends_with(&format!(" --formats {}", crate::product_name::SET_FILE)));
    let gates = SITE_STEPS
        .iter()
        .take_while(|step| step.starts_with("cargo --locked xtask "));
    assert_eq!(gates.count(), SITE_STEPS.len() - 1);
    for gate in [
        "product-name-gate",
        "document-gate",
        "vet-gate",
        "merge-rule-gate",
    ] {
        assert_eq!(
            SITE_STEPS
                .iter()
                .filter(|step| step.starts_with(&format!("cargo --locked xtask {gate}")))
                .count(),
            1,
            "{gate}"
        );
    }
}

#[test]
fn no_job_may_fail_and_count_as_passed() {
    only(
        &edited(&[(
            CHECK_JOB,
            &format!("{CHECK_JOB}    continue-on-error: true\n"),
        )]),
        "job `check` has a `continue-on-error` of its own",
    );
}

#[test]
fn the_check_s_name_is_shown_once() {
    let shown = "    name: merge rule\n";
    assert_eq!(edited(&[(shown, "    name: the merge rule\n")]).len(), 2);
    only(
        &edited(&[(
            "    name: coverage of the host tests\n",
            "    name: \"Merge Rule\"\n",
        )]),
        "2 names `merge rule`, not one",
    );
    let other = "jobs:\n  pass:\n    name: 'merge rule'\n".to_string();
    only(
        &workflow_problems(&ci(), &[(".github/workflows/other.yml".to_string(), other)]),
        ".github/workflows/other.yml: a name `merge rule`",
    );
}

#[test]
fn a_document_compiled_in_is_found() {
    let source = r##"
        //! include_str!("../in-a-comment.md")
        #![doc = include_str!("../README.md")]
        const A: &[u8] = include_bytes!(concat!(env!("X"), "/a.md"));
        const B: &str = include_str!("vectors.txt");
        const C: &str = "a string that says include_str!(\"c.md\")";
        #[path = "module.md"]
        mod module;
        include!(r"generated.md");
        const D: &str = include_str!("../../assets/badges/requirements-done.svg");
        fn e(path: &str) -> bool { path == "e.md" }
    "##;
    assert_eq!(
        documents_compiled_in(source),
        [
            (3, "../README.md"),
            (4, "/a.md"),
            (7, "module.md"),
            (9, "generated.md"),
            (10, "../../assets/badges/requirements-done.svg"),
        ]
        .map(|(line, document)| (line, document.to_string()))
    );
}

// ------------------------------------------------------------------ Verus's job (TASKS item 149)

/// What `verus` says of a pull request that changes these files.
fn verus_for(files: &[(&str, &str, &str)]) -> bool {
    verus(PULL, &|arguments| match arguments.first() {
        Some(&"merge-base") => Some(format!("{BASE}\n").into_bytes()),
        Some(&"diff-tree") => Some(raw(files)),
        _ => panic!("git {arguments:?}"),
    })
}

#[test]
fn verus_runs_only_when_a_file_its_proofs_rest_on_changed() {
    const PLAIN: &str = "100644 100644";
    for path in [
        "tests/verus/frames/frames.rs",
        "tests/verus/check.py",
        "framekernel/frame/src/frames.rs",
        ".github/ci/install-verus.sh",
        ".github/ci/verus.sh",
        ".github/workflows/ci.yml",
    ] {
        assert!(verus_for(&[(PLAIN, "M", path)]), "{path}");
        // Beside another file, and added.
        assert!(
            verus_for(&[(PLAIN, "M", "docs/STATUS.md"), ("000000 100644", "A", path)]),
            "{path}"
        );
    }
    for path in [
        "framekernel/frame/src/frames/proofs.rs",
        "framekernel/frame/src/frames.rs.bk",
        "tests/verus",
        "tests/verusx/a.rs",
        "docs/engineering/TASKS.md",
        "developer-tools/public-index/index.html",
        ".github/ci/verus.sh.old",
    ] {
        assert!(!verus_for(&[(PLAIN, "M", path)]), "{path}");
    }
    // Nothing changed is no file of the proofs'.
    assert!(!verus_for(&[]));
}

/// TASKS item 382: the handle table's copy rests on the real `handles.rs`, on `nospec::index`,
/// which it stubs, and on the ABI's `Handle` and `Error`, which it stubs too; a change to any of
/// them runs the proofs. Kani's proofs of the table and the drift tests are not among them:
/// neither changes what Verus proves.
#[test]
fn verus_runs_when_the_handle_tables_real_code_changed() {
    const PLAIN: &str = "100644 100644";
    for path in [
        "framekernel/src/handles.rs",
        "framekernel/frame/src/nospec.rs",
        "runtime/abi/src/lib.rs",
    ] {
        assert!(verus_for(&[(PLAIN, "M", path)]), "{path}");
        // Beside another file, and added.
        assert!(
            verus_for(&[(PLAIN, "M", "docs/STATUS.md"), ("000000 100644", "A", path)]),
            "{path}"
        );
    }
    for path in [
        "framekernel/src/handles/proofs.rs",
        "framekernel/src/verus_drift/handles.rs",
        "framekernel/src/handles.rs.bk",
        "framekernel/frame/src/nospec/x.rs",
        "runtime/abi/src/lib.rs.orig",
        "runtime/abi/src/lib.rs/x",
    ] {
        assert!(!verus_for(&[(PLAIN, "M", path)]), "{path}");
    }
}

/// A change that cannot be listed runs the proofs.
#[test]
fn verus_runs_when_the_change_cannot_be_listed() {
    assert!(verus(PULL, &|_| None));
    assert!(verus(PULL, &|arguments| match arguments.first() {
        Some(&"merge-base") => Some(format!("{BASE}\n").into_bytes()),
        Some(&"diff-tree") => Some(b":100644 100644 cut short".to_vec()),
        _ => panic!("git {arguments:?}"),
    }));
    let elsewhere = Change {
        into: "elsewhere",
        ..PULL
    };
    assert!(verus(elsewhere, &|arguments| panic!("git {arguments:?}")));
}

/// The Founder session's ruling of 2026-12-17: Verus's job may be skipped only when no file of its
/// changed, a skip when one did is refused, and a failure is refused on every kind.
#[test]
fn verus_may_be_skipped_only_when_no_file_of_its_changed() {
    let skip_refused =
        format!("job `{VERUS_JOB}`: skipped, though a file its proofs rest on changed");
    for kind in [code("a reason"), Kind::Documents(1), Kind::Site(1)] {
        let skipped = results(&needs(&skipped_for(&kind, &[]))).unwrap();
        let ran = results(&needs(&skipped_for(&kind, &[(VERUS_JOB, "success")]))).unwrap();
        let failed = results(&needs(&skipped_for(&kind, &[(VERUS_JOB, "failure")]))).unwrap();
        assert!(refusals(&kind, &skipped).is_empty(), "{kind:?}");
        assert!(verus_refusals(false, &skipped).is_empty());
        assert_eq!(
            verus_refusals(true, &skipped),
            std::slice::from_ref(&skip_refused)
        );
        for changed in [false, true] {
            assert!(refusals(&kind, &ran).is_empty(), "{kind:?}");
            assert!(verus_refusals(changed, &ran).is_empty());
            assert_eq!(
                refusals(&kind, &failed),
                [format!("job `{VERUS_JOB}`: failure")]
            );
        }
    }
}

/// Verus's job holds its condition and is needed by the last job, and `changes` answers `verus`.
#[test]
fn verus_s_job_is_held_to_its_condition() {
    for other in [
        CONDITIONS[0],
        SITE_CONDITION,
        "${{ needs.changes.outputs.verus == 'true' }}",
    ] {
        only(
            &edited(&[(
                &format!("    if: {VERUS_CONDITION}\n"),
                &format!("    if: {other}\n"),
            )]),
            "job `verus` must have one of these conditions, as a job that runs on a change of the files Verus's proofs rest on",
        );
    }
    only(
        &edited(&[("      verus: ${{ steps.kind.outputs.verus }}\n", "")]),
        "job `changes` must hold `verus: ${{ steps.kind.outputs.verus }}` once, and does 0 times",
    );
    only(
        &edited(&[(
            "      - aml-oracle\n      - verus\n",
            "      - aml-oracle\n",
        )]),
        "must need `verus` once, and does 0 times",
    );
}

// ------------------------------------------------------------------ what ran

/// A repository that holds today's files the judge looks at, in the commit `tip`.
struct Ran {
    repository: Repository,
    tip: String,
}

impl Ran {
    fn new(name: &str) -> Self {
        let repository = Repository::new(name);
        let root = repo_root();
        let mut files = tree::from_folder(&root).unwrap();
        files.extend(fixed::from_folder(&root).unwrap());
        for file in files {
            let text = String::from_utf8(file.holds.unwrap()).unwrap();
            repository.write(&file.path, &text);
        }
        repository.write("Cargo.toml", "[workspace]\n");
        let tip = repository.commit();
        Self { repository, tip }
    }

    /// The last commit of a pull request that makes `change`, and GitHub's merge of it.
    fn pull(&self, change: impl FnOnce(&Repository)) -> (String, String) {
        self.repository.git(&[
            "switch",
            "--quiet",
            "--discard-changes",
            "--detach",
            &self.tip,
        ]);
        change(&self.repository);
        let head = self.repository.commit();
        let merged = self.merge(&self.tip, &head);
        // The judge reads the commit, whatever a step left in the folder.
        self.repository.write(CI, "not read\n");
        (head, merged)
    }

    /// A commit that holds `second`'s files and has these two parents, in this order.
    fn merge(&self, first: &str, second: &str) -> String {
        let files = format!("{second}^{{tree}}");
        self.repository.git(&[
            "commit-tree",
            "-p",
            first,
            "-p",
            second,
            "-m",
            "a merge",
            &files,
        ])
    }

    fn look(
        &self,
        event: &str,
        base: &str,
        head: &str,
        checked: Option<&str>,
    ) -> Result<ran::Seen> {
        let change = Change {
            event,
            into: MAIN,
            base,
            head,
        };
        let root = &self.repository.0;
        ran::look(change, checked, &|arguments| {
            documents::git(root, arguments)
        })
    }

    /// What the judge sees in a pull request that writes `text` to `path`.
    fn with(&self, path: &str, text: &str) -> ran::Seen {
        let (head, merged) = self.pull(|repository| repository.write(path, text));
        self.look(PULL_REQUEST, &self.tip, &head, Some(&merged))
            .unwrap()
    }
}

/// The judge refuses a change of what decides, though every job's result is `success`; it leaves
/// the rest to the gate; and it names each file that a reader has to look at.
#[test]
fn the_judge_looks_at_the_files_of_the_commit_that_ran() {
    let ran = Ran::new("ran");
    let seen = ran.with("docs/a.md", "# A\n");
    assert_eq!(seen.problems, Vec::<String>::new());
    assert_eq!(seen.touched, Ok(Vec::new()));
    let github = tree::from_folder(&repo_root()).unwrap().len();
    assert!(seen.files.1 == github && seen.files.0 > github, "{seen:?}");

    let command = "      - run: cargo --locked xtask check\n";
    let skipped = forms::replaced(&ci(), command, &format!("{command}        if: false\n"));
    let other = "      - run: cargo --locked xtask vnbf-nversion --full\n";
    let another_job = forms::replaced(&ci(), other, "      - run: true\n");
    let read = |path: &str| fs::read_to_string(repo_root().join(path)).unwrap();
    let more = |path: &str| format!("{}\n# more\n", read(path));
    let not_known = "isn't the file that the merge rule knows";
    let obeyed = "is a file that cargo, rustup or git would obey";
    for (path, text, problem) in [
        (CI, skipped, "job `check` isn't the text"),
        (CI, another_job, ""),
        (".github/ci/verus.sh", more(".github/ci/verus.sh"), ""),
        (
            ".github/ci/install-rust.sh",
            more(".github/ci/install-rust.sh"),
            not_known,
        ),
        (".cargo/config.toml", more(".cargo/config.toml"), not_known),
        (".cargo/userspace.toml", more(".cargo/userspace.toml"), ""),
        (
            "rust-toolchain.toml",
            more("rust-toolchain.toml"),
            not_known,
        ),
        ("rust-toolchain", "1.100.1\n".to_string(), obeyed),
        ("docs/.cargo/config.toml", "\n".to_string(), obeyed),
        ("docs/.gitattributes", "* text\n".to_string(), obeyed),
        ("Cargo.toml", "[workspace]\nmembers = []\n".to_string(), ""),
        (
            "developer-tools/xtask/Cargo.toml",
            "[package]\n".to_string(),
            "",
        ),
        (
            ".github/workflows/x.yml",
            "on: push\npermissions: {}\njobs:\n  x:\n    runs-on: x\n".to_string(),
            "isn't one of the workflow files",
        ),
        (".github/x", "a\tb\n".to_string(), "isn't plain text"),
    ] {
        let seen = ran.with(path, &text);
        if problem.is_empty() {
            assert_eq!(seen.problems, Vec::<String>::new(), "{path}");
        } else {
            only(&seen.problems, problem);
        }
        assert_eq!(seen.touched, Ok(vec![path.to_string()]));
        let lines = ran::lines(&seen);
        assert!(
            lines.len() == 2 && lines[1].contains(&format!("touches \"{path}\"")),
            "{lines:?}"
        );
    }
}

/// A file that is gone, a link in a script's place, a submodule, and a push that has nothing to
/// compare with.
#[cfg(unix)]
#[test]
fn the_judge_sees_what_is_gone_and_what_is_a_link() {
    let ran = Ran::new("ran-kinds");
    let (head, merged) = ran.pull(|repository| {
        fs::remove_file(repository.0.join("rust-toolchain.toml")).unwrap();
        let script = repository.0.join(".github/ci/verus.sh");
        fs::remove_file(&script).unwrap();
        std::os::unix::fs::symlink("../../x", script).unwrap();
        // A submodule that nobody fetched: an entry in the index, and an empty folder.
        fs::create_dir(repository.0.join(".github/x")).unwrap();
        let entry = format!("160000,{},.github/x", ran.tip);
        repository.git(&["update-index", "--add", "--cacheinfo", &entry]);
    });
    let seen = ran
        .look(PULL_REQUEST, &ran.tip, &head, Some(&merged))
        .unwrap();
    assert_eq!(
        seen.problems,
        [
            ".github/ci/verus.sh isn't an ordinary file: it is a link",
            ".github/x isn't an ordinary file: it is a submodule",
            "rust-toolchain.toml is not there",
        ]
    );
    let touched = [".github/ci/verus.sh", ".github/x", "rust-toolchain.toml"];
    assert_eq!(seen.touched, Ok(touched.map(str::to_string).to_vec()));
    let pushed = ran.look(PUSH, "", &head, Some(&head)).unwrap();
    assert_eq!(pushed.problems, seen.problems);
    let lines = ran::lines(&pushed);
    assert!(
        lines[1].contains("cannot be said: the workflow named no commit"),
        "{lines:?}"
    );
}

/// `CHECKED` is the change's own commit, or the judge looks at nothing and refuses.
#[test]
fn the_judge_looks_at_the_change_s_own_commit_alone() {
    let ran = Ran::new("ran-checked");
    let (head, merged) = ran.pull(|repository| repository.write("a", "a\n"));
    let tip = ran.tip.as_str();
    assert!(ran.look(PULL_REQUEST, tip, &head, Some(&merged)).is_ok());
    assert!(ran.look(PUSH, tip, &head, Some(&head)).is_ok());
    let turned = ran.merge(&head, tip);
    let again = ran.merge(&merged, &head);
    let name = "is not a commit's full name";
    let cases: &[(&str, &str, Option<&str>, &str)] = &[
        (PULL_REQUEST, tip, None, "CHECKED is not set"),
        (PULL_REQUEST, tip, Some(""), name),
        (PULL_REQUEST, tip, Some("HEAD"), name),
        (PULL_REQUEST, tip, Some(OTHER), "git finds no commit"),
        (PULL_REQUEST, tip, Some(tip), "doesn't merge"),
        (PULL_REQUEST, tip, Some(&head), "doesn't merge"),
        (PULL_REQUEST, tip, Some(&turned), "doesn't merge"),
        (PULL_REQUEST, tip, Some(&again), "doesn't merge"),
        (PULL_REQUEST, "", Some(&merged), "doesn't merge"),
        (PUSH, tip, None, "CHECKED is not set"),
        (PUSH, tip, Some(&merged), "is not the push's last commit"),
        ("workflow_dispatch", tip, Some(&head), "nothing is known"),
    ];
    for (event, base, checked, why) in cases {
        let refused = ran.look(event, base, &head, *checked).unwrap_err();
        assert!(
            refused.starts_with("CHECKED") && refused.contains(why),
            "{event} {checked:?}: {refused}"
        );
    }
}
