//! What a stop's report shows once a person may have typed text into a program (ADR-0021 Amendment 2, P6; TASKS item
//! 420). A stop's report is a panic's, or that of an exception the kernel cannot recover from. It goes to the screen and
//! to the serial line, and what was typed must not go there with it.
//!
//! From the mark on ([`marked`]):
//!
//! - **RAX, RBX, RCX and RDX are not shown,** whatever they hold ([`register`]). A few letters fit into one of them, and
//!   nothing about the number tells whether they do.
//! - **RIP, RSP and each address of a backtrace are shown only in a window of the kernel's** ([`address`]): the image, the
//!   kernel stacks' region or the direct map, each as an offset, as in every report (ADR-0004 Amendment 2, A6.2). Any
//!   other number is not shown. A program can put letters into RSP too.
//! - **Everything else stays:** the exception and its error code, RFLAGS, CS, a machine check's text and a panic's own
//!   words.
//!
//! **The mark** is set before the program is lent the screen and the keyboard, once in a boot, and nothing clears it. The
//! loans end, but what was typed can still lie in memory or in a register after that. It is read without a lock, so a
//! report may ask whatever its processor was doing.
//!
//! **Two builds set it.** The package's kernel does (`--cfg intuence_alpha`; TASKS item 444), in the one place that starts
//! a program for a person to type into. And the build for typed keys does (`--cfg intuence_typed_keys`), where boots of
//! their own look at the reports. In every other image nothing does, so its reports are what they were.
//!
//! **Besides the reports,** the kernel's line on a damaged page of a program's file asks the mark (`crate::sealed`), since
//! which pages of a font are touched depends on the letters.
#![forbid(unsafe_code)]

use core::fmt;
use core::sync::atomic::{AtomicBool, Ordering};

use intuence_frame::told::Shown;

use crate::paging::layout::Told;

/// A person may have typed into a program of this boot.
static MARK: AtomicBool = AtomicBool::new(false);

/// From here on a person may have typed into a program. Called before the program's loans begin. `cargo xtask check`
/// holds this name to its callers, one by one.
#[cfg(any(test, intuence_alpha, intuence_typed_keys))]
pub(crate) fn typed_text_from_here() {
    MARK.store(true, Ordering::Release);
}

/// Whether the mark is set. A report asks once, so that all its lines go by one answer.
pub fn marked() -> bool {
    MARK.load(Ordering::Acquire)
}

/// A register or an address, as a stop's report prints it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reported {
    /// As in every report.
    Told(Shown),
    /// Not the number, and nothing about it.
    NotShown,
}

impl fmt::Display for Reported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Told(shown) => shown.fmt(f),
            Self::NotShown => f.write_str("not shown"),
        }
    }
}

/// RAX, RBX, RCX or RDX, which holds what `told` tells: not shown once the mark is set.
pub const fn register(told: Shown, marked: bool) -> Reported {
    if marked {
        Reported::NotShown
    } else {
        Reported::Told(told)
    }
}

/// RIP, RSP or an address of a backtrace: once the mark is set, shown only if it lies in a window of the kernel's.
pub const fn address(told: Shown, marked: bool) -> Reported {
    match told.0 {
        Told::Image(_) | Told::StackRegion(_) | Told::DirectMap(_) => Reported::Told(told),
        Told::Address(_) => register(told, marked),
    }
}

#[cfg(test)]
mod tests;
