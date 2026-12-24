//! What each job of `ci.yml` holds (TASKS item 437): [`SHAPES`], its head and its steps in order.
//!
//! A step that is skipped, that may fail and count as passed, or that runs in another shell leaves
//! its job green without its work done. So the list holds every step, not only the commands that
//! matter, and one that is added, taken out or moved is refused as well as one that is changed.
//!
//! - **A step is one line of the list:** its command, `a block` for a script of several lines, or
//!   its action without the hash; and behind it in brackets every key that it has besides, with
//!   its value. A key nobody thought of shows there too, so no list of allowed keys is needed.
//! - **What doesn't show:** a step's `name:`, and its `timeout-minutes:` unless the step may fail
//!   and count as passed; a block's text; the hash of an action, which
//!   [`super::tree::action_problems`] looks at; and the values below the `with:` of an upload,
//!   whose keys are [`UPLOAD_KEYS`].
//! - **A job's head** is every line of it but its `name:`, `needs:`, `if:`, `timeout-minutes:` and
//!   steps. `needs:` and `if:` are [`super::job_problems`]'s.
//!
//! The jobs of [`ELSEWHERE`] are held elsewhere.

use super::plain::{JOB_KEY, Job, Key, Line, STEP_KEY, Workflow};

/// What one job holds.
pub(super) struct Shape {
    job: &'static str,
    /// The lines of its head, as they stand in the file but four columns further left.
    head: &'static [&'static str],
    /// Its steps in order, each as [`step_line`] writes it.
    steps: &'static [&'static str],
}

/// The jobs that are held elsewhere, line by line: the four whose result decides, by the last
/// job's judge, and `kani`, by `kani.rs`'s gate.
pub(super) const ELSEWHERE: &[&str] = &["changes", "check", super::SITE_JOB, "kani", super::LAST];

/// The keys of a job that are not its head's.
const NOT_HEAD: &[&str] = &["name", "needs", "if", "timeout-minutes", "steps"];

const UPLOAD: &str = "actions/upload-artifact";
/// What may stand below the `with:` of an upload.
const UPLOAD_KEYS: &[&str] = &[
    "name",
    "path",
    "if-no-files-found",
    "retention-days",
    "overwrite",
];

const LINUX: &[&str] = &["runs-on: ubuntu-24.04"];
const FETCH: &str = "actions/checkout (with: {persist-credentials: false})";
const FETCH_WITH_HISTORY: &str =
    "actions/checkout (with: {persist-credentials: false, fetch-depth: 0})";
const RUST: &str = "bash .github/ci/install-rust.sh";
const QEMU: &str = "bash .github/ci/install-qemu.sh";
const REPORT: &str = "a block (if: ${{ !cancelled() }})";
const KEEP: &str = "actions/upload-artifact (if: always(), continue-on-error: true)";
const KEEP_UNLESS_CANCELLED: &str =
    "actions/upload-artifact (if: ${{ !cancelled() }}, continue-on-error: true)";
const KEEP_WHEN_FAILED: &str = "actions/upload-artifact (if: failure(), continue-on-error: true)";
const UNCHANGED: &str = "bash .github/ci/checkout-unchanged.sh";

/// Every job of `ci.yml` but those of [`ELSEWHERE`], in the file's order. Whoever changes a step
/// changes its line here, in the same pull request.
pub(super) const SHAPES: &[Shape] = &[
    Shape {
        job: "toolchain",
        head: LINUX,
        steps: &[
            FETCH,
            RUST,
            "bash developer-tools/toolchain/verify.sh --report \"$RUNNER_TEMP/VERIFICATION.md\"",
            REPORT,
            UNCHANGED,
        ],
    },
    Shape {
        job: "images-on-macos",
        head: &["runs-on: macos-26"],
        steps: &[
            FETCH,
            RUST,
            "cargo --locked xtask reproducible-gate",
            KEEP,
            "actions/download-artifact (with: {name: reproducible-gate-files, path: ${{ runner.temp }}/linux-files})",
            "cargo --locked xtask reproducible-compare \"$RUNNER_TEMP/linux-files\"",
            UNCHANGED,
        ],
    },
    Shape {
        job: "boot-software-cpu",
        head: LINUX,
        steps: &[
            FETCH,
            RUST,
            QEMU,
            "cargo --locked xtask boot-matrix",
            "cargo --locked xtask boot-test (env: {INTUENCE_BOOT_TEST_ONLY: program})",
            KEEP_WHEN_FAILED,
        ],
    },
    Shape {
        job: "boot-real-cpu",
        head: &[
            "strategy:",
            "  fail-fast: false",
            "  matrix:",
            "    runner: [ubuntu-24.04, ubuntu-26.04]",
            "runs-on: ${{ matrix.runner }}",
            "env:",
            "  INTUENCE_QEMU_ACCEL: kvm",
        ],
        steps: &[
            FETCH,
            "bash .github/ci/processor-report.sh \"processor/${{ matrix.runner }}\" (env: {RUNNER_LABEL: ${{ matrix.runner }}})",
            UPLOAD,
            RUST,
            QEMU,
            "bash .github/ci/enable-kvm.sh",
            "cargo --locked xtask boot-matrix",
            "cargo --locked xtask boot-test (if: ${{ !cancelled() }}, env: {INTUENCE_QEMU_CPU: host, INTUENCE_QEMU_SMP: 4, INTUENCE_BOOT_TEST_ONLY: kernel boot})",
            KEEP_WHEN_FAILED,
        ],
    },
    Shape {
        job: "windows-firmware-script",
        head: &["runs-on: windows-2025"],
        steps: &[
            FETCH,
            "a block (shell: pwsh)",
            "a block (shell: pwsh)",
            "bash .github/ci/checkout-unchanged.sh (shell: bash)",
        ],
    },
    Shape {
        job: "processors",
        head: &[
            "runs-on: ubuntu-24.04",
            "permissions:",
            "  contents: read",
            "  actions: read",
        ],
        steps: &[
            FETCH,
            "actions/download-artifact (with: {pattern: processor-*, path: processor, merge-multiple: true})",
            "bash .github/ci/boot-step-durations.sh \"$RUNNER_TEMP/boot-step\" (env: {GH_TOKEN: ${{ github.token }}})",
            "bash .github/ci/processor-coverage.sh processor \"$RUNNER_TEMP/boot-step\"",
        ],
    },
    Shape {
        job: "fuzz",
        head: &[
            "runs-on: ubuntu-24.04",
            "strategy:",
            "  fail-fast: false",
            "  max-parallel: 4",
            "  matrix:",
            "    target:",
            "      - vnbf_image",
            "      - vnbf_image_built",
            "      - loader_place",
            "      - vcbor",
            "      - vcbor_built",
            "      - signature",
            "      - signature_built",
            "      - aml",
            "      - aml_built",
            "      - mldsa65",
            "      - acpi_tables",
            "      - acpi_tables_built",
            "      - spcr",
            "      - nvme",
            "      - virtio",
            "      - virtqueue",
            "      - pci",
            "      - net_echo",
            "      - net_udp",
            "      - net_arp",
            "      - dhcp_frame",
            "      - dhcp_client",
            "      - tftp_packet",
            "      - tftp_download",
            "      - font",
            "      - outline",
            "      - text_engine",
            "env:",
            "  TARGET: ${{ matrix.target }}",
        ],
        steps: &[
            FETCH,
            RUST,
            "bash .github/ci/install-cargo-fuzz.sh",
            "a block (shell: bash)",
            "cargo --locked xtask fuzz audit \"$RUNNER_TEMP/fuzz-job-output.txt\" (if: always())",
            "actions/upload-artifact (if: failure() || cancelled(), continue-on-error: true)",
            UNCHANGED,
        ],
    },
    Shape {
        job: "vnbf-nversion",
        head: LINUX,
        steps: &[
            FETCH,
            RUST,
            "cargo --locked xtask vnbf-nversion --full",
            KEEP_WHEN_FAILED,
            UNCHANGED,
        ],
    },
    Shape {
        job: "coverage",
        head: LINUX,
        steps: &[
            FETCH_WITH_HISTORY,
            "bash .github/ci/processor-report.sh (env: {RUNNER_LABEL: coverage})",
            RUST,
            "cargo --locked xtask coverage (continue-on-error: true, timeout-minutes: 80)",
            REPORT,
            KEEP_UNLESS_CANCELLED,
            UNCHANGED,
        ],
    },
    Shape {
        job: "supply-chain",
        head: LINUX,
        steps: &[
            FETCH,
            RUST,
            "bash .github/ci/install-cargo-deny.sh",
            "cargo --locked xtask deny",
            REPORT,
            KEEP_UNLESS_CANCELLED,
            UNCHANGED,
        ],
    },
    Shape {
        job: "audits",
        head: LINUX,
        steps: &[
            FETCH,
            RUST,
            "bash .github/ci/install-cargo-vet.sh",
            "cargo --locked xtask vet",
            REPORT,
            KEEP_UNLESS_CANCELLED,
            UNCHANGED,
        ],
    },
    Shape {
        job: "aml-oracle",
        head: &[
            "runs-on: ubuntu-24.04",
            "env:",
            "  ACPICA_URL: https://github.com/open-acpica/acpica/releases/download/20260930/acpica-unix-20260930.tar.gz",
            "  ACPICA_SHA256: aa18901b92e30749be0edc3081c8d550c61fce4fa37546fc6a65d367a4ae71a5",
            "  BLOCKS: target/aml-oracle/blocks",
        ],
        steps: &[
            FETCH,
            RUST,
            "cargo --locked xtask aml-oracle write \"$BLOCKS\"",
            QEMU,
            "cargo --locked xtask aml-oracle qemu \"$BLOCKS\"",
            "a block",
            "a block",
            "a block",
            "a block",
            "cargo --locked xtask aml-oracle compare \"$BLOCKS\"",
            "a block (if: failure())",
            UNCHANGED,
        ],
    },
    Shape {
        job: super::VERUS_JOB,
        head: LINUX,
        steps: &[
            FETCH,
            "bash .github/ci/install-verus.sh",
            "bash .github/ci/verus.sh",
            KEEP,
            UNCHANGED,
        ],
    },
];

/// What in `ci`, the workflow `ci.yml`, is not as [`SHAPES`] says.
pub(super) fn problems(ci: &Workflow<'_>) -> Vec<String> {
    let mut problems = Vec::new();
    for job in &ci.jobs {
        if ELSEWHERE.contains(&job.id) {
            continue;
        }
        let mut problem = |what: String| {
            problems.push(format!(
                "{}: job `{}`: {what} (developer-tools/xtask/src/merge_rule/shapes.rs)",
                super::CI,
                job.id
            ));
        };
        let Some(shape) = SHAPES.iter().find(|shape| shape.job == job.id) else {
            problem("it isn't in SHAPES".to_string());
            continue;
        };
        if let Some(place) = difference(&head(job), shape.head) {
            problem(format!("its head isn't the one in SHAPES: {place}"));
        }
        let steps = job.steps();
        let lines: Vec<String> = steps.iter().map(|step| step_line(step)).collect();
        if let Some(place) = difference(&lines, shape.steps) {
            problem(format!("its steps aren't the ones in SHAPES: {place}"));
        }
        for line in steps.iter().flat_map(|step| unknown_upload_keys(step)) {
            problem(format!(
                "line {} gives the action a key that SHAPES doesn't know: `{}`",
                line.number,
                line.written(STEP_KEY + 2)
            ));
        }
    }
    problems
}

/// The lines of `job`'s head, four columns further left.
fn head(job: &Job<'_>) -> Vec<String> {
    job.keys()
        .iter()
        .filter(|key| !NOT_HEAD.contains(&key.line.key))
        .flat_map(|key| std::iter::once(&key.line).chain(key.below))
        .map(|line| line.written(JOB_KEY))
        .collect()
}

/// A step's action without its hash, if it has one.
fn action<'a>(step: &[Key<'_, 'a>]) -> Option<&'a str> {
    let uses = step.iter().find(|key| key.line.key == "uses")?;
    uses.line.value.split('@').next()
}

/// `step` in one line: what it runs, and in brackets every key that it has besides.
fn step_line(step: &[Key<'_, '_>]) -> String {
    let may_fail = step.iter().any(|key| key.line.is("continue-on-error"));
    let mut what = None;
    let mut besides = Vec::new();
    for key in step {
        let Line {
            key: name, value, ..
        } = key.line;
        let alone = key.below.is_empty();
        match name {
            "name" if alone => {}
            "timeout-minutes" if alone && !may_fail => {}
            "run" if alone && what.is_none() => {
                what = Some(if value == "|" { "a block" } else { value });
            }
            "uses" if alone && what.is_none() => what = action(step),
            "with" if value.is_empty() && action(step) == Some(UPLOAD) => {}
            _ if alone => besides.push(format!("{name}: {value}")),
            _ => {
                let below: Vec<String> = key
                    .below
                    .iter()
                    .map(|line| line.written(STEP_KEY + 2))
                    .collect();
                besides.push(format!("{name}: {{{}}}", below.join(", ")));
            }
        }
    }
    let what = what.unwrap_or("nothing");
    if besides.is_empty() {
        what.to_string()
    } else {
        format!("{what} ({})", besides.join(", "))
    }
}

/// The lines below the `with:` of `step`, if it is an upload, that are none of [`UPLOAD_KEYS`] with
/// a value.
fn unknown_upload_keys<'a>(step: &[Key<'_, 'a>]) -> Vec<Line<'a>> {
    if action(step) != Some(UPLOAD) {
        return Vec::new();
    }
    step.iter()
        .filter(|key| key.line.key == "with")
        .flat_map(|key| key.below)
        .filter(|line| {
            let known = line.column == STEP_KEY + 2 && UPLOAD_KEYS.contains(&line.key);
            line.entry || !known || line.value.is_empty()
        })
        .copied()
        .collect()
}

/// The first place where `found` is not as `wanted`, in words; nothing if they are the same.
pub(super) fn difference(found: &[String], wanted: &[&str]) -> Option<String> {
    let at = (0..found.len().max(wanted.len()))
        .find(|at| found.get(*at).map(String::as_str) != wanted.get(*at).copied())?;
    let shown = |line: Option<&str>| {
        line.map_or_else(
            || "nothing".to_string(),
            |line| format!("`{}`", line.trim()),
        )
    };
    Some(format!(
        "number {} is {}, and has to be {}",
        at + 1,
        shown(found.get(at).map(String::as_str)),
        shown(wanted.get(at).copied())
    ))
}

/// The steps that the list has for `job`.
#[cfg(test)]
pub(super) fn steps_of(job: &str) -> &'static [&'static str] {
    let shape = SHAPES.iter().find(|shape| shape.job == job);
    shape.map_or(&[], |shape| shape.steps)
}

#[cfg(test)]
mod tests {
    use super::super::{JOBS, forms, plain};
    use super::*;

    /// The one step of a job whose steps are `lines`, as the list writes it.
    fn line(lines: &str) -> String {
        let text = format!("on: push\njobs:\n  one:\n    steps:\n{lines}");
        let workflow = plain::workflow(&text).unwrap();
        let steps = workflow.jobs[0].steps();
        assert_eq!(steps.len(), 1, "{lines}");
        step_line(&steps[0])
    }

    #[test]
    fn every_job_is_held_once_here_or_elsewhere() {
        for (job, _) in JOBS {
            let here = SHAPES.iter().filter(|shape| shape.job == *job).count();
            let elsewhere = ELSEWHERE.iter().filter(|other| *other == job).count();
            assert_eq!(here + elsewhere, 1, "{job}");
        }
        assert_eq!(SHAPES.len() + ELSEWHERE.len(), JOBS.len());
    }

    #[test]
    fn a_step_s_line_shows_every_key_but_a_name_and_a_time_that_does_no_harm() {
        for (step, wanted) in [
            ("      - run: a b\n", "a b"),
            ("      - name: x\n        run: a # why\n", "a"),
            (
                "      - name: x\n        timeout-minutes: 5\n        run: a\n",
                "a",
            ),
            (
                "      - continue-on-error: true\n        timeout-minutes: 5\n        run: a\n",
                "a (continue-on-error: true, timeout-minutes: 5)",
            ),
            ("      - id: x\n        run: a\n", "a (id: x)"),
            ("      - run: |\n          a\n", "a block"),
            (
                "      - shell: bash\n        run: |\n          a\n",
                "a block (shell: bash)",
            ),
            (
                "      - if: b\n        env:\n          A: c\n          B: d\n        run: a\n",
                "a (if: b, env: {A: c, B: d})",
            ),
            (
                "      - run: a\n        nobody-knows: b\n",
                "a (nobody-knows: b)",
            ),
            ("      - run: a\n        uses: b/c@d\n", "a (uses: b/c@d)"),
            ("      - name: x\n", "nothing"),
            ("      - uses: a/b@c\n", "a/b"),
            (
                "      - uses: a/b@c\n        with:\n          d: e\n",
                "a/b (with: {d: e})",
            ),
            (
                "      - uses: actions/upload-artifact@c\n        with:\n          d: e\n",
                "actions/upload-artifact",
            ),
        ] {
            assert_eq!(line(step), wanted, "{step}");
        }
    }

    #[test]
    fn the_first_difference_is_named() {
        let found = ["a".to_string(), "b".to_string()];
        assert_eq!(difference(&found, &["a", "b"]), None);
        for (wanted, what) in [
            (&["a", "c"][..], "number 2 is `b`, and has to be `c`"),
            (&["a"][..], "number 2 is `b`, and has to be nothing"),
            (
                &["a", "b", "c"][..],
                "number 3 is nothing, and has to be `c`",
            ),
        ] {
            assert_eq!(difference(&found, wanted).as_deref(), Some(what));
        }
    }

    #[test]
    fn a_job_that_has_no_shape_is_refused() {
        let text = "on: push\njobs:\n  another:\n    steps:\n      - run: true\n";
        let found = problems(&plain::workflow(text).unwrap());
        assert!(
            found.len() == 1 && found[0].contains("job `another`: it isn't in SHAPES"),
            "{found:#?}"
        );
        assert!(problems(&plain::workflow(&forms::ci()).unwrap()).is_empty());
    }
}
