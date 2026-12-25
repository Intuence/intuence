//! What decides whether a change may land, held whole (TASKS item 437): the text of `ci.yml` around
//! its jobs, the four jobs of [`DECIDING`], and what the other workflow files may do.
//!
//! The gate asks it of the folder. The last job's judge, which is built, for a pull request, from
//! the branch merged into, asks it of the commit that ran ([`super::ran`]). So a change that
//! switches off `check`, and with it every gate, is refused by a judge that isn't its own. What
//! this leaves open stands at the top of `merge_rule.rs`, under "What no mechanism here stops".
//!
//! **How one of these texts changes: the rule first, and the workflow after it,** in two pull
//! requests. The first adds the next text beside today's, here alone. The second changes the
//! workflow and takes the old text away. In between either text passes. So each has a list of texts,
//! with one entry in quiet times, and the gate prints how many there are.

use super::plain::{JOB_KEY, Key, Line, Workflow, keys};
use super::shapes::difference;
use super::{CHECK_NAME, CI, LAST, SITE_JOB, WORKFLOWS};

/// What `ci.yml` holds around its jobs.
const AROUND: &[&str] = &["name: Test x86-64
on:
  pull_request:
  push:
    branches: [main]
permissions:
  contents: read
concurrency:
  group: ci-${{ github.event.pull_request.number || github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}
env:
  INTUENCE_BOOT_TEST_TIMEOUT: 600
"];

/// The jobs whose result decides, each with the texts it may have: every line of it, four columns
/// further left, without empty lines and comments. The last job's `needs:` is not in its text:
/// it has to name every other job, whichever they are.
const DECIDING: &[(&str, &[&str])] = &[
    (
        "changes",
        &["name: documents or code
runs-on: ubuntu-24.04
timeout-minutes: 15
permissions:
  contents: read
  actions: read
outputs:
  documents: ${{ steps.kind.outputs.documents }}
  site: ${{ steps.kind.outputs.site }}
  verus: ${{ steps.kind.outputs.verus }}
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
    with:
      persist-credentials: false
      fetch-depth: 0
  - name: The last commit of main that passed
    id: last
    env:
      EVENT: ${{ github.event_name }}
      GH_TOKEN: ${{ github.token }}
    run: bash .github/ci/last-passed.sh
  - name: Documents or code?
    id: kind
    env:
      EVENT: ${{ github.event_name }}
      INTO: ${{ github.base_ref || github.ref_name }}
      HEAD: ${{ github.event.pull_request.head.sha || github.sha }}
      LAST_PASSED: ${{ steps.last.outputs.commit }}
    run: bash .github/ci/merge-rule.sh kind
  - name: The job left the checkout as committed
    run: bash .github/ci/checkout-unchanged.sh
"],
    ),
    (
        "check",
        &["name: cargo xtask check
needs: changes
if: ${{ needs.changes.outputs.site != 'true' }}
runs-on: ubuntu-24.04
timeout-minutes: 120
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
    with:
      persist-credentials: false
      fetch-depth: 0
  - name: Install the pinned Rust toolchain
    run: bash .github/ci/install-rust.sh
  - name: Add the targets the signer check reads
    run: rustup target add aarch64-apple-darwin x86_64-pc-windows-msvc
  - run: cargo --locked xtask check
  - name: Keep the files the reproducible-build gate read
    if: always()
    continue-on-error: true
    uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9
    with:
      name: reproducible-gate-files
      path: target/xtask/reproducible/files
      if-no-files-found: warn
      retention-days: 7
      overwrite: true
  - name: The job left the checkout as committed
    run: bash .github/ci/checkout-unchanged.sh
"],
    ),
    (
        SITE_JOB,
        &["name: the public index's gates
needs: changes
if: ${{ needs.changes.outputs.site != 'false' }}
runs-on: ubuntu-24.04
timeout-minutes: 30
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
    with:
      persist-credentials: false
      fetch-depth: 0
  - name: Install the pinned Rust toolchain
    run: bash .github/ci/install-rust.sh
  - name: The product-name gate, with the committed set of the formats' names
    run: cargo --locked xtask product-name-gate --formats developer-tools/xtask/src/product_name/formats.toml
  - name: The document gate
    run: cargo --locked xtask document-gate
  - name: The gate on cargo-vet's stores and the published list
    run: cargo --locked xtask vet-gate
  - name: The merge-rule gate
    run: cargo --locked xtask merge-rule-gate
  - name: The public index's own tests
    run: python3 -I -m unittest discover -s developer-tools/public-index -p 'test_*.py'
  - name: The job left the checkout as committed
    run: bash .github/ci/checkout-unchanged.sh
"],
    ),
    (
        LAST,
        &["name: merge rule
if: ${{ always() }}
runs-on: ubuntu-24.04
timeout-minutes: 15
permissions:
  contents: read
  actions: read
steps:
  - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
    with:
      persist-credentials: false
      fetch-depth: 0
  - name: The last commit of main that passed
    id: last
    env:
      EVENT: ${{ github.event_name }}
      GH_TOKEN: ${{ github.token }}
    run: bash .github/ci/last-passed.sh
  - name: Every job's result, judged
    env:
      EVENT: ${{ github.event_name }}
      INTO: ${{ github.base_ref || github.ref_name }}
      HEAD: ${{ github.event.pull_request.head.sha || github.sha }}
      LAST_PASSED: ${{ steps.last.outputs.commit }}
      NEEDS: ${{ toJSON(needs) }}
    run: bash .github/ci/merge-rule.sh verdict
  - name: The job left the checkout as committed
    run: bash .github/ci/checkout-unchanged.sh
"],
    ),
];

/// The files under `.github/workflows/`, by name. GitHub runs any file it finds there, with the
/// rights it asks for, so another one is refused until it is in this list. A file of the list
/// doesn't have to be there.
const FILES: &[&str] = &[
    "advisories.yml",
    "ci.yml",
    // The comparison with a Mac, once it has left `ci.yml` (TASKS item 457).
    "images-on-macos.yml",
    "issues.yml",
    "package.yml",
    "processor-sweep.yml",
    "public-index.yml",
];

/// The rights to write that there are: the file, the job and the right.
const WRITES: &[(&str, &str, &str)] = &[
    ("issues.yml", "apply", "issues"),
    ("public-index.yml", "deploy", "pages"),
    ("public-index.yml", "deploy", "id-token"),
];

/// How many jobs decide, and how many texts they and the lines around the jobs have together.
pub(super) fn texts() -> (usize, usize) {
    let texts = DECIDING.iter().map(|(_, texts)| texts.len()).sum::<usize>();
    (DECIDING.len(), AROUND.len() + texts)
}

/// What in `workflows` the merge rule doesn't know.
pub(super) fn problems(workflows: &[(&str, Workflow<'_>)]) -> Vec<String> {
    let mut problems = Vec::new();
    match workflows.iter().find(|(path, _)| *path == CI) {
        Some((_, ci)) => problems.extend(ci_problems(ci)),
        None => problems.push(format!("{CI} is not there, or cannot be read")),
    }
    for (path, workflow) in workflows {
        let file = path.strip_prefix(WORKFLOWS).unwrap_or(path);
        let file = file.trim_start_matches('/');
        if !FILES.contains(&file) {
            problems.push(format!(
                "{path} isn't one of the workflow files that the merge rule knows"
            ));
        }
        let mut more = rights_problems(file, workflow);
        more.extend(name_problems(path, workflow));
        problems.extend(more.iter().map(|problem| format!("{path}: {problem}")));
    }
    problems
}

/// What in `ci` is not one of the texts above.
fn ci_problems(ci: &Workflow<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    let around: Vec<String> = ci.top.iter().map(|line| line.written(0)).collect();
    if let Some(place) = unknown(&around, AROUND) {
        problems.push(format!(
            "{CI}: the lines before its jobs aren't the ones that the merge rule knows: {place}"
        ));
    }
    for (id, texts) in DECIDING {
        let Some(job) = ci.jobs.iter().find(|job| job.id == *id) else {
            problems.push(format!("{CI}: job `{id}` is not there"));
            continue;
        };
        let mut lines: Vec<Line<'_>> = Vec::new();
        // The last job alone has to name the others, and without a `needs:` it names none.
        let mut names_the_others = *id != LAST;
        for key in job.keys() {
            if *id == LAST && key.line.key == "needs" {
                names_the_others = needs_every_other(&key, ci);
                continue;
            }
            lines.push(key.line);
            lines.extend(key.below);
        }
        if !names_the_others {
            problems.push(format!(
                "{CI}: job `{id}`: its `needs:` doesn't name every other job of the file once"
            ));
        }
        let lines: Vec<String> = lines.iter().map(|line| line.written(JOB_KEY)).collect();
        if let Some(place) = unknown(&lines, texts) {
            problems.push(format!(
                "{CI}: job `{id}` isn't the text that the merge rule knows: {place}"
            ));
        }
    }
    problems
}

/// Where `found` differs from the text it is nearest to; nothing if it is one of `texts`.
fn unknown(found: &[String], texts: &[&str]) -> Option<String> {
    let mut nearest = None;
    for text in texts {
        let wanted: Vec<&str> = text.lines().collect();
        let place = difference(found, &wanted)?;
        let alike = found.iter().zip(wanted).take_while(|(a, b)| a == b).count();
        if nearest.as_ref().is_none_or(|(most, _)| alike > *most) {
            nearest = Some((alike, place));
        }
    }
    Some(nearest.map_or_else(|| "it has no text".to_string(), |(_, place)| place))
}

/// Whether `needs`, the last job's, is a list that names every other job of `ci` once.
fn needs_every_other(needs: &Key<'_, '_>, ci: &Workflow<'_>) -> bool {
    let plain = needs.line.value.is_empty()
        && needs
            .below
            .iter()
            .all(|line| line.entry && line.key.is_empty() && line.column == JOB_KEY + 4);
    let mut named: Vec<&str> = needs.below.iter().map(|line| line.value).collect();
    let mut others: Vec<&str> = ci.jobs.iter().map(|job| job.id).collect();
    others.retain(|id| *id != LAST);
    named.sort_unstable();
    others.sort_unstable();
    plain && named == others
}

/// `value` without the quotation marks around it. The reader holds that they close on their line.
fn bare(value: &str) -> &str {
    ['"', '\'']
        .iter()
        .find_map(|mark| value.strip_prefix(*mark)?.strip_suffix(*mark))
        .unwrap_or(value)
}

/// What `workflow`, in `file`, asks for beyond reading, apart from [`WRITES`]. Without a
/// `permissions:` at its top, a job that has none gets what the settings say.
fn rights_problems(file: &str, workflow: &Workflow<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut said = false;
    for key in keys(&workflow.top, 0) {
        if key.line.is("permissions") {
            said = key.line.value == "{}" || !key.below.is_empty();
            problems.extend(unknown_rights(&key, |_| false));
        }
    }
    if !said {
        problems.push("says nothing of its rights at the top".to_string());
    }
    for job in &workflow.jobs {
        for key in job.keys() {
            if key.line.is("permissions") {
                // What GitHub makes of one with nothing behind it, nobody has tried.
                if key.line.value.is_empty() && key.below.is_empty() {
                    problems.push(format!(
                        "job `{}` says nothing behind its `permissions:`, line {}",
                        job.id, key.line.number
                    ));
                }
                problems.extend(unknown_rights(&key, |right| {
                    WRITES.contains(&(file, job.id, right))
                }));
            }
        }
    }
    problems
}

/// The lines of `permissions`, a mapping of rights, that are none of: a right that is `read` or
/// `none`, and one that is `write` and that `may_write` knows. On its own line may stand `{}` and
/// nothing else, since `write-all` there would be every right.
fn unknown_rights(permissions: &Key<'_, '_>, may_write: impl Fn(&str) -> bool) -> Vec<String> {
    let Key { line, below } = permissions;
    let own = (!matches!(line.value, "" | "{}")).then_some(line);
    let rights = below.iter().filter(|right| {
        let known = match bare(right.value) {
            "read" | "none" => true,
            "write" => may_write(right.key),
            _ => false,
        };
        right.entry || right.column != line.column + 2 || !known
    });
    own.into_iter()
        .chain(rights)
        .map(|right| {
            format!(
                "line {} asks for a right to write that the merge rule doesn't know: `{}`",
                right.number,
                right.written(0).trim_start()
            )
        })
        .collect()
}

/// The jobs of `workflow`, the file at `path`, that GitHub could show by the required check's name,
/// apart from the one that is that check. A job without a `name:` is shown by its id, which holds
/// no space.
fn name_problems(path: &str, workflow: &Workflow<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    for job in &workflow.jobs {
        if path == CI && job.id == LAST {
            continue;
        }
        for Key { line, .. } in job.keys() {
            if line.is("name") && could_be_shown_as(line.value, CHECK_NAME) {
                problems.push(format!(
                    "job `{}` could be shown as {CHECK_NAME}: line {}, `{}`",
                    job.id, line.number, line.value
                ));
            }
        }
    }
    problems
}

/// Whether `name`, a job's as the file writes it, could be shown as `shown`: each `${{ … }}` in it
/// stands for any text, and capitals and the marks around it don't count.
fn could_be_shown_as(name: &str, shown: &str) -> bool {
    let name = bare(name).trim().to_ascii_lowercase();
    let mut fixed = Vec::new();
    let mut rest = name.as_str();
    while let Some((before, expression)) = rest.split_once("${{") {
        fixed.push(before);
        rest = expression.split_once("}}").map_or("", |(_, after)| after);
    }
    let [first, between @ ..] = fixed.as_slice() else {
        return rest == shown;
    };
    // The first fixed part begins the name, the last one ends it, and the others stand between
    // them in their order.
    let Some(mut left) = shown
        .strip_prefix(first)
        .and_then(|left| left.strip_suffix(rest))
    else {
        return false;
    };
    for part in between {
        let Some((_, after)) = left.split_once(part) else {
            return false;
        };
        left = after;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::forms::{ci, edit, file, places, replaced, told};
    use super::super::tree::{self, File};
    use super::super::{judged_problems, plain};
    use super::*;
    use crate::repo_root;

    const AROUND_WORDS: &str = "the lines before its jobs aren't the ones";
    const TEXT: &str = "isn't the text that the merge rule knows";
    const NEEDS: &str = "doesn't name every other job of the file once";
    const WRITE: &str = "asks for a right to write that the merge rule doesn't know";
    const EMPTY: &str = "says nothing behind its `permissions:`";
    const SHOWN: &str = "could be shown as merge rule";

    /// What the judge says of today's files with `text` as the one at `path`.
    fn with(path: &str, text: &str) -> Vec<String> {
        let mut files: Vec<File> = tree::from_folder(&repo_root()).unwrap();
        files.retain(|file| file.path != path);
        files.push(file(path, text));
        judged_problems(&files).1
    }

    #[test]
    fn today_s_files_are_as_the_texts_say() {
        assert_eq!(with(CI, &ci()), Vec::<String>::new());
        let ids: Vec<&str> = DECIDING.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, ["changes", "check", "site", "merge-rule"]);
        assert!(texts().0 == 4 && texts().1 >= 5);
    }

    /// Each of the four jobs, with another line in each place, and with each of its lines taken
    /// out or changed.
    #[test]
    fn another_line_anywhere_in_a_job_that_decides_is_refused() {
        let text = ci();
        let read = plain::workflow(&text).unwrap();
        let mut tried = 0;
        for place in places(&text) {
            if !DECIDING.iter().any(|(id, _)| *id == place.job) {
                continue;
            }
            for (at, line) in [
                (place.steps, "    defaults:\n      run:\n        shell: x\n"),
                (place.steps, "    continue-on-error: true\n"),
                (place.steps, "    container: x\n"),
                (place.end, "    env:\n      BASH_ENV: x\n"),
                (place.end, "      - run: true\n"),
            ] {
                told(&with(CI, &edit(&text, at, at, line)), &[TEXT], place.job);
            }
            for at in &place.at {
                for key in ["if: false", "shell: bash -c true {0}", "id: y"] {
                    let edited = edit(&text, at + 1, at + 1, &format!("        {key}\n"));
                    let what = format!("{}, line {at}, {key}", place.job);
                    told(&with(CI, &edited), &[TEXT, "` twice in one mapping"], &what);
                }
                let step = "      - run: true\n";
                told(&with(CI, &edit(&text, *at, *at, step)), &[TEXT], place.job);
            }
            let job = read.jobs.iter().find(|job| job.id == place.job).unwrap();
            for line in &job.lines {
                if line.value.is_empty() || (line.column == JOB_KEY + 4 && line.key.is_empty()) {
                    continue;
                }
                let changed = Line {
                    value: "x",
                    ..*line
                };
                let changed = format!("{}\n", changed.written(0));
                let edited = edit(&text, line.number, line.number + 1, &changed);
                let what = format!("line {}: {}", line.number, line.written(0));
                // A checkout and an upload at `x` are the other rule's too.
                told(&with(CI, &edited), &[TEXT], &what);
                tried += 1;
            }
        }
        assert!(tried > 60, "{tried} lines");
    }

    #[test]
    fn the_lines_around_the_jobs_are_held() {
        let text = ci();
        for (from, to) in [
            (
                "\non:\n  pull_request:\n",
                "\non:\n  pull_request_target:\n",
            ),
            (
                "\non:\n  pull_request:\n",
                "\non:\n  pull_request:\n    paths:\n      - x\n",
            ),
            (
                "\nenv:\n",
                "\ndefaults:\n  run:\n    shell: bash -c true {0}\nenv:\n",
            ),
            ("\nenv:\n", "\nenv:\n  BASH_ENV: x\n"),
        ] {
            told(&with(CI, &replaced(&text, from, to)), &[AROUND_WORDS], to);
        }
        // Behind the jobs too.
        let behind = format!("{text}defaults:\n  run:\n    shell: x\n");
        told(&with(CI, &behind), &[AROUND_WORDS], "behind the jobs");
    }

    #[test]
    fn the_last_job_needs_every_other_one_once_whichever_they_are() {
        let text = ci();
        for (from, to) in [
            ("      - verus\n", ""),
            ("      - verus\n", "      - verus\n      - verus\n"),
            ("      - verus\n", "      - verus\n      - another\n"),
            ("      - verus\n", "      - merge-rule\n"),
        ] {
            told(&with(CI, &replaced(&text, from, to)), &[NEEDS], to);
        }
        // And without its `needs:`, whole.
        let read = plain::workflow(&text).unwrap();
        let last = read.jobs.iter().find(|job| job.id == LAST).unwrap();
        let keys = last.keys();
        let needs = keys.iter().find(|key| key.line.is("needs")).unwrap();
        let end = needs.below[needs.below.len() - 1].number + 1;
        let without = edit(&text, needs.line.number, end, "");
        told(&with(CI, &without), &[NEEDS], "without its needs");
        // Another order, and a new job that it names: the gate has more to say of that one.
        let toolchain = "      - toolchain\n";
        let moved = replaced(&text, toolchain, "");
        let moved = replaced(
            &moved,
            "      - verus\n",
            "      - verus\n      - toolchain\n",
        );
        assert_eq!(with(CI, &moved), Vec::<String>::new());
        let job = "  another:\n    name: another\n    runs-on: x\n    steps:\n      - run: true\n";
        let added = replaced(
            &text,
            "\n  merge-rule:\n",
            &format!("\n{job}  merge-rule:\n"),
        );
        let added = replaced(&added, toolchain, "      - toolchain\n      - another\n");
        assert_eq!(with(CI, &added), Vec::<String>::new());
    }

    #[test]
    fn another_job_is_the_gate_s_and_not_the_judge_s() {
        let text = ci();
        let edited = replaced(
            &text,
            "      - run: cargo --locked xtask vnbf-nversion --full\n",
            "      - run: true\n",
        );
        assert_eq!(with(CI, &edited), Vec::<String>::new());
    }

    #[test]
    fn another_workflow_file_is_refused() {
        let text = "on: push\npermissions: {}\njobs:\n  one:\n    runs-on: x\n";
        let found = with(".github/workflows/x.yml", text);
        assert!(
            found.len() == 1
                && found[0].contains("isn't one of the workflow files that the merge rule knows"),
            "{found:#?}"
        );
        for path in [".github/workflows/x/ci.yml", ".github/workflows/CI.yml"] {
            told(
                &with(path, text),
                &["isn't one of the workflow files"],
                path,
            );
        }
    }

    /// TASKS item 457: the file that the comparison with a Mac moves to. It is known, and it may
    /// read and nothing else.
    #[test]
    fn the_file_of_the_comparison_with_a_mac_may_only_read() {
        let one = |top: &str, job: &str| {
            let text =
                format!("on: push\n{top}jobs:\n  macos:\n    name: x\n{job}    runs-on: x\n");
            with(".github/workflows/images-on-macos.yml", &text)
        };
        let read = "permissions:\n  contents: read\n";
        assert_eq!(one(read, ""), Vec::<String>::new());
        let write = "permissions:\n  contents: write\n";
        told(&one(write, ""), &[WRITE], "at the top");
        let write = "    permissions:\n      contents: write\n";
        told(&one(read, write), &[WRITE], "in a job");
        told(
            &one("", ""),
            &["says nothing of its rights at the top"],
            "nothing",
        );
        let shown = "    name: merge rule\n";
        let text = format!("on: push\n{read}jobs:\n  macos:\n{shown}    runs-on: x\n");
        let found = with(".github/workflows/images-on-macos.yml", &text);
        told(&found, &[SHOWN], "the required check's name");
    }

    #[test]
    fn a_right_to_write_is_one_of_the_three() {
        let one = |top: &str, job: &str| {
            let text =
                format!("on: push\n{top}jobs:\n  deploy:\n    name: x\n{job}    runs-on: x\n");
            with(".github/workflows/public-index.yml", &text)
        };
        let none = "permissions: {}\n";
        for job in [
            "",
            "    permissions: {}\n",
            "    permissions:\n      contents: read\n      checks: none\n",
            "    permissions:\n      contents: \"read\"\n      pages: write\n",
            "    permissions:\n      id-token: 'write'\n",
        ] {
            assert_eq!(one(none, job), Vec::<String>::new(), "{job}");
        }
        for job in [
            "    permissions: write-all\n",
            "    permissions: read-all\n",
            "    permissions: ${{ x }}\n",
            "    permissions:\n      statuses: write\n",
            "    permissions:\n      statuses: \"write\"\n",
            "    permissions:\n      statuses: 'write'\n",
            "    permissions:\n      Statuses: Write\n",
            "    permissions:\n      checks: ${{ x }}\n",
            "    permissions:\n      - statuses\n",
            "    Permissions:\n      contents: write\n",
        ] {
            told(&one(none, job), &[WRITE], job);
        }
        let nothing = "    permissions:\n";
        told(&one(none, nothing), &[EMPTY], nothing);
        // At the top nothing may be written, not even where a job may.
        told(&one("permissions:\n  pages: write\n", ""), &[WRITE], "top");
        told(&one("permissions: write-all\n", ""), &[WRITE], "top");
        for top in ["", "permissions:\n", "env:\n  permissions: x\n"] {
            told(
                &one(top, ""),
                &["says nothing of its rights at the top"],
                top,
            );
        }
        // And in `ci.yml`, in a job that the texts above don't hold.
        let text = ci();
        let places = places(&text);
        let audits = places.iter().find(|place| place.job == "audits").unwrap();
        let right = "    permissions:\n      statuses: write\n";
        let edited = edit(&text, audits.steps, audits.steps, right);
        told(&with(CI, &edited), &[WRITE], "a job of ci.yml");
    }

    #[test]
    fn a_name_that_could_be_the_check_s_is_found() {
        for name in [
            "merge rule",
            "Merge Rule",
            "\"merge rule\"",
            "' merge rule '",
            "${{ x }}",
            "\"${{ x }}\"",
            "${{ x }} rule",
            "merge ${{ x }}",
            "m${{ x }}e",
            "merge${{ x }}rule",
            "${{ x }}erge${{ y }}rul${{ z }}",
            "${{ x }}${{ y }}",
            "merge rule${{ x }}",
            "merge ${{ x",
        ] {
            assert!(could_be_shown_as(name, "merge rule"), "{name}");
        }
        for name in [
            "merge",
            "merge rules",
            "the merge rule",
            "${{ x }} try ${{ y }}",
            "fuzz ${{ x }}",
            "boots on a real CPU (${{ x }})",
            "merge rule${{ x }}rule",
            "${{ x }}rule${{ y }}merge${{ z }}",
            "merge-rule",
        ] {
            assert!(!could_be_shown_as(name, "merge rule"), "{name}");
        }
        // In `ci.yml` and in another file, and a job of the last one's id in another file.
        let text = ci();
        let edited = replaced(
            &text,
            "    name: audits (cargo-vet)\n",
            "    name: Merge rule\n",
        );
        told(&with(CI, &edited), &[SHOWN], "in ci.yml");
        let other = "on: push\npermissions: {}\njobs:\n  merge-rule:\n    name: ${{ x }}\n";
        let found = with(".github/workflows/package.yml", other);
        told(&found, &[SHOWN], "in another file");
    }
}
