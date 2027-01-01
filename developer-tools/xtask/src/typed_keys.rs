//! TASKS item 289, K3 (ADR-0022; ruling Q4): the keyboard's typed boots, all of one kernel. `cargo xtask
//! boot-typed-keys` runs them alone, as a job of CI does (TASKS item 458), and `boot-test` runs them among its scenarios.
//!
//! The build is the kernel with one more flag, `--cfg intuence_typed_keys` ([`CFG`]), given by
//! `toolchain::typed_keys_config` alone, into `target/typed-keys` ([`target`]). The flag adds only the
//! keyboard proof's steps that wait for keys (`framekernel/src/keyboard_proof/typed.rs`) and what the three stops
//! planted there need, so the interrupt, the decoder, the queue and the read are the same code in both builds. F1
//! (`bench::gate`) holds the flag's
//! name to [`FILES`]. F2 (`reproducible::gate`) keeps its text, "typed keys boot" ([`MARKER`]), out of every
//! other image, and [`build`] shows that it is in this one. Clippy runs on the build each time it is made,
//! since no other command compiles the typed part.
//!
//! Each boot is `boot-test`'s kernel boot, with lines of the typed kernel's in place of the keyboard's lines in a boot
//! that types nothing. xtask types through QEMU's second monitor, a unix socket of its own (ADR-0022 KB7; never TCP),
//! at some of the kernel's lines, once at each. The first of them comes before every case of the check, and the key typed
//! there chooses the boot ([`CHOICE_LINE`]; TASKS item 420).
//!
//! **The first boot** ([`scenario`]) types at thirteen lines ([`TYPING`]). After the first, three disturb the check's
//! ordinary cases, as a person would who doesn't know of them (ADR-0013 Amendment 7; TASKS item 429): a key before a
//! program's first read, a key after it, and control, alt and delete. Each of those tries must be run again, and the last
//! try passes. Then come the typed steps: the sequence, x held for [`HOLD`] ms, control, alt and delete, y, which its
//! holder leaves unread, z, which its holder reads before the keyboard thread's round (TASKS item 289's U1), control, alt
//! and delete three times more: with the screen lent alone, between the two loans, and after the program's own fault
//! (TASKS item 427), and twelve keys, for which the holder's channel has no room.
//!
//! **The second** ([`in_every_try`]) types a key in every try ([`IN_EVERY_TRY`]). The check must end as "not checked":
//! not as a failure, not as a pass, and with no step after it. The keyboard is then lent to nobody. This boot alone lets
//! those words through, for the keyboard alone, as `boot-other-network` does for the network card: its verdict must name
//! the keyboard so, and nothing else. In every other boot they are a failure.
//!
//! **The last three** ([`stopped`]) each end with the report of a stop that the kernel plants (ADR-0021 Amendment 2, P6;
//! TASKS item 420), with four known values in RAX, RBX, RCX and RDX:
//!
//! - **Before the mark** ([`BEFORE_THE_MARK`]) that a person may have typed into a program. The report shows the four,
//!   and [`check_stop`] must find each. This is the control of the same search in the other two.
//! - **With the mark set, while a program has the screen and the keyboard** ([`WHILE_IT_RUNS`]).
//! - **With the mark set, once the secure attention key has ended both loans** ([`AFTER_THE_KEYS`]). A mark that went out
//!   with a loan would show here.
//!
//! In the last two the report must say "not shown" for each of the four, and [`check_stop`] may find none. That they are
//! missing is not enough, since they are also missing from a report that never came or was cut short. In all three the
//! kernel says that the stop's situation is there, and that line is demanded. The report must be the last thing said, and
//! the screen must show it.
//!
//! On a machine whose keyboard has nothing to prove (no 8042, or IRQ 1 not routed) the kernel prints none of those
//! lines, nothing is typed, and every one of these boots is judged as `boot-test`'s own.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::settings::Settings;
use crate::{
    Completed, Looks, Result, STOP_EXCEPTION, Scenario, Typing, boot_scenarios, stack_overflow,
    toolchain,
};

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
        "framekernel/src/typed_text.rs",
        "what sets the mark that a person may have typed, which no other build does yet",
    ),
    (
        "framekernel/frame/src/cpu.rs",
        "the planted stop with four known registers",
    ),
    (
        "developer-tools/xtask/src/toolchain.rs",
        "the one place the flag is given",
    ),
    ("developer-tools/xtask/src/typed_keys.rs", "this command"),
    (
        "developer-tools/xtask/src/kernel_stops_keys.rs",
        "the condition on which the keyboard proof isn't among the files that a person's keys go through",
    ),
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

/// The second's. It begins with the first's, as every other here, so whoever chooses the first gets them all.
const IN_EVERY_TRY_LABEL: &str = "typed keys in every try";

/// The label of each of [`scenarios`], in their order.
pub(crate) const LABELS: &[&str] = &[
    LABEL,
    IN_EVERY_TRY_LABEL,
    BEFORE_THE_MARK.label,
    WHILE_IT_RUNS.label,
    AFTER_THE_KEYS.label,
];

/// How the last of the keyboard's lines ends in a boot that types nothing (ADR-0013 Amendment 7, N1): the controller gave
/// no byte while the keyboard was checked, and nothing was tried again. `keyboard_markers` in the crate's root demands it
/// of every such boot, behind [`crate::KEYBOARD_LAST`], and each of [`scenarios`] leaves it out.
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
/// The first comes before every case, with a program that has the screen and the keyboard. The key says how the boot goes
/// on (TASKS item 420): n for no planted stop, s for one before any mark is set, r for one with the mark set and a program
/// running, e for one with the mark set and the screen back.
const CHOICE_LINE: &str =
    "intuence-kernel: keyboard: typed keys boot: a key chooses how this boot goes on";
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

/// The choice of a boot without a planted stop.
const NO_STOP: &[(&str, u64)] = &[("sendkey n", 0)];

/// What xtask types in the first boot, and at which line: QEMU's `sendkey` names (QEMU's manual), each with the pause
/// after it. The burst, 1 to 5, has none. x is held for [`HOLD`] ms.
const TYPING: &[Typing] = &[
    (CHOICE_LINE, NO_STOP),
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
    (CHOICE_LINE, NO_STOP),
    (BEFORE_READ_LINE, STRAY),
    (AFTER_READ_LINE, STRAY),
    (THIRD_TRY_LINE, STRAY),
    (LAST_TRY_LINE, STRAY),
];

/// A boot that ends with a planted stop.
struct Stop {
    label: &'static str,
    /// What xtask types: the choice, and what the stop waits for.
    typing: &'static [Typing],
    /// The kernel's lines from the choice to the report, in order. The last says that the stop's situation is there.
    lines: &'static [&'static str],
    /// How the report begins, which says who had the screen.
    begins: &'static str,
    /// Whether the kernel has set the mark, so the report may show none of the four values.
    marked: bool,
}

/// The stop before the mark, with the first program ready and both its loans open.
const BEFORE_THE_MARK: Stop = Stop {
    label: "typed keys and a stop before the mark",
    typing: &[(CHOICE_LINE, &[("sendkey s", 0)])],
    lines: &[
        CHOICE_LINE,
        "intuence-kernel: keyboard: typed keys boot: s: the program is ready and has both loans: the kernel stops here, before any mark, with four known registers",
    ],
    begins: crate::SCREEN_SEIZED,
    marked: false,
};

/// The stop with the mark set, while a second program has both loans.
const WHILE_IT_RUNS: Stop = Stop {
    label: "typed keys and a stop with the mark set",
    typing: &[(CHOICE_LINE, &[("sendkey r", 0)])],
    lines: &[
        CHOICE_LINE,
        "intuence-kernel: keyboard: typed keys boot: r: a stop with the mark set and a program running; the program that heard the key ended with its own code: true; the console had the screen again: true",
        "intuence-kernel: keyboard: typed keys boot: with the mark set, the program is ready and has both loans: the kernel stops here, with four known registers",
    ],
    begins: crate::SCREEN_SEIZED,
    marked: true,
};

/// The second program has both loans, with the mark set: the secure attention key ends them.
const MARKED_LINE: &str = "intuence-kernel: keyboard: typed keys boot: with the mark set, the program is ready and has both loans: the secure attention key";

/// The stop with the mark set, once the secure attention key has ended both loans, the console has the screen again and
/// the keyboard's thread has written the key's line.
const AFTER_THE_KEYS: Stop = Stop {
    label: "typed keys and a stop with the mark set and the screen back",
    typing: &[(CHOICE_LINE, &[("sendkey e", 0)]), (MARKED_LINE, CHORD)],
    lines: &[
        CHOICE_LINE,
        "intuence-kernel: keyboard: typed keys boot: e: a stop with the mark set, once the keys have taken the screen; the program that heard the key ended with its own code: true; the console had the screen again: true",
        MARKED_LINE,
        "intuence-kernel: keyboard: the secure attention key: process ",
        "'s loan ended, and it is lent nothing more in this boot",
        "intuence-kernel: keyboard: typed keys boot: with the mark set, the keys ended both loans, the console has the screen again and the thread has written the key's line: the kernel stops here, with four known registers",
    ],
    begins: "intuence-kernel: for this report: ",
    marked: true,
};

/// How long the output of a planted stop's boot is read on after its last marker: nothing may follow the report.
const QUIET: Duration = Duration::from_secs(2);

/// What a planted stop has in RAX, RBX and RCX, as letters: the kernel's `registers` (`keyboard_proof/typed.rs`), copied.
/// The first letter is the lowest byte.
const LETTERS: [(&str, &[u8; 8]); 3] = [
    ("RAX", b"rosewood"),
    ("RBX", b"icebergs"),
    ("RCX", b"marigold"),
];

/// What it has in RDX: the address that lies this far behind the image's base.
const IN_THE_IMAGE: u64 = 0x5AFE;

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
    vec![
        scenario(settings),
        in_every_try(settings),
        stopped(settings, &BEFORE_THE_MARK),
        stopped(settings, &WHILE_IT_RUNS),
        stopped(settings, &AFTER_THE_KEYS),
    ]
}

/// The first boot: keys in the ordinary cases, which pass on their last try, and the typed steps after them.
pub(crate) fn scenario(settings: &Settings) -> Scenario {
    typed(settings, LABEL, TYPING, &NO_STOP_LINES, markers())
}

/// The second: a key in every try, so the check ends as "not checked", which this boot alone lets through. Where the
/// keyboard has nothing to prove, no key is typed, and the words are a failure as in every other boot.
fn in_every_try(settings: &Settings) -> Scenario {
    let mut scenario = typed(
        settings,
        IN_EVERY_TRY_LABEL,
        IN_EVERY_TRY,
        &NO_STOP_LINES,
        markers_in_every_try(),
    );
    if scenario.markers.iter().any(|marker| marker == NOT_CHECKED) {
        crate::let_unchecked(&mut scenario, "keyboard", |done, settings| {
            crate::check_unchecked_boot(done, settings, "keyboard", "with a key in every try")
        });
    }
    scenario
}

/// The boot that ends with `stop`: the kernel stops where the key chooses it, once it has said that the stop's situation is
/// there, and its report ends the boot. Taken out of the failures is only what such a report is meant to say, an
/// undefined instruction's name and the beginning of its last line. Every other exception still fails the boot, and so
/// does a second report. Where the keyboard has nothing to prove, nothing is planted, and the boot is judged as every
/// other.
fn stopped(settings: &Settings, stop: &Stop) -> Scenario {
    let mut scenario = typed(settings, stop.label, stop.typing, stop.lines, Vec::new());
    let stops_here = scenario
        .markers
        .iter()
        .position(|m| stop.lines.last().is_some_and(|line| m == line));
    let Some(last) = stops_here else {
        return scenario;
    };
    scenario.markers.truncate(last + 1);
    scenario.markers.extend(stop.report().map(String::from));
    scenario
        .failures
        .retain(|f| *f != UNDEFINED && *f != STOP_EXCEPTION);
    let check: fn(&Completed, &Settings) -> Result = if stop.marked {
        |done, _| check_report(done, true)
    } else {
        |done, _| check_report(done, false)
    };
    scenario.check = Some(check);
    scenario.quiet = Some(QUIET);
    scenario
}

/// `boot-test`'s kernel boot on the machine `settings` describes, its screen judged as that boot's, with the second
/// monitor for the typing `typed`, with the lines of the `choice` before the check's cases, and with `lines` in place of
/// the keyboard's own.
fn typed(
    settings: &Settings,
    label: &'static str,
    typed: &'static [Typing],
    choice: &[&str],
    lines: Vec<String>,
) -> Scenario {
    let mut scenario = crate::boot_scenario(settings);
    scenario.label = label;
    scenario.built = Some(target());
    scenario.picture = Some(Looks {
        during: &[],
        end: crate::check_screen_text,
        typed,
        typed_start: None,
    });
    put_in(&mut scenario.markers, choice, lines);
    scenario
}

/// Puts `lines` into `markers` in place of the keyboard's lines of a boot that types nothing: from
/// [`crate::KEYBOARD_LENT`], the first that a key can change, to the end of [`NOTHING_TYPED`], which says that none came. And
/// the lines of the `choice` before [`FIRST_CASE`], where the kernel writes them. A machine whose keyboard has nothing to
/// prove has none of them, and its markers stay as they are. If one of the three is there and not in this order with the
/// others, the boot must fail, so [`NO_END`] is demanded, which no kernel writes.
fn put_in(markers: &mut Vec<String>, choice: &[&str], lines: Vec<String>) {
    let Some(from) = markers.iter().position(|m| m == crate::KEYBOARD_LENT) else {
        return;
    };
    let quiet = |m: &String| NOTHING_TYPED.last().is_some_and(|end| m == end);
    let first = markers.iter().position(|m| m.starts_with(FIRST_CASE));
    match (first, markers.iter().rposition(quiet)) {
        (Some(first), Some(to)) if first < from && from < to => {
            markers.splice(from..=to, lines);
            markers.splice(first..first, choice.iter().map(|&line| line.into()));
        }
        _ => markers.push(NO_END.into()),
    }
}

/// How the line of the check's first case begins, which no key can change: the kernel asks for the choice before it.
const FIRST_CASE: &str =
    "intuence-kernel: keyboard: refused to a process with the display and without the right: ";

/// What a typed boot demands, and never gets, where the ordinary boot's list has [`crate::KEYBOARD_LENT`] and not the
/// first case's line before it, or not the end of the keyboard's lines behind it.
const NO_END: &str = "typed keys: the kernel boot's list has not the first case's line (typed_keys::FIRST_CASE), then the lent program's, then the end of the keyboard's lines (typed_keys::NOTHING_TYPED)";

/// The kernel's lines about the choice in a boot without a planted stop.
const NO_STOP_LINES: [&str; 2] = [
    CHOICE_LINE,
    "intuence-kernel: keyboard: typed keys boot: n: no stop is planted in this boot; the program that heard the key ended with its own code: true; the console had the screen again: true",
];

/// What a boot's list of failures calls the planted stop's exception.
const UNDEFINED: &str = "(#UD invalid opcode)";

impl Stop {
    /// The report, in order: who had the screen, and that the kernel's own instruction was undefined. [`check_stop`]
    /// judges what it says of the registers.
    fn report(&self) -> [&'static str; 4] {
        [
            self.begins,
            "intuence-kernel: exception 6 (#UD invalid opcode) at rip image +0x",
            ", error code 0x0",
            STOP_EXCEPTION,
        ]
    }
}

/// The whole boot of a planted stop: QEMU did not reset the machine, which under `-no-reboot` ends it, and [`check_stop`]
/// on the kernel's lines. That the screen shows those lines is the picture's own check.
fn check_report(done: &Completed, marked: bool) -> Result {
    if done.exited {
        return Err("QEMU exited by itself: under -no-reboot that is the machine resetting".into());
    }
    check_stop(&done.serial, marked)
}

/// From the line at which the key is typed on: one exception's report, whose last line is the last thing said, with RSP
/// told as an offset in the direct map, where the boot stack lies. If the stop came before any mark, that line ends with
/// the four values and [`given_away`] finds each of them. If a mark was set (`marked`), it finds none, and the line says
/// "not shown" four times.
fn check_stop(serial: &str, marked: bool) -> Result {
    let start = serial
        .find(CHOICE_LINE)
        .ok_or("no line that asks for the first key")?;
    let after = serial[start..].trim_end();
    let exceptions = after.matches("intuence-kernel: exception ").count();
    if exceptions != 1 {
        return Err(format!(
            "{exceptions} exception reports after the first key, where only the planted stop's may be"
        ));
    }
    let last = after.lines().last().unwrap_or_default();
    let Some(registers) = last.strip_prefix(STOP_EXCEPTION) else {
        return Err(format!(
            "{last:?} is the last line, where the planted stop's report must end the boot"
        ));
    };
    let found = given_away(after, image_base(serial)?);
    let told = |(register, how): &(&str, Option<&str>)| {
        how.map_or_else(
            || format!("{register} is not there"),
            |how| format!("{register} is there {how}"),
        )
    };
    if found.iter().any(|(_, how)| how.is_some() == marked) {
        return Err(format!(
            "with {}, of a planted stop's registers {}",
            if marked {
                "a mark set"
            } else {
                "no mark set, where the search must find each"
            },
            found.iter().map(told).collect::<Vec<_>>().join(", ")
        ));
    }
    let ends = if marked {
        " rax not shown rbx not shown rcx not shown rdx not shown".into()
    } else {
        let [(_, rax), (_, rbx), (_, rcx)] =
            LETTERS.map(|(name, letters)| (name, u64::from_le_bytes(*letters)));
        format!(" rax {rax:#x} rbx {rbx:#x} rcx {rcx:#x} rdx image +{IN_THE_IMAGE:#x}")
    };
    // In the direct map, where the boot stack lies.
    let in_the_direct_map = registers.starts_with("direct map +0x");
    if !in_the_direct_map || !registers.ends_with(&ends) {
        return Err(format!(
            "{last:?} is the report's last line, where RSP must be told as an offset in the direct map and the end must be {ends:?}"
        ));
    }
    Ok(())
}

/// The base of the kernel's image, as the kernel's first lines say it in a test boot.
fn image_base(serial: &str) -> Result<u64> {
    const LOADED: &str = "intuence-kernel: loaded at 0x";
    let at = serial.find(LOADED).ok_or("no line says the image's base")? + LOADED.len();
    let digits = serial[at..].split(' ').next().unwrap_or_default();
    u64::from_str_radix(digits, 16).map_err(|_| format!("{digits:?} is no base of an image"))
}

/// Of each of a planted stop's registers, in which way `text` gives its value away, if it does. The image's base is
/// `image`.
fn given_away(text: &str, image: u64) -> [(&'static str, Option<&'static str>); 4] {
    let text = text.to_lowercase();
    let [rax, rbx, rcx] = LETTERS.map(|(name, letters)| {
        let word = String::from_utf8_lossy(letters).into_owned();
        (name, ("as letters", word), u64::from_le_bytes(*letters))
    });
    let told = ("as an offset", format!("image +{IN_THE_IMAGE:#x}"));
    let rdx = ("RDX", told, image.wrapping_add(IN_THE_IMAGE));
    [rax, rbx, rcx, rdx].map(|(name, own, value)| {
        let how = [own]
            .into_iter()
            .chain(as_numbers(value))
            .find(|(_, form)| text.contains(form.as_str()));
        (name, how.map(|(how, _)| how))
    })
}

/// The ways in which `value` can stand in a text as a number, in small letters: whole, with its bytes in the other order,
/// and each half of both. A half with every bit set is left out, since it is the upper half of every address in the
/// kernel's image, and says nothing.
fn as_numbers(value: u64) -> impl Iterator<Item = (&'static str, String)> {
    let other = value.swap_bytes();
    let half = |half: u64| format!("{:x}", half & u64::from(u32::MAX));
    [
        ("as a number", format!("{value:x}")),
        ("with its bytes in the other order", format!("{other:x}")),
        ("with its upper half", half(value >> 32)),
        ("with its lower half", half(value)),
        ("with its upper half in the other order", half(other >> 32)),
        ("with its lower half in the other order", half(other)),
    ]
    .into_iter()
    .filter(|(_, form)| form != "ffffffff")
}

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

    const STOPS: [&Stop; 3] = [&BEFORE_THE_MARK, &WHILE_IT_RUNS, &AFTER_THE_KEYS];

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
        let stops = STOPS.map(|stop| stop.typing);
        for typing in [TYPING, IN_EVERY_TRY].into_iter().chain(stops) {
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
        let stops = STOPS.map(|stop| (stop.typing, stopped(&machine, stop).markers));
        for (typing, markers) in [
            (TYPING, scenario(&machine).markers),
            (IN_EVERY_TRY, in_every_try(&machine).markers),
        ]
        .into_iter()
        .chain(stops)
        {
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
    /// for the verdict's own "not checked" in the second. The last three end at the stop: all before the choice is demanded
    /// there too, then the stop's own lines, the last of which says that its situation is there, and then the report alone.
    #[test]
    fn the_ordinary_cases_lines_are_demanded_here_too() {
        let machine = Settings::default();
        let boot = crate::boot_scenario(&machine).markers;
        let at = |line: &str| boot.iter().position(|marker| marker == line).expect(line);
        let (from, to) = (at(crate::KEYBOARD_LENT), at(NOTHING_TYPED[0]));
        let case = boot
            .iter()
            .position(|marker| marker.starts_with(FIRST_CASE));
        let case = case.expect("the first case's line");
        let first = markers();
        let mut rest = first.iter();
        for line in &boot[from..to] {
            assert!(rest.any(|marker| marker == line), "{line}");
        }
        let around = |lines: Vec<String>| {
            let choice = NO_STOP_LINES.map(String::from);
            [
                &boot[..case],
                &choice,
                &boot[case..from],
                &lines,
                &boot[to + 1..],
            ]
            .concat()
        };
        assert_eq!(scenario(&machine).markers, around(markers()));
        let mut second = in_every_try(&machine).markers;
        second.retain(|marker| marker != "; not checked: keyboard");
        assert_eq!(second, around(markers_in_every_try()));
        for stop in STOPS {
            let own = [stop.lines, &stop.report()].concat();
            let own: Vec<String> = own.into_iter().map(String::from).collect();
            assert_eq!(
                stopped(&machine, stop).markers,
                [&boot[..case], &own].concat(),
                "{}",
                stop.label
            );
        }
    }

    /// The typed lines go in only where the keyboard's lines are, whole: a list without them stays as it is, and one that
    /// has their beginning, and not the first case before it or not their end behind it, demands what no kernel writes, so
    /// its boot fails.
    #[test]
    fn a_list_without_the_end_of_the_keyboard_s_lines_fails_the_boot() {
        let list = |lines: &[&str]| -> Vec<String> {
            lines.iter().map(|line| (*line).to_owned()).collect()
        };
        let (case, lent, quiet) = (FIRST_CASE, crate::KEYBOARD_LENT, NOTHING_TYPED[0]);
        for (before, after) in [
            (list(&["a", "b"]), list(&["a", "b"])),
            (
                list(&["a", case, "b", lent, "c", quiet, "d"]),
                list(&["a", "choice", case, "b", "typed", "d"]),
            ),
            (
                list(&["a", lent, "b", quiet]),
                list(&["a", lent, "b", quiet, NO_END]),
            ),
            (
                list(&[lent, case, quiet]),
                list(&[lent, case, quiet, NO_END]),
            ),
            (
                list(&["a", case, lent, "b"]),
                list(&["a", case, lent, "b", NO_END]),
            ),
            (
                list(&[quiet, case, lent]),
                list(&[quiet, case, lent, NO_END]),
            ),
        ] {
            let mut markers = before;
            put_in(&mut markers, &["choice"], list(&["typed"]));
            assert_eq!(markers, after);
        }
    }

    /// Every line that a boot waits for about the choice and the planted stops is the kernel's own, once and word for word as
    /// its source writes it, so a word too many fails here and not in a boot. Each text is looked for with its quotation
    /// marks: without them one that is too short would pass, here and in a boot. The two parts of the line about the secure
    /// attention key are the keyboard's own, in `kbd.rs`, with the process's number between them.
    #[test]
    fn the_lines_of_the_choice_and_of_the_stops_are_the_kernel_s() {
        const KEYBOARD: &str = "intuence-kernel: keyboard: ";
        const TYPED: &str = "typed keys boot: ";
        const HEARD: &str = "; the program that heard the key";
        let typed_part = include_str!("../../../framekernel/src/keyboard_proof/typed.rs");
        let keyboard = include_str!("../../../framekernel/src/kbd.rs");
        let stands = |source: &str, text: &str| {
            let times = source.matches(&format!("\"{text}\"")).count();
            assert_eq!(times, 1, "in the kernel's source: {text:?}");
        };
        stands(typed_part, &format!("{KEYBOARD}{TYPED}{{line}}"));
        stands(keyboard, &format!("{KEYBOARD}{{line}}"));
        let mut own = Vec::new();
        let stops = STOPS.iter().flat_map(|stop| stop.lines);
        for &line in NO_STOP_LINES.iter().chain(stops) {
            let text = line.strip_prefix(KEYBOARD).unwrap_or(line);
            let Some(text) = text.strip_prefix(TYPED) else {
                own.push(text);
                continue;
            };
            let Some((choice, values)) = text.split_once(HEARD) else {
                stands(typed_part, text);
                continue;
            };
            stands(typed_part, choice);
            // The end is the same for every key, with the two values that the kernel found.
            let values = values.replacen("true", "{gone}", 1);
            let values = values.replacen("true", "{back}", 1);
            stands(typed_part, &format!("{{choice}}{HEARD}{values}{{}}"));
        }
        stands(keyboard, &own.join("{holder}"));
    }

    /// The image's base in the texts below, as a test boot says it.
    const BASE: u64 = 0xFFFF_FFFF_DC20_0000;

    /// Real records, word for word, one of each of [`STOPS`] and in their order. They come from the three starts of the turn
    /// `try-4` of TASKS item 420, 2026-12-26, on the development Mac, in QEMU 11.2.0 with its software processor. Of each there
    /// is the line that says the image's base, the two lines of the breakpoint that every boot tries, which is an exception
    /// before the first key, and all from the choice to the end.
    const REAL_STOPS: [&str; 3] = [
        "intuence-kernel: loaded at 0xffffffffaac00000 (physical 0x1d4fd000), span 0x2dd000 bytes; direct map at 0xffffb86e40000000 (KASLR)\n\
        intuence-kernel: exception 3 (#BP breakpoint) at rip image +0x234ad0, error code 0x0\n\
        intuence-kernel: breakpoint handled; resuming\n\
        intuence-kernel: keyboard: typed keys boot: a key chooses how this boot goes on\n\
        intuence-kernel: keyboard: typed keys boot: s: the program is ready and has both loans: the kernel stops here, before any mark, with four known registers\n\
        intuence-kernel: display: taken from its holder for this report; 1 other processors stopped\n\
        intuence-kernel: exception 6 (#UD invalid opcode) at rip image +0xe5f68, error code 0x0\n\
        intuence-kernel: rsp direct map +0x1d4f9830 rflags 0x10086 cs 0x8 rax 0x646f6f7765736f72 rbx 0x7367726562656369 rcx 0x646c6f676972616d rdx image +0x5afe\n",
        "intuence-kernel: loaded at 0xffffffffeea00000 (physical 0x1d4fd000), span 0x2dd000 bytes; direct map at 0xffff9376c0000000 (KASLR)\n\
        intuence-kernel: exception 3 (#BP breakpoint) at rip image +0x234ad0, error code 0x0\n\
        intuence-kernel: breakpoint handled; resuming\n\
        intuence-kernel: keyboard: typed keys boot: a key chooses how this boot goes on\n\
        intuence-kernel: display: process 207 was told to give it back; the console has the screen again\n\
        intuence-kernel: keyboard: typed keys boot: r: a stop with the mark set and a program running; the program that heard the key ended with its own code: true; the console had the screen again: true\n\
        intuence-kernel: keyboard: typed keys boot: with the mark set, the program is ready and has both loans: the kernel stops here, with four known registers\n\
        intuence-kernel: display: taken from its holder for this report; 1 other processors stopped\n\
        intuence-kernel: exception 6 (#UD invalid opcode) at rip image +0xe7a8b, error code 0x0\n\
        intuence-kernel: rsp direct map +0x1daf0830 rflags 0x10086 cs 0x8 rax not shown rbx not shown rcx not shown rdx not shown\n",
        "intuence-kernel: loaded at 0xffffffff83600000 (physical 0x1d4f0000), span 0x2dd000 bytes; direct map at 0xffff953d40000000 (KASLR)\n\
        intuence-kernel: exception 3 (#BP breakpoint) at rip image +0x234ad0, error code 0x0\n\
        intuence-kernel: breakpoint handled; resuming\n\
        intuence-kernel: keyboard: typed keys boot: a key chooses how this boot goes on\n\
        intuence-kernel: display: process 207 was told to give it back; the console has the screen again\n\
        intuence-kernel: keyboard: typed keys boot: e: a stop with the mark set, once the keys have taken the screen; the program that heard the key ended with its own code: true; the console had the screen again: true\n\
        intuence-kernel: keyboard: typed keys boot: with the mark set, the program is ready and has both loans: the secure attention key\n\
        intuence-kernel: display: process 208 was escaped from with the secure attention key; the console has the screen again\n\
        intuence-kernel: keyboard: the secure attention key: process 208's loan ended, and it is lent nothing more in this boot\n\
        intuence-kernel: keyboard: typed keys boot: with the mark set, the keys ended both loans, the console has the screen again and the thread has written the key's line: the kernel stops here, with four known registers\n\
        intuence-kernel: for this report: 1 other processors stopped\n\
        intuence-kernel: exception 6 (#UD invalid opcode) at rip image +0xe7acf, error code 0x0\n\
        intuence-kernel: rsp direct map +0x1dae3830 rflags 0x10086 cs 0x8 rax not shown rbx not shown rcx not shown rdx not shown\n",
    ];

    /// The real record of `stop`, but for two things: the image's base is [`BASE`], and `registers` ends the report.
    fn said(stop: &Stop, registers: &str) -> String {
        let at = STOPS.iter().position(|one| one.label == stop.label);
        let real = REAL_STOPS[at.expect(stop.label)];
        let (lines, _) = real.rsplit_once(" rax ").expect("the four registers");
        let base = image_base(real).expect("the image's base");
        let lines = lines.replacen(&format!("{base:#x}"), &format!("{BASE:#x}"), 1);
        format!("{lines}{registers}\n")
    }

    /// `text`, whose last line tells RSP as `other`.
    fn rsp_told(text: &str, other: &str) -> String {
        let (before, line) = text.rsplit_once(STOP_EXCEPTION).expect("the last line");
        let (_, behind) = line.split_once(" rflags ").expect("RSP, then the flags");
        format!("{before}{STOP_EXCEPTION}{other} rflags {behind}")
    }

    /// The end of the report before any mark, and after one.
    const SHOWN: &str =
        " rax 0x646f6f7765736f72 rbx 0x7367726562656369 rcx 0x646c6f676972616d rdx image +0x5afe";
    const NOT_SHOWN: &str = " rax not shown rbx not shown rcx not shown rdx not shown";

    /// The end that the report of `stop` must have.
    fn right(stop: &Stop) -> &'static str {
        if stop.marked { NOT_SHOWN } else { SHOWN }
    }

    /// The first of `stop`'s markers from the choice on that `text` does not have, in their order.
    fn missing(stop: &Stop, text: &str) -> Option<&'static str> {
        let mut rest = text;
        [stop.lines, &stop.report()]
            .concat()
            .into_iter()
            .find(|marker| match rest.split_once(marker) {
                Some((_, behind)) => {
                    rest = behind;
                    false
                }
                None => true,
            })
    }

    /// TASKS item 420: a report with all four values passes before the mark alone, and one that says "not shown" four
    /// times passes after it alone.
    #[test]
    fn the_report_shows_all_four_values_before_the_mark_and_none_after_it() {
        assert_eq!(STOPS.map(|stop| stop.marked), [false, true, true]);
        for stop in STOPS {
            let text = said(stop, right(stop));
            assert_eq!(check_stop(&text, stop.marked), Ok(()));
            // The markers are the lines' parts, in order.
            assert_eq!(missing(stop, &text), None, "{}", stop.label);
        }
        let hidden = check_stop(&said(&BEFORE_THE_MARK, NOT_SHOWN), false).unwrap_err();
        assert!(hidden.contains("RAX is not there"), "{hidden}");
        for stop in [&WHILE_IT_RUNS, &AFTER_THE_KEYS] {
            let shown = check_stop(&said(stop, SHOWN), true).unwrap_err();
            for says in ["RAX is there as a number", "RDX is there as an offset"] {
                assert!(shown.contains(says), "{shown}");
            }
        }
    }

    /// The Chief Security Architect's two conditions. A report that ends early shows none of the four values, and still
    /// fails its boot: cut off before the registers, within them, or before their line. And so does a boot whose stop never
    /// came, because a launch failed or a wait ran out: it has no report, and not the line that says that the stop's
    /// situation is there.
    #[test]
    fn a_stop_that_never_came_and_a_report_cut_short_fail_the_boot() {
        for stop in [&WHILE_IT_RUNS, &AFTER_THE_KEYS] {
            let whole = said(stop, NOT_SHOWN);
            for (cut, says) in [
                (" rax not shown", "the end must be"),
                (" rdx not shown", "the end must be"),
                ("intuence-kernel: rsp ", "is the last line"),
                ("intuence-kernel: exception 6", "0 exception reports"),
            ] {
                let (report, _) = whole.split_once(cut).expect(cut);
                let why = check_stop(report, true).unwrap_err();
                assert!(why.contains(says), "{cut}: {why}");
            }
            let here = *stop.lines.last().expect("the line of the stop's situation");
            let (before, _) = whole.split_once(here).expect(here);
            for failed in [
                "with the mark set, the program was not launched: it was not lent the keyboard: no",
                "with the mark set, the program is ready: true; it has both loans: false",
                "with the mark set, the keys ended both loans: true; the console has the screen again: false; the thread has written the key's line: true",
            ] {
                let text = format!(
                    "{before}intuence-kernel: keyboard: typed keys boot: {failed}: keyboard failed\n"
                );
                assert_eq!(missing(stop, &text), Some(here), "{failed}");
                let why = check_stop(&text, true).unwrap_err();
                assert!(why.contains("0 exception reports"), "{why}");
            }
        }
    }

    /// Every form in which a value could stand there is found, each by a text that is written here and not made by the
    /// search's own code. In a boot after the mark one of them fails it. A form that never matched would be seen nowhere
    /// else, since the report before the mark holds no letters and no number in the other order.
    #[test]
    fn a_value_is_found_in_every_form() {
        const LETTERS_THERE: &str = "as letters";
        const OFFSET: &str = "as an offset";
        const NUMBER: &str = "as a number";
        const OTHER: &str = "with its bytes in the other order";
        const UPPER: &str = "with its upper half";
        const LOWER: &str = "with its lower half";
        const OTHER_UPPER: &str = "with its upper half in the other order";
        const OTHER_LOWER: &str = "with its lower half in the other order";
        let planted = [
            ("RAX", LETTERS_THERE, "rosewood"),
            ("RAX", NUMBER, "0x646f6f7765736f72"),
            ("RAX", OTHER, "0x726f7365776f6f64"),
            ("RAX", UPPER, "0x646f6f77"),
            ("RAX", LOWER, "0x65736f72"),
            ("RAX", OTHER_UPPER, "0x726f7365"),
            ("RAX", OTHER_LOWER, "0x776f6f64"),
            ("RBX", LETTERS_THERE, "Icebergs"),
            ("RBX", NUMBER, "0x7367726562656369"),
            ("RBX", OTHER, "0x6963656265726773"),
            ("RBX", UPPER, "0x73677265"),
            ("RBX", LOWER, "0x62656369"),
            ("RBX", OTHER_UPPER, "0x69636562"),
            ("RBX", OTHER_LOWER, "0x65726773"),
            ("RCX", LETTERS_THERE, "MARIGOLD"),
            ("RCX", NUMBER, "0x646C6F676972616D"),
            ("RCX", OTHER, "0x6d617269676f6c64"),
            ("RCX", UPPER, "0x646c6f67"),
            ("RCX", LOWER, "0x6972616d"),
            ("RCX", OTHER_UPPER, "0x6d617269"),
            ("RCX", OTHER_LOWER, "0x676f6c64"),
            ("RDX", OFFSET, "image +0x5afe"),
            ("RDX", NUMBER, "0xffffffffdc205afe"),
            ("RDX", OTHER, "0xfe5a20dcffffffff"),
            ("RDX", LOWER, "0xdc205afe"),
            ("RDX", OTHER_UPPER, "0xfe5a20dc"),
        ];
        for (register, how, form) in planted {
            for (name, found) in given_away(&format!("a line with {form} in it"), BASE) {
                let want = (name == register).then_some(how);
                assert_eq!(found, want, "{form}: {name}");
            }
            // As a line of the report's own, which the other checks let through.
            for stop in [&WHILE_IT_RUNS, &AFTER_THE_KEYS] {
                let text = said(stop, NOT_SHOWN).replace(
                    stop.begins,
                    &format!("intuence-kernel: a line with {form} in it\n{}", stop.begins),
                );
                let why = check_stop(&text, true).unwrap_err();
                assert!(why.contains(&format!("{register} is there {how}")), "{why}");
            }
        }
        // Each register has every form of its own there. An address in the image has one half that says nothing.
        let count = |name: &str| planted.iter().filter(|(of, ..)| *of == name).count();
        assert_eq!(["RAX", "RBX", "RCX", "RDX"].map(count), [7, 7, 7, 5]);
        for stop in STOPS {
            let none = given_away(&said(stop, NOT_SHOWN), BASE);
            assert!(none.iter().all(|(_, how)| how.is_none()), "{none:?}");
        }
    }

    /// The report ends the boot, is one, and tells RSP as an offset, before the mark and after it. A number of a register
    /// that stands before the key is typed is none that the report gave away.
    #[test]
    fn the_report_is_one_and_the_last_thing_said() {
        for stop in STOPS {
            let (text, marked) = (said(stop, right(stop)), stop.marked);
            let fails = |text: &str, says: &str| {
                let why = check_stop(text, marked).unwrap_err();
                assert!(why.contains(says), "{why}");
            };
            assert_eq!(check_stop(&format!("rosewood\n{text}"), marked), Ok(()));
            fails(
                &format!("{text}intuence-kernel: more\n"),
                "is the last line",
            );
            fails(&text.replace(CHOICE_LINE, ""), "no line that asks");
            fails(&text.replace("loaded at", "at"), "the image's base");
            fails(&rsp_told(&text, "not shown"), "RSP");
            fails(
                &text.replace(
                    "intuence-kernel: rsp",
                    "intuence-kernel: exception 14 (#PF page fault)\nintuence-kernel: rsp",
                ),
                "2 exception reports",
            );
            fails(
                &text.replace("exception 6", "nothing"),
                "0 exception reports",
            );
        }
        // The right values in the wrong registers are none of the report's.
        let swapped = SHOWN
            .replace("rax", "r?x")
            .replace("rbx", "rax")
            .replace("r?x", "rbx");
        let why = check_stop(&said(&BEFORE_THE_MARK, &swapped), false).unwrap_err();
        assert!(why.contains("the end must be"), "{why}");
        let one_left = NOT_SHOWN.replace("rcx not shown", "rcx 0x0");
        let why = check_stop(&said(&WHILE_IT_RUNS, &one_left), true).unwrap_err();
        assert!(why.contains("the end must be"), "{why}");
    }

    /// The judge accepts the real record of each stop, and every marker is in its place there. The record of a stop before the
    /// mark fails as one after it, and the other way round. Each has RSP in the direct map, where the boot stack lies. RSP in
    /// another of the kernel's windows, below the direct map's base, as a bare number or "not shown" fails the boot.
    #[test]
    fn a_real_stop_passes_and_rsp_is_told_in_the_direct_map_alone() {
        for (stop, real) in STOPS.into_iter().zip(REAL_STOPS) {
            assert_eq!(check_stop(real, stop.marked), Ok(()), "{}", stop.label);
            assert_eq!(missing(stop, real), None, "{}", stop.label);
            let why = check_stop(real, !stop.marked).unwrap_err();
            let says = if stop.marked {
                "with no mark set, where the search must find each, of a planted stop's registers RAX is not there, RBX is not there, RCX is not there, RDX is not there"
            } else {
                "with a mark set, of a planted stop's registers RAX is there as a number, RBX is there as a number, RCX is there as a number, RDX is there as an offset"
            };
            assert_eq!(why, says, "{}", stop.label);
            for other in [
                "stack region +0x1fd38",
                "image +0x2bdf50",
                "direct map -0x1dae3830",
                "0xffffad2fddae3830",
                "not shown",
            ] {
                let why = check_stop(&rsp_told(real, other), stop.marked).unwrap_err();
                assert!(why.contains("RSP must be told"), "{other}: {why}");
            }
        }
    }

    /// Only what a planted stop's report is meant to say is taken out of the failures, and in those three boots alone: a
    /// page fault, a double fault and a panic still fail them.
    #[test]
    fn only_the_planted_stop_is_let_through() {
        let machine = Settings::default();
        let ordinary = crate::boot_scenario(&machine).failures;
        for stop in STOPS {
            let left = stopped(&machine, stop).failures;
            let mut let_through = ordinary.clone();
            let_through.retain(|words| !left.contains(words));
            assert_eq!(let_through, [STOP_EXCEPTION, UNDEFINED]);
            assert_eq!(left.len() + let_through.len(), ordinary.len());
            for still in [
                "(#DF double fault)",
                "(#PF page fault)",
                "intuence-kernel: panic:",
            ] {
                assert!(left.contains(&still), "{still}");
            }
        }
    }

    /// What a planted stop's boot says is held against the whole scenario of that boot: from the choice on, every marker is
    /// there in its place, and none of the failures is. Of the ordinary boot's failures the text has the two that are taken
    /// out, so the search does find what is there.
    #[test]
    fn a_planted_stop_s_words_pass_its_whole_scenario() {
        let machine = Settings::default();
        let ordinary = crate::boot_scenario(&machine).failures;
        for stop in STOPS {
            let (text, whole) = (said(stop, right(stop)), stopped(&machine, stop));
            let there = |failures: &[&'static str]| -> Vec<&'static str> {
                let found = |words: &&&str| text.contains(**words);
                failures.iter().filter(found).copied().collect()
            };
            assert_eq!(there(&whole.failures), [""; 0], "{}", stop.label);
            assert_eq!(there(&ordinary), [STOP_EXCEPTION, UNDEFINED]);
            let mut rest = text.as_str();
            let choice = |marker: &&String| *marker != CHOICE_LINE;
            let from_the_choice = whole.markers.iter().skip_while(choice);
            assert!(from_the_choice.clone().count() > stop.lines.len());
            for marker in from_the_choice {
                let Some((_, behind)) = rest.split_once(marker.as_str()) else {
                    panic!("{}: {marker:?} is not in its place", stop.label);
                };
                rest = behind;
            }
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
