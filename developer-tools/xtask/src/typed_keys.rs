//! TASKS item 289, K3 (ADR-0022; ruling Q4): the keyboard's typed boot. `cargo xtask boot-typed-keys` runs it
//! alone, as a job of CI does (TASKS item 458), and `boot-test` runs it as one of its scenarios.
//!
//! The build is the kernel with one more flag, `--cfg intuence_typed_keys` ([`CFG`]), given by
//! `toolchain::typed_keys_config` alone, into `target/typed-keys` ([`target`]). The flag adds only the
//! keyboard proof's steps that wait for keys (`framekernel/src/keyboard_proof/typed.rs`), so the interrupt,
//! the decoder, the queue and the read are the same code in both builds. F1 (`bench::gate`) holds the flag's
//! name to [`FILES`]. F2 (`reproducible::gate`) keeps its text, "typed keys boot" ([`MARKER`]), out of every
//! other image, and [`build`] shows that it is in this one. Clippy runs on the build each time it is made,
//! since no other command compiles the typed part.
//!
//! The boot is `boot-test`'s kernel boot, with the typed proof's lines in place of the line of the boot that
//! types nothing ([`scenario`]). xtask types through QEMU's second monitor, a unix socket of its own
//! (ADR-0022 KB7; never TCP), at eight of the kernel's lines ([`TYPING`]): the sequence, x held for
//! [`HOLD`] ms, control, alt and delete, y, which its holder leaves unread, z, which its holder reads
//! before the keyboard thread's round (TASKS item 289's U1), and control, alt and delete three times more: with
//! the screen lent alone, between the two loans, and after the program's own fault (TASKS item 427). On a machine
//! whose keyboard has nothing to prove (no 8042, or IRQ 1 not routed) the kernel prints none of those lines,
//! nothing is typed, and the boot is judged as `boot-test`'s own.

use std::path::PathBuf;
use std::time::Instant;

use crate::settings::Settings;
use crate::{Looks, Result, Scenario, Typing, boot_scenarios, stack_overflow, toolchain};

/// The text every line of the typed part holds and no other image may (F2).
pub(crate) const MARKER: &[u8] = b"typed keys boot";

/// The flag's name, which only [`FILES`] may hold (F1).
pub(crate) const CFG: &str = "intuence_typed_keys";

/// The files that may name the flag, each for a reason (F1).
pub(crate) const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "the flag's check-cfg declaration"),
    (
        "framekernel/src/keyboard_proof.rs",
        "the typed part's module, and the stand-in every other build has",
    ),
    (
        "framekernel/src/keyboard_proof/typed.rs",
        "the typed part, which says how it is built",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/typed_keys.rs", "this command"),
];

/// The function that gives the flag, which only [`CONFIG_FILES`] may name (F1): a build that called it would
/// carry the flag without naming it.
pub(crate) const CONFIG_FN: &str = "typed_keys_config";

/// The files that may name [`CONFIG_FN`].
pub(crate) const CONFIG_FILES: &[(&str, &str)] = &[
    ("developer-tools/xtask/src/toolchain.rs", "its definition"),
    ("developer-tools/xtask/src/typed_keys.rs", "its one caller"),
];

/// The scenario's label, which `INTUENCE_BOOT_TEST_ONLY` chooses by.
pub(crate) const LABEL: &str = "typed keys";

/// The label of each of [`scenarios`], in their order.
pub(crate) const LABELS: &[&str] = &[LABEL];

/// What the kernel's last line of the keyboard's proof ends with in a boot that types nothing. `keyboard_markers`
/// in the crate's root requires it in every such boot, and [`scenario`] leaves it out.
pub(crate) const NOTHING_TYPED: &[&str] = &[];

/// How long x is held, in milliseconds: the kernel's `HOLD_MS`, copied (ruling Q15: not lengthened without a
/// ruling). The next loan must begin within it.
const HOLD: u64 = 3_000;

/// The pause after each key typed alone, in milliseconds: longer than QEMU's own hold of a key, so that no
/// two of them cross.
const GAP: u64 = 300;

/// The kernel's lines that xtask types at.
const READY_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: typed_keys is ready; type the sequence";
const HOLD_LINE: &str = "intuence-kernel: keyboard: typed keys boot: hold x";
const CHORD_LINE: &str = "intuence-kernel: keyboard: typed keys boot: the secure attention key";
/// A holder reads nothing more: y, typed now, is still queued when its loan ends (TASKS item 289's control 11).
const UNREAD_LINE: &str = "intuence-kernel: keyboard: typed keys boot: one key unread";
/// The keyboard thread's rounds are held off: z, typed now, is queued, and its holder reads its press before any
/// round (TASKS item 289's U1, (a)).
const BEFORE_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: one key read before the thread's round";

/// The program has closed its keyboard, has the screen still, and has drawn on it once more (TASKS item 427).
const ALONE_LINE: &str = "intuence-kernel: keyboard: typed keys boot: the secure attention key with the screen lent alone";
/// The program has been lent the screen, and the keyboard's lender has not been asked yet.
const BETWEEN_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: the secure attention key between the two loans";
/// The program has ended by a fault of its own, and the kernel has recorded that.
const FAULT_LINE: &str = "intuence-kernel: keyboard: typed keys boot: the secure attention key after the program's own fault";

/// The secure attention key.
const CHORD: &[(&str, u64)] = &[("sendkey ctrl-alt-delete", 0)];

/// What xtask types, and at which line: QEMU's `sendkey` names (QEMU's manual), each with the pause after
/// it. The burst, 1 to 5, has none. x is held for [`HOLD`] ms.
const TYPING: &[Typing] = &[
    (
        READY_LINE,
        &[
            ("sendkey a", GAP),
            ("sendkey b", GAP),
            ("sendkey shift-c", GAP),
            ("sendkey ret", GAP),
            ("sendkey delete", GAP),
            ("sendkey kp_enter", GAP),
            ("sendkey 1", 0),
            ("sendkey 2", 0),
            ("sendkey 3", 0),
            ("sendkey 4", 0),
            ("sendkey 5", 0),
        ],
    ),
    (HOLD_LINE, &[("sendkey x 3000", 0)]),
    (CHORD_LINE, CHORD),
    (UNREAD_LINE, &[("sendkey y", 0)]),
    (BEFORE_LINE, &[("sendkey z", 0)]),
    (ALONE_LINE, CHORD),
    (BETWEEN_LINE, CHORD),
    (FAULT_LINE, CHORD),
];

/// Where the typed kernel is built.
pub(crate) fn target() -> PathBuf {
    crate::target_dir().join("typed-keys")
}

/// Clippy on the typed build, then the build, packed and signed.
pub(crate) fn build() -> Result<Vec<u8>> {
    stack_overflow::clippy_with(&target(), toolchain::typed_keys_config()?)?;
    stack_overflow::build_with(
        &target(),
        &toolchain::typed_keys_config()?,
        MARKER,
        "KERNEL.typed-keys.VNBF",
    )
}

/// Whether `boot-test`'s filter `only` chooses one of the typed boots: their kernel is built only then.
pub(crate) fn chosen(only: &str) -> bool {
    LABELS
        .iter()
        .any(|label| boot_scenarios::chosen(label, only))
}

/// `cargo xtask boot-typed-keys`: the build and its boots, on the machine `base` describes.
pub(crate) fn boot(base: &Settings) -> Result {
    let started = Instant::now();
    let kernel = build()?;
    for typed in scenarios(base) {
        crate::run_scenario(&typed, &kernel, base, None)
            .map_err(|e| format!("boot-typed-keys: {e}"))?;
    }
    println!(
        "xtask: boot-typed-keys passed in {} s",
        started.elapsed().as_secs()
    );
    Ok(())
}

/// Every boot of the typed build, on the machine `settings` describes: `boot-test` and `boot-typed-keys` make all
/// of them, and [`LABELS`] names them to the list of `boot_scenarios.rs` and to the merge rule's test.
pub(crate) fn scenarios(settings: &Settings) -> Vec<Scenario> {
    vec![scenario(settings)]
}

/// The boot: `boot-test`'s kernel boot on the machine `settings` describes, its screen judged as that boot's,
/// with the second monitor for the typing and the typed proof's lines.
pub(crate) fn scenario(settings: &Settings) -> Scenario {
    let mut scenario = crate::boot_scenario(settings);
    scenario.label = LABEL;
    scenario.built = Some(target());
    scenario.picture = Some(Looks {
        during: &[],
        end: crate::check_screen_text,
        typed: TYPING,
    });
    if let Some(at) = scenario
        .markers
        .iter()
        .position(|m| m == crate::KEYBOARD_LENT)
    {
        scenario.markers.splice(at..=at, markers());
    }
    scenario
}

/// The typed proof's lines, in order, in place of the program's line in a boot that types nothing. The
/// numbers the kernel measures (its waits each way, the time to the next loan, the process's number) are
/// left out; the kernel judges them.
fn markers() -> Vec<String> {
    vec![
        READY_LINE.into(),
        "intuence-kernel: keyboard: typed keys boot: typed_keys read 24 events: a, b, shift with c, return, delete and keypad enter, in order, each pressed then released, shift's bit on c: true; 1 to 5 at once, each pressed before it was released: true".into(),
        HOLD_LINE.into(),
        "intuence-kernel: keyboard: typed_keys was lent the display and the keyboard, with read and wait alone, and its first read was told to wait and its copy and its send of the handle refused: true; taken back with the display, its read answered loan_ended after ".into(),
        " through a port: true; it ended with its own code: true; the console had the screen again: true".into(),
        CHORD_LINE.into(),
        "intuence-kernel: keyboard: the secure attention key: process ".into(),
        "'s loan ended, and it is lent nothing more in this boot".into(),
        "intuence-kernel: keyboard: typed keys boot: the first holder waited through wait_one and through a port: true; x, held from its loan into the next one's, which began ".into(),
        format!(
            " ms after the press, within the hold of {HOLD} ms: true; the new holder's first read was told to wait, and it read no release of x: true; at the secure attention key it read left control and left alt pressed, and nothing of delete, then loan_ended: true; it is lent neither the display nor the keyboard again: true; it ended with its own code: true; the console had the screen again: true"
        ),
        UNREAD_LINE.into(),
        "intuence-kernel: keyboard: typed keys boot: a holder that read nothing after it was ready had y typed, and the display was taken back with y queued: true; the next holder's first read was told to wait, and it read nothing of y: true; taken back with the display, its read answered loan_ended: true; both ended with their own code: true; the console had the screen again: true".into(),
        BEFORE_LINE.into(),
        "intuence-kernel: keyboard: typed keys boot: a holder that read z's press before the keyboard thread's round, its release still queued, was woken through its port by that round: true; it ended with its own code: true; the console had the screen again: true".into(),
        "intuence-kernel: keyboard: typed keys boot: a holder drew on the screen once more after it had closed its keyboard, and read back what it had drawn: true".into(),
        ALONE_LINE.into(),
        "intuence-kernel: keyboard: the secure attention key: process ".into(),
        "'s loan ended, and it is lent nothing more in this boot".into(),
        "intuence-kernel: keyboard: typed keys boot: a holder closed its keyboard and kept the screen: true; the secure attention key ended its loan of the screen, and the console had the screen again: true; it is lent neither again: true; it ended with its own code: true".into(),
        BETWEEN_LINE.into(),
        "intuence-kernel: keyboard: the secure attention key: process ".into(),
        "'s loan ended, and it is lent nothing more in this boot".into(),
        "intuence-kernel: keyboard: typed keys boot: the secure attention key came once a program had been lent the screen, and before it was lent the keyboard: both lenders refused it then: true; it was not launched, for that reason: true; no loan of the keyboard began: true; the console had the screen again: true".into(),
        FAULT_LINE.into(),
        "intuence-kernel: keyboard: the secure attention key: nothing was lent".into(),
        "intuence-kernel: keyboard: typed keys boot: a holder ended by a fault of its own: true; the secure attention key that came after it did not change what had ended its loan: true; that is a failure: true; with the key's mark it would not be one: true; the console had the screen again: true".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hold xtask types is the one the markers name, and each key typed alone is followed by a pause.
    #[test]
    fn the_typing_holds_x_for_the_hold_and_pauses_between_keys() {
        let hold = TYPING
            .iter()
            .flat_map(|(_, keys)| keys.iter())
            .find(|(k, _)| k.starts_with("sendkey x "));
        assert_eq!(
            hold.map(|(k, _)| *k),
            Some(format!("sendkey x {HOLD}").as_str())
        );
        let (line, keys) = TYPING[0];
        assert_eq!(line, READY_LINE);
        assert!(keys.iter().take(6).all(|&(_, pause)| pause == GAP));
        assert!(keys.iter().skip(6).all(|&(_, pause)| pause == 0));
        assert!(
            TYPING
                .iter()
                .all(|(_, keys)| keys.iter().all(|(k, _)| k.starts_with("sendkey ")))
        );
    }

    /// The filter chooses the typed boot as `select_scenarios` would choose its scenario.
    #[test]
    fn the_filter_chooses_by_label() {
        assert!(chosen(""));
        assert!(chosen("typed"));
        assert!(chosen("kernel boot,typed keys"));
        assert!(!chosen("kernel boot"));
        for label in LABELS {
            assert!(chosen(label), "{label}");
        }
    }

    /// The labels are the scenarios' own, one each, whatever the machine.
    #[test]
    fn every_typed_boot_is_named() {
        for iommu in [crate::Iommu::Intel, crate::Iommu::Amd] {
            let made = scenarios(&Settings {
                iommu,
                ..Settings::default()
            });
            let labels: Vec<&str> = made.iter().map(|typed| typed.label).collect();
            assert_eq!(labels, LABELS);
        }
    }

    /// Whether the boot types is the machine's description, not the kernel's answer: on a machine that routes
    /// IRQ 1, the typed scenario expects every typed line and not the keyboard's "not supported", so a kernel
    /// that answered "not supported" there would fail on the first typed line it never printed, and xtask,
    /// which types only at those lines, would type nothing. Both IOMMUs route IRQ 1 (AMD-Vi since TASKS item
    /// 296), so both machines type; only one described without an 8042 drops the typed lines.
    #[test]
    fn every_machine_that_routes_irq_1_boots_typing() {
        for iommu in [crate::Iommu::Intel, crate::Iommu::Amd] {
            let typed = scenario(&Settings {
                iommu: iommu.clone(),
                ..Settings::default()
            });
            for line in markers() {
                assert!(typed.markers.contains(&line), "{iommu:?}: {line:?}");
            }
            assert!(
                !typed
                    .markers
                    .iter()
                    .any(|m| m.contains("keyboard: not supported")),
                "{iommu:?}"
            );
        }
    }
}
