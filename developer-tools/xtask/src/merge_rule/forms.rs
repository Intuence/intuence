//! Tests alone (TASKS item 437): each form of an edit, put into every job of today's `ci.yml` that
//! [`shapes`] holds, and the rule that refuses it, asked for by its own words. So an edit that some
//! other rule refuses by accident doesn't pass for one that is held.

use std::fs;

use super::plain::{self, JOB_KEY, Line, STEP_KEY};
use super::tree::File;
use super::{CI, files_problems, shapes};
use crate::repo_root;

/// The words of the rules.
const HEAD: &str = "its head isn't the one in SHAPES";
const STEPS: &str = "its steps aren't the ones in SHAPES";
pub(super) const TWICE: &str = "` twice in one mapping";
pub(super) const NOT_PLAIN: &str = " isn't plain YAML, ";
pub(super) const NOT_THERE: &str = "stands where the line before it doesn't allow it";
const FETCHES: &str = "fetches something else than the change";
const TWO_HASHES: &str = "stands at two hashes";
const UPLOADS: &str = "gives the action a key that SHAPES doesn't know";

pub(super) fn ci() -> String {
    fs::read_to_string(repo_root().join(CI)).unwrap()
}

/// `text` as the file at `path`.
pub(super) fn file(path: &str, text: &str) -> File {
    File {
        path: path.to_string(),
        holds: Ok(text.as_bytes().to_vec()),
    }
}

/// What the gate says of `text` as `ci.yml`.
fn problems(text: &str) -> Vec<String> {
    files_problems(&[file(CI, text)])
}

/// One of `problems` holds one of `words`.
pub(super) fn told(problems: &[String], words: &[&str], what: &str) {
    assert!(
        problems
            .iter()
            .any(|problem| words.iter().any(|words| problem.contains(words))),
        "{what}: not {words:?}: {problems:#?}"
    );
}

/// `text` with the lines from `from` up to `to`, which stays, taken out and `with` in their place.
pub(super) fn edit(text: &str, from: usize, to: usize, with: &str) -> String {
    let mut edited = String::new();
    let mut lines = 0;
    for (at, line) in text.lines().enumerate() {
        lines = at + 1;
        if lines == from {
            edited.push_str(with);
        }
        if !(from..to).contains(&lines) {
            edited.push_str(line);
            edited.push('\n');
        }
    }
    assert!((1..=lines + 1).contains(&from), "no line {from}");
    if from == lines + 1 {
        edited.push_str(with);
    }
    edited
}

/// `text` with `from`, which it holds once, as `to`.
pub(super) fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?}");
    text.replace(from, to)
}

/// One job of `text`, by the numbers of its lines.
pub(super) struct Place<'a> {
    pub(super) job: &'a str,
    /// The line of its `steps:`.
    pub(super) steps: usize,
    /// The first line of each step.
    pub(super) at: Vec<usize>,
    /// The first line behind the last step.
    pub(super) end: usize,
    /// Each command on one line, and the last line of the first step's `with:`.
    pub(super) commands: Vec<Line<'a>>,
    pub(super) with: usize,
}

/// The jobs of `text`.
pub(super) fn places(text: &str) -> Vec<Place<'_>> {
    let lines: Vec<&str> = text.lines().collect();
    let read = plain::workflow(text).unwrap();
    read.jobs
        .iter()
        .map(|job| {
            let steps = job.steps();
            let at: Vec<usize> = steps.iter().map(|step| step[0].line.number).collect();
            let last = at[at.len() - 1];
            let behind = lines[last..]
                .iter()
                .position(|line| !line.is_empty() && !line.starts_with("     "));
            let key = |name: &str| job.keys().into_iter().find(|key| key.line.is(name));
            let with = steps[0].iter().find(|key| key.line.is("with")).unwrap();
            Place {
                job: job.id,
                steps: key("steps").unwrap().line.number,
                end: behind.map_or(lines.len(), |behind| last + behind) + 1,
                commands: job
                    .lines
                    .iter()
                    .filter(|line| line.column == STEP_KEY && line.key == "run")
                    .filter(|line| line.value != "|")
                    .copied()
                    .collect(),
                with: with.below[with.below.len() - 1].number,
                at,
            }
        })
        .collect()
}

/// The jobs of `text` that [`shapes`] holds.
fn held(text: &str) -> Vec<Place<'_>> {
    let mut places = places(text);
    places.retain(|place| !shapes::ELSEWHERE.contains(&place.job));
    assert!(places.len() > 1);
    places
}

/// The command `line` of a step with `value` in the place of its own.
pub(super) fn command(line: Line<'_>, value: &str) -> String {
    format!("{}\n", Line { value, ..line }.written(0))
}

#[test]
fn today_s_file_is_as_the_lists_say() {
    assert_eq!(problems(&ci()), Vec::<String>::new());
}

#[test]
fn a_key_more_on_any_step_is_refused() {
    let text = ci();
    for place in held(&text) {
        for at in &place.at {
            for key in [
                "if: false",
                "if: ${{ github.event_name == 'push' }}",
                "continue-on-error: true",
                "shell: bash -c true {0}",
                "id: x",
                "working-directory: x",
                "env:\n          BASH_ENV: x",
                "with:\n          ref: x",
            ] {
                let edited = edit(&text, at + 1, at + 1, &format!("        {key}\n"));
                let what = format!("{}, line {at}, {key}", place.job);
                told(&problems(&edited), &[STEPS, TWICE, UPLOADS], &what);
            }
            for (key, words) in [
                ("\"if\": false", NOT_PLAIN),
                ("? if\n        : false", NOT_PLAIN),
                ("<<: *x", NOT_PLAIN),
                ("env: {BASH_ENV: x}", NOT_PLAIN),
            ] {
                let edited = edit(&text, at + 1, at + 1, &format!("        {key}\n"));
                told(&problems(&edited), &[words], place.job);
            }
        }
    }
}

#[test]
fn another_command_in_any_step_is_refused() {
    let text = ci();
    for place in held(&text) {
        for line in &place.commands {
            let number = line.number;
            for value in [
                "echo done".to_string(),
                format!("{} || true", line.value),
                format!("true # {}", line.value),
            ] {
                let edited = edit(&text, number, number + 1, &command(*line, &value));
                told(
                    &problems(&edited),
                    &[STEPS],
                    &format!("{}, {value}", place.job),
                );
            }
            for more in [
                "          || true\n",
                "\n          || true\n",
                "          - x\n",
            ] {
                let edited = edit(&text, number + 1, number + 1, more);
                told(
                    &problems(&edited),
                    &[NOT_THERE],
                    &format!("{}, {more}", place.job),
                );
            }
        }
    }
}

#[test]
fn a_step_taken_out_written_twice_or_moved_is_refused() {
    let text = ci();
    let shown = |place: &Place<'_>| {
        let shape = shapes::steps_of(place.job);
        assert_eq!(shape.len(), place.at.len(), "{}", place.job);
        shape
    };
    let mut alike = 0;
    for place in held(&text) {
        let ends: Vec<usize> = place.at[1..].iter().copied().chain([place.end]).collect();
        let step = |n: usize| {
            text.lines()
                .skip(place.at[n] - 1)
                .take(ends[n] - place.at[n])
                .fold(String::new(), |step, line| step + line + "\n")
        };
        for (n, at) in place.at.iter().enumerate() {
            let what = format!("{}, line {at}", place.job);
            told(&problems(&edit(&text, *at, ends[n], "")), &[STEPS], &what);
            told(&problems(&edit(&text, *at, *at, &step(n))), &[STEPS], &what);
            if n + 1 < ends.len() {
                let moved = edit(&text, *at, ends[n + 1], &(step(n + 1) + &step(n)));
                if shown(&place)[n] == shown(&place)[n + 1] {
                    // Two scripts of several lines, whose text the list doesn't hold.
                    assert!(shown(&place)[n].starts_with("a block"), "{what}");
                    assert!(problems(&moved).is_empty(), "{what}");
                    alike += 1;
                } else {
                    told(&problems(&moved), &[STEPS], &what);
                }
            }
        }
    }
    assert_eq!(
        alike, 4,
        "pairs of neighbours that the list can't tell apart"
    );
}

#[test]
fn a_new_step_is_refused_wherever_it_stands() {
    let text = ci();
    for place in held(&text) {
        for at in place.at.iter().chain([&place.end]) {
            for step in [
                "      - run: echo \"BASH_ENV=x\" >> \"$GITHUB_ENV\"\n",
                "      - run: |\n          x\n",
                "      - name: x\n",
                "      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333\n        with:\n          path: .\n",
            ] {
                let edited = edit(&text, *at, *at, step);
                told(
                    &problems(&edited),
                    &[STEPS],
                    &format!("{}, {step}", place.job),
                );
            }
        }
    }
}

#[test]
fn a_key_more_on_any_job_is_refused() {
    let text = ci();
    for place in held(&text) {
        // Above its steps, below them, and below them behind a comment of another column.
        for (at, before) in [(place.steps, ""), (place.end, ""), (place.end, "\n  # x\n")] {
            for key in [
                "defaults:\n      run:\n        shell: bash -c true {0}",
                "defaults:\n      run:\n        working-directory: x",
                "container: x",
                "services: {}",
                "environment: x",
                "env:\n      BASH_ENV: x",
                "env:\n      PATH: x",
                "permissions: {}",
                "outputs:\n      x: y",
                "strategy:\n      matrix:\n        x: [a]",
                "runs-on: self-hosted",
                "continue-on-error: true",
            ] {
                let edited = edit(&text, at, at, &format!("{before}    {key}\n"));
                let what = format!("{}, line {at}, {key}", place.job);
                told(&problems(&edited), &[HEAD, TWICE], &what);
            }
            let braces = format!("{before}    defaults: {{run: {{shell: x}}}}\n");
            told(
                &problems(&edit(&text, at, at, &braces)),
                &[NOT_PLAIN],
                place.job,
            );
        }
        let read = plain::workflow(&text).unwrap();
        let job = read.jobs.iter().find(|job| job.id == place.job).unwrap();
        let runs_on = job.keys().into_iter().find(|key| key.line.is("runs-on"));
        let line = runs_on.unwrap().line;
        assert_eq!(line.column, JOB_KEY);
        let edited = edit(
            &text,
            line.number,
            line.number + 1,
            &command(line, "self-hosted"),
        );
        told(&problems(&edited), &[HEAD], place.job);
    }
}

#[test]
fn a_matrix_and_an_environment_are_held() {
    let text = ci();
    let runners = "        runner: [ubuntu-24.04, ubuntu-26.04]\n";
    let targets = "        target:\n";
    let accel = "      INTUENCE_QEMU_ACCEL: kvm\n";
    for (from, to) in [
        (runners, "        runner: [ubuntu-24.04]\n".to_string()),
        (
            runners,
            format!("{runners}        exclude:\n          - runner: ubuntu-26.04\n"),
        ),
        (
            runners,
            format!("{runners}        include:\n          - runner: x\n"),
        ),
        ("          - vcbor_built\n", String::new()),
        (
            targets,
            format!("        exclude:\n          - target: aml\n{targets}"),
        ),
        (accel, "      INTUENCE_QEMU_ACCEL: tcg\n".to_string()),
        (
            accel,
            format!("{accel}      INTUENCE_BOOT_TEST_ONLY: program\n"),
        ),
    ] {
        told(&problems(&replaced(&text, from, &to)), &[HEAD], &to);
    }
    for (from, to) in [
        (
            "          INTUENCE_BOOT_TEST_ONLY: kernel boot\n",
            "          INTUENCE_BOOT_TEST_ONLY: program\n",
        ),
        (
            "        timeout-minutes: 80\n",
            "        timeout-minutes: 8\n",
        ),
        ("          path: processor\n", "          path: .\n"),
        ("          merge-multiple: true\n", "          run-id: 1\n"),
    ] {
        told(&problems(&replaced(&text, from, to)), &[STEPS], to);
    }
}

#[test]
fn a_checkout_of_something_else_is_refused_in_every_job() {
    let text = ci();
    for place in places(&text) {
        for key in ["ref: main", "repository: x/y", "path: x", "token: x"] {
            let line = format!("          {key}\n");
            let edited = edit(&text, place.with + 1, place.with + 1, &line);
            told(
                &problems(&edited),
                &[FETCHES],
                &format!("{}, {key}", place.job),
            );
        }
        // Without its `with:`, whose lines stand below the step's first.
        let edited = edit(&text, place.at[0] + 1, place.with + 1, "");
        told(&problems(&edited), &[FETCHES], place.job);
    }
    for place in held(&text) {
        // One of the two texts in the place of the other.
        let edited = if place.job == "coverage" {
            edit(&text, place.with, place.with + 1, "")
        } else {
            let line = "          fetch-depth: 0\n";
            edit(&text, place.with + 1, place.with + 1, line)
        };
        told(&problems(&edited), &[STEPS], place.job);
    }
}

#[test]
fn an_upload_takes_no_key_that_the_list_doesn_t_know() {
    let text = ci();
    let path = "          path: target/xtask/deny\n";
    for key in ["archive: false", "include-hidden-files: true", "path:"] {
        let to = if key == "path:" {
            "          path:\n            x: y\n".to_string()
        } else {
            format!("{path}          {key}\n")
        };
        told(&problems(&replaced(&text, path, &to)), &[UPLOADS], key);
    }
}

/// What the lists leave open, and whoever reads a change has to look at.
#[test]
fn what_stays_open_passes() {
    let text = ci();
    // Another hash for an action in every place at once; `ci.yml` has this one in one place.
    let download = "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333";
    let other = format!("actions/download-artifact@{}", "a".repeat(40));
    let moved = replaced(&text, download, &other);
    assert_eq!(problems(&moved), Vec::<String>::new());
    // With today's hash in another file, it's refused.
    let again = format!(
        "on: push\npermissions: {{}}\njobs:\n  one:\n    runs-on: x\n    steps:\n      - uses: {download}\n"
    );
    told(
        &files_problems(&[
            file(CI, &moved),
            file(".github/workflows/package.yml", &again),
        ]),
        &[TWO_HASHES],
        "in one place alone",
    );
    for (from, to) in [
        // A line in a script of several, and a value below the `with:` of an upload.
        ("          flex --version\n", "          true\n"),
        ("          path: target/verus\n", "          path: x\n"),
        // A step's name, a job's, and a time on a step that fails when it runs out.
        ("      - name: Install Verus\n", "      - name: x\n"),
        ("    name: audits (cargo-vet)\n", "    name: x\n"),
        (
            "      - name: Install Verus\n",
            "      - name: Install Verus\n        timeout-minutes: 5\n",
        ),
    ] {
        assert_eq!(
            problems(&replaced(&text, from, to)),
            Vec::<String>::new(),
            "{to}"
        );
    }
}
