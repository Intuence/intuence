//! TASKS item 289, K3 (ADR-0022; ruling Q4): the keyboard's typed boots, two of one kernel. `cargo xtask
//! boot-typed-keys` runs them alone, as a job of CI does (TASKS item 458), and `boot-test` runs them among its scenarios.
//!
//! The build is the kernel with one more flag, `--cfg intuence_typed_keys` ([`CFG`]), given by
//! `toolchain::typed_keys_config` alone, into `target/typed-keys` ([`target`]). The flag adds only the
//! keyboard proof's steps that wait for keys (`framekernel/src/keyboard_proof/typed.rs`), so the interrupt,
//! the decoder, the queue and the read are the same code in both builds. F1 (`bench::gate`) holds the flag's
//! name to [`FILES`]. F2 (`reproducible::gate`) keeps its text, "typed keys boot" ([`MARKER`]), out of every
//! other image, and [`build`] shows that it is in this one. Clippy runs on the build each time it is made,
//! since no other command compiles the typed part.
//!
//! Each boot is `boot-test`'s kernel boot, with lines of the typed kernel's in place of the keyboard's lines in a boot
//! that types nothing. xtask types through QEMU's second monitor, a unix socket of its own (ADR-0022 KB7; never TCP),
//! at some of the kernel's lines, once at each.
//!
//! **The first boot** ([`scenario`]) types at twelve lines ([`TYPING`]). Three disturb the check's ordinary cases, as a
//! person would who doesn't know of them (ADR-0013 Amendment 7; TASKS item 429): a key before a program's first read, a
//! key after it, and control, alt and delete. Each of those tries must be run again, and the last try passes. Then come
//! the typed steps: the sequence, x held for [`HOLD`] ms, control, alt and delete, y, which its holder leaves unread, z,
//! which its holder reads before the keyboard thread's round (TASKS item 289's U1), control, alt and delete three times
//! more: with the screen lent alone, between the two loans, and after the program's own fault (TASKS item 427), and
//! twelve keys, for which the holder's channel has no room.
//!
//! **The second** ([`in_every_try`]) types a key in every try ([`IN_EVERY_TRY`]). The check must end as "not checked":
//! not as a failure, not as a pass, and with no step after it. The keyboard is then lent to nobody. This boot alone lets
//! those words through, for the keyboard alone, as `boot-other-network` does for the network card: its verdict must name
//! the keyboard so, and nothing else. In every other boot they are a failure.
//!
//! On a machine whose keyboard has nothing to prove (no 8042, or IRQ 1 not routed) the kernel prints none of those
//! lines, nothing is typed, and both boots are judged as `boot-test`'s own.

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

/// The first boot's label, which `INTUENCE_BOOT_TEST_ONLY` chooses by.
pub(crate) const LABEL: &str = "typed keys";

/// The second's. It begins with the first's, so whoever chooses the one gets both.
const IN_EVERY_TRY_LABEL: &str = "typed keys in every try";

/// The label of each of [`scenarios`], in their order.
pub(crate) const LABELS: &[&str] = &[LABEL, IN_EVERY_TRY_LABEL];

/// How the last of the keyboard's lines ends in a boot that types nothing (ADR-0013 Amendment 7, N1): the controller gave
/// no byte while the keyboard was checked, and nothing was tried again. `keyboard_markers` in the crate's root demands it
/// of every such boot, behind [`crate::KEYBOARD_LAST`], and both of [`scenarios`] leave it out.
pub(crate) const NOTHING_TYPED: &[&str] = &["; 0 bytes from the controller, tried again 0 times"];

/// How long x is held, in milliseconds: the kernel's `HOLD_MS`, copied (ruling Q15: not lengthened without a
/// ruling). The next loan must begin within it.
const HOLD: u64 = 3_000;

/// The pause after each key typed alone, in milliseconds: longer than QEMU's own hold of a key, so that no
/// two of them cross.
const GAP: u64 = 300;

/// The kernel's lines that xtask types at: at the first line of the whole output that begins with the text, so no line
/// before it may have it.
///
/// Three are in the ordinary cases (TASKS item 429). The program has been lent the keyboard and has not read yet, in the
/// first try.
const BEFORE_READ_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: a key before the first read";
/// It has read once, in the second try.
const AFTER_READ_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: a key after the first read";
/// The case that holds off the keyboard thread's rounds, with one new try left.
const CHECK_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: during a check, the secure attention key";
/// The program has read once, in the third try and in the last one. The first boot leaves the third try's line
/// unanswered, so that try passes. The second answers both.
const THIRD_TRY_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: a key in try 3 too, or none";
const LAST_TRY_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: a key in try 4 too, or none";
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
/// The launcher reads nothing of what the program hands on, for as long as the keys come (TASKS item 429).
const MANY_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: twelve keys with the channel unread";

/// The secure attention key.
const CHORD: &[(&str, u64)] = &[("sendkey ctrl-alt-delete", 0)];

/// The key of somebody who doesn't know of the check.
const STRAY: &[(&str, u64)] = &[("sendkey q", 0)];

/// What xtask types in the first boot, and at which line: QEMU's `sendkey` names (QEMU's manual), each with the pause
/// after it. The burst, 1 to 5, has none. x is held for [`HOLD`] ms.
const TYPING: &[Typing] = &[
    (BEFORE_READ_LINE, STRAY),
    (AFTER_READ_LINE, STRAY),
    (CHECK_LINE, CHORD),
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
    (
        MANY_LINE,
        &[
            ("sendkey a", GAP),
            ("sendkey b", GAP),
            ("sendkey c", GAP),
            ("sendkey d", GAP),
            ("sendkey e", GAP),
            ("sendkey f", GAP),
            ("sendkey g", GAP),
            ("sendkey h", GAP),
            ("sendkey i", GAP),
            ("sendkey j", GAP),
            ("sendkey k", GAP),
            ("sendkey l", 0),
        ],
    ),
];

/// What xtask types in the second boot: a key in each of the check's four tries.
const IN_EVERY_TRY: &[Typing] = &[
    (BEFORE_READ_LINE, STRAY),
    (AFTER_READ_LINE, STRAY),
    (THIRD_TRY_LINE, STRAY),
    (LAST_TRY_LINE, STRAY),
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
    vec![scenario(settings), in_every_try(settings)]
}

/// The first boot: keys in the ordinary cases, which pass on their last try, and the typed steps after them.
pub(crate) fn scenario(settings: &Settings) -> Scenario {
    typed(settings, LABEL, TYPING, markers())
}

/// The second: a key in every try, so the check ends as "not checked", which this boot alone lets through. Where the
/// keyboard has nothing to prove, no key is typed, and the words are a failure as in every other boot.
fn in_every_try(settings: &Settings) -> Scenario {
    let mut scenario = typed(
        settings,
        IN_EVERY_TRY_LABEL,
        IN_EVERY_TRY,
        markers_in_every_try(),
    );
    if scenario.markers.iter().any(|marker| marker == NOT_CHECKED) {
        crate::let_unchecked(&mut scenario, "keyboard", |done, settings| {
            crate::check_unchecked_boot(done, settings, "keyboard", "with a key in every try")
        });
    }
    scenario
}

/// `boot-test`'s kernel boot on the machine `settings` describes, its screen judged as that boot's, with the second
/// monitor for the typing `typed`, and `lines` in place of the keyboard's own.
fn typed(
    settings: &Settings,
    label: &'static str,
    typed: &'static [Typing],
    lines: Vec<String>,
) -> Scenario {
    let mut scenario = crate::boot_scenario(settings);
    scenario.label = label;
    scenario.built = Some(target());
    scenario.picture = Some(Looks {
        during: &[],
        end: crate::check_screen_text,
        typed,
    });
    put_in(&mut scenario.markers, lines);
    scenario
}

/// Puts `lines` into `markers` in place of the keyboard's lines of a boot that types nothing: from
/// [`crate::KEYBOARD_LENT`], the first that a key can change, to the end of [`NOTHING_TYPED`], which says that none came. A
/// machine whose keyboard has nothing to prove has none of them, and its markers stay as they are. If the first is there
/// and the end is not behind it, the boot must fail, so [`NO_END`] is demanded, which no kernel writes.
fn put_in(markers: &mut Vec<String>, lines: Vec<String>) {
    let Some(from) = markers.iter().position(|m| m == crate::KEYBOARD_LENT) else {
        return;
    };
    let quiet = |m: &String| NOTHING_TYPED.last().is_some_and(|end| m == end);
    match markers.iter().rposition(quiet) {
        Some(to) if from < to => {
            markers.splice(from..=to, lines);
        }
        _ => markers.push(NO_END.into()),
    }
}

/// What a typed boot demands, and never gets, where the ordinary boot's list has the beginning of the keyboard's lines and
/// not their end.
const NO_END: &str = "typed keys: the kernel boot's list has no end of the keyboard's lines (typed_keys::NOTHING_TYPED)";

/// The record of a try that is run again, the `of_three`th.
fn tried_again(of_three: u32) -> String {
    format!(
        "intuence-kernel: keyboard: keys came during this check, so it is tried again ({of_three} of 3)"
    )
}

/// The check's own word where keys came in its every try.
const NOT_CHECKED: &str =
    "intuence-kernel: keyboard: not checked, because keys came in the last try too";

/// The end of the check's last line, after its count of the controller's bytes, which is left out: the first boot's last
/// new try passes, and the second's is the one that ends the check.
const THREE_NEW_TRIES: &str = " bytes from the controller, tried again 3 times";

/// The keyboard's lines in the first boot, in order, in place of those from [`crate::KEYBOARD_LENT`] to
/// [`NOTHING_TYPED`] in a boot that types nothing. [`crate::KEYBOARD_BEFORE`] is the last ordinary case's, which the typed
/// steps follow, and [`crate::KEYBOARD_LAST`] begins the check's last line. The numbers the kernel measures (its waits each
/// way, the time to the next loan, the process's number) are left out; the kernel judges them.
fn markers() -> Vec<String> {
    vec![
        BEFORE_READ_LINE.into(),
        tried_again(1),
        AFTER_READ_LINE.into(),
        tried_again(2),
        THIRD_TRY_LINE.into(),
        crate::KEYBOARD_LENT.into(),
        CHECK_LINE.into(),
        "intuence-kernel: keyboard: the secure attention key: process ".into(),
        "'s loan ended, and it is lent nothing more in this boot".into(),
        tried_again(3),
        crate::KEYBOARD_BEFORE.into(),
        READY_LINE.into(),
        "intuence-kernel: keyboard: typed keys boot: typed_keys read 24 events: a, b, shift with c, return, delete and keypad enter, in order, each pressed then released, shift's bit on c: true; 1 to 5 at once, each pressed before it was released: true".into(),
        HOLD_LINE.into(),
        "intuence-kernel: keyboard: typed keys boot: the first holder's first read was told to wait: true; the display was taken back on x's press, and its read answered loan_ended: true; it ended with its own code: true; the console had the screen again: true".into(),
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
        "intuence-kernel: keyboard: typed keys boot: a holder that read z's press before the keyboard thread's round, its release still queued, was woken through its port by that round: true; it read the release after that: true; it ended with its own code: true; the console had the screen again: true".into(),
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
        MANY_LINE.into(),
        "intuence-kernel: keyboard: typed keys boot: a holder of more keys than the channel had room for, while nobody read it, handed on every one, in order: true; taken back with the display, its read answered loan_ended: true; it ended with its own code: true; the console had the screen again: true".into(),
        crate::KEYBOARD_LAST.into(),
        THREE_NEW_TRIES.into(),
    ]
}

/// The keyboard's lines in the second boot, in place of the same: a key in each of the check's four tries, and then the
/// check's end.
fn markers_in_every_try() -> Vec<String> {
    vec![
        BEFORE_READ_LINE.into(),
        tried_again(1),
        AFTER_READ_LINE.into(),
        tried_again(2),
        THIRD_TRY_LINE.into(),
        tried_again(3),
        LAST_TRY_LINE.into(),
        NOT_CHECKED.into(),
        crate::KEYBOARD_LAST.into(),
        THREE_NEW_TRIES.into(),
        "intuence-kernel: keyboard: typed keys boot: the check has not passed, and a process that was granted the keyboard and had the screen was not lent it after that: true".into(),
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
        let at = |line: &str| {
            let (_, keys) = TYPING.iter().find(|(at, _)| *at == line).expect(line);
            *keys
        };
        let keys = at(READY_LINE);
        assert!(keys.iter().take(6).all(|&(_, pause)| pause == GAP));
        assert!(keys.iter().skip(6).all(|&(_, pause)| pause == 0));
        // Twelve keys, each with a pause before the next.
        let (last, others) = at(MANY_LINE).split_last().expect("twelve keys");
        assert_eq!((others.len(), last.1), (11, 0));
        assert!(others.iter().all(|&(_, pause)| pause == GAP));
        for typing in [TYPING, IN_EVERY_TRY] {
            for (_, keys) in typing {
                assert!(keys.iter().all(|(k, _)| k.starts_with("sendkey ")));
            }
        }
    }

    /// TASKS item 429: each line that xtask types at is one of its boot's markers, in the markers' order, so a boot whose
    /// kernel never wrote it goes red. And no line that the boot demands before it has its text, from the first line of the
    /// kernel's on, so nothing is typed too early. The first boot leaves the third try's line unanswered.
    #[test]
    fn each_line_that_is_typed_at_is_waited_for() {
        let machine = Settings::default();
        for (typing, markers) in [
            (TYPING, scenario(&machine).markers),
            (IN_EVERY_TRY, in_every_try(&machine).markers),
        ] {
            let mut last = None;
            for (line, _) in typing {
                let at = markers.iter().position(|marker| marker.contains(line));
                let at = at.expect(line);
                assert_eq!(markers[at], *line);
                assert!(last < Some(at), "{line}");
                last = Some(at);
            }
        }
        assert!(!TYPING.iter().any(|(line, _)| *line == THIRD_TRY_LINE));
        assert!(markers().iter().any(|marker| marker == THIRD_TRY_LINE));
    }

    /// What a typed boot takes out of the ordinary boot's markers is the demand for no byte, and nothing else: every other
    /// of the keyboard's lines there is demanded here too, in the same order. The second boot ends within the second case,
    /// so it demands none of the cases' lines. All before the keyboard's lines and all behind them is demanded in both, but
    /// for the verdict's own "not checked" in the second.
    #[test]
    fn the_ordinary_cases_lines_are_demanded_here_too() {
        let machine = Settings::default();
        let boot = crate::boot_scenario(&machine).markers;
        let at = |line: &str| boot.iter().position(|marker| marker == line).expect(line);
        let (from, to) = (at(crate::KEYBOARD_LENT), at(NOTHING_TYPED[0]));
        let first = markers();
        let mut rest = first.iter();
        for line in &boot[from..to] {
            assert!(rest.any(|marker| marker == line), "{line}");
        }
        let around = |lines: Vec<String>| [&boot[..from], &lines, &boot[to + 1..]].concat();
        assert_eq!(scenario(&machine).markers, around(markers()));
        let mut second = in_every_try(&machine).markers;
        second.retain(|marker| marker != "; not checked: keyboard");
        assert_eq!(second, around(markers_in_every_try()));
    }

    /// The typed lines go in only where the keyboard's lines are, whole: a list without them stays as it is, and one that
    /// has their beginning and not their end behind it demands what no kernel writes, so its boot fails.
    #[test]
    fn a_list_without_the_end_of_the_keyboard_s_lines_fails_the_boot() {
        let list = |lines: &[&str]| -> Vec<String> {
            lines.iter().map(|line| (*line).to_owned()).collect()
        };
        let quiet = NOTHING_TYPED[0];
        for (before, after) in [
            (list(&["a", "b"]), list(&["a", "b"])),
            (
                list(&["a", crate::KEYBOARD_LENT, "b", quiet, "c"]),
                list(&["a", "typed", "c"]),
            ),
            (
                list(&["a", crate::KEYBOARD_LENT, "b"]),
                list(&["a", crate::KEYBOARD_LENT, "b", NO_END]),
            ),
            (
                list(&[quiet, crate::KEYBOARD_LENT]),
                list(&[quiet, crate::KEYBOARD_LENT, NO_END]),
            ),
        ] {
            let mut markers = before;
            put_in(&mut markers, list(&["typed"]));
            assert_eq!(markers, after);
        }
    }

    /// TASKS item 429, the Founder session's conditions: "not checked" is let through by the one boot that types a key in
    /// every try, and for the keyboard alone. The first typed boot fails on the same words as every other boot, and the
    /// second demands them of its verdict.
    #[test]
    fn only_a_key_in_every_try_lets_not_checked_through() {
        let machine = Settings::default();
        let ordinary = crate::boot_scenario(&machine).failures;
        let (first, second) = (scenario(&machine), in_every_try(&machine));
        assert_eq!(first.failures, ordinary, "the first boot's failures");
        let mut let_through = ordinary;
        let_through.retain(|words| !second.failures.contains(words));
        assert_eq!(let_through.len(), 1, "{let_through:?}");
        assert!(let_through[0].contains("not checked"), "{let_through:?}");
        let demands = |scenario: &Scenario| {
            let of_verdict = |marker: &&String| marker.contains("; not checked: ");
            scenario.markers.iter().filter(of_verdict).count()
        };
        assert_eq!((demands(&first), demands(&second)), (0, 1));
    }

    /// The filter chooses the typed boots as `select_scenarios` would choose their scenarios.
    #[test]
    fn the_filter_chooses_by_label() {
        assert!(chosen(""));
        assert!(chosen("typed"));
        assert!(chosen("kernel boot,typed keys"));
        assert!(chosen("in every try"));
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
