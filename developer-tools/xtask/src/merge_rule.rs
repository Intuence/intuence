//! The merge rule: the one check for `main`'s branch protection to require (owner items 430 and
//! 439, part 3(c); TASKS item 229). CI's first job, `changes`, asks [`kind`] whether a change is
//! documents only, and then every job but `check` is skipped, or the public index's files only
//! (TASKS item 358), and then every job but `site` is skipped. Its last job, `merge-rule`, asks
//! again and judges every job's result ([`refusals`]): for code, only `success` passes.
//!
//! - **The last job never skips itself.** GitHub counts a required job that was skipped as
//!   passed, and skips a job when one it needs fails ("Troubleshooting required status checks",
//!   read 2026-12-03). So it runs under `always()`, and judges what the others did.
//! - **What cannot be shown to be documents only, or the public index's files only, is code.** A
//!   change that holds both is code.
//! - **The public index's files alone** ([`SITE`]) run `site` in `check`'s place: the folder's
//!   own tests and the gates that read the folder or decide the run, [`SITE_STEPS`]. That list is
//!   the gates' own account of what reads the folder. A gate added later that reads it must be
//!   added to the list by hand: nothing here can see that it reads the folder.
//! - **Verus's job** ([`VERUS_JOB`]; TASKS item 149, the Founder session's ruling of 2026-12-17
//!   under owner item 440) runs only when a file its proofs rest on changed ([`VERUS_PATHS`]),
//!   whatever the kind: `changes` answers `verus`. It may be skipped only when none did; a skip when
//!   one did is refused ([`verus_refusals`]). What it cannot be told apart from a skipped change of
//!   those files is a change it cannot list, so then it must run.
//! - **On a pull request the judge is built from the tip of the branch merged into**
//!   (`.github/ci/merge-rule.sh`), so a change to this file judges the next pull request, not its
//!   own.
//! - **The judge asks for a result from every job it lists** ([`JOBS`]; TASKS item 314). So a pull
//!   request that drops a job, from `ci.yml` or from the last job's `needs`, is refused by the
//!   tip's list, whatever its own list says. A job that is to go stands in the tip's [`LEAVING`]
//!   first, as the last item below says. A job the tip's list does not hold, as a pull request
//!   that adds one has, is judged by its result alone.
//! - **The judge looks at what ran, too** ([`ran`]; TASKS item 437): at the change's own files under
//!   `.github/`, at the four jobs whose result decides, whole ([`held`]), and at what says what
//!   `cargo xtask` is ([`fixed`]). So a change that switches off `check`, and with it every gate, is
//!   refused by a judge that isn't its own. For the same reason a change of one of these takes two
//!   pull requests: the first adds the next text or SHA-256 to the judge's list, and the second
//!   changes the file and takes the old one away.
//! - **What no mechanism here stops:** GitHub runs a pull request's own workflow file, scripts and
//!   gates (TASKS item 229). So a change of one of them can judge itself, and a job's log is then
//!   its own too. Whoever merges looks at `check` as well as at `merge rule`, and asks git, and not
//!   a log, which of the files that [`ran`] names the change touches, and whether it touches the
//!   merge rule's own code. The session that asks for a merge reads each of them line by line, and
//!   says so.
//! - **A job removed or renamed on purpose** (TASKS items 314 and 457; the Founder session's
//!   rulings of 2026-12-11 and 2026-12-25, under owner item 440). The judge cannot see a change to
//!   the list of jobs until it lands, and `main` takes no pull request whose merge rule is red
//!   (decision item 591). So it takes two, the rule first:
//!   1. The first puts the job into [`LEAVING`], and changes nothing of what runs. From then on the
//!      judge passes a change that has no result for this one job, and the gate a `ci.yml` without
//!      it. While the job is there, it still has to succeed, and the last job still has to need it.
//!   2. The second takes the job out of `ci.yml`, [`JOBS`] and [`LEAVING`]. A renamed job runs
//!      under its new name in the same run, and is judged by its result.
//!   3. The description and the TASKS entry of both name the job, with the reason, before CI runs.
//!      They say what covers its checks from then on, or that nothing does and why; that last needs
//!      the Founder session's word in so many words, beyond the merge word.
//!   4. The merge word for the second quotes the judge's line that says that the job has no result.
//!   5. The run of the push to `main` that follows is green, the merge rule included, under the
//!      new list. If it is not, it goes to the Founder session before anything else lands.
//!
//! [`gate`], part of `check`, holds `ci.yml` to [`JOBS`], so a job added under a new name fails
//! until it is listed here, and holds the `site` job to [`SITE_STEPS`], in order, so a step
//! dropped fails. It reads the workflow's lines and not its YAML, and refuses a line
//! where a job's name stands that it cannot read plainly. It also refuses a Rust file that
//! compiles a document in, since no job but `check` would then see the change. What it cannot
//! see: a document a job opens while it runs.
//!
//! It holds the files under `.github/` too ([`files_problems`]; TASKS item 437): their names, their
//! kinds and their bytes, the workflow files' plain YAML ([`plain`]), the actions and checkouts in
//! them ([`tree`]), what they may do and the four jobs that decide ([`held`]), what each other job
//! of `ci.yml` holds, step by step ([`shapes`]), and the scripts under `.github/ci/` ([`fixed`]).
//! The comparisons with a Mac stand in other files, and no merge waits for them; it holds their
//! text, and that of the jobs whose numbers they compare ([`macs`]; TASKS item 457).

use std::path::Path;

use crate::json::Json;
use crate::lex;
use crate::progress::BADGE;
use crate::{Result, collect_files, documents, repo_root};

#[cfg(test)]
mod boots;
mod fixed;
#[cfg(test)]
mod forms;
mod held;
mod macs;
mod plain;
mod ran;
mod shapes;
mod tree;

/// The branch item 430 speaks of.
const MAIN: &str = "main";

/// GitHub's names of the two events the workflow runs on.
const PULL_REQUEST: &str = "pull_request";
const PUSH: &str = "push";

// ------------------------------------------------------------------ documents or code

/// What a change holds.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// Documents only: this many files, each of them one item 430 names.
    Documents(usize),
    /// The public index's files only (TASKS item 358): this many files, each under [`SITE`].
    Site(usize),
    /// Code, or nothing that can be shown to be one of the two above, and why.
    Code(String),
}

/// A change, as the workflow names it.
#[derive(Debug, Clone, Copy)]
struct Change<'a> {
    /// GitHub's name of the event.
    event: &'a str,
    /// The branch the change goes to.
    into: &'a str,
    /// A pull request's: the tip of that branch. A push's: the last commit of `main` whose run
    /// passed. Empty if the workflow could not say.
    base: &'a str,
    /// The change's last commit.
    head: &'a str,
}

/// `git` with these arguments: its output, if it ran and succeeded.
type Git<'a> = &'a dyn Fn(&[&str]) -> Option<Vec<u8>>;

/// Whether `change` is documents only, the public index's files only, or code.
fn kind(change: Change<'_>, git: Git<'_>) -> Kind {
    short_kind(change, git).unwrap_or_else(Kind::Code)
}

/// The kind of `change`, if it is documents only or the public index's files only; or why that
/// cannot be said.
fn short_kind(change: Change<'_>, git: Git<'_>) -> Result<Kind> {
    files_kind(&changed_files(change, git)?)
}

/// Whether `change` holds a file Verus's proofs rest on ([`VERUS_PATHS`]). A change that cannot
/// be listed is taken to hold one, so that the proofs run.
fn verus(change: Change<'_>, git: Git<'_>) -> bool {
    changed_files(change, git)
        .and_then(|raw| holds_verus_path(&raw))
        .unwrap_or(true)
}

/// The files `change` changed since its merge base, `git diff-tree --raw -z`'s output; or why
/// they cannot be listed.
fn changed_files(change: Change<'_>, git: Git<'_>) -> Result<Vec<u8>> {
    let Change {
        event,
        into,
        base,
        head,
    } = change;
    // A check belongs to a commit, not to a pull request. Without this, a pull request from the
    // same head into another branch, where the difference is documents, could pass the check for
    // a head that brings code to `main`.
    if into != MAIN {
        return Err(format!("the change goes to `{into}`, not to `{MAIN}`"));
    }
    if event != PULL_REQUEST && event != PUSH {
        return Err(format!(
            "the event is `{event}`, not `{PULL_REQUEST}` or `{PUSH}`"
        ));
    }
    if base.is_empty() {
        return Err("the workflow named no commit to compare with".to_string());
    }
    for commit in [base, head] {
        if !is_commit(commit) {
            return Err(format!("`{commit}` is not a commit's full name"));
        }
    }
    let bases = git(&["merge-base", "--all", base, head])
        .ok_or_else(|| format!("git found no merge base of {base} and {head}"))?;
    let bases = String::from_utf8(bases).map_err(|_| "git's merge base is not text")?;
    let bases: Vec<&str> = bases.lines().collect();
    let [from] = bases.as_slice() else {
        return Err(format!("{} merge bases, not one", bases.len()));
    };
    if !is_commit(from) {
        return Err(format!(
            "git's merge base `{from}` is not a commit's full name"
        ));
    }
    // The last commit that passed says something of this one only if this one was made from it.
    if event == PUSH && *from != base {
        return Err(format!(
            "{base}, whose run passed, is not an ancestor of {head}"
        ));
    }
    // `--no-renames`: a renamed file is then a deletion and an addition, and both paths are
    // judged. `diff-tree` reads no setting of the user's that could change the list.
    git(&[
        "diff-tree",
        "-r",
        "--raw",
        "-z",
        "--no-renames",
        "--no-abbrev",
        from,
        head,
    ])
    .ok_or_else(|| format!("git could not list the files changed from {from} to {head}"))
}

/// The files Verus's proofs rest on (TASKS items 149 and 382): the copies and their checks, the
/// real code each copy is of, the job's two scripts, and the workflow that holds the job. A path
/// that ends in `/` names the files under it.
const VERUS_PATHS: &[&str] = &[
    "tests/verus/",
    "framekernel/frame/src/frames.rs",
    "framekernel/src/handles.rs",
    "framekernel/frame/src/nospec.rs",
    "runtime/abi/src/lib.rs",
    ".github/ci/install-verus.sh",
    ".github/ci/verus.sh",
    CI,
];

/// Whether `path` is one of [`VERUS_PATHS`].
fn is_verus_path(path: &str) -> bool {
    VERUS_PATHS.iter().any(|p| match p.strip_suffix('/') {
        Some(folder) => path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.len() > 1 && rest.starts_with('/')),
        None => path == *p,
    })
}

/// Whether `raw`, `git diff-tree --raw -z`'s output, lists a file of [`VERUS_PATHS`]; or what
/// cannot be read.
fn holds_verus_path(raw: &[u8]) -> Result<bool> {
    const CUT: &str = "git's list of the changed files is cut short";
    if raw.is_empty() {
        return Ok(false);
    }
    let mut fields = raw.strip_suffix(b"\0").ok_or(CUT)?.split(|byte| *byte == 0);
    while let Some(entry) = fields.next() {
        std::str::from_utf8(entry).map_err(|_| "git's list is not text")?;
        let path = fields.next().ok_or(CUT)?;
        let path = std::str::from_utf8(path).map_err(|_| "a changed file's path is not UTF-8")?;
        if is_verus_path(path) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether `text` is a commit's name in full.
fn is_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The kind of the files in `raw`, `git diff-tree --raw -z`'s output, with their number: if each
/// is a document, [`Kind::Documents`]; if each is under [`SITE`], [`Kind::Site`]. Otherwise the
/// first file that is neither, or of the other kind than the first, or what cannot be read.
fn files_kind(raw: &[u8]) -> Result<Kind> {
    const CUT: &str = "git's list of the changed files is cut short";
    if raw.is_empty() {
        return Err("no file changed".to_string());
    }
    let mut fields = raw.strip_suffix(b"\0").ok_or(CUT)?.split(|byte| *byte == 0);
    // The first file's path, and whether it is the public index's.
    let mut first: Option<(&str, bool)> = None;
    let mut files = 0;
    while let Some(entry) = fields.next() {
        let entry = std::str::from_utf8(entry).map_err(|_| "git's list is not text")?;
        let path = fields.next().ok_or(CUT)?;
        let path = std::str::from_utf8(path).map_err(|_| "a changed file's path is not UTF-8")?;
        let parts: Vec<&str> = entry.strip_prefix(':').unwrap_or("").split(' ').collect();
        let [old, new, _, _, status] = parts.as_slice() else {
            return Err(format!("git's line `{entry}` cannot be read"));
        };
        if !matches!(*status, "A" | "D" | "M") {
            return Err(format!("{path}: git's status `{status}`"));
        }
        // A symlink, a submodule or an executable is of neither short kind, whatever its name.
        for mode in [old, new] {
            if !matches!(*mode, "000000" | "100644") {
                return Err(format!("{path} is not a plain file (mode {mode})"));
            }
        }
        let site = if is_document(path) {
            false
        } else if is_site(path) {
            true
        } else {
            return Err(format!("{path} is neither a document nor under {SITE}"));
        };
        match first {
            None => first = Some((path, site)),
            Some((other, other_site)) if other_site != site => {
                return Err(format!(
                    "{other} and {path}: a document and a file under {SITE}, so code"
                ));
            }
            Some(_) => {}
        }
        files += 1;
    }
    Ok(if first.is_some_and(|(_, site)| site) {
        Kind::Site(files)
    } else {
        Kind::Documents(files)
    })
}

/// Item 430's list, narrowed by TASKS item 343: Markdown at the root of the tree or under `docs/`,
/// which the requirements matrix and `PROGRESS.md` are, and the progress page's badge. Markdown
/// anywhere else lies among code that a job skipped for documents may read while it runs, as
/// cargo-vet reads `supply-chain/NOTICE.md`, or is the workflow's own, as `.github/`'s is. So it
/// is code.
pub(crate) fn is_document(path: &str) -> bool {
    let markdown = path.ends_with(".md") && (!path.contains('/') || path.starts_with("docs/"));
    markdown || path == BADGE
}

/// The public index's folder (TASKS item 358): the index's source, its tests and the list of files
/// it publishes. A change of these files alone runs `site` in `check`'s place. The folder's own
/// README is one of them, not a document: it lies among the index's code.
const SITE: &str = "developer-tools/public-index/";

/// Whether `path` is a file under [`SITE`].
fn is_site(path: &str) -> bool {
    path.strip_prefix(SITE).is_some_and(|rest| !rest.is_empty())
}

// ------------------------------------------------------------------ the verdict

/// When a job runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Runs {
    /// On every change.
    Always,
    /// On code alone: on every change but a documents-only one and one of the public index's
    /// files alone.
    UnlessShort,
    /// On every change but one of the public index's files alone.
    UnlessSite,
    /// On the public index's files alone (TASKS item 358).
    ForSite,
    /// On a change that holds a file of [`VERUS_PATHS`], whatever its kind (TASKS item 149). By
    /// kind alone it may be skipped; [`verus_refusals`] holds it to the paths.
    ForVerus,
    /// After every other job, whatever they did: the required check.
    Last,
}

impl Runs {
    /// Whether a job that runs so runs on a change of `kind`, whatever files it holds.
    fn on(self, kind: &Kind) -> bool {
        match self {
            Runs::Always | Runs::Last => true,
            Runs::UnlessShort => matches!(kind, Kind::Code(_)),
            Runs::UnlessSite => !matches!(kind, Kind::Site(_)),
            Runs::ForSite => matches!(kind, Kind::Site(_)),
            Runs::ForVerus => false,
        }
    }
}

/// Every job of `ci.yml`, by its id, and when it runs. A new job is added here, and to the last
/// job's `needs`, with its reason if it is not code's alone.
const JOBS: &[(&str, Runs)] = &[
    ("changes", Runs::Always),
    ("toolchain", Runs::UnlessShort),
    // It runs every gate that reads a document (item 430), and is skipped for the public index's
    // files alone, which `site` checks (TASKS item 358).
    ("check", Runs::UnlessSite),
    (SITE_JOB, Runs::ForSite),
    ("kani", Runs::UnlessShort),
    ("boot-software-cpu", Runs::UnlessShort),
    ("boot-real-cpu", Runs::UnlessShort),
    ("windows-firmware-script", Runs::UnlessShort),
    ("processors", Runs::UnlessShort),
    ("fuzz", Runs::UnlessShort),
    ("vnbf-nversion", Runs::UnlessShort),
    ("coverage", Runs::UnlessShort),
    ("supply-chain", Runs::UnlessShort),
    ("audits", Runs::UnlessShort),
    ("aml-oracle", Runs::UnlessShort),
    (VERUS_JOB, Runs::ForVerus),
    (LAST, Runs::Last),
];

/// The jobs of [`JOBS`] that are about to leave `ci.yml` (TASKS item 457): the judge takes a change
/// that has no result for one, and the gate a `ci.yml` without it. One that is there still has to
/// succeed. The pull request that takes the job out of `ci.yml` takes it out of both lists, so in
/// quiet times this one is empty.
const LEAVING: &[&str] = &[];

/// The jobs of [`JOBS`] that aren't `there`: first those that `leaving` holds, and then the others.
fn missing(
    there: impl Fn(&str) -> bool,
    leaving: &[&str],
) -> (Vec<&'static str>, Vec<&'static str>) {
    JOBS.iter()
        .map(|(job, _)| *job)
        .filter(|job| !there(job))
        .partition(|job| leaving.contains(job))
}

/// The id of Verus's job (TASKS item 149).
const VERUS_JOB: &str = "verus";

/// The id of the required check's job.
const LAST: &str = "merge-rule";

/// The required check's name, as GitHub shows it and as the branch protection names it.
const CHECK_NAME: &str = "merge rule";

/// The id of the job that runs for the public index's files alone.
const SITE_JOB: &str = "site";

/// The jobs but the last that run on a change of `kind`.
fn running(kind: &Kind) -> impl Iterator<Item = &'static str> + '_ {
    JOBS.iter()
        .filter(move |(_, runs)| *runs != Runs::Last && runs.on(kind))
        .map(|(job, _)| *job)
}

/// Each job's result in `needs`, GitHub's `toJSON(needs)`.
fn results(needs: &str) -> Result<Vec<(String, String)>> {
    let Json::Object(jobs) =
        Json::parse(needs).map_err(|e| format!("the jobs' results cannot be read: {e}"))?
    else {
        return Err("the jobs' results are not an object".to_string());
    };
    jobs.into_iter()
        .map(|(job, value)| {
            let result = value
                .get("result")
                .and_then(Json::as_str)
                .ok_or_else(|| format!("job `{job}` has no result"))?
                .to_string();
            Ok((job, result))
        })
        .collect()
}

/// The jobs of [`JOBS`] but the last that have no result: first those that `leaving` holds, and
/// then the others.
fn without_result(
    results: &[(String, String)],
    leaving: &[&str],
) -> (Vec<&'static str>, Vec<&'static str>) {
    let there = |job: &str| job == LAST || results.iter().any(|(name, _)| name == job);
    missing(there, leaving)
}

/// Why a change of this kind does not pass with these results: nothing, if it does. Every job of
/// [`JOBS`] but the last and those of [`LEAVING`] must have a result (TASKS item 314). One that
/// does not run on this kind may be skipped, and passes if it ran and succeeded; any other must
/// succeed, one of [`LEAVING`] too. A job the list does not hold is judged by its result alone, and
/// may be skipped for documents only.
fn refusals(kind: &Kind, results: &[(String, String)]) -> Vec<String> {
    let (_, lost) = without_result(results, LEAVING);
    let mut refused: Vec<String> = lost
        .iter()
        .map(|job| format!("job `{job}` has no result"))
        .collect();
    for (job, result) in results {
        let may_skip = JOBS
            .iter()
            .find(|(name, _)| *name == job.as_str())
            .map_or(matches!(kind, Kind::Documents(_)), |(_, runs)| {
                !runs.on(kind)
            });
        if result != "success" && !(may_skip && result == "skipped") {
            refused.push(format!("job `{job}`: {result}"));
        }
    }
    refused
}

/// Why Verus's job does not pass, when `verus` says whether the change holds a file of
/// [`VERUS_PATHS`]: skipped when one changed. [`refusals`] refuses any result but `success` and
/// `skipped`.
fn verus_refusals(verus: bool, results: &[(String, String)]) -> Vec<String> {
    results
        .iter()
        .filter(|(job, result)| verus && job == VERUS_JOB && result == "skipped")
        .map(|(job, _)| format!("job `{job}`: skipped, though a file its proofs rest on changed"))
        .collect()
}

// ------------------------------------------------------------------ the commands

/// What `merge-rule` says of a change's kind, on standard error: "1 file" or "N files".
fn kind_line(kind: &Kind) -> String {
    let files = |n: usize| {
        if n == 1 {
            "1 file".to_string()
        } else {
            format!("{n} files")
        }
    };
    match kind {
        Kind::Documents(n) => {
            format!(
                "xtask: merge-rule: documents only: {}, each item 430's",
                files(*n)
            )
        }
        Kind::Site(n) => format!(
            "xtask: merge-rule: the public index's files only: {}, each under {SITE}",
            files(*n)
        ),
        Kind::Code(why) => format!("xtask: merge-rule: code: {why}"),
    }
}

/// `merge-rule kind` and `merge-rule verdict`, with the event, the branch, the commit to compare
/// with and the change's last commit; `verdict` reads the jobs' results from `NEEDS`, and the commit
/// that they checked out from `CHECKED`.
pub(crate) fn run(arguments: &[&str]) -> Result {
    let [what @ ("kind" | "verdict"), event, into, base, head] = arguments else {
        return Err(
            "merge-rule: give `kind` or `verdict`, then the event, the branch the change goes to, \
             the commit to compare with (empty if there is none) and the change's last commit"
                .to_string(),
        );
    };
    let root = repo_root();
    let change = Change {
        event,
        into,
        base,
        head,
    };
    let kind = kind(change, &|arguments| documents::git(&root, arguments));
    let verus = verus(change, &|arguments| documents::git(&root, arguments));
    eprintln!("{}", kind_line(&kind));
    eprintln!(
        "xtask: merge-rule: {}",
        if verus {
            "a file Verus's proofs rest on changed, or the change cannot be listed: `verus` runs"
        } else {
            "no file Verus's proofs rest on changed"
        }
    );
    if *what == "kind" {
        // Standard output holds these three lines alone: the workflow keeps them as the job's
        // outputs.
        println!("documents={}", matches!(kind, Kind::Documents(_)));
        println!("site={}", matches!(kind, Kind::Site(_)));
        println!("verus={verus}");
        return Ok(());
    }
    let needs = std::env::var("NEEDS").map_err(|e| format!("merge-rule: NEEDS: {e}"))?;
    let results = results(&needs)?;
    for (job, result) in &results {
        println!("xtask: merge-rule: {job}: {result}");
    }
    for job in without_result(&results, LEAVING).0 {
        println!("xtask: merge-rule: {job}: no result, and it needs none: LEAVING holds it");
    }
    let mut refused = refusals(&kind, &results);
    refused.extend(verus_refusals(verus, &results));
    let checked = std::env::var("CHECKED").ok();
    match ran::look(change, checked.as_deref(), &|arguments| {
        documents::git(&root, arguments)
    }) {
        Ok(seen) => {
            for line in ran::lines(&seen) {
                println!("xtask: merge-rule: {line}");
            }
            refused.extend(seen.problems);
        }
        Err(why) => refused.push(why),
    }
    if refused.is_empty() {
        println!("xtask: merge-rule: passed");
        Ok(())
    } else {
        Err(format!("merge-rule: refused:\n  {}", refused.join("\n  ")))
    }
}

// ------------------------------------------------------------------ the workflow

const WORKFLOWS: &str = ".github/workflows";
const CI: &str = ".github/workflows/ci.yml";

/// The conditions a job that runs on code alone may have. The second is a job's that runs after
/// failed ones too.
const CONDITIONS: &[&str] = &[
    "${{ needs.changes.outputs.documents != 'true' && needs.changes.outputs.site != 'true' }}",
    "${{ !cancelled() && needs.changes.outputs.documents != 'true' && needs.changes.outputs.site != 'true' }}",
];

/// `check`'s condition: every change but one of the public index's files alone.
const CHECK_CONDITION: &str = "${{ needs.changes.outputs.site != 'true' }}";

/// The `site` job's condition: `!= 'false'`, not `== 'true'`. A judge from before TASKS item 358
/// answers no `site`, and it judges the pull request that adds the job, as the judge is built from
/// the tip merged into. That judge does not list the job, so it holds it to its result, and on
/// code a skipped job is refused. With this condition the job runs on that pull request, and on
/// any other change only when the answer is "the public index's files only". The judge after it
/// lets the job be skipped on any other kind, and passes it there if it ran and succeeded.
const SITE_CONDITION: &str = "${{ needs.changes.outputs.site != 'false' }}";

/// Verus's job's condition (TASKS item 149): `!= 'false'`, as [`SITE_CONDITION`], so that the job
/// runs on the pull request that adds it, which a judge with no `verus` answer judges, and on any
/// other change only when a file of [`VERUS_PATHS`] changed or the change cannot be listed.
const VERUS_CONDITION: &str = "${{ needs.changes.outputs.verus != 'false' }}";

/// What the `site` job runs, in order (TASKS item 358; the Founder session's ruling of
/// 2026-12-14, under owner item 440), between installing the pinned toolchain and the check that
/// it left the checkout as committed:
///
/// - each gate of `check` whose module reads the folder, by the modules' own account: the
///   product-name gate reads every tracked file, given the committed set of the formats' names as
///   `check` gives it (`product_name::SET_FILE`); the document gate reads every tracked file and
///   the history; `vet-gate` reads the list the index publishes (`identifiers::PUBLISHED`).
/// - this module's gate, which holds the workflow that decides the run.
/// - the folder's own tests. The Public file index workflow runs them too, but this workflow's
///   last job cannot see that workflow's result, so without them here the merge rule could pass a
///   change whose own tests fail. They stand behind the gates (TASKS item 437): they are the
///   change's own code, and a step can change what the steps after it run.
///
/// The limit: a gate added later that reads the folder must be added here by hand. Nothing here
/// can see that it reads the folder.
const SITE_STEPS: &[&str] = &[
    "cargo --locked xtask product-name-gate --formats developer-tools/xtask/src/product_name/formats.toml",
    "cargo --locked xtask document-gate",
    "cargo --locked xtask vet-gate",
    "cargo --locked xtask merge-rule-gate",
    "python3 -I -m unittest discover -s developer-tools/public-index -p 'test_*.py'",
];

/// What the `site` job runs before [`SITE_STEPS`], and after them.
const SITE_BEFORE: &str = "bash .github/ci/install-rust.sh";
const SITE_AFTER: &str = "bash .github/ci/checkout-unchanged.sh";

/// The lines the first and the last job, and `site`, must hold, each once: what carries the
/// answer, what judges, and the history the document gate reads.
const HELD_LINES: &[(&str, &[&str])] = &[
    (
        "changes",
        &[
            "      documents: ${{ steps.kind.outputs.documents }}",
            "      site: ${{ steps.kind.outputs.site }}",
            "      verus: ${{ steps.kind.outputs.verus }}",
            "        id: kind",
            "        run: bash .github/ci/merge-rule.sh kind",
        ],
    ),
    (SITE_JOB, &["          fetch-depth: 0"]),
    (
        LAST,
        &[
            "          NEEDS: ${{ toJSON(needs) }}",
            "        run: bash .github/ci/merge-rule.sh verdict",
        ],
    ),
];

/// One job of a workflow: its id, and its lines but the blank ones and the comments.
#[derive(Debug)]
struct Job<'a> {
    id: &'a str,
    lines: Vec<&'a str>,
}

/// `text`'s key and value, if it is a plain `key:` or `key: value`.
fn plain_key(text: &str) -> Option<(&str, &str)> {
    let (key, value) = text.split_once(':')?;
    let plain = !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    (plain && (value.is_empty() || value.starts_with(' '))).then(|| (key, value.trim()))
}

/// The jobs of the workflow `text`, in order, or the first line that cannot be read plainly where
/// a job could stand. GitHub reads YAML, which has many ways to write a job; this reads one, and
/// refuses the rest, so that no job GitHub would run is passed over.
fn jobs_in(text: &str) -> Result<Vec<Job<'_>>> {
    let mut jobs: Vec<Job<'_>> = Vec::new();
    let mut in_jobs = false;
    let mut sections = 0;
    for (at, line) in text.lines().enumerate() {
        let refuse = |what: &str| Err(format!("line {}: {what}: `{}`", at + 1, line.trim()));
        let body = line.trim_start_matches(' ');
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        if body.starts_with('\t') {
            return refuse("a tab where the spaces of an indentation stand");
        }
        match line.len() - body.len() {
            0 => {
                let Some((key, value)) = plain_key(body) else {
                    return refuse("not a plain key");
                };
                in_jobs = key == "jobs";
                if in_jobs {
                    sections += 1;
                    if !value.is_empty() || sections > 1 {
                        return refuse("`jobs:` must stand once, alone on its line");
                    }
                }
            }
            _ if !in_jobs => {}
            2 => {
                let Some((id, "")) = plain_key(body) else {
                    return refuse("not a plain job");
                };
                if jobs.iter().any(|job| job.id == id) {
                    return refuse("a second job of one name");
                }
                jobs.push(Job {
                    id,
                    lines: Vec::new(),
                });
            }
            indentation => {
                let Some(job) = jobs.last_mut().filter(|_| indentation >= 4) else {
                    return refuse("neither a job nor part of one");
                };
                if indentation == 4 {
                    let Some((key, _)) = plain_key(body) else {
                        return refuse("not a plain key of a job");
                    };
                    if job.value(key).is_some() {
                        return refuse("a second key of one name");
                    }
                }
                job.lines.push(line);
            }
        }
    }
    Ok(jobs)
}

impl<'a> Job<'a> {
    /// The job's own keys, with where each stands in its lines.
    fn keys(&self) -> impl Iterator<Item = (usize, &'a str, &'a str)> {
        self.lines.iter().enumerate().filter_map(|(at, line)| {
            let (key, value) = plain_key(line.strip_prefix("    ")?)?;
            Some((at, key, value))
        })
    }

    /// The value on the line of the job's own key `name`.
    fn value(&self, name: &str) -> Option<&'a str> {
        self.keys()
            .find(|(_, key, _)| *key == name)
            .map(|(_, _, value)| value)
    }

    /// The value of each `run:` of the job's steps, in order.
    fn runs(&self) -> Vec<&'a str> {
        self.step_values("run:")
    }

    /// The value of each `uses:` of the job's steps, in order.
    fn uses(&self) -> Vec<&'a str> {
        self.step_values("uses:")
    }

    /// The value of each step key `key` (with its colon), in order: a step's first key, after its
    /// `- `, or a later one.
    fn step_values(&self, key: &str) -> Vec<&'a str> {
        self.lines
            .iter()
            .filter(|line| line.starts_with("      "))
            .filter_map(|line| {
                line.trim_start()
                    .trim_start_matches("- ")
                    .strip_prefix(key)
                    .map(str::trim)
            })
            .collect()
    }

    /// The jobs this one needs: one name, a list in brackets, or one `- name` on each line.
    fn needs(&self) -> Vec<&'a str> {
        let Some((at, _, value)) = self.keys().find(|(_, key, _)| *key == "needs") else {
            return Vec::new();
        };
        if value.is_empty() {
            return self
                .lines
                .iter()
                .skip(at + 1)
                .map_while(|line| line.strip_prefix("      - "))
                .map(str::trim)
                .collect();
        }
        value
            .strip_prefix('[')
            .and_then(|list| list.strip_suffix(']'))
            .map_or_else(
                || vec![value],
                |list| list.split(',').map(str::trim).collect(),
            )
    }
}

/// What in `ci`, the text of `ci.yml`, is not as [`JOBS`] and [`LEAVING`] say, and what in the
/// other workflows (`others`, each with its path) would show a second check under the required
/// one's name.
fn workflow_problems(ci: &str, others: &[(String, String)]) -> Vec<String> {
    let jobs = match jobs_in(ci) {
        Ok(jobs) => jobs,
        Err(e) => return vec![format!("{CI} cannot be read plainly: {e}")],
    };
    let mut problems = Vec::new();
    for job in &jobs {
        let Some((_, runs)) = JOBS.iter().find(|(id, _)| *id == job.id) else {
            problems.push(format!(
                "{CI}: job `{}` is not in JOBS (developer-tools/xtask/src/merge_rule.rs): list it there, with when it runs",
                job.id
            ));
            continue;
        };
        problems.extend(job_problems(job, *runs, &jobs));
    }
    let (_, lost) = missing(|id| jobs.iter().any(|job| job.id == id), LEAVING);
    for id in lost {
        problems.push(format!("{CI}: no job `{id}`, which JOBS lists"));
    }
    let shown = |text: &str| {
        text.lines()
            .filter_map(|line| {
                let line = line.trim_start().trim_start_matches("- ");
                line.strip_prefix("name:")
            })
            .filter(|name| {
                name.trim()
                    .trim_matches(['"', '\''])
                    .eq_ignore_ascii_case(CHECK_NAME)
            })
            .count()
    };
    if shown(ci) != 1 {
        problems.push(format!(
            "{CI}: {} names `{CHECK_NAME}`, not one: the required check's",
            shown(ci)
        ));
    }
    for (path, text) in others {
        if shown(text) != 0 {
            problems.push(format!(
                "{path}: a name `{CHECK_NAME}`, which is the required check's in {CI}"
            ));
        }
    }
    problems
}

/// The lines of `job` that would let one of its steps not run, or fail and count as passed: a
/// step's `if:`, and any `continue-on-error:`.
fn unobeyed<'a>(job: &Job<'a>) -> Vec<&'a str> {
    job.lines
        .iter()
        .map(|line| (line, line.trim_start().trim_start_matches("- ")))
        .filter(|(line, key)| {
            let step = !line.starts_with("    if:") && key.starts_with("if:");
            step || key.starts_with("continue-on-error:")
        })
        .map(|(_, key)| key)
        .collect()
}

/// What in `job`, one of `jobs`, is not as `runs` says.
fn job_problems(job: &Job<'_>, runs: Runs, jobs: &[Job<'_>]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut problem = |what: String| problems.push(format!("{CI}: job `{}` {what}", job.id));
    let needs = job.needs();
    let condition = job.value("if");
    // A job that may fail and count as passed would hide its failure from the last job.
    if job.value("continue-on-error").is_some() {
        problem("has a `continue-on-error` of its own".to_string());
    }
    match runs {
        Runs::Always => {
            if condition.is_some() || !needs.is_empty() {
                problem(
                    "runs on every change, so it has no `if:` and needs no other job".to_string(),
                );
            }
        }
        Runs::UnlessShort | Runs::UnlessSite | Runs::ForSite | Runs::ForVerus => {
            if !needs.contains(&"changes") {
                problem("does not need `changes`".to_string());
            }
            let conditions: &[&str] = match runs {
                Runs::UnlessShort => CONDITIONS,
                Runs::UnlessSite => &[CHECK_CONDITION],
                Runs::ForVerus => &[VERUS_CONDITION],
                _ => &[SITE_CONDITION],
            };
            if !condition.is_some_and(|condition| conditions.contains(&condition)) {
                problem(format!(
                    "must have one of these conditions, as a job that runs on {}: {}",
                    match runs {
                        Runs::UnlessShort => "code alone",
                        Runs::UnlessSite => "every change but the public index's files alone",
                        Runs::ForVerus => "a change of the files Verus's proofs rest on",
                        _ => "the public index's files alone",
                    },
                    conditions.join(" or ")
                ));
            }
            if runs == Runs::ForSite {
                for key in unobeyed(job) {
                    problem(format!("must run and obey every step, and has `{key}`"));
                }
                let wanted: Vec<&str> = std::iter::once(SITE_BEFORE)
                    .chain(SITE_STEPS.iter().copied())
                    .chain(std::iter::once(SITE_AFTER))
                    .collect();
                let ran = job.runs();
                if ran != wanted {
                    problem(format!(
                        "must run these, one step each, in order, and nothing else (SITE_STEPS in developer-tools/xtask/src/merge_rule.rs): `{}`; it runs `{}`",
                        wanted.join("`, `"),
                        ran.join("`, `")
                    ));
                }
                let actions = job.uses();
                if actions.len() != 1 || !actions[0].starts_with("actions/checkout@") {
                    problem(format!(
                        "must use one action, the checkout, and uses `{}`",
                        actions.join("`, `")
                    ));
                }
            }
        }
        Runs::Last => {
            if condition != Some("${{ always() }}") {
                problem("must have the condition `${{ always() }}`: GitHub counts a skipped check as passed".to_string());
            }
            if job.value("name") != Some(CHECK_NAME) {
                problem(format!("must be shown as `{CHECK_NAME}`"));
            }
            for other in jobs.iter().filter(|other| other.id != job.id) {
                let found = needs.iter().filter(|id| **id == other.id).count();
                if found != 1 {
                    problem(format!(
                        "must need `{}` once, and does {found} times",
                        other.id
                    ));
                }
            }
            for key in unobeyed(job) {
                problem(format!("must run and obey every step, and has `{key}`"));
            }
        }
    }
    for (_, lines) in HELD_LINES.iter().filter(|(id, _)| *id == job.id) {
        for held in *lines {
            let found = job.lines.iter().filter(|line| *line == held).count();
            if found != 1 {
                problem(format!(
                    "must hold `{}` once, and does {found} times",
                    held.trim()
                ));
            }
        }
    }
    problems
}

/// Where `source` compiles a document in: `include_str!`, `include_bytes!` or `include!` of one,
/// or a module whose file is one. Each with its line.
fn documents_compiled_in(source: &str) -> Vec<(usize, String)> {
    let badge = BADGE.rsplit('/').next().unwrap_or(BADGE);
    let tokens = lex::tokens(source);
    let mut found = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        let next = |n: usize| tokens.get(at + n);
        let included = ["include_str", "include_bytes", "include"]
            .iter()
            .any(|name| token.is_ident(name))
            && next(1).is_some_and(|t| t.is_punct('!'));
        let end = if included {
            lex::closing(&tokens, at + 2).unwrap_or(at)
        } else if token.is_ident("path") && next(1).is_some_and(|t| t.is_punct('=')) {
            at + 2
        } else {
            continue;
        };
        for text in tokens.get(at + 2..=end).unwrap_or_default() {
            if matches!(text.kind, lex::Kind::Str { .. })
                && (text.text.ends_with(".md") || text.text.ends_with(badge))
            {
                found.push((lex::line_of(source, text.start), text.text.to_string()));
            }
        }
    }
    found
}

/// What in `files`, those under `.github/`, is not as the merge rule takes it, for the gate and for
/// the last job's judge alike (TASKS item 437); and the workflows among them.
fn judged_problems(files: &[tree::File]) -> (Vec<(&str, plain::Workflow<'_>)>, Vec<String>) {
    let (workflows, mut problems) = tree::read(files);
    problems.extend(tree::action_problems(&workflows));
    problems.extend(held::problems(&workflows));
    (workflows, problems)
}

/// What [`judged_problems`] says of `files`, and what in the jobs of `ci.yml` isn't as the gate
/// alone holds them.
fn files_problems(files: &[tree::File]) -> Vec<String> {
    let (workflows, mut problems) = judged_problems(files);
    if let Some((_, ci)) = workflows.iter().find(|(path, _)| *path == CI) {
        problems.extend(shapes::problems(ci));
    }
    problems
}

/// `cargo xtask check`'s gate on the merge rule, which `site` runs too: `ci.yml` as [`JOBS`] and
/// [`SITE_STEPS`] say, no second check of the required one's name, the files under `.github/` as
/// [`files_problems`] takes them, the comparisons with a Mac as [`macs`] has them, and no document
/// compiled into a program.
pub(crate) fn gate() -> Result {
    let root = repo_root();
    let read = |path: &Path| {
        std::fs::read_to_string(path)
            .map_err(|e| format!("merge-rule gate: {}: {e}", path.display()))
    };
    let relative = |path: &Path| {
        path.strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned()
    };
    let files = |directory: &Path, want: &dyn Fn(&str) -> bool| {
        let mut files = Vec::new();
        collect_files(directory, &|_| false, want, &mut files)
            .map_err(|e| format!("merge-rule gate: {}: {e}", directory.display()))?;
        Ok::<_, String>(files)
    };
    let ci = read(&root.join(CI))?;
    let mut others = Vec::new();
    for path in files(&root.join(WORKFLOWS), &|_| true)? {
        if path != root.join(CI) {
            others.push((relative(&path), read(&path)?));
        }
    }
    let mut problems = workflow_problems(&ci, &others);
    let github = tree::from_folder(&root).map_err(|e| format!("merge-rule gate: {e}"))?;
    problems.extend(files_problems(&github));
    problems.extend(macs::problems(&github));
    problems.extend(fixed::script_problems(&github));
    let known = fixed::from_folder(&root).map_err(|e| format!("merge-rule gate: {e}"))?;
    problems.extend(fixed::known_problems(&known));
    // The names as git has them: a walk through the folder would meet what a build left there.
    if let Some(paths) = documents::tracked_paths(&root)? {
        problems.extend(fixed::name_problems(paths.iter().map(String::as_str)));
    }
    let sources = files(&root, &|name| name.ends_with(".rs"))?;
    for path in &sources {
        for (line, document) in documents_compiled_in(&read(path)?) {
            problems.push(format!(
                "{}:{line}: compiles in {document}: a change to it alone would run `check` and no other job",
                relative(path)
            ));
        }
    }
    if problems.is_empty() {
        let (deciding, texts) = held::texts();
        println!(
            "xtask: merge-rule gate: {} jobs, {} of them run on documents, {} on the public index's files alone and {} about to leave, all judged by `{CHECK_NAME}`; `{SITE_JOB}` runs the {} steps SITE_STEPS lists; {} files under .github plain; {deciding} jobs that decide and the lines before them as one of {texts} texts; {} jobs as SHAPES has them; the comparisons with a Mac as macs.rs has them; {} scripts as SCRIPTS has them; no document compiled into {} Rust files",
            JOBS.len(),
            running(&Kind::Documents(1)).count(),
            running(&Kind::Site(1)).count(),
            LEAVING.len(),
            SITE_STEPS.len(),
            github.len(),
            shapes::SHAPES.len(),
            fixed::scripts(),
            sources.len()
        );
        return Ok(());
    }
    Err(format!(
        "the merge-rule gate (TASKS item 229; developer-tools/xtask/src/merge_rule.rs):\n  {}",
        problems.join("\n  ")
    ))
}

#[cfg(test)]
mod tests;
