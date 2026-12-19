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
//! `intuence_real_computer` cfg, set by no build yet) writes [`KEY_LINES`] instead, waits for a key or
//! [`KEY_WAIT_SECONDS`] ([`close_and_wait`]), and then returns, so the firmware can try its other boot
//! options (TASKS item 384; ADR-0002 Amendment 9 as the Founder session revised it, owner item 440).
//! On an unattended computer that records nothing from its serial port, the reason then leaves the
//! screen and is lost: a stated limit.
#![forbid(unsafe_code)]

use core::fmt;

use crate::uefi::Status;

/// The code the loader gives `SetWatchdogTimer` when it disables the timer: 0x0001_0000, one of the
/// loader's own, since UEFI 2.11 §7.5.1 reserves 0x0000 to 0xFFFF for the firmware, and a strict
/// firmware could refuse one of those from an image. With a timeout of 0 nothing is logged under it.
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
/// item 440). The watchdog is disarmed first, so nothing resets the machine meanwhile.
pub const KEY_WAIT_SECONDS: u64 = 300;

/// [`KEY_WAIT_SECONDS`] in the 100 ns units of `SetTimer` (UEFI 2.11 §7.1).
pub const KEY_WAIT_100NS: u64 = KEY_WAIT_SECONDS * 10_000_000;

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

/// Writes [`KEY_LINES`] under the reason that `said` shows was written, once `disarmed` shows that
/// nothing is left to reset the machine, and waits for a key or [`KEY_WAIT_SECONDS`] on `keyboard`.
///
/// The keys typed before are discarded first, and the lines are written only if that worked, so the
/// screen never asks for a key that cannot end the wait. `None` if the keyboard cannot be used or the
/// wait failed: the caller then writes [`HAND_BACK`] and goes back to the firmware at once.
///
/// ```compile_fail
/// // Not without a `Disarmed`, which only `ending` makes.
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
    disarmed: &Disarmed,
    keyboard: &mut impl Keyboard,
) -> Option<Waited> {
    let (Said(()), Disarmed(())) = (said, disarmed);
    if !keyboard.discard() {
        return None;
    }
    for line in KEY_LINES {
        let _ = writeln!(out, "{line}");
    }
    keyboard.wait(KEY_WAIT_100NS)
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
                &disarmed(),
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
            close_and_wait(&mut out, &said, &disarmed(), &mut keys),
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
            close_and_wait(&mut out, &said, &disarmed(), &mut keys),
            None
        );
        assert_eq!(keys.calls, ["discard", "wait 3000000000"]);
    }
}
