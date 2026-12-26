//! Tests alone (TASKS item 458): a job of `ci.yml` boots every scenario of `boot-test`. `boot-test` itself
//! holds its scenarios to the names that `boot_scenarios.rs` gives here.
//!
//! What this doesn't say: that a boot passes, or that the job runs. The first is the boot's own, the second
//! is held by [`super::JOBS`].

use super::forms::{ci, replaced};
use super::plain::{self, Job, Workflow};
use crate::boot_scenarios::{ON_EVERY_MACHINE, all, chosen};
use crate::{settings, typed_keys};

/// The scenarios that no job boots, each with its reason.
const NOT_ON_GITHUB: &[(&str, &str)] = &[];

const TYPED: &str = "      - run: cargo --locked xtask boot-typed-keys\n";

/// The scenarios that a step of `ci` boots, whatever else happens in its job.
fn booted(ci: &Workflow<'_>) -> Vec<&'static str> {
    let is_filter = |line: &plain::Line<'_>| settings::is_the_filter(line.key);
    let mut booted = Vec::new();
    for job in &ci.jobs {
        // A filter that stands outside a step chooses for each of them, and nothing here reads it.
        let of_the_job = job.keys();
        let outside = of_the_job.iter().filter(|key| !key.line.is("steps"));
        if ci.top.iter().any(is_filter) || outside.flat_map(|key| key.below).any(is_filter) {
            continue;
        }
        booted.extend(of_a_job(job));
    }
    booted
}

fn of_a_job(job: &Job<'_>) -> Vec<&'static str> {
    let mut booted = Vec::new();
    for step in job.steps() {
        let value = |name: &str| {
            step.iter()
                .find(|key| key.line.is(name))
                .map(|key| key.line.value)
        };
        // A step that may be left out, or that may fail unseen, shows nothing.
        let may_be_left_out = value("if").is_some_and(|when| when != "${{ !cancelled() }}");
        if may_be_left_out || value("continue-on-error").is_some() {
            continue;
        }
        let only = step
            .iter()
            .flat_map(|key| key.below)
            .find(|line| settings::is_the_filter(line.key))
            .map_or("", |line| line.value);
        let labels = match value("run") {
            Some("cargo --locked xtask boot-matrix") => ON_EVERY_MACHINE.to_vec(),
            Some("cargo --locked xtask boot-test") => all(),
            Some("cargo --locked xtask boot-typed-keys") => {
                booted.extend(typed_keys::LABELS);
                continue;
            }
            _ => continue,
        };
        booted.extend(labels.into_iter().filter(|label| chosen(label, only)));
    }
    booted
}

/// The scenarios that no job of the workflow `text` boots.
fn left_out(text: &str) -> Vec<&'static str> {
    let booted = booted(&plain::workflow(text).unwrap());
    let mut left_out = all();
    left_out.retain(|label| !booted.contains(label));
    left_out
}

#[test]
fn a_job_boots_every_scenario_of_boot_test() {
    let listed: Vec<&str> = NOT_ON_GITHUB.iter().map(|(label, _)| *label).collect();
    assert_eq!(left_out(&ci()), listed);
}

/// The step taken out, or written so that it may show nothing, leaves the typed boots out, by name.
#[test]
fn a_boot_that_no_job_boots_is_named() {
    let text = ci();
    for with in [
        String::new(),
        TYPED.replace("boot-typed-keys", "boot-typed-key"),
        format!("{TYPED}        if: failure()\n"),
        format!("{TYPED}        continue-on-error: true\n"),
    ] {
        let edited = replaced(&text, TYPED, &with);
        assert_eq!(left_out(&edited), typed_keys::LABELS, "{with:?}");
    }
}

/// The other two commands' part: without the filter's word, and with a filter for a whole job.
#[test]
fn the_filter_is_read_where_it_stands() {
    let text = ci();
    let program = "          INTUENCE_BOOT_TEST_ONLY: program\n";
    let edited = replaced(
        &text,
        program,
        "          INTUENCE_BOOT_TEST_ONLY: changed\n",
    );
    assert_eq!(
        left_out(&edited).len(),
        crate::boot_scenarios::BY_ITSELF.len() - 1
    );
    let accel = "      INTUENCE_QEMU_ACCEL: kvm\n";
    let whole = format!("{accel}      INTUENCE_BOOT_TEST_ONLY: program\n");
    let edited = replaced(&replaced(&text, accel, &whole), TYPED, "");
    assert_eq!(left_out(&edited), typed_keys::LABELS);
    let edited = edited.replace("xtask boot-matrix\n", "xtask boot-matrices\n");
    let neither = ON_EVERY_MACHINE.len() + typed_keys::LABELS.len();
    assert_eq!(left_out(&edited).len(), neither);
}
