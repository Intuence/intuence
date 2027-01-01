//! TASKS item 384 (ADR-0002 Amendment 9 as the Founder session revised it, owner item 440): the loader for a
//! real computer, and `cargo xtask boot-loader-wait` ([`boot`]), its boots under QEMU.
//!
//! The build is the verifying loader with one more flag, `--cfg intuence_real_computer` ([`CFG`]), given by
//! `toolchain::real_computer_config` alone ([`CONFIG_FN`]), into `target/real-computer` ([`target`]). The flag
//! changes only how a refusal and a panic end before `ExitBootServices`: in the place of the development
//! snapshot's hold, the loader writes its key lines ([`KEY_LINES`]), waits for a key or 5 minutes, and goes
//! back to the firmware. F1 (`bench::gate`) holds the flag's name to [`FILES`] and its function's to
//! [`CONFIG_FILES`]. F2 (`reproducible::gate`) keeps [`MARKER`] out of every image a normal build makes, and
//! [`build_loader`] shows that it is in this one. Clippy runs on the build each time [`boot`] runs, since no
//! other command compiles the flag's code. No build for a computer sets the flag yet: a build for real
//! computers, once one exists, must (the Founder session's ruling on question 1 of b36's plan).
//!
//! Each boot is refused by this loader on a processor without AVX2, as `boot-loader-hold`'s is, and is judged
//! on its serial record:
//! - an early key does not end the wait ([`early`]): a key typed at the firmware's line before it starts the
//!   loader is discarded by the loader's `ConIn.Reset`, so nothing comes after the key lines for
//!   [`EARLY_QUIET`];
//! - Enter ends it ([`enter`]): Enter, typed through QEMU's second monitor at the second key line, and the
//!   firmware's own lines well before the wait could have run out ([`ENTER_DEADLINE`]);
//! - the wait runs out ([`waits`]): with no key, nothing comes after the key lines for [`NOTHING_FOR`], then
//!   the firmware's lines by [`BACK_BY`], and it is watched to [`WAITS_QUIET`], 120 s past the latest return,
//!   with no reset and one start of the loader. The loader arms the watchdog for 360 s before its wait
//!   (review (d), design B), disarms it after the wait, before it returns (review (d2), issue A), and the boot
//!   manager disables it on the return (UEFI 2.11 §3.1.2): a reset in that watch shows neither did. The watch
//!   costs 110 s more than the 340 s before it.
//!
//! Their controls (W1 to W4: no arm and no timer event, a spin after the wait, no `Reset`, no timer event) are
//! plants in the loader, each booted once with this command and restored, by lane A's script c8w on a committed
//! tree, and recorded with TASKS item 384.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::alpha::{FIRMWARE_AFTER, LOADER_BANNER, LOADER_REFUSES, REFUSED_PROCESSORS};
use crate::settings::Settings;
use crate::{
    Capture, Completed, Loader, Looks, Result, STOP_LOADER_BASELINE, Scenario, Typing,
    boot_scenario, run_scenario, screen, toolchain,
};

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_real_computer";

/// The files that may name the flag, each for a reason (F1, as for the bench flag).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    (
        "boot/uefi/src/main.rs",
        "the loader's ending for a real computer, which the flag selects",
    ),
    (
        "boot/uefi/src/ending.rs",
        "the key lines and the wait, which say how they are built",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/real_computer.rs", "this command"),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1): a build that called it would
/// carry the flag without naming it.
pub(crate) const CONFIG_FN: &str = "real_computer_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    (
        "developer-tools/xtask/src/real_computer.rs",
        "its callers, the build and its Clippy run",
    ),
];

/// The text the loader for a real computer holds and no other image may (F2): the start of its second key
/// line, which only `ending::close_and_wait` writes, and only this build calls.
pub(crate) const MARKER: &[u8] = b"Press Enter, or wait 5 minutes.";

/// The two lines the loader writes under a refusal before it waits, as `intuence_boot_uefi::ending::KEY_LINES`
/// has them, with no prefix. [`tests::the_key_lines_are_the_loader_s`] holds them to the loader's source.
pub(crate) const KEY_LINES: [&str; 2] = [
    "This start has stopped, for the reason above.",
    "Press Enter, or wait 5 minutes. The computer then tries its next way to start.",
];

/// The line the loader writes in the place of the key lines when it cannot wait, as
/// `intuence_boot_uefi::ending::HAND_BACK` has it. No boot here may show it. xtask's one copy of the words:
/// `same_records` reads it here.
pub(crate) const HAND_BACK: &str =
    "This start has stopped, for the reason above. The firmware's own lines follow.";

/// The firmware's line before it starts a boot option (OVMF's, as QEMU's boots show it), at which [`early`]
/// types its key: the loader has not started, so the key waits in the firmware's queue.
const EARLY_AT: &str = "BdsDxe: loading Boot";

/// The key [`early`] types: any key would end an undiscarded wait.
const EARLY_KEYS: &[Typing] = &[(EARLY_AT, &[("sendkey z", 0)])];

/// Enter, typed at the second key line ([`enter`]). The loader has discarded the earlier keys by then.
const ENTER_KEYS: &[Typing] = &[(KEY_LINES[1], &[("sendkey ret", 0)])];

/// How long [`early`] reads on after the key lines: an undiscarded key ends the wait at once, and the
/// firmware's lines come within a second or two.
const EARLY_QUIET: Duration = Duration::from_secs(30);

/// [`enter`]'s deadline from QEMU's start: far short of the key lines' time plus the 300 s wait, and long
/// enough for the firmware and the loader to reach the key lines on a slow host.
const ENTER_DEADLINE: Duration = Duration::from_secs(180);

/// How long [`enter`] reads on after the firmware's first line, so that the check sees what followed it.
const ENTER_QUIET: Duration = Duration::from_secs(15);

/// Nothing may come after the key lines for this long in [`waits`]: the 300 s wait, less 5 s for the
/// time between the loader's lines and its timer (the Founder session's bound).
const NOTHING_FOR: Duration = Duration::from_secs(295);

/// The firmware's first line must have come by this long after the key lines in [`waits`] (the Founder
/// session's bound).
const BACK_BY: Duration = Duration::from_secs(330);

/// How long [`waits`] reads on after the key lines: [`BACK_BY`] and 120 s more (review (d), design B), so a
/// line that comes after [`BACK_BY`] is seen as late, not missed, and even the latest return is watched for
/// the loader's watchdog, armed for 360 s, past its 300 s wait and 60 s more: a reset in it fails the boot.
const WAITS_QUIET: Duration = Duration::from_secs(450);

/// Where the loader for a real computer is built, apart from every other build.
pub(crate) fn target() -> PathBuf {
    crate::target_dir().join("real-computer")
}

/// The loader for a real computer: the verifying loader with the flag, into [`target`]. Fails unless it
/// holds [`MARKER`] (F2's control).
pub(crate) fn build_loader() -> Result<PathBuf> {
    let efi = crate::build_loader_with(
        Some(Loader::RealComputer.feature()),
        Some(&target()),
        &toolchain::real_computer_config()?,
    )?;
    let bytes = std::fs::read(&efi).map_err(|e| format!("{}: {e}", efi.display()))?;
    if !crate::bench::holds(&bytes, MARKER) {
        return Err(format!(
            "{} does not hold the text {:?}: the flag's code did not reach the loader for a real computer (TASKS item 384, F2's control)",
            efi.display(),
            String::from_utf8_lossy(MARKER)
        ));
    }
    Ok(efi)
}

/// Clippy over the flag's code, which no other Clippy run sees: the loader on its target, into [`target`].
fn clippy() -> Result {
    let mut loader = crate::cargo();
    loader
        .args(["clippy", "--package", crate::LOADER_PACKAGE, "--target"])
        .arg(crate::UEFI_TARGET)
        .args(["--features", Loader::RealComputer.feature(), "--target-dir"])
        .arg(target())
        .args(toolchain::real_computer_config()?)
        .args(["--", "-D", "warnings"]);
    crate::run_step(&mut loader)
}

/// `cargo xtask boot-loader-wait`: Clippy on the build, then its three boots on a processor without AVX2,
/// on the machine `base` describes: [`early`], [`enter`] and [`waits`].
pub(crate) fn boot(base: &Settings) -> Result {
    let began = Instant::now();
    clippy()?;
    // The loader refuses the processor before it reads the kernel; the kernel is on the boot partition only
    // because the loader looks for it there.
    let elf = crate::build_kernel()?;
    let image = crate::pack_kernel(&elf)?;
    let kernel = std::fs::read(&image).map_err(|e| format!("{}: {e}", image.display()))?;
    let (missing, named) = REFUSED_PROCESSORS[0];
    let old = Settings {
        cpu: format!("{},{missing}", base.cpu),
        ..base.clone()
    };
    run_scenario(&early(&old, named), &kernel, &old, None)
        .map_err(|e| format!("boot-loader-wait: {e}"))?;
    let soon = Settings {
        timeout: Some(ENTER_DEADLINE),
        ..old.clone()
    };
    run_scenario(&enter(&soon, named), &kernel, &soon, None)
        .map_err(|e| format!("boot-loader-wait: {e}"))?;
    run_scenario(&waits(&old, named), &kernel, &old, None)
        .map_err(|e| format!("boot-loader-wait: {e}"))?;
    println!(
        "xtask: boot-loader-wait passed: the loader for a real computer refused a processor without {named} and wrote its key lines under the reason; a key typed before it started did not end its wait in {} s; Enter ended it at once and the firmware went on; and with no key nothing came for {} s, then the firmware's own lines by {} s, with no reset and one start of the loader to {} s, in {:.0} s",
        EARLY_QUIET.as_secs(),
        NOTHING_FOR.as_secs(),
        BACK_BY.as_secs(),
        WAITS_QUIET.as_secs(),
        began.elapsed().as_secs_f64()
    );
    Ok(())
}

/// A boot on a processor without `named` that this loader refuses: `boot-test`'s machine, with the loader's
/// refusal and its key lines as the markers, then `more`, and the keys `typed`. No line of the kernel's may
/// come, the loader never reads its image or leaves the firmware, and it never writes [`HAND_BACK`]. The
/// firmware's own lines may come, after the wait; each boot's check says when. The screen is not judged
/// here: these boots judge the record and its times.
fn refused(
    settings: &Settings,
    named: &'static str,
    more: &[&str],
    typed: &'static [Typing],
) -> Scenario {
    let mut scenario = boot_scenario(settings);
    scenario
        .failures
        .retain(|failure| *failure != STOP_LOADER_BASELINE && !FIRMWARE_AFTER.contains(failure));
    scenario.failures.extend([
        "intuence-boot: read ",
        "intuence-boot: exiting boot services",
        "intuence-kernel: ",
        HAND_BACK,
    ]);
    let mut markers = vec![
        LOADER_REFUSES.to_string(),
        format!(" {named}"),
        STOP_LOADER_BASELINE.into(),
        KEY_LINES[0].into(),
        KEY_LINES[1].into(),
    ];
    markers.extend(more.iter().map(|line| (*line).to_string()));
    Scenario {
        loader: Loader::RealComputer,
        markers,
        built: None,
        picture: Some(Looks {
            during: &[],
            end: screen_not_judged,
            typed,
            typed_start: None,
        }),
        ..scenario
    }
}

/// The screen at the end of these boots, which is not judged here: it holds the firmware's console, or its
/// shell once the loader went back to it.
fn screen_not_judged(_: &screen::Image, _: &str) -> Result {
    Ok(())
}

/// A key typed at the firmware's line before it starts the loader, which the loader's `Reset` discards:
/// nothing comes after the key lines for [`EARLY_QUIET`] ([`early_discarded`]).
fn early(settings: &Settings, named: &'static str) -> Scenario {
    Scenario {
        label: "the loader for a real computer, a key typed before it started",
        quiet: Some(EARLY_QUIET),
        check: Some(|done, _| early_discarded(done)),
        ..refused(settings, named, &[], EARLY_KEYS)
    }
}

/// Enter typed at the second key line, and the firmware's first line, which must come before the boot's
/// deadline, [`ENTER_DEADLINE`] from QEMU's start: without the key it would come only after the 300 s wait
/// ([`key_ended`]).
fn enter(settings: &Settings, named: &'static str) -> Scenario {
    Scenario {
        label: "the loader for a real computer, Enter typed",
        quiet: Some(ENTER_QUIET),
        check: Some(|done, _| key_ended(done)),
        ..refused(settings, named, &[FIRMWARE_AFTER[0]], ENTER_KEYS)
    }
}

/// No key: read on for [`WAITS_QUIET`] after the key lines, and judged by when the first line after them came
/// ([`ran_out`]). Nothing is typed, so the boot has COM1 alone and no screen dump: once the firmware has gone
/// on, its screen need not settle.
fn waits(settings: &Settings, named: &'static str) -> Scenario {
    Scenario {
        label: "the loader for a real computer, no key",
        quiet: Some(WAITS_QUIET),
        check: Some(|done, _| ran_out(done)),
        capture: Capture::Com1,
        picture: None,
        ..refused(settings, named, &[], &[])
    }
}

/// The record of a boot this loader refused: QEMU did not reset the machine, which under `-no-reboot` ends it,
/// and the loader started once; its refusal's line, then its two key lines right under it (blank lines aside).
/// Returns the lines after the key lines that are not blank.
fn record(done: &Completed) -> Result<Vec<&str>> {
    if done.exited {
        return Err(match done.quiet_before_exit {
            Some(quiet) => format!(
                "QEMU exited by itself {:.0} s after its last output: under -no-reboot that is the machine resetting",
                quiet.as_secs_f64()
            ),
            None => "QEMU exited by itself: under -no-reboot that is the machine resetting".into(),
        });
    }
    let starts = done.serial.matches(LOADER_BANNER).count();
    if starts != 1 {
        return Err(format!(
            "the loader started {starts} times: the machine was reset"
        ));
    }
    let lines: Vec<&str> = done.serial.lines().map(str::trim_end).collect();
    let Some(at) = lines.iter().position(|line| line.contains(LOADER_REFUSES)) else {
        return Err("the loader did not say it refused the processor".into());
    };
    let rest: Vec<&str> = lines
        .iter()
        .skip(at + 1)
        .copied()
        .filter(|line| !line.is_empty())
        .collect();
    match rest.split_first_chunk::<2>() {
        Some((keys, after)) if *keys == KEY_LINES => Ok(after.to_vec()),
        _ => Err(format!(
            "after the loader's refusal the log has {:?}, and not its two key lines",
            rest.get(..2)
        )),
    }
}

/// The lines after the key lines begin with the firmware's: the loader went back to it, and wrote nothing more.
fn went_back(after: &[&str]) -> Result {
    match after.first() {
        Some(line) if line.starts_with(FIRMWARE_AFTER[0]) => Ok(()),
        other => Err(format!(
            "after the key lines the log has {other:?}, and not the firmware's `{}`",
            FIRMWARE_AFTER[0]
        )),
    }
}

/// [`early`]'s check: the key was typed before the loader started (its line is before the loader's first), and
/// nothing came after the key lines.
fn early_discarded(done: &Completed) -> Result {
    let after = record(done)?;
    if !after.is_empty() {
        return Err(format!(
            "a key typed before the loader started ended its wait: after the key lines the log has {after:?}"
        ));
    }
    match (done.serial.find(EARLY_AT), done.serial.find(LOADER_BANNER)) {
        (Some(typed), Some(started)) if typed < started => Ok(()),
        _ => Err(format!(
            "no `{EARLY_AT}` line came before the loader's first, so no key was typed before it started"
        )),
    }
}

/// [`enter`]'s check: the record, and the firmware's lines after the key lines. The deadline did the timing.
fn key_ended(done: &Completed) -> Result {
    went_back(&record(done)?)
}

/// [`waits`]'s check: the record, the firmware's lines after the key lines, and their time: nothing for
/// [`NOTHING_FOR`], then the firmware's first line by [`BACK_BY`].
fn ran_out(done: &Completed) -> Result {
    went_back(&record(done)?)?;
    match done.first_after_markers {
        Some(after) if (NOTHING_FOR..=BACK_BY).contains(&after) => Ok(()),
        Some(after) => Err(format!(
            "the firmware's first line came {:.1} s after the key lines, not between {} s and {} s",
            after.as_secs_f64(),
            NOTHING_FOR.as_secs(),
            BACK_BY.as_secs()
        )),
        None => Err(format!(
            "nothing came after the key lines in {} s",
            WAITS_QUIET.as_secs()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key lines and the hand-back line are the loader's own, as `ending.rs` writes them.
    #[test]
    fn the_key_lines_are_the_loader_s() {
        let path = "boot/uefi/src/ending.rs";
        let source = std::fs::read_to_string(crate::repo_root().join(path)).expect(path);
        for line in KEY_LINES {
            assert!(
                source.contains(&format!("    \"{line}\",\n")),
                "{path} does not have {line:?}"
            );
        }
        assert!(source.contains(&format!("\"{HAND_BACK}\"")), "{path}");
        assert!(KEY_LINES[1].as_bytes().starts_with(MARKER));
        assert!(!HAND_BACK.contains(KEY_LINES[1]));
        assert!(!KEY_LINES.iter().any(|line| line.contains(LOADER_BANNER)));
    }

    /// The bounds as the Founder session set them, and each boot's quiet time past what it waits for: the
    /// no-key boot's watch outlasts even the latest return by the loader's arm past its wait (W, read from
    /// `ending.rs`, less the 300 s wait) and 60 s more (review (d), design B).
    #[test]
    fn the_bounds() {
        assert_eq!(NOTHING_FOR, Duration::from_secs(295));
        assert_eq!(BACK_BY, Duration::from_secs(330));
        assert!(WAITS_QUIET > BACK_BY);
        assert!(ENTER_DEADLINE < Duration::from_secs(300));
        let path = "boot/uefi/src/ending.rs";
        let source = std::fs::read_to_string(crate::repo_root().join(path)).expect(path);
        let wait = |name: &str| -> u64 {
            let line = source
                .lines()
                .find(|line| line.starts_with(&format!("pub const {name}: u64 = ")))
                .unwrap_or_else(|| panic!("{path} has no {name}"));
            let value = line.rsplit(' ').next().expect("a value");
            value.trim_end_matches(';').parse().expect("seconds")
        };
        let (armed, key_wait) = (wait("WAIT_WATCHDOG_SECONDS"), wait("KEY_WAIT_SECONDS"));
        assert_eq!((armed, key_wait), (360, 300));
        assert!(WAITS_QUIET >= BACK_BY + Duration::from_secs(armed - key_wait + 60));
    }

    /// A reset during the no-key boot's watch, after the firmware's lines came in time, fails it, and
    /// says how long after QEMU's last output the reset came.
    #[test]
    fn a_reset_during_the_watch_fails_with_its_time() {
        let back = format!("{}{} Boot0002: Unsupported\n", refusal(), FIRMWARE_AFTER[0]);
        let mut reset = done(back, Some(Duration::from_secs(301)));
        reset.exited = true;
        reset.quiet_before_exit = Some(Duration::from_secs(59));
        let error = ran_out(&reset).expect_err("a reset passed");
        assert!(
            error.to_string().contains("59 s after its last output"),
            "{error}"
        );
    }

    fn done(serial: String, after: Option<Duration>) -> Completed {
        Completed {
            serial,
            screen: None,
            pictures: Vec::new(),
            com1: None,
            exited: false,
            quiet_before_exit: None,
            first_after_markers: after,
        }
    }

    fn refusal() -> String {
        format!(
            "{EARLY_AT}0002 \"UEFI QEMU HARDDISK\"\nIntuence Operating System 0.1.0-dev{LOADER_BANNER}0)\n{LOADER_REFUSES} AVX2; the kernel is not started\n{}\n{}\n",
            KEY_LINES[0], KEY_LINES[1]
        )
    }

    /// The wait's bounds: the firmware's first line between 295 s and 330 s after the key lines.
    #[test]
    fn the_wait_is_judged_by_its_time() {
        let back = format!("{}{} Boot0002: Unsupported\n", refusal(), FIRMWARE_AFTER[0]);
        assert!(ran_out(&done(back.clone(), Some(Duration::from_secs(301)))).is_ok());
        for wrong in [0, 294, 331] {
            assert!(
                ran_out(&done(back.clone(), Some(Duration::from_secs(wrong)))).is_err(),
                "{wrong}"
            );
        }
        assert!(ran_out(&done(back, None)).is_err());
        assert!(ran_out(&done(refusal(), Some(Duration::from_secs(301)))).is_err());
    }

    /// An early key that ended the wait fails, as does a boot with no line before the loader's to type at.
    #[test]
    fn an_early_key_must_leave_the_wait() {
        assert!(early_discarded(&done(refusal(), None)).is_ok());
        let ended = format!("{}{} Boot0002\n", refusal(), FIRMWARE_AFTER[0]);
        assert!(early_discarded(&done(ended, None)).is_err());
        let untyped = refusal().replacen(EARLY_AT, "BdsDxe: other", 1);
        assert!(early_discarded(&done(untyped, None)).is_err());
    }

    /// A second start of the loader, a reset, or the hand-back line in the place of the key lines fail every boot.
    #[test]
    fn a_reset_or_a_hand_back_fails() {
        let twice = format!("{}{}", refusal(), refusal());
        assert!(key_ended(&done(twice, None)).is_err());
        let mut reset = done(refusal(), None);
        reset.exited = true;
        assert!(early_discarded(&reset).is_err());
        let handed = refusal().replace(
            &format!("{}\n{}\n", KEY_LINES[0], KEY_LINES[1]),
            &format!("{HAND_BACK}\n"),
        );
        assert!(record(&done(handed, None)).is_err());
    }
}
