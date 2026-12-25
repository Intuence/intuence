//! `cargo xtask boot-silent-cpu`: a boot of its own in which the last processor takes no interrupt while the
//! TLB proof and the kernel-half proof take their pages off every processor. It passes only if each of the
//! two proofs gives up in time, fails in its own words and keeps what that processor may still reach, if a
//! further request for a page that has left the tables stalls as well, if the slots of such pages are kept
//! once the pages are dropped, if every other proof runs once that processor is back, and if the kernel then
//! refuses the boot for these two and no other (the kernel's `silent_cpu` module, `tlb::prove` and
//! `aspace::prove_kernel_half`; ADR-0013 R4, R5).
//!
//! The build is the kernel with one more flag, `--cfg intuence_silent_cpu` ([`CFG`]), given by
//! `toolchain::silent_cpu_config` alone, into `target/silent-cpu` ([`target`]). It is held apart from every
//! other image as the stack-overflow boot's is ([`crate::stack_overflow`], whose build and Clippy it
//! shares): its text, "silent processor boot" ([`MARKER`]), by F2 (`reproducible::gate`), which [`build`]
//! shows can see it, and its flag's name, with the one function that gives it, by F1 (`bench::gate`).
//!
//! **One boot of two processors.** It is judged on its lines in order ([`markers`]), on each of the two
//! proofs failing as often as it must and no more, and on the refusal being its last line ([`check_text`]).
//! It has no verdict line, since a refused boot has none.
//!
//! What it shows is a wait and the ways out of it, in the kernel's own code, so it runs under the software
//! processor alone: under KVM it says "not run". `boot-matrix` runs it.

use std::time::{Duration, Instant};

use crate::settings::{Settings, Topology};
use crate::{
    Accel, BOOT_VERDICT, Capture, Completed, Loader, Result, Scenario, qemu_boot_failures,
    run_scenario, stack_overflow, toolchain,
};

/// The text every line of this build's module holds and no other image may (F2).
pub(crate) const MARKER: &[u8] = b"silent processor boot";

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_silent_cpu";

/// The files that may name the flag, each for a reason (F1, as for the bench flag).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    ("framekernel/src/lib.rs", "the module's declaration"),
    (
        "framekernel/src/sched.rs",
        "the calls around the two proofs, once each has given its verdict",
    ),
    (
        "framekernel/src/tlb.rs",
        "the call within the TLB proof, the one where either proof gives up, and what the threads have read",
    ),
    (
        "framekernel/src/silent_cpu.rs",
        "the silent processor, and what the two proofs have kept",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/silent_cpu.rs", "this command"),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1): a build that called
/// it would carry the flag without naming it.
pub(crate) const CONFIG_FN: &str = "silent_cpu_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    ("developer-tools/xtask/src/silent_cpu.rs", "its one caller"),
];

/// How many processors the machine has. The last one is silent.
const CPUS: u32 = 2;

/// The start of the module's lines.
const LINE: &str = "intuence-kernel: silent processor boot";

/// What ends a line of each of the two proofs that failed, and on how many lines of this boot.
const TLB_FAILED: &str = ": TLB failed";
const TLB_LINES: usize = 1;
const KERNEL_HALF_FAILED: &str = ": address spaces failed";
const KERNEL_HALF_LINES: usize = 2;

/// The start of a refusal.
const REFUSED: &str = "intuence-kernel: boot refused: ";

/// The refusal that this boot ends in: these two proofs and no other.
const REFUSAL: &str = "intuence-kernel: boot refused: TLB shootdown, kernel half fixed at boot failed; the kernel stops rather than run without them (ADR-0013)";

/// How long the output is read on after the last line: nothing may follow it.
const QUIET: Duration = Duration::from_secs(2);

/// How long the boot may take, unless the person sets a limit. It is twice a small machine's usual limit,
/// since about 36 s of this boot are the same on every computer: three waits of 10 s and four of 1 s in the
/// kernel, for a processor that never answers, and [`QUIET`]. Only the rest depends on how fast the computer is.
const LIMIT: Duration = Duration::from_secs(240);

/// Where this build goes, apart from every other build.
pub(crate) fn target() -> std::path::PathBuf {
    crate::target_dir().join("silent-cpu")
}

/// `cargo xtask boot-silent-cpu`: Clippy on the build, the build, and the boot, with how long each took.
pub(crate) fn boot(base: &Settings) -> Result {
    if base.accel == Accel::Kvm {
        println!(
            "xtask: boot-silent-cpu: what it shows does not depend on the processor, so it runs under the software processor alone: not run"
        );
        return Ok(());
    }
    let started = Instant::now();
    stack_overflow::clippy_with(&target(), toolchain::silent_cpu_config()?)?;
    let kernel = build()?;
    let built = started.elapsed().as_secs();
    let said = format!(
        "xtask: boot-silent-cpu: a plain machine of {CPUS} processors, of which CPU {} is silent",
        CPUS - 1
    );
    println!("{said}");
    let booting = Instant::now();
    run_scenario(&scenario(), &kernel, &machine(base), Some(&said))
        .map_err(|e| format!("boot-silent-cpu: {e}"))?;
    println!(
        "xtask: boot-silent-cpu passed: two proofs gave up on a processor that did not answer, kept what it may still reach, and the kernel refused the boot for them alone, in {} s: Clippy and the build {built} s, the boot {} s",
        started.elapsed().as_secs(),
        booting.elapsed().as_secs()
    );
    Ok(())
}

/// Builds, packs and signs the kernel with the flag, and returns the signed image. Fails unless
/// the unsigned image holds [`MARKER`] (F2's control).
pub(crate) fn build() -> Result<Vec<u8>> {
    stack_overflow::build_with(
        &target(),
        &toolchain::silent_cpu_config()?,
        MARKER,
        "KERNEL.silent-cpu.VNBF",
    )
}

/// The boot's machine and its limit. Everything else is as the person sets it.
fn machine(base: &Settings) -> Settings {
    Settings {
        topology: Topology::Plain(CPUS),
        timeout: base.timeout.or(Some(LIMIT)),
        ..base.clone()
    }
}

/// The boot.
fn scenario() -> Scenario {
    let mut failures = qemu_boot_failures();
    // The two proofs must fail here, and the kernel must refuse the boot: `check_text` counts both and
    // compares the refusal whole.
    failures.retain(|f| !expected(f));
    failures.push("silent processor boot failed");
    Scenario {
        label: "a silent processor on 2 processors",
        loader: Loader::Verifying,
        markers: markers(),
        failures,
        check: Some(check),
        stderr: vec![],
        capture: Capture::Com1,
        qemu_args: None,
        quiet: Some(QUIET),
        picture: None,
        built: Some(target()),
    }
}

/// Whether `failure`, one of the words that fail every other boot, is one that this boot must print.
fn expected(failure: &str) -> bool {
    [TLB_FAILED, KERNEL_HALF_FAILED, REFUSED]
        .iter()
        .any(|must| must.contains(failure.trim_end()))
}

/// The lines the boot must print, in order.
fn markers() -> Vec<String> {
    let cpu = CPUS - 1;
    let silent = format!(
        "{LINE}: CPU {cpu} takes no interrupt from here on, until this proof has given its verdict"
    );
    vec![
        silent.clone(),
        " ms for the TLB proof's threads to probe their pages, past the former 2000 ms, in vain"
            .into(),
        format!("intuence-kernel: TLB: single-page shootdown: CPU {cpu} had not answered after "),
        format!(
            " ms (requests sent again: 0); 3 of the 3 pages kept for good, since a processor may still read there{TLB_FAILED}"
        ),
        format!(
            "{LINE}: the TLB proof has given its verdict: 3 stack slots kept for good; its threads had read 0 pages by then, and have read 3 now that the processor is back; 1 of 1 finished; further requests that stalled: 3 of 3; this boot's own slots kept for good: 2 of 2"
        ),
        silent,
        format!("; the probe page is not global: true{KERNEL_HALF_FAILED}"),
        format!(
            "intuence-kernel: address spaces: the probe page has not left every processor: CPU {cpu} had not answered after "
        ),
        format!(" ms (requests sent again: 0); it is kept for good{KERNEL_HALF_FAILED}"),
        format!(
            "{LINE}: the kernel-half proof has given its verdict: the processor is back: true; further requests that stalled: 1 of 1; a second probe page is refused: true"
        ),
        REFUSAL.into(),
    ]
}

/// The whole boot, as [`check_boot`] judges it.
fn check(done: &Completed, _settings: &Settings) -> Result {
    check_boot(done.exited, &done.serial)
}

/// QEMU did not end by itself, and [`check_text`] on its serial output.
fn check_boot(exited: bool, serial: &str) -> Result {
    if exited {
        return Err(
            "QEMU exited by itself: under -no-reboot that is the machine resetting, where the kernel must halt".into(),
        );
    }
    check_text(serial)
}

/// Each of the two proofs failed on as many lines as it must, the kernel refused the boot once, for these two
/// alone, nothing follows the refusal, and there is no verdict.
fn check_text(serial: &str) -> Result {
    for (failed, must) in [
        (TLB_FAILED, TLB_LINES),
        (KERNEL_HALF_FAILED, KERNEL_HALF_LINES),
    ] {
        let lines = serial
            .lines()
            .filter(|line| line.trim_end().ends_with(failed))
            .count();
        if lines != must {
            return Err(format!(
                "{lines} lines end in {failed:?}, where {must} must"
            ));
        }
    }
    if serial.contains(BOOT_VERDICT) {
        return Err("the boot reached a verdict, where the kernel must refuse it".into());
    }
    let mut refusals = serial.lines().filter(|line| line.contains(REFUSED));
    let refusal = refusals
        .next()
        .ok_or("the kernel did not refuse the boot")?;
    if refusal.trim() != REFUSAL {
        return Err(format!(
            "the boot was refused for other proofs than the two: {refusal:?}"
        ));
    }
    if refusals.next().is_some() {
        return Err("the boot was refused twice".into());
    }
    let last = serial.rfind(REFUSAL).ok_or("no refusal")? + REFUSAL.len();
    let rest = serial[last..].trim();
    if !rest.is_empty() {
        return Err(format!(
            "output followed the refusal, where the boot must halt: {rest:?}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A boot's lines from the TLB proof on, as the kernel prints them.
    fn passing() -> String {
        format!(
            "{LINE}: CPU 1 takes no interrupt from here on, until this proof has given its verdict\n\
             intuence-kernel: waited 10002 ms for the TLB proof's threads to probe their pages, past the former 2000 ms, in vain\n\
             intuence-kernel: TLB: single-page shootdown: CPU 1 had not answered after 10000 ms (requests sent again: 0); 3 of the 3 pages kept for good, since a processor may still read there: TLB failed\n\
             {LINE}: the TLB proof has given its verdict: 3 stack slots kept for good; its threads had read 0 pages by then, and have read 3 now that the processor is back; 1 of 1 finished; further requests that stalled: 3 of 3; this boot's own slots kept for good: 2 of 2\n\
             intuence-kernel: IPC: another proof's line\n\
             {LINE}: CPU 1 takes no interrupt from here on, until this proof has given its verdict\n\
             intuence-kernel: address spaces: the kernel half is the same tables in every space: true; the probe page is not global: true: address spaces failed\n\
             intuence-kernel: address spaces: the probe page has not left every processor: CPU 1 had not answered after 10000 ms (requests sent again: 0); it is kept for good: address spaces failed\n\
             {LINE}: the kernel-half proof has given its verdict: the processor is back: true; further requests that stalled: 1 of 1; a second probe page is refused: true\n\
             {REFUSAL}\n"
        )
    }

    #[test]
    fn a_boot_with_every_line_in_order_and_the_refusal_last_passes() {
        let text = passing();
        assert_eq!(check_boot(false, &text), Ok(()));
        let mut at = 0;
        for marker in markers() {
            let found = text[at..].find(&marker).expect(&marker);
            at += found + marker.len();
        }
    }

    #[test]
    fn a_machine_that_reset_fails_whatever_it_printed() {
        assert!(
            check_boot(true, &passing())
                .unwrap_err()
                .contains("QEMU exited by itself")
        );
    }

    /// A proof that passes although its processor did not answer.
    #[test]
    fn a_proof_that_does_not_fail_fails_the_boot() {
        for failed in [TLB_FAILED, KERNEL_HALF_FAILED] {
            let text = passing().replace(failed, "");
            assert!(
                check_text(&text).unwrap_err().contains("0 lines end in"),
                "{failed}"
            );
        }
        let half = passing().replacen(KERNEL_HALF_FAILED, "", 1);
        assert!(check_text(&half).unwrap_err().contains("1 lines end in"));
    }

    #[test]
    fn another_line_that_fails_one_of_the_two_fails_the_boot() {
        let text = format!(
            "intuence-kernel: TLB: global pages{TLB_FAILED}\n{}",
            passing()
        );
        assert!(check_text(&text).unwrap_err().contains("2 lines end in"));
    }

    #[test]
    fn a_refusal_for_a_third_proof_or_for_one_of_them_fails() {
        for other in [
            "TLB shootdown, IPC, kernel half fixed at boot",
            "TLB shootdown",
        ] {
            let text = passing().replace("TLB shootdown, kernel half fixed at boot", other);
            assert!(
                check_text(&text).unwrap_err().contains("other proofs"),
                "{other}"
            );
        }
    }

    #[test]
    fn a_boot_that_is_not_refused_or_goes_on_after_it_fails() {
        let goes_on = passing() + "intuence-kernel: i8042: a proof after the refusal\n";
        assert!(
            check_text(&goes_on)
                .unwrap_err()
                .contains("followed the refusal")
        );
        let not_refused = passing().replace(REFUSAL, "");
        assert!(
            check_text(&not_refused)
                .unwrap_err()
                .contains("did not refuse")
        );
        let verdict = passing().replace(REFUSAL, BOOT_VERDICT);
        assert!(check_text(&verdict).unwrap_err().contains("a verdict"));
        let twice = passing() + REFUSAL;
        assert!(check_text(&twice).unwrap_err().contains("twice"));
    }

    /// The boot has a longer limit than a small machine's usual one, and the person's own goes before it.
    #[test]
    fn the_boot_has_a_limit_of_its_own_unless_the_person_sets_one() {
        let usual = Settings::default();
        let ours = machine(&usual);
        assert_eq!(ours.topology, Topology::Plain(CPUS));
        assert_eq!(ours.boot_timeout(), LIMIT);
        assert!(LIMIT > usual.boot_timeout());
        let set = Settings {
            timeout: Some(Duration::from_secs(90)),
            ..usual
        };
        assert_eq!(machine(&set).boot_timeout(), Duration::from_secs(90));
    }

    /// The words that this boot takes out of those that fail every boot are its three and no other, and each of
    /// the three was among them: a boot of ours that printed one would fail.
    #[test]
    fn only_the_words_this_boot_must_print_are_let_pass() {
        let every = qemu_boot_failures();
        let here = scenario().failures;
        for must in [TLB_FAILED, KERNEL_HALF_FAILED, REFUSED] {
            assert!(every.iter().any(|f| must.contains(f.trim_end())), "{must}");
            assert!(!here.iter().any(|f| must.contains(f.trim_end())), "{must}");
        }
        assert_eq!(here.len(), every.len() - 3 + 1);
        assert!(here.contains(&"silent processor boot failed"));
    }

    /// The names in the refusal are those of the kernel's table, in its order.
    #[test]
    fn the_refusal_names_the_two_proofs_as_the_kernels_table_does() {
        let table = include_str!("../../../framekernel/src/bootproof.rs");
        let tlb = table.find("Tlb \"TLB shootdown\" => Refuse;");
        let half = table.find("KernelHalf \"kernel half fixed at boot\" => Refuse;");
        assert!(tlb.is_some() && half.is_some() && tlb < half);
    }

    /// The module's lines start as xtask looks for them, and hold what F2 looks for.
    #[test]
    fn the_modules_lines_are_the_kernels() {
        let kernel = include_str!("../../../framekernel/src/silent_cpu.rs");
        let line = format!("const LINE: &str = \"{LINE}\";");
        assert_eq!(kernel.matches(&line).count(), 1, "{line}");
        assert!(LINE.as_bytes().ends_with(MARKER));
    }
}
