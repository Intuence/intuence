//! The comparisons with a Mac, which no merge waits for (TASKS item 457; owner item 640).
//!
//! The last job of `ci.yml` asks for no result of theirs. So a step that is skipped there, or an
//! event that is gone, would show nowhere, and an alpha is published only when they passed on its
//! commit. The gate holds them as text, a script's lines too: every line but the empty ones and
//! the comments. Whoever changes one changes it here, in the same pull request.
//!
//! - **The workflow of the images** is held whole.
//! - **The workflow of the package,** in parts: what stands outside its jobs, since a `defaults:`
//!   or an `env:` there reaches every one of them; both comparisons; and the three jobs whose
//!   numbers they compare.
//!
//! **What isn't held there:** its events and their lists of paths, its job `loader-wait`, and its
//! job `windows`, whose number is printed and not compared.
//!
//! The judge of a pull request doesn't look at them. It holds what decides a merge, and these
//! decide none.

use super::plain::{keys, workflow};
use super::shapes::difference;
use super::tree::File;

/// The workflow that makes the images on two hosts and compares them. It is held whole.
const IMAGES: &str = ".github/workflows/images-on-macos.yml";
const IMAGES_TEXT: &str = r#"name: Images on macOS
on:
  pull_request:
    paths-ignore:
      - "*.md"
      - "docs/**/*.md"
      - assets/badges/requirements-done.svg
      - developer-tools/public-index/**
  push:
    branches: [main]
    paths-ignore:
      - "*.md"
      - "docs/**/*.md"
      - assets/badges/requirements-done.svg
      - developer-tools/public-index/**
  workflow_dispatch:
permissions:
  contents: read
concurrency:
  group: images-on-macos-${{ github.event.pull_request.number || github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}
jobs:
  linux:
    name: the images on a Linux host
    runs-on: ubuntu-24.04
    timeout-minutes: 45
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Install the pinned Rust toolchain
        run: bash .github/ci/install-rust.sh
      - run: cargo --locked xtask reproducible-gate
      - name: Keep the files the reproducible-build gate read
        if: always()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: reproducible-gate-files
          path: target/xtask/reproducible/files
          if-no-files-found: error
          retention-days: 7
          overwrite: true
      - name: The job left the checkout as committed
        run: bash .github/ci/checkout-unchanged.sh
  macos:
    name: the images on a macOS host, compared with the Linux host's
    needs: linux
    runs-on: macos-26
    timeout-minutes: 45
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Install the pinned Rust toolchain
        run: bash .github/ci/install-rust.sh
      - run: cargo --locked xtask reproducible-gate
      - name: Keep the files the reproducible-build gate read
        if: always()
        continue-on-error: true
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: reproducible-gate-files-macos
          path: target/xtask/reproducible/files
          if-no-files-found: warn
          retention-days: 7
          overwrite: true
      - name: Fetch the files the Linux job kept
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: reproducible-gate-files
          path: ${{ runner.temp }}/linux-files
      - name: Compare this host's files with the Linux host's
        run: cargo --locked xtask reproducible-compare "$RUNNER_TEMP/linux-files"
      - name: The job left the checkout as committed
        run: bash .github/ci/checkout-unchanged.sh
"#;

/// The workflow that starts the package.
const PACKAGE: &str = ".github/workflows/package.yml";

/// What it has outside its jobs, wherever that stands, without what stands below `on:`.
const PACKAGE_AROUND: &str = "name: Test the package
on:
permissions:
  contents: read
concurrency:
  group: package-${{ github.event.pull_request.number || github.ref }}
  cancel-in-progress: ${{ github.event_name == 'pull_request' }}
env:
  INTUENCE_BOOT_TEST_TIMEOUT: 600
";

/// Its jobs that are held: the three that make the numbers, and the two that compare them.
const PACKAGE_JOBS: &[(&str, &str)] = &[
    (
        "linux",
        "  linux:
    name: Linux, with the QEMU the boot tests are pinned to
    runs-on: ubuntu-24.04
    timeout-minutes: 60
    outputs:
      sha256: ${{ steps.package.outputs.sha256 }}
    env:
      INTUENCE_QEMU_ACCEL: kvm
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Install the pinned Rust toolchain
        run: bash .github/ci/install-rust.sh
      - name: Build QEMU
        run: bash .github/ci/install-qemu.sh
      - name: Let this job use KVM
        run: bash .github/ci/enable-kvm.sh
      - name: Start the package as a tester would
        id: package
        run: bash .github/ci/package-test.sh
      - name: A refused start stays past the firmware's watchdog
        run: cargo --locked xtask boot-loader-hold
      - name: The job left the checkout as committed
        run: bash .github/ci/checkout-unchanged.sh
",
    ),
    (
        "ubuntu",
        "  ubuntu:
    name: Linux, with Ubuntu's own QEMU and firmware
    runs-on: ubuntu-24.04
    timeout-minutes: 45
    outputs:
      sha256: ${{ steps.package.outputs.sha256 }}
    env:
      INTUENCE_QEMU_ACCEL: kvm
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Install the pinned Rust toolchain
        run: bash .github/ci/install-rust.sh
      - name: Install the packages START-HERE.txt names, from Ubuntu's archive alone
        run: |
          bash .github/ci/apt-ubuntu.sh update
          bash .github/ci/apt-ubuntu.sh install -y qemu-system-x86 qemu-system-gui ovmf
      - name: Let this job use KVM
        run: bash .github/ci/enable-kvm.sh
      - name: Start the package as a tester would
        id: package
        run: bash .github/ci/package-test.sh
      - name: The job left the checkout as committed
        run: bash .github/ci/checkout-unchanged.sh
",
    ),
    (
        "macos",
        "  macos:
    name: macOS, with Homebrew's QEMU
    runs-on: macos-26
    timeout-minutes: 60
    outputs:
      sha256: ${{ steps.package.outputs.sha256 }}
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
          fetch-depth: 0
      - name: Install the pinned Rust toolchain
        run: bash .github/ci/install-rust.sh
      - name: Install Homebrew's QEMU, as START-HERE.txt says
        run: |
          brew --version
          brew install qemu
          brew list --versions qemu
      - name: Start the package as a tester would
        id: package
        run: bash .github/ci/package-test.sh
      - name: The tests of the library that signs
        run: cargo test --locked --package vnbf-pack --lib
      - name: The job left the checkout as committed
        run: bash .github/ci/checkout-unchanged.sh
",
    ),
    (
        "same-bytes",
        r#"  same-bytes:
    name: the same bytes in both Linux jobs, and what Windows made
    needs: [linux, ubuntu, windows]
    if: ${{ !cancelled() }}
    runs-on: ubuntu-24.04
    timeout-minutes: 5
    permissions: {}
    steps:
      - name: Compare the packages' SHA-256
        env:
          LINUX: ${{ needs.linux.outputs.sha256 }}
          UBUNTU: ${{ needs.ubuntu.outputs.sha256 }}
          WINDOWS: ${{ needs.windows.outputs.sha256 }}
        run: |
          case $WINDOWS in
            '') windows="none, since its job failed" ;;
            "$LINUX") windows="$WINDOWS, the same as Linux's" ;;
            *) windows="$WINDOWS, not the same as Linux's" ;;
          esac
          printf '%s\n' "Linux: $LINUX" "Ubuntu: $UBUNTU" "Windows: $windows" |
            tee -a "$GITHUB_STEP_SUMMARY"
          if [ -z "$LINUX" ] || [ -z "$UBUNTU" ]; then
            echo "::error::a job gave no number, so the packages cannot be compared: look at that job" >&2
            exit 1
          fi
          if [ "$LINUX" != "$UBUNTU" ]; then
            echo "::error::the hosts made different packages" >&2
            exit 1
          fi
"#,
    ),
    (
        "same-bytes-mac",
        r#"  same-bytes-mac:
    name: the same bytes on a Mac
    needs: [linux, macos]
    runs-on: ubuntu-24.04
    timeout-minutes: 5
    permissions: {}
    steps:
      - name: Compare the packages' SHA-256
        env:
          LINUX: ${{ needs.linux.outputs.sha256 }}
          MACOS: ${{ needs.macos.outputs.sha256 }}
        run: |
          printf '%s\n' "Linux: $LINUX" "macOS: $MACOS" | tee -a "$GITHUB_STEP_SUMMARY"
          if [ -z "$LINUX" ] || [ -z "$MACOS" ]; then
            echo "::error::a job gave no number, so the packages cannot be compared: look at that job" >&2
            exit 1
          fi
          if [ "$LINUX" != "$MACOS" ]; then
            echo "::error::the hosts made different packages" >&2
            exit 1
          fi
"#,
    ),
];

/// What in `files`, those under `.github/`, isn't as the texts say.
pub(super) fn problems(files: &[File]) -> Vec<String> {
    let images = text(files, IMAGES).map(|text| lines(text).map(str::to_string).collect());
    let package = text(files, PACKAGE);
    let mut parts = vec![
        (IMAGES.to_string(), images, IMAGES_TEXT),
        (
            format!("{PACKAGE}, outside its jobs,"),
            package.and_then(around),
            PACKAGE_AROUND,
        ),
    ];
    for &(id, wanted) in PACKAGE_JOBS {
        let found = package.and_then(|text| job(text, id));
        parts.push((format!("{PACKAGE}, job `{id}`,"), found, wanted));
    }
    parts
        .into_iter()
        .filter_map(|(what, found, wanted)| {
            let wanted: Vec<&str> = wanted.lines().collect();
            let place = match found {
                Some(found) => difference(&found, &wanted)?,
                None => "it isn't there as plain text".to_string(),
            };
            Some(format!(
                "{what} isn't the text that the merge rule knows: {place} (developer-tools/xtask/src/merge_rule/macs.rs)"
            ))
        })
        .collect()
}

/// The file at `path`, if it is there as text.
fn text<'a>(files: &'a [File], path: &str) -> Option<&'a str> {
    let file = files.iter().find(|file| file.path == path)?;
    std::str::from_utf8(file.holds.as_ref().ok()?).ok()
}

/// What the workflow `text` has outside its jobs, in front of them, between them and behind them,
/// without its events: each key of its own, and what stands below it. Nothing if the file can't be
/// read plainly.
fn around(text: &str) -> Option<Vec<String>> {
    let workflow = workflow(text).ok()?;
    let mut held = Vec::new();
    for key in keys(&workflow.top, 0) {
        held.push(key.line.written(0));
        if !key.line.is("on") {
            held.extend(key.below.iter().map(|line| line.written(0)));
        }
    }
    Some(held)
}

/// The lines of the job `id` of the workflow `text`, its scripts' among them, if it is there.
fn job(text: &str, id: &str) -> Option<Vec<String>> {
    let head = format!("  {id}:");
    let mut lines = lines(text)
        .skip_while(|line| *line != "jobs:")
        .skip(1)
        .take_while(|line| line.starts_with(' '))
        .skip_while(|line| *line != head);
    let mut held = vec![lines.next()?.to_string()];
    let below = lines.take_while(|line| line.starts_with("   "));
    held.extend(below.map(str::to_string));
    Some(held)
}

/// The lines of `text` that count: neither empty nor a comment alone.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|line| {
        let line = line.trim_start();
        !line.is_empty() && !line.starts_with('#')
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::forms::{edit, file};
    use super::super::{SITE, is_document, is_site};
    use super::*;
    use crate::progress::BADGE;
    use crate::repo_root;

    fn read(path: &str) -> String {
        fs::read_to_string(repo_root().join(path)).unwrap()
    }

    /// What is said of the file at `path` with `text` in it.
    fn said(path: &str, text: &str) -> Vec<String> {
        let mut found = problems(&[file(path, text)]);
        found.retain(|one| one.starts_with(path));
        found
    }

    /// Whether `line` is neither empty nor a comment alone.
    fn counts(line: &str) -> bool {
        lines(line).next().is_some()
    }

    #[test]
    fn today_s_workflow_of_the_images_is_as_its_text_says() {
        assert_eq!(said(IMAGES, &read(IMAGES)), Vec::<String>::new());
    }

    #[test]
    fn today_s_workflow_of_the_package_is_as_its_texts_say() {
        assert_eq!(said(PACKAGE, &read(PACKAGE)), Vec::<String>::new());
    }

    #[test]
    fn a_file_that_isn_t_there_compares_nothing() {
        let found = problems(&[]);
        assert_eq!(found.len(), 2 + PACKAGE_JOBS.len());
        assert!(
            found.iter().all(|one| one.contains("isn't there")),
            "{found:#?}"
        );
    }

    /// Each line of the images' workflow and of the package's held jobs: taken out, changed, and
    /// with another one behind it. The refusal names the part that the line stands in.
    #[test]
    fn another_line_anywhere_in_a_held_text_is_refused() {
        let mut held = vec![(IMAGES, String::new(), IMAGES_TEXT)];
        for &(id, wanted) in PACKAGE_JOBS {
            held.push((PACKAGE, format!(", job `{id}`,"), wanted));
        }
        for (path, part, wanted) in held {
            let text = read(path);
            let part = format!("{path}{part} isn't the text");
            let refused = |edited: &str, what: &str| {
                let found = said(path, edited);
                assert!(
                    found.iter().any(|one| one.starts_with(&part)),
                    "{part}, {what}: {found:#?}"
                );
            };
            let first = wanted.lines().next().unwrap();
            let first = text.lines().position(|line| line == first).unwrap();
            let places = (1..).zip(text.lines()).skip(first);
            let places = places.filter(|(_, line)| counts(line));
            let more = "    continue-on-error: true\n";
            let mut tried = 0;
            for (line, (at, found)) in wanted.lines().zip(places) {
                assert_eq!(found, line, "{part}, line {at}");
                refused(&edit(&text, at, at + 1, ""), &format!("without line {at}"));
                let changed = format!("{line} x\n");
                refused(&edit(&text, at, at + 1, &changed), &format!("line {at}"));
                refused(&edit(&text, at + 1, at + 1, more), &format!("behind {at}"));
                tried += 1;
            }
            assert_eq!(tried, wanted.lines().count(), "{part}");
        }
    }

    /// GitHub gives a step the shell and the variables that stand outside the jobs, in front of
    /// them, between them or behind them, unless the job or the step has its own. A step whose
    /// shell is `bash -c true {0}` runs no line of its script and is green, and bash first reads
    /// the file that `BASH_ENV` names.
    #[test]
    fn another_line_outside_the_package_s_jobs_is_refused() {
        let text = read(PACKAGE);
        let refused = |edited: &str, what: &str| {
            let found = said(PACKAGE, edited);
            let part = format!("{PACKAGE}, outside its jobs, isn't the text");
            assert!(
                found.iter().any(|one| one.starts_with(&part)),
                "{what}: {found:#?}"
            );
        };
        for line in PACKAGE_AROUND.lines() {
            let there = text.lines().filter(|one| *one == line).count();
            assert_eq!(there, 1, "{line}");
            let at = 1 + text.lines().position(|one| one == line).unwrap();
            refused(&edit(&text, at, at + 1, ""), &format!("without line {at}"));
            let changed = format!("{line} x\n");
            refused(&edit(&text, at, at + 1, &changed), &format!("line {at}"));
        }
        // In front of each key that is no job's own, and at the end.
        let shell = "defaults:\n  run:\n    shell: bash -c true {0}\n";
        let mut tried = 0;
        for (at, line) in (1..).zip(text.lines()) {
            if counts(line) && !line.starts_with("   ") {
                refused(&edit(&text, at, at, shell), &format!("before line {at}"));
                tried += 1;
            }
        }
        assert!(tried > 15, "{tried}");
        refused(&format!("{text}{shell}"), "at the end");
        let more = text.replace("\nenv:\n", "\nenv:\n  BASH_ENV: README.md\n");
        refused(&more, "another variable");
    }

    /// The control: an empty line and a comment change nothing, and neither does what isn't held.
    #[test]
    fn what_isn_t_held_may_change() {
        for (path, from, to) in [
            (IMAGES, "permissions:\n", "\n# why\npermissions:\n"),
            (PACKAGE, "permissions:\n", "\n# why\npermissions:\n"),
            (PACKAGE, "  same-bytes:\n", "  # why\n\n  same-bytes:\n"),
            (PACKAGE, "  workflow_dispatch:\n", ""),
            (PACKAGE, "  loader-wait:\n", "  another:\n"),
            (PACKAGE, "windows-2025", "windows-2022"),
        ] {
            let text = read(path);
            assert_eq!(text.matches(from).count(), 1, "{path}: {from:?}");
            let found = said(path, &text.replace(from, to));
            assert_eq!(found, Vec::<String>::new(), "{path}: {from:?}");
        }
    }

    /// What leaves a change out of the workflow is what the merge rule calls documents, and the
    /// public index's files. GitHub reads the four entries like this: a `*` stops at a `/`, `**/`
    /// may stand for nothing, and `/**` is everything below a folder.
    #[test]
    fn a_change_is_left_out_as_the_merge_rule_says() {
        let index = format!("{SITE}**");
        let wanted = ["\"*.md\"", "\"docs/**/*.md\"", BADGE, index.as_str()];
        let lists: Vec<Vec<&str>> = IMAGES_TEXT
            .split("    paths-ignore:\n")
            .skip(1)
            .map(|list| {
                list.lines()
                    .map_while(|line| line.strip_prefix("      - "))
                    .collect()
            })
            .collect();
        assert_eq!(lists, [wanted, wanted]);
        let left_out = |path: &str| {
            let markdown = path.ends_with(".md");
            (markdown && !path.contains('/'))
                || (markdown && path.starts_with("docs/"))
                || path == BADGE
                || path.starts_with(SITE)
        };
        for (path, out) in [
            ("README.md", true),
            ("docs/STATUS.md", true),
            ("docs/engineering/provenance/xtask/457-x.md", true),
            (BADGE, true),
            ("developer-tools/public-index/README.md", true),
            ("developer-tools/public-index/build.py", true),
            ("docs/a-picture.svg", false),
            ("assets/badges/another.svg", false),
            ("developer-tools/public-index.md", false),
            ("tests/README.md", false),
            ("Cargo.lock", false),
            (IMAGES, false),
        ] {
            assert_eq!(left_out(path), out, "{path}");
            assert_eq!(is_document(path) || is_site(path), out, "{path}");
        }
    }
}
