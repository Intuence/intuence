//! How a refused start ends while boot services still run (ADR-0002 Amendment 9; TASKS item 373).
//!
//! When a boot image returns, the firmware's boot manager goes on to its next boot option (UEFI
//! 2.11 §3.1.1). Under QEMU that is the firmware's own shell, which clears the screen and the
//! reason with it. So the loader stays instead, with the reason on the screen and two lines under
//! it ([`CLOSING`]), and halts. The boot manager armed a 5-minute watchdog before it started the
//! loader (§3.1.2), which would reset the machine and so refuse it again in a circle: the loader
//! disarms it first (§7.5.1), and stays only if that worked ([`ending`]). Otherwise it returns to
//! the firmware, as before, under one line that says so ([`HAND_BACK`]).
//!
//! The closing lines say "for the reason above", so they are written only under a reason: [`close`]
//! takes a [`Said`], which only [`Said::write`] makes, once its line was written, and a [`Refusal`]
//! holds one, made only by [`Refusal::write`]. A refusal path that wrote no reason, or whose reason
//! could not be written, cannot reach the closing lines. And they are written only after the
//! watchdog's call answered so that nothing is left to reset the machine: [`close`] takes a
//! [`Disarmed`] too, which only [`ending`] makes, from that answer. Under `cli; hlt` a firmware
//! whose watchdog is a timer event cannot fire it, so no boot under QEMU could show a lost disarm;
//! the type holds it instead (the coordinating session's ruling, accepted by the Founder session
//! under owner item 440). Calling [`ending`] with an answer that no call gave is still possible: it
//! would be faking that answer in plain sight.
//!
//! This is the development snapshot's ending, for QEMU. A build for a real computer (the loader's
//! `intuence_real_computer` cfg, set by no build yet) does not disarm the watchdog before its wait: it
//! arms it for [`WAIT_WATCHDOG_SECONDS`], past its wait, writes [`KEY_LINES`], waits for a key or
//! [`KEY_WAIT_SECONDS`] ([`close_and_wait`]), and then disarms it and returns ([`refusal_close`]), so
//! the firmware can try its other boot options with no watchdog of the loader's running, whatever
//! started the loader (review (d2), issue A). A panic ends there by [`panic_close`], which keeps its arm
//! through `Exit`. If anything holds the loader after an arm that answered `EFI_SUCCESS`, the watchdog
//! resets the machine, unless the hold is a firmware call that never returns and leaves the timer
//! unable to fire, which the specification does not settle (TASKS item 384; ADR-0002 Amendment 9 as the
//! Founder session revised it, owner item 440). On an unattended computer that records nothing from its
//! serial port, the reason then leaves the screen and is lost: a stated limit.
#![forbid(unsafe_code)]

use core::fmt;

use crate::uefi::Status;

/// The code the loader gives `SetWatchdogTimer` when it disables the timer: 0x0001_0000, one of the
/// loader's own, since UEFI 2.11 §7.5.1 reserves 0x0000 to 0xFFFF for the firmware, and a strict
/// firmware could refuse one of those from an image. With a timeout of 0 nothing is logged under it.
/// A build for a real computer arms the timer with it too ([`WAIT_WATCHDOG_SECONDS`]), and the
/// firmware logs it if that timer runs out.
pub const DISARM_CODE: u64 = 0x0001_0000;

// The code is outside the firmware's range, as its comment says.
const _: () = assert!(DISARM_CODE > 0xFFFF);

/// The two lines the loader writes under the reason when it stays, as they are written: with no
/// `intuence-boot: ` before them, so that the record's last line of the loader's own is still the
/// reason, which the start files quote (TASKS items 373 and 374). Worded by the HCI Architect
/// session and accepted by the Founder session (owner item 440).
pub const CLOSING: [&str; 2] = [
    "This start has stopped, for the reason above. Nothing more will happen here.",
    "Close this window, or leave full screen. The start file then says what to do.",
];

/// The line the loader writes under the reason when it goes back to the firmware, because the
/// watchdog could not be disarmed or the reason could not be written. With no `intuence-boot: `
/// before it, as [`CLOSING`], and right under the reason, so that "the reason above" is that line.
/// Worded by the HCI Architect session and accepted by the Founder session (owner item 440).
pub const HAND_BACK: &str =
    "This start has stopped, for the reason above. The firmware's own lines follow.";

/// That a line saying why was written: made only by [`Said::write`], once the line was written.
///
/// ```
/// // The one way to get one: write the line.
/// let mut out = String::new();
/// let said = intuence_boot_uefi::ending::Said::write(&mut out, format_args!("a reason"));
/// assert!(said.is_some());
/// ```
///
/// ```compile_fail
/// // Nothing outside this module makes one without writing its line.
/// let _ = intuence_boot_uefi::ending::Said(());
/// ```
#[derive(Debug)]
pub struct Said(());

impl Said {
    /// Writes `line` on a line of its own, and returns that it was written, or `None` if the
    /// writer refused it.
    pub fn write(out: &mut impl fmt::Write, line: fmt::Arguments<'_>) -> Option<Self> {
        writeln!(out, "{line}").ok().map(|()| Self(()))
    }
}

/// A refusal whose reason was written: its status, and the [`Said`] of its line, if the writer
/// took it.
///
/// ```
/// // The one way to get one: write the reason.
/// use intuence_boot_uefi::{ending::Refusal, uefi::Status};
/// let mut out = String::new();
/// let refusal = Refusal::write(&mut out, Status::LOAD_ERROR, format_args!("a reason"));
/// assert!(refusal.said().is_some());
/// ```
///
/// ```compile_fail
/// // Nothing outside this module makes one without writing its reason.
/// use intuence_boot_uefi::{ending::Refusal, uefi::Status};
/// let _ = Refusal { status: Status::LOAD_ERROR, said: None };
/// ```
#[derive(Debug)]
pub struct Refusal {
    status: Status,
    said: Option<Said>,
}

impl Refusal {
    /// Writes the reason, `line`, and returns the refusal with `status`.
    pub fn write(out: &mut impl fmt::Write, status: Status, line: fmt::Arguments<'_>) -> Self {
        let said = Said::write(out, line);
        Self { status, said }
    }

    /// The status the loader returns if it goes back to the firmware.
    pub const fn status(&self) -> Status {
        self.status
    }

    /// That its reason was written, or `None` if the writer refused it.
    pub const fn said(&self) -> Option<&Said> {
        self.said.as_ref()
    }
}

/// Writes [`CLOSING`] under the reason that `said` shows was written, once `disarmed` shows that
/// nothing is left to reset the machine. Its refusal below is shown by the control
/// `closing-lines-without-the-disarm` (`cargo xtask doctest-controls`), which takes the third
/// argument away and so would break any doctest that passes one.
///
/// ```compile_fail
/// // Not without a `Disarmed`, which only `ending` makes.
/// use intuence_boot_uefi::ending::{Said, close};
/// let mut out = String::new();
/// let said = Said::write(&mut out, format_args!("intuence-boot: a reason")).unwrap();
/// close(&mut out, &said);
/// ```
pub fn close(out: &mut impl fmt::Write, said: &Said, disarmed: &Disarmed) {
    let (Said(()), Disarmed(())) = (said, disarmed);
    for line in CLOSING {
        let _ = writeln!(out, "{line}");
    }
}

/// That `SetWatchdogTimer(0, …)` answered so that nothing is left to reset the machine: made only by
/// [`ending`], from that answer.
///
/// ```
/// // The one way to get one: from the call's answer.
/// use intuence_boot_uefi::{ending::{Ending, ending}, uefi::Status};
/// assert!(matches!(ending(Some(Status::SUCCESS)), Ending::Stay(_)));
/// ```
///
/// ```compile_fail
/// // Nothing outside this module makes one: dropping the call would mean faking its answer.
/// let _ = intuence_boot_uefi::ending::Disarmed(());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Disarmed(());

/// What a refusal ends in.
#[derive(Debug, PartialEq, Eq)]
pub enum Ending {
    /// The watchdog is off, or there is none: the loader writes [`CLOSING`] and halts.
    Stay(Disarmed),
    /// The watchdog may still be armed: the loader writes [`HAND_BACK`] and returns its refusal's
    /// status to the firmware.
    HandBack,
}

/// The ending for what `SetWatchdogTimer(0, …)` returned, or `None` where it could not be called:
/// no valid boot-services table, or no such member in it.
///
/// `EFI_UNSUPPORTED` means the system has no watchdog timer (§7.5.1), so nothing can reset the
/// machine and the loader stays. Every other status, warnings included, leaves the timer as it may
/// have been.
pub const fn ending(disarmed: Option<Status>) -> Ending {
    match disarmed {
        Some(Status::SUCCESS) | Some(Status::UNSUPPORTED) => Ending::Stay(Disarmed(())),
        _ => Ending::HandBack,
    }
}

/// The lines a build for a real computer writes under the reason, in the place of [`CLOSING`]
/// (TASKS item 384; ADR-0002 Amendment 9 as the Founder session revised it under owner item 440):
/// it waits for a key or [`KEY_WAIT_SECONDS`], whichever comes first, and then goes back to the
/// firmware, so the firmware can try its other boot options. With no `intuence-boot: ` before them,
/// as [`CLOSING`]. Worded by the HCI Architect session and accepted by the Founder session (owner
/// item 440); no usability test has been run. "Enter" is named because UEFI reports only scan codes
/// and printable characters, and any key it reports ends the wait.
pub const KEY_LINES: [&str; 2] = [
    "This start has stopped, for the reason above.",
    "Press Enter, or wait 5 minutes. The computer then tries its next way to start.",
];

/// How long a build for a real computer waits for a key before it goes back to the firmware: 300
/// seconds, the 5 minutes [`KEY_LINES`] names (the Founder session's revision of Amendment 9, owner
/// item 440). The watchdog is armed first for [`WAIT_WATCHDOG_SECONDS`], so the wait ends before it.
pub const KEY_WAIT_SECONDS: u64 = 300;

/// [`KEY_WAIT_SECONDS`] in the 100 ns units of `SetTimer` (UEFI 2.11 §7.1).
pub const KEY_WAIT_100NS: u64 = KEY_WAIT_SECONDS * 10_000_000;

/// What a build for a real computer arms the watchdog for, before its wait: the wait and 60 seconds
/// more, 360 (review (d) of TASKS item 384, design B, accepted by the Founder session under owner
/// item 440). The wait ends first, at a key or its own timer; a refusal then disarms the watchdog and
/// returns ([`refusal_close`], review (d2), issue A), and a panic's `Exit` hands back to the boot
/// manager, which disables it (UEFI 2.11 §3.1.2, §7.5.1). Anything that holds the loader after an arm
/// that answered `EFI_SUCCESS` ends in the watchdog's reset, unless it is a firmware call that never
/// returns and leaves the timer unable to fire (not settled by the specification).
pub const WAIT_WATCHDOG_SECONDS: u64 = 360;

// The watchdog outlasts the wait by a minute at least.
const _: () = assert!(WAIT_WATCHDOG_SECONDS >= KEY_WAIT_SECONDS + 60);

/// That `SetWatchdogTimer(`[`WAIT_WATCHDOG_SECONDS`]`, …)` answered so that a build for a real computer
/// may wait: made only by [`armed`], from that answer.
///
/// ```
/// // The one way to get one: from the call's answer.
/// use intuence_boot_uefi::{ending::armed, uefi::Status};
/// assert!(armed(Some(Status::SUCCESS)).is_some());
/// ```
///
/// ```compile_fail
/// // Nothing outside this module makes one: dropping the call would mean faking its answer.
/// let _ = intuence_boot_uefi::ending::ArmedForWait(());
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct ArmedForWait(());

/// The token for what `SetWatchdogTimer(`[`WAIT_WATCHDOG_SECONDS`]`, …)` returned, or `None` where it
/// gives none: where it could not be called, or answered anything but `EFI_SUCCESS` or
/// `EFI_UNSUPPORTED`. `EFI_UNSUPPORTED` means the system has no watchdog (§7.5.1): the wait goes on, and
/// its own timer ends it, but [`Watchdog::after`] records it as a call that failed.
pub const fn armed(answer: Option<Status>) -> Option<ArmedForWait> {
    match answer {
        Some(Status::SUCCESS) | Some(Status::UNSUPPORTED) => Some(ArmedForWait(())),
        _ => None,
    }
}

/// What the loader's own `SetWatchdogTimer` calls left, for a panic's closing line in a build for a
/// real computer ([`panic_close`]). The loader keeps it as a byte, stored right after each call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Watchdog {
    /// No call of the loader's was made: what runs is whatever armed one before the loader, which the
    /// loader cannot know (the boot manager's 5 minutes, §3.1.2, only where it started the loader).
    Untouched = 0,
    /// The loader's arm answered `EFI_SUCCESS`: the watchdog runs for [`WAIT_WATCHDOG_SECONDS`].
    Armed = 1,
    /// A call answered anything but `EFI_SUCCESS`, `EFI_UNSUPPORTED` included: no watchdog is known.
    Failed = 2,
}

impl Watchdog {
    /// The record after a call that answered `answer`.
    pub const fn after(answer: Status) -> Self {
        match answer {
            Status::SUCCESS => Self::Armed,
            _ => Self::Failed,
        }
    }

    /// The record kept as `byte`: anything but the two known values is a call that failed.
    pub const fn from_byte(byte: u8) -> Self {
        match byte {
            0 => Self::Untouched,
            1 => Self::Armed,
            _ => Self::Failed,
        }
    }

    /// Whether a watchdog is known to run, so that the machine restarts by itself: only the loader's
    /// own arm that answered `EFI_SUCCESS` (review (d2), issue B). An untouched record is not: the
    /// boot manager's watchdog runs only where the boot manager started the loader.
    pub const fn restarts(self) -> bool {
        matches!(self, Self::Armed)
    }
}

/// The line a panic in a build for a real computer writes last where a watchdog is known to run, so
/// that the machine restarts by itself within 6 minutes: the loader's own arm (TASKS item 384, review
/// (d), and review (d2), issue B). Worded by the HCI Architect session and accepted by the Founder
/// session (owner item 440), with no `intuence-boot: ` before it.
pub const RESTART: &str =
    "This start has stopped. The computer will restart by itself within 6 minutes.";

/// The line a panic in a build for a real computer writes last where no watchdog is known to run: no
/// arm of the loader's answered `EFI_SUCCESS`, the record untouched included (review (d2), issue B).
/// Worded by the HCI Architect session and accepted by the Founder session (owner item 440), with no
/// `intuence-boot: ` before it.
pub const BY_HAND: &str =
    "This start has stopped. Nothing more will happen: turn the computer off and on.";

/// What a wait for a key ended in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waited {
    /// A key came first.
    Key,
    /// The timeout came first.
    Timeout,
}

/// The firmware's keyboard and a timer, as a build for a real computer waits on them: in the loader,
/// `ConIn.Reset` and `WaitForEvent` on `ConIn.WaitForKey` beside the loader's own timer event (UEFI
/// 2.11 §7.1, §12.3); in the host tests, a fake.
pub trait Keyboard {
    /// Discards the keys typed before the wait, so that none of them ends it. `false` if the
    /// keyboard cannot be used.
    fn discard(&mut self) -> bool;
    /// Waits for a key or `timeout_100ns`, whichever comes first, and takes the key. `None` if the
    /// firmware refused a call.
    fn wait(&mut self, timeout_100ns: u64) -> Option<Waited>;
}

/// Writes [`KEY_LINES`] under the reason that `said` shows was written, once `armed` shows that the
/// watchdog was armed past the wait, or that there is none, and waits for a key or
/// [`KEY_WAIT_SECONDS`] on `keyboard`.
///
/// The keys typed before are discarded first, and the lines are written only if that worked, so the
/// screen never asks for a key that cannot end the wait. `None` if the keyboard cannot be used or the
/// wait failed: the caller then writes [`HAND_BACK`] and goes back to the firmware at once.
///
/// ```compile_fail
/// // Not without an `ArmedForWait`, which only `armed` makes.
/// use intuence_boot_uefi::ending::{Said, Waited, Keyboard, close_and_wait};
/// struct K;
/// impl Keyboard for K {
///     fn discard(&mut self) -> bool { true }
///     fn wait(&mut self, _: u64) -> Option<Waited> { Some(Waited::Key) }
/// }
/// let mut out = String::new();
/// let said = Said::write(&mut out, format_args!("intuence-boot: a reason")).unwrap();
/// close_and_wait(&mut out, &said, &mut K);
/// ```
pub fn close_and_wait(
    out: &mut impl fmt::Write,
    said: &Said,
    armed: &ArmedForWait,
    keyboard: &mut impl Keyboard,
) -> Option<Waited> {
    let (Said(()), ArmedForWait(())) = (said, armed);
    if !keyboard.discard() {
        return None;
    }
    for line in KEY_LINES {
        let _ = writeln!(out, "{line}");
    }
    keyboard.wait(KEY_WAIT_100NS)
}

/// The console as a refusal's ending writes to it in a build for a real computer ([`refusal_close`]):
/// in the loader, `console::Consoles`; in the host tests, a fake.
pub trait RefusalConsole: fmt::Write {
    /// One empty row on each screen, before the key lines, never in the record (TASKS item 386).
    fn screens_empty_row(&mut self);
    /// From here on, only the system table's console output (review (d), I-1).
    fn unsplit(&mut self);
}

/// What a refusal's ending calls in a build for a real computer ([`refusal_close`]): in the loader,
/// `SetWatchdogTimer` and the firmware's keyboard (UEFI 2.11 §7.5.1, §12.3); in the host tests, a
/// fake.
pub trait RefusalFirmware {
    /// The keyboard the wait uses.
    type Keys: Keyboard;
    /// Arms the watchdog for `seconds`, and records the answer at once; `None` where no call could
    /// be made.
    fn arm(&mut self, seconds: u64) -> Option<Status>;
    /// The firmware's keyboard, where the boot-services table validated.
    fn keyboard(&mut self) -> Option<&mut Self::Keys>;
    /// Disables the watchdog, `SetWatchdogTimer(0, …)`: the ending's last call, after its last line.
    fn disarm(&mut self);
}

/// How a refusal ends in a build for a real computer, under its reason if it was written (`said`)
/// (TASKS item 384; review (d2), issue A, option 2): the watchdog armed for [`WAIT_WATCHDOG_SECONDS`];
/// where the arm gave its token and the reason was written, the screens' empty row, the key lines and
/// the wait ([`close_and_wait`]), then only the system table's console output, and [`HAND_BACK`]
/// where no wait was had; otherwise [`HAND_BACK`] at once. On every path the watchdog is then
/// disabled, after the last line, so that whatever started the loader, the firmware's boot manager or
/// another, gets control back with no arm of the loader's running. The caller returns the refusal's
/// status right after, with nothing between.
pub fn refusal_close(
    out: &mut impl RefusalConsole,
    said: Option<&Said>,
    firmware: &mut impl RefusalFirmware,
) {
    let token = armed(firmware.arm(WAIT_WATCHDOG_SECONDS));
    let waited = match (said, &token) {
        (Some(said), Some(armed)) => {
            out.screens_empty_row();
            let waited = match firmware.keyboard() {
                Some(keyboard) => close_and_wait(out, said, armed, keyboard),
                None => None,
            };
            out.unsplit();
            waited
        }
        _ => None,
    };
    if waited.is_none() {
        let _ = writeln!(out, "{HAND_BACK}");
    }
    firmware.disarm();
}

/// What a panic's ending calls in a build for a real computer ([`panic_close`]): in the loader, the
/// system table and its boot services validated again, `SetWatchdogTimer`, the firmware's keyboard and
/// `Exit` (UEFI 2.11 §7.5.1, §12.3, §7.4.5); in the host tests, a fake.
pub trait PanicFirmware {
    /// The keyboard the wait uses.
    type Keys: Keyboard;
    /// What the loader's own watchdog calls left before the panic, from its record.
    fn before(&self) -> Watchdog;
    /// Arms the watchdog for `seconds`, and records the answer at once; `None` where no call could
    /// be made, as when the tables did not validate again.
    fn arm(&mut self, seconds: u64) -> Option<Status>;
    /// The firmware's keyboard, where the tables validated again.
    fn keyboard(&mut self) -> Option<&mut Self::Keys>;
    /// Whether `Exit` can be called: the tables validated again, and the image handle and the
    /// table's `Exit` are not null.
    fn exit_callable(&self) -> bool;
    /// `Exit` with `EFI_ABORTED`. It returns only where the firmware refused it.
    fn exit(&mut self);
}

/// How a panic ends in a build for a real computer, under its words if they were written (`said`)
/// (TASKS item 384, review (d), design B): the watchdog armed for [`WAIT_WATCHDOG_SECONDS`] where the
/// tables validated again; the key lines and the wait, as a refusal has them, where the arm gave its
/// token and the words were written; `Exit`, with [`HAND_BACK`] before it only where no wait was had.
/// It returns only where `Exit` cannot be called or was refused, and then writes one closing line
/// before the caller spins: [`RESTART`] where a watchdog is known to run (the loader's arm, or the boot
/// manager's, untouched), and [`BY_HAND`] where none is.
pub fn panic_close(
    out: &mut impl fmt::Write,
    said: Option<&Said>,
    firmware: &mut impl PanicFirmware,
) {
    let mut watchdog = firmware.before();
    let mut token = None;
    if let Some(answer) = firmware.arm(WAIT_WATCHDOG_SECONDS) {
        watchdog = Watchdog::after(answer);
        token = armed(Some(answer));
    }
    let waited = match (said, &token, firmware.keyboard()) {
        (Some(said), Some(token), Some(keys)) => close_and_wait(out, said, token, keys),
        _ => None,
    };
    if firmware.exit_callable() {
        if waited.is_none() {
            let _ = writeln!(out, "{HAND_BACK}");
        }
        firmware.exit();
    }
    let last = if watchdog.restarts() {
        RESTART
    } else {
        BY_HAND
    };
    let _ = writeln!(out, "{last}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `Disarmed`, as the loader gets one: from `ending`, on `SetWatchdogTimer`'s success.
    fn disarmed() -> Disarmed {
        let Ending::Stay(disarmed) = ending(Some(Status::SUCCESS)) else {
            panic!("SetWatchdogTimer's success did not end in staying");
        };
        disarmed
    }

    /// An `ArmedForWait`, as a build for a real computer gets one: from `armed`, on the arm's success.
    fn armed_for_wait() -> ArmedForWait {
        armed(Some(Status::SUCCESS)).expect("SetWatchdogTimer's success gave no token")
    }

    /// A console that refuses every line, as a broken one would.
    struct Refusing;

    impl fmt::Write for Refusing {
        fn write_str(&mut self, _: &str) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    /// Each line the loader writes under a reason fits the 80 columns that the alpha's texts keep
    /// to, in plain ASCII, and none begins as the loader's own lines do.
    #[test]
    fn each_line_under_a_reason_fits_80_columns_and_is_not_the_loader_s() {
        let widths: Vec<usize> = CLOSING
            .iter()
            .chain([&HAND_BACK])
            .map(|line| line.len())
            .collect();
        assert_eq!(widths, [76, 77, 78]);
        for line in CLOSING.iter().chain([&HAND_BACK]) {
            assert!(line.bytes().all(|b| (0x20..0x7F).contains(&b)), "{line}");
            assert!(!line.starts_with("intuence-"), "{line}");
        }
    }

    /// The first closing line and the hand-back line begin alike, as the HCI Architect session wrote
    /// them: "This start has stopped, for the reason above."
    #[test]
    fn the_hand_back_line_begins_as_the_first_closing_line() {
        assert_eq!(
            CLOSING[0],
            "This start has stopped, for the reason above. Nothing more will happen here."
        );
        assert!(HAND_BACK.starts_with("This start has stopped, for the reason above. "));
    }

    /// Check 1 of TASKS item 373: on a refusal's path the closing lines come under its reason,
    /// which is written first, and the record's last prefixed line is that reason.
    #[test]
    fn a_refusal_s_reason_comes_before_the_closing_lines() {
        let mut out = String::new();
        let refusal = Refusal::write(
            &mut out,
            Status::SECURITY_VIOLATION,
            format_args!("intuence-boot: kernel rejected: {}", "bad signature"),
        );
        close(
            &mut out,
            refusal.said().expect("the reason was written"),
            &disarmed(),
        );
        assert_eq!(refusal.status(), Status::SECURITY_VIOLATION);
        assert_eq!(
            out,
            format!(
                "intuence-boot: kernel rejected: bad signature\n{}\n{}\n",
                CLOSING[0], CLOSING[1]
            )
        );
        let last_prefixed = out.lines().rfind(|l| l.starts_with("intuence-boot: "));
        assert_eq!(
            last_prefixed,
            Some("intuence-boot: kernel rejected: bad signature")
        );
    }

    /// Check 2 of TASKS item 373: after a panic, the closing lines come after the panic's own
    /// words.
    #[test]
    fn after_a_panic_the_closing_lines_come_after_its_words() {
        let mut out = String::new();
        let said = Said::write(
            &mut out,
            format_args!("\nintuence-boot: panic: {}", "at boot/uefi/src/main.rs:1:1"),
        )
        .expect("the panic's words were written");
        close(&mut out, &said, &disarmed());
        assert_eq!(
            out,
            format!(
                "\nintuence-boot: panic: at boot/uefi/src/main.rs:1:1\n{}\n{}\n",
                CLOSING[0], CLOSING[1]
            )
        );
    }

    /// A reason the console refused gives no `Said`, so the loader cannot stay with nothing on the
    /// screen: it goes back to the firmware.
    #[test]
    fn a_reason_the_console_refused_gives_no_said() {
        assert!(Said::write(&mut Refusing, format_args!("a reason")).is_none());
        let refusal = Refusal::write(&mut Refusing, Status::LOAD_ERROR, format_args!("a reason"));
        assert!(refusal.said().is_none());
        assert_eq!(refusal.status(), Status::LOAD_ERROR);
    }

    /// The loader stays only where nothing is left to reset the machine.
    #[test]
    fn it_stays_only_where_no_watchdog_is_left() {
        assert_eq!(ending(Some(Status::SUCCESS)), Ending::Stay(Disarmed(())));
        assert_eq!(
            ending(Some(Status::UNSUPPORTED)),
            Ending::Stay(Disarmed(()))
        );
        for left in [
            Status::INVALID_PARAMETER,
            Status::DEVICE_ERROR,
            Status::LOAD_ERROR,
            Status::WARN_UNKNOWN_GLYPH,
        ] {
            assert_eq!(ending(Some(left)), Ending::HandBack, "{left:?}");
        }
        assert_eq!(ending(None), Ending::HandBack);
    }

    /// The key lines as the HCI Architect session wrote them: 45 and 78 columns, plain ASCII, none
    /// beginning as the loader's own lines do, so the record's last prefixed line is still the reason.
    #[test]
    fn the_key_lines_widths_and_characters() {
        assert_eq!(KEY_LINES.map(str::len), [45, 78]);
        assert_eq!(
            KEY_LINES[0],
            "This start has stopped, for the reason above."
        );
        assert!(CLOSING[0].starts_with(KEY_LINES[0]));
        for line in KEY_LINES {
            assert!(line.bytes().all(|b| (0x20..0x7F).contains(&b)), "{line}");
            assert!(!line.starts_with("intuence-"), "{line}");
            assert!(!line.contains("intuence"), "{line}");
        }
        assert_eq!(KEY_WAIT_SECONDS, 300);
        assert_eq!(KEY_WAIT_100NS, 3_000_000_000);
        assert_eq!(WAIT_WATCHDOG_SECONDS, 360);
    }

    /// The panic's two closing lines as the HCI Architect session wrote them, in one row each: 77 and
    /// 79 columns, plain ASCII, none beginning as the loader's own lines do, so the record's last
    /// prefixed line stays the panic's words.
    #[test]
    fn the_panic_s_closing_lines_widths_and_characters() {
        assert_eq!([RESTART.len(), BY_HAND.len()], [77, 79]);
        for line in [RESTART, BY_HAND] {
            assert!(line.bytes().all(|b| (0x20..0x7F).contains(&b)), "{line}");
            assert!(!line.contains("intuence"), "{line}");
            assert!(line.starts_with("This start has stopped. "), "{line}");
        }
    }

    /// The arm's token and its record: `EFI_UNSUPPORTED` lets the wait go on, and is recorded as a
    /// call that failed, so a panic after it writes the by-hand line.
    #[test]
    fn the_arm_s_answer_gives_the_token_and_the_record() {
        assert_eq!(armed(Some(Status::SUCCESS)), Some(ArmedForWait(())));
        assert_eq!(armed(Some(Status::UNSUPPORTED)), Some(ArmedForWait(())));
        assert_eq!(armed(Some(Status::DEVICE_ERROR)), None);
        assert_eq!(armed(None), None);
        assert_eq!(Watchdog::after(Status::SUCCESS), Watchdog::Armed);
        assert_eq!(Watchdog::after(Status::UNSUPPORTED), Watchdog::Failed);
        assert_eq!(Watchdog::after(Status::DEVICE_ERROR), Watchdog::Failed);
        for record in [Watchdog::Untouched, Watchdog::Armed, Watchdog::Failed] {
            assert_eq!(Watchdog::from_byte(record as u8), record);
        }
        assert_eq!(Watchdog::from_byte(7), Watchdog::Failed);
        assert!(Watchdog::Armed.restarts());
        // Review (d2), issue B: only the loader's own arm counts; an untouched record does not.
        assert!(!Watchdog::Untouched.restarts());
        assert!(!Watchdog::Failed.restarts());
    }

    /// The firmware as a panic's ending sees it: a record of the calls, and the answers it was told to
    /// give.
    struct Firmware {
        calls: Vec<String>,
        before: Watchdog,
        arm: Option<Status>,
        keys: Option<Fake>,
        exit_callable: bool,
    }

    impl Firmware {
        /// Tables that validated again, an arm that succeeded, a key, and `Exit` that can be called.
        fn usable() -> Self {
            Self {
                calls: Vec::new(),
                before: Watchdog::Untouched,
                arm: Some(Status::SUCCESS),
                keys: Some(Fake {
                    discard: true,
                    wait: Some(Waited::Key),
                    ..Fake::default()
                }),
                exit_callable: true,
            }
        }

        /// Tables that no longer validate: no call can be made.
        fn gone(before: Watchdog) -> Self {
            Self {
                calls: Vec::new(),
                before,
                arm: None,
                keys: None,
                exit_callable: false,
            }
        }
    }

    impl PanicFirmware for Firmware {
        type Keys = Fake;
        fn before(&self) -> Watchdog {
            self.before
        }
        fn arm(&mut self, seconds: u64) -> Option<Status> {
            if self.arm.is_some() {
                self.calls.push(format!("arm {seconds}"));
            }
            self.arm
        }
        fn keyboard(&mut self) -> Option<&mut Fake> {
            self.keys.as_mut()
        }
        fn exit_callable(&self) -> bool {
            self.exit_callable
        }
        fn exit(&mut self) {
            self.calls.push("exit".into());
        }
    }

    /// The panic's words, written as the panic handler writes them.
    fn words(out: &mut String) -> Said {
        Said::write(
            out,
            format_args!("\nintuence-boot: panic: {}", "at a place"),
        )
        .expect("written")
    }

    /// The lines after the panic's words.
    fn after_words(out: &str) -> Vec<&str> {
        out.lines().skip(2).collect()
    }

    /// Design B's ending: the arm for 360 s, the key lines, `Exit`; refused, so the restart line, and
    /// no second arm: the wait's own arm still runs.
    #[test]
    fn a_panic_arms_waits_and_exits_and_after_a_refused_exit_says_it_restarts() {
        let mut out = String::new();
        let said = words(&mut out);
        let mut firmware = Firmware::usable();
        panic_close(&mut out, Some(&said), &mut firmware);
        assert_eq!(firmware.calls, ["arm 360", "exit"]);
        let keys = firmware.keys.expect("a keyboard");
        assert_eq!(keys.calls, ["discard", "wait 3000000000"]);
        assert_eq!(after_words(&out), [KEY_LINES[0], KEY_LINES[1], RESTART]);
    }

    /// An arm that answered `EFI_UNSUPPORTED`: no watchdog. The wait still goes on, but after a refused
    /// `Exit` the line is the by-hand line, never the restart line.
    #[test]
    fn with_no_watchdog_a_panic_says_to_restart_by_hand() {
        let mut out = String::new();
        let said = words(&mut out);
        let mut firmware = Firmware {
            arm: Some(Status::UNSUPPORTED),
            ..Firmware::usable()
        };
        panic_close(&mut out, Some(&said), &mut firmware);
        assert_eq!(firmware.calls, ["arm 360", "exit"]);
        assert_eq!(after_words(&out), [KEY_LINES[0], KEY_LINES[1], BY_HAND]);
    }

    /// A wait that failed: the hand-back line before `Exit`, then, `Exit` refused, the restart line.
    #[test]
    fn a_failed_wait_hands_back_before_exit() {
        let mut out = String::new();
        let said = words(&mut out);
        let mut firmware = Firmware {
            keys: Some(Fake {
                discard: true,
                ..Fake::default()
            }),
            ..Firmware::usable()
        };
        panic_close(&mut out, Some(&said), &mut firmware);
        assert_eq!(firmware.calls, ["arm 360", "exit"]);
        assert_eq!(
            after_words(&out),
            [KEY_LINES[0], KEY_LINES[1], HAND_BACK, RESTART]
        );
    }

    /// `Exit` that cannot be called: no hand-back line, since the firmware's lines will not follow.
    #[test]
    fn with_no_exit_a_panic_waits_and_says_it_restarts() {
        let mut out = String::new();
        let said = words(&mut out);
        let mut firmware = Firmware {
            exit_callable: false,
            ..Firmware::usable()
        };
        panic_close(&mut out, Some(&said), &mut firmware);
        assert_eq!(firmware.calls, ["arm 360"]);
        assert_eq!(after_words(&out), [KEY_LINES[0], KEY_LINES[1], RESTART]);
    }

    /// Tables that no longer validate: no call at all, and the line by what the loader's earlier calls
    /// left. A refusal's arm restarts the machine; an untouched record or a call that failed leaves
    /// nothing known, so the by-hand line (review (d2), issue B), and no arm.
    #[test]
    fn with_no_tables_the_line_is_the_record_s() {
        for (before, last) in [
            (Watchdog::Armed, RESTART),
            (Watchdog::Untouched, BY_HAND),
            (Watchdog::Failed, BY_HAND),
        ] {
            let mut out = String::new();
            let said = words(&mut out);
            let mut firmware = Firmware::gone(before);
            panic_close(&mut out, Some(&said), &mut firmware);
            assert!(firmware.calls.is_empty(), "{before:?}");
            assert_eq!(after_words(&out), [last], "{before:?}");
        }
    }

    /// Words the console refused: no key lines and no wait, but `Exit` and, refused, the closing line.
    #[test]
    fn with_no_words_a_panic_does_not_wait() {
        let mut out = String::new();
        let mut firmware = Firmware::usable();
        panic_close(&mut out, None, &mut firmware);
        assert_eq!(firmware.calls, ["arm 360", "exit"]);
        assert_eq!(out, format!("{HAND_BACK}\n{RESTART}\n"));
    }

    /// A keyboard that records what was asked of it, and answers as it was told to.
    #[derive(Default)]
    struct Fake {
        calls: Vec<String>,
        discard: bool,
        wait: Option<Waited>,
    }

    impl Keyboard for Fake {
        fn discard(&mut self) -> bool {
            self.calls.push("discard".into());
            self.discard
        }
        fn wait(&mut self, timeout_100ns: u64) -> Option<Waited> {
            self.calls.push(format!("wait {timeout_100ns}"));
            self.wait
        }
    }

    /// Check of TASKS item 384: the earlier keys are discarded, the key lines come under the reason,
    /// and the wait is for a key or 300 seconds.
    #[test]
    fn a_real_computer_s_ending_discards_writes_and_waits() {
        for answer in [Waited::Key, Waited::Timeout] {
            let mut out = String::new();
            let refusal = Refusal::write(
                &mut out,
                Status::UNSUPPORTED,
                format_args!("intuence-boot: a reason"),
            );
            let mut keys = Fake {
                discard: true,
                wait: Some(answer),
                ..Fake::default()
            };
            let waited = close_and_wait(
                &mut out,
                refusal.said().expect("written"),
                &armed_for_wait(),
                &mut keys,
            );
            assert_eq!(waited, Some(answer));
            assert_eq!(keys.calls, ["discard", "wait 3000000000"]);
            assert_eq!(
                out,
                format!(
                    "intuence-boot: a reason\n{}\n{}\n",
                    KEY_LINES[0], KEY_LINES[1]
                )
            );
        }
    }

    /// A keyboard that cannot be used: no key lines, and the caller goes back to the firmware at once.
    #[test]
    fn with_no_keyboard_no_key_lines_are_written() {
        let mut out = String::new();
        let said = Said::write(&mut out, format_args!("intuence-boot: a reason")).expect("written");
        let mut keys = Fake::default();
        assert_eq!(
            close_and_wait(&mut out, &said, &armed_for_wait(), &mut keys),
            None
        );
        assert_eq!(keys.calls, ["discard"]);
        assert_eq!(out, "intuence-boot: a reason\n");
    }

    /// A wait the firmware refused ends as no keyboard does: the caller goes back at once.
    #[test]
    fn a_refused_wait_goes_back() {
        let mut out = String::new();
        let said = Said::write(&mut out, format_args!("intuence-boot: a reason")).expect("written");
        let mut keys = Fake {
            discard: true,
            ..Fake::default()
        };
        assert_eq!(
            close_and_wait(&mut out, &said, &armed_for_wait(), &mut keys),
            None
        );
        assert_eq!(keys.calls, ["discard", "wait 3000000000"]);
    }

    /// One ordered record of what a refusal's ending did, written to by its console, its firmware and
    /// its keyboard alike: the order is what review (d2)'s issue A turns on.
    type Events = core::cell::RefCell<Vec<String>>;

    /// A console that records each line whole, the screens' empty row, and the return to the
    /// system table's console output.
    struct LogConsole<'a> {
        events: &'a Events,
        line: String,
    }

    impl fmt::Write for LogConsole<'_> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for c in s.chars() {
                if c == '\n' {
                    let line = core::mem::take(&mut self.line);
                    self.events.borrow_mut().push(format!("line {line}"));
                } else {
                    self.line.push(c);
                }
            }
            Ok(())
        }
    }

    impl RefusalConsole for LogConsole<'_> {
        fn screens_empty_row(&mut self) {
            self.events.borrow_mut().push("row".into());
        }
        fn unsplit(&mut self) {
            self.events.borrow_mut().push("unsplit".into());
        }
    }

    /// A keyboard that records into the same events, and answers as it was told to.
    struct LogKeys<'a> {
        events: &'a Events,
        discard: bool,
        wait: Option<Waited>,
    }

    impl Keyboard for LogKeys<'_> {
        fn discard(&mut self) -> bool {
            self.events.borrow_mut().push("discard".into());
            self.discard
        }
        fn wait(&mut self, timeout_100ns: u64) -> Option<Waited> {
            self.events
                .borrow_mut()
                .push(format!("wait {timeout_100ns}"));
            self.wait
        }
    }

    /// The firmware as a refusal's ending sees it, recording into the same events: an arm that
    /// answers `arm` (`None`: no call could be made), a keyboard or none, and the disarm.
    struct LogFirmware<'a> {
        events: &'a Events,
        arm: Option<Status>,
        keys: Option<LogKeys<'a>>,
    }

    impl<'a> RefusalFirmware for LogFirmware<'a> {
        type Keys = LogKeys<'a>;
        fn arm(&mut self, seconds: u64) -> Option<Status> {
            if self.arm.is_some() {
                self.events.borrow_mut().push(format!("arm {seconds}"));
            }
            self.arm
        }
        fn keyboard(&mut self) -> Option<&mut LogKeys<'a>> {
            self.keys.as_mut()
        }
        fn disarm(&mut self) {
            self.events.borrow_mut().push("disarm".into());
        }
    }

    /// A refusal's ending, its reason written first where `said`, over a firmware whose arm answers
    /// `arm` and whose keyboard discards as `keys` says and then waits to its answer (`None`: no
    /// keyboard); the events, in order.
    fn refusal(
        arm: Option<Status>,
        keys: Option<(bool, Option<Waited>)>,
        said: bool,
    ) -> Vec<String> {
        let events = Events::default();
        let mut out = LogConsole {
            events: &events,
            line: String::new(),
        };
        let reason = if said {
            Said::write(&mut out, format_args!("intuence-boot: a reason"))
        } else {
            None
        };
        let mut firmware = LogFirmware {
            events: &events,
            arm,
            keys: keys.map(|(discard, wait)| LogKeys {
                events: &events,
                discard,
                wait,
            }),
        };
        refusal_close(&mut out, reason.as_ref(), &mut firmware);
        events.into_inner()
    }

    /// The events `items` names, as owned strings; "key lines" stands for the two key lines and
    /// "hand back" for the hand-back line, each as the console records it.
    fn events(items: &[&str]) -> Vec<String> {
        let mut all = Vec::new();
        for item in items {
            match *item {
                "key lines" => all.extend(KEY_LINES.map(|line| format!("line {line}"))),
                "hand back" => all.push(format!("line {HAND_BACK}")),
                other => all.push(other.to_string()),
            }
        }
        all
    }

    /// The reason as the console records it.
    const REASON: &str = "line intuence-boot: a reason";

    /// Review (d2), issue A: after a key or the timeout, the return to the console output, and the
    /// disarm last, after the last line.
    #[test]
    fn a_refusal_waits_then_disarms_last() {
        for answer in [Waited::Key, Waited::Timeout] {
            assert_eq!(
                refusal(Some(Status::SUCCESS), Some((true, Some(answer))), true),
                events(&[
                    REASON,
                    "arm 360",
                    "row",
                    "discard",
                    "key lines",
                    "wait 3000000000",
                    "unsplit",
                    "disarm",
                ]),
                "{answer:?}"
            );
        }
    }

    /// A wait that failed: the hand-back line under the key lines, through the console output, then
    /// the disarm.
    #[test]
    fn a_failed_wait_hands_back_then_disarms() {
        assert_eq!(
            refusal(Some(Status::SUCCESS), Some((true, None)), true),
            events(&[
                REASON,
                "arm 360",
                "row",
                "discard",
                "key lines",
                "wait 3000000000",
                "unsplit",
                "hand back",
                "disarm",
            ])
        );
    }

    /// No keyboard, or one that cannot be reset: no key lines, the hand-back line, then the disarm.
    #[test]
    fn with_no_keyboard_a_refusal_hands_back_then_disarms() {
        assert_eq!(
            refusal(Some(Status::SUCCESS), None, true),
            events(&[REASON, "arm 360", "row", "unsplit", "hand back", "disarm",])
        );
        assert_eq!(
            refusal(
                Some(Status::SUCCESS),
                Some((false, Some(Waited::Key))),
                true
            ),
            events(&[
                REASON,
                "arm 360",
                "row",
                "discard",
                "unsplit",
                "hand back",
                "disarm",
            ])
        );
    }

    /// An arm that answered `EFI_UNSUPPORTED`: no watchdog, but the wait still goes on, and the
    /// disarm still comes last.
    #[test]
    fn with_no_watchdog_a_refusal_still_waits_then_disarms() {
        assert_eq!(
            refusal(
                Some(Status::UNSUPPORTED),
                Some((true, Some(Waited::Key))),
                true
            ),
            events(&[
                REASON,
                "arm 360",
                "row",
                "discard",
                "key lines",
                "wait 3000000000",
                "unsplit",
                "disarm",
            ])
        );
    }

    /// An arm that failed, or that could not be called: no row and no wait, the hand-back line at
    /// once, then the disarm.
    #[test]
    fn a_failed_arm_hands_back_at_once_then_disarms() {
        assert_eq!(
            refusal(
                Some(Status::DEVICE_ERROR),
                Some((true, Some(Waited::Key))),
                true
            ),
            events(&[REASON, "arm 360", "hand back", "disarm"])
        );
        assert_eq!(
            refusal(None, Some((true, Some(Waited::Key))), true),
            events(&[REASON, "hand back", "disarm"])
        );
    }

    /// A reason the console did not take: no wait, the hand-back line, then the disarm.
    #[test]
    fn with_no_reason_a_refusal_hands_back_then_disarms() {
        assert_eq!(
            refusal(
                Some(Status::SUCCESS),
                Some((true, Some(Waited::Key))),
                false
            ),
            events(&["arm 360", "hand back", "disarm"])
        );
    }
}
