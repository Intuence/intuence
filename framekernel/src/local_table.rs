//! What the case of "IPC and handles" on the local descriptor table goes by, as plain data tested on the host.
//!
//! No processor has a local descriptor table. A selector with its table bit set names a segment of one, so its use is
//! a general protection fault, and the error code names that selector (Intel SDM Vol. 3A §7.13; AMD APM Vol. 2
//! §8.4.1). Two programs show it on each processor, each by loading ES: [`FIRST`] and [`OWN`].
//!
//! **The vector alone is not enough:** a selector past the GDT's end gives the same one. So [`Case::as_it_must`] asks
//! for the error code too, and each case has its own written out, not worked out from its selector.
#![forbid(unsafe_code)]

use crate::descriptors;
use crate::usercopy::USER_START;

/// Where the second program has its descriptor: the lowest address that a program can have.
pub const AT: u64 = USER_START;
/// The descriptor there: the eight bytes of the kernel's own data segment for programs, marked accessed (bit 40).
pub const DESCRIPTOR: u64 = descriptors::user_data_segment() | 1 << 40;
/// RFLAGS.AC. Each program sets it, and reports it before it loads ES.
pub const AC: u64 = 1 << 18;

/// One of the two programs.
#[derive(Debug, PartialEq, Eq)]
pub struct Case {
    /// The selector that it loads into ES.
    pub selector: u64,
    /// The error code that its fault must have: the selector without its two lowest bits.
    pub error: u64,
    /// What it reports before it loads ES.
    pub reports: &'static [u64],
}

/// The table's first entry.
pub const FIRST: Case = Case {
    selector: 0x0007,
    error: 0x0004,
    reports: &[AC],
};
/// The entry whose distance from the table's start is [`AT`]. The program has its own descriptor at that address, and
/// reports its two halves first.
pub const OWN: Case = Case {
    selector: 0x1007,
    error: 0x1004,
    reports: &[DESCRIPTOR & 0xFFFF_FFFF, DESCRIPTOR >> 32, AC],
};

/// How a program ended by a fault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    /// Its vector.
    pub vector: u64,
    /// Its error code.
    pub error: u64,
    /// For a page fault its address, and 0 for any other.
    pub address: u64,
}

impl Case {
    /// Whether the program that reported `reports` and ended by `fault`, or by none, did as it must.
    #[must_use]
    pub fn as_it_must(&self, reports: &[u64], fault: Option<Fault>) -> bool {
        let right = Fault {
            vector: 13,
            error: self.error,
            address: 0,
        };
        reports == self.reports && fault == Some(right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn fault(vector: u64, error: u64, address: u64) -> Option<Fault> {
        Some(Fault {
            vector,
            error,
            address,
        })
    }

    #[test]
    fn each_case_names_a_local_entry_and_its_own_error_code() {
        for case in [&FIRST, &OWN] {
            assert_eq!(case.selector & 7, 7, "{case:x?}: the table bit, and ring 3");
            assert_eq!(case.error, case.selector & !3, "{case:x?}");
        }
        assert_eq!(FIRST.selector >> 3, 0, "the first entry");
        assert_eq!(
            (OWN.selector >> 3) * 8,
            AT,
            "the entry at the descriptor's address"
        );
        // Present, for ring 3, a data segment that can be written, accessed.
        assert_eq!(DESCRIPTOR, 0x00CF_F300_0000_FFFF);
    }

    #[test]
    fn only_the_fault_that_names_the_selector_is_right() {
        for (case, other) in [(&FIRST, &OWN), (&OWN, &FIRST)] {
            assert!(case.as_it_must(case.reports, fault(13, case.error, 0)));
            let wrong = [
                None,
                // The same vector, for the same index in the GDT, for the other case's entry, and with no selector named.
                fault(13, case.error & !4, 0),
                fault(13, other.error, 0),
                fault(13, 0, 0),
                fault(14, 0, case.selector & !7),
                fault(14, 1, case.selector & !7),
                fault(14, case.error, 0),
                fault(13, case.error, AT),
            ];
            for end in wrong {
                assert!(!case.as_it_must(case.reports, end), "{case:x?}: {end:x?}");
            }
            // It did not come to its last step as it must.
            for reports in [&[][..], other.reports, &[0]] {
                assert!(!case.as_it_must(reports, fault(13, case.error, 0)));
            }
        }
    }
}
