//! How a refused start ends while boot services still run (ADR-0002 Amendment 9; TASKS item 373).
//!
//! When a boot image returns, the firmware's boot manager goes on to its next boot option (UEFI
//! 2.11 §3.1.1). Under QEMU that is the firmware's own shell, which clears the screen and the
//! reason with it. So the loader stays instead, with the reason on the screen and two lines under
//! it ([`CLOSING`]), and halts. The boot manager armed a 5-minute watchdog before it started the
//! loader (§3.1.2), which would reset the machine and so refuse it again in a circle: the loader
//! disarms it first (§7.5.1), and stays only if that worked ([`ending`]). Otherwise it returns to
//! the firmware, as before, and says why ([`HandedBack`]).
//!
//! The closing lines say "for the reason above", so they are written only under a reason: [`close`]
//! takes a [`Said`], which only [`Said::write`] makes, after writing its line, and a [`Refusal`]
//! holds one, made only by [`Refusal::write`]. A refusal path that wrote no reason cannot reach the
//! closing lines. And they are written only after the watchdog's call answered so that nothing is
//! left to reset the machine: [`close`] takes a [`Disarmed`] too, which only [`ending`] makes, from
//! that answer. Under `cli; hlt` a firmware whose watchdog is a timer event cannot fire it, so no
//! boot under QEMU could show a lost disarm; the type holds it instead (the coordinating session's
//! ruling, accepted by the Founder session under owner item 440).
//!
//! This is the development snapshot's ending, for QEMU. On a real computer a refusal will wait for
//! a key and then return, so the firmware can try its other boot options (TASKS item 384).
#![forbid(unsafe_code)]

use core::fmt;

use crate::uefi::Status;

/// The code the loader gives `SetWatchdogTimer`: one of its own, since the firmware reserves
/// 0x0000 to 0xFFFF (UEFI 2.11 §7.5.1). With a timeout of 0 nothing is logged under it.
pub const DISARM_CODE: u64 = 0x0001_0000;

/// The two lines the loader writes under the reason when it stays, as they are written: with no
/// `intuence-boot: ` before them, so that the record's last line of the loader's own is still the
/// reason, which the start files quote (TASKS items 373 and 374). Worded by the HCI Architect
/// session and accepted by the Founder session (owner item 440).
pub const CLOSING: [&str; 2] = [
    "This start has stopped, for the reason above. Nothing more will happen here.",
    "Close this window, or leave full screen. The start file then says what to do.",
];

/// That a line saying why was written: made only by [`Said::write`], which writes it first.
///
/// ```compile_fail
/// // Nothing outside this module makes one without writing its line.
/// let _ = intuence_boot_uefi::ending::Said(());
/// ```
#[derive(Debug)]
pub struct Said(());

impl Said {
    /// Writes `line` on a line of its own, and returns that it was written.
    pub fn write(out: &mut impl fmt::Write, line: fmt::Arguments<'_>) -> Self {
        let _ = writeln!(out, "{line}");
        Self(())
    }
}

/// A refusal whose reason was written: its status, and the [`Said`] of its line.
///
/// ```compile_fail
/// // Nothing outside this module makes one without writing its reason.
/// use intuence_boot_uefi::{ending::Refusal, uefi::Status};
/// let _ = Refusal { status: Status::LOAD_ERROR, said: todo!() };
/// ```
#[derive(Debug)]
pub struct Refusal {
    status: Status,
    said: Said,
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

    /// That its reason was written.
    pub const fn said(&self) -> &Said {
        &self.said
    }
}

/// Writes [`CLOSING`] under the reason that `said` shows was written, once `disarmed` shows that
/// nothing is left to reset the machine.
///
/// ```compile_fail
/// // Not without a `Disarmed`, which only `ending` makes.
/// use intuence_boot_uefi::ending::{Said, close};
/// let mut out = String::new();
/// let said = Said::write(&mut out, format_args!("intuence-boot: a reason"));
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
    /// The watchdog may still be armed: the loader says so ([`HandedBack`]) and returns its
    /// refusal's status to the firmware.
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

/// The line, after `intuence-boot: `, when the loader returns to the firmware because it could
/// not disarm the watchdog: what `SetWatchdogTimer` returned, or that it could not be called.
#[derive(Clone, Copy, Debug)]
pub struct HandedBack(pub Option<Status>);

impl fmt::Display for HandedBack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the firmware's watchdog could not be stopped (")?;
        match self.0 {
            Some(status) => write!(f, "{status:?}")?,
            None => f.write_str("no SetWatchdogTimer to call")?,
        }
        f.write_str("), so the machine goes back to the firmware")
    }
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

    /// Each closing line fits the 80 columns that the alpha's texts keep to, in plain ASCII, and
    /// none begins as the loader's own lines do.
    #[test]
    fn each_closing_line_fits_80_columns_and_is_not_the_loader_s() {
        let widths: Vec<usize> = CLOSING.iter().map(|line| line.len()).collect();
        assert_eq!(widths, [76, 77]);
        for line in CLOSING {
            assert!(line.bytes().all(|b| (0x20..0x7F).contains(&b)), "{line}");
            assert!(!line.starts_with("intuence-"), "{line}");
        }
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
        close(&mut out, refusal.said(), &disarmed());
        assert_eq!(refusal.status(), Status::SECURITY_VIOLATION);
        assert_eq!(
            out,
            format!(
                "intuence-boot: kernel rejected: bad signature\n{}\n{}\n",
                CLOSING[0], CLOSING[1]
            )
        );
        let last_prefixed = out
            .lines()
            .filter(|l| l.starts_with("intuence-boot: "))
            .last();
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
        );
        close(&mut out, &said, &disarmed());
        assert_eq!(
            out,
            format!(
                "\nintuence-boot: panic: at boot/uefi/src/main.rs:1:1\n{}\n{}\n",
                CLOSING[0], CLOSING[1]
            )
        );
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

    /// The code is outside the firmware's range.
    #[test]
    fn the_code_is_the_loader_s_own() {
        assert!(DISARM_CODE > 0xFFFF);
    }

    #[test]
    fn the_line_says_what_the_call_returned() {
        assert_eq!(
            HandedBack(Some(Status::DEVICE_ERROR)).to_string(),
            "the firmware's watchdog could not be stopped (EFI_DEVICE_ERROR), so the machine goes back to the firmware"
        );
        assert_eq!(
            HandedBack(None).to_string(),
            "the firmware's watchdog could not be stopped (no SetWatchdogTimer to call), so the machine goes back to the firmware"
        );
    }
}
