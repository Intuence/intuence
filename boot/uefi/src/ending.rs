//! How a refused start ends while boot services still run (ADR-0002 Amendment 9; TASKS item 373).
//!
//! When the loader refuses a start, it stays, with the reason on the screen and the two lines of
//! [`CLOSING`] under it, instead of returning to the firmware, whose next boot option under QEMU is
//! its own shell. The loader's endings that write them follow in the next commit.
#![forbid(unsafe_code)]

/// The two lines the loader writes under the reason when it stays, as they are written: with no
/// `intuence-boot: ` before them, so that the record's last line of the loader's own is still the
/// reason, which the start files quote (TASKS items 373 and 374). Worded by the HCI Architect
/// session and accepted by the Founder session (owner item 440).
pub const CLOSING: [&str; 2] = [
    "This start has stopped, for the reason above. Nothing more will happen here.",
    "Close this window, or leave full screen. The start file then says what to do.",
];

#[cfg(test)]
mod tests {
    use super::*;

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
}
