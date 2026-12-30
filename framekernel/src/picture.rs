//! What the picture came to that the alpha shows after its checks (ADR-0022 I4, Amendment 2; TASKS item 427):
//! it worked, the secure attention key took the screen back, or it failed. Pure: `frame_proof.rs` launches the
//! program, gathers what it saw ([`Seen`]) and asks [`judge`]. The host tests ask it of every combination.
//!
//! **"Taken back" is no fault, so it must never hide one.** The secure attention key is not enough for it. What
//! the program did must also be what the key makes a correct program do, and the console must have the screen
//! again in time.
//!
//! | When the key came | What must hold beside it |
//! |---|---|
//! | During the hand-over | The lender answers that the key ended the loan, and no step failed by itself |
//! | Before the program mapped the screen | Its own code for that, and the kernel refused a mapping because the loan was over |
//! | While it drew | A page fault inside its own screen, on a page that was missing, and the way back took every page |
//! | After it had drawn | It ended as it must, and no wrong pixel was read while it had the screen |
//!
//! **Why the third row shows the order.** While the program has its screen, every page of it is there: the kernel
//! maps the whole of it or nothing. The way back starts only once the loan's record is out, and the key can mark
//! the process only while it is in. So if the page was missing, and the way back itself took all of them, then the
//! key came first, then the taking, then the fault. A program that unmaps a page and touches it leaves the count
//! too low.
//!
//! **What that rests on.** The program has one thread. The count is read only once the console has the screen
//! again. **Accepted by name:** a page that was missing when the program touched it, by a fault of the kernel's
//! own, and that was there again when the way back came. If the key came right after that, this would say "taken
//! back". Such a fault shows in every start without the key, unless it goes by itself.
#![forbid(unsafe_code)]

use crate::alpha_page::Picture;
use crate::bootproof::{Proof, Tally};
use crate::paging::PAGE;

/// The program's exit code once it has drawn, said so and was let go (`tests/kernel/first-frame`), copied.
pub const DRAWN: u64 = 0x4452_4157;
/// Its exit code if the kernel did not map the screen for it, copied: "a call failed", and which one.
pub const NOT_MAPPED: u64 = 0x4641_0004;

/// A page fault's vector.
const PAGE_FAULT: u64 = 14;
/// Bit 0 of a page fault's error code: the page was there, and the access was not allowed.
const PRESENT: u64 = 1;

/// How the program ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// With this exit code.
    Exited(u64),
    /// By a fault: its vector, its error code, and the address of a page fault.
    Faulted {
        /// The vector.
        vector: u64,
        /// The error code.
        error: u64,
        /// The address that was touched.
        address: u64,
    },
    /// In another way, or not at all.
    Other,
}

/// How far it came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// It never ran. `by_key`: the screen's lender answered that the secure attention key had ended the loan, and
    /// that no step of the hand-over had failed by itself.
    NotLaunched {
        /// The lender's answer was that, and nothing else.
        by_key: bool,
    },
    /// It ended without saying that it had drawn, or did neither.
    Silent(End),
    /// It said that it had drawn.
    Drew {
        /// Whether every pixel was right. `None` if the loan was over once they had been read: the console may
        /// have been drawing by then, so they are not judged.
        right: Option<bool>,
        /// Its picture stayed for as long as it was to.
        stayed: bool,
        /// How it ended once it was let go.
        end: End,
    },
}

/// The screen in the program's address space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    /// Where it was mapped, or 0.
    pub at: u64,
    /// How many pages it has.
    pub pages: u64,
    /// How many of them the kernel's way back took out.
    pub taken: u64,
    /// The kernel refused to map it because the loan was over.
    pub refused: bool,
}

/// What was seen of one start of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// How far it came.
    pub came: Came,
    /// The secure attention key ended its loan, and nothing else had before (`keyboard::Cause::KeysCame`).
    pub marked: bool,
    /// The screen in its address space.
    pub screen: Screen,
    /// The console had the screen again in time, without the kernel having to take it.
    pub back: bool,
}

/// Whether the picture is tried after a boot whose checks came to `proofs`: the check "first frame" passed, or it had
/// nothing to test. In that case there is no screen that a frame can be drawn on, and the try finds that out and says
/// "not tested". After a failure, or where the check did not run, nothing is drawn (TASKS item 430).
#[must_use]
pub const fn is_tried(proofs: Tally) -> bool {
    proofs.passed(Proof::FirstFrame) || proofs.empty(Proof::FirstFrame).is_some()
}

/// What the picture came to: see the module's text.
#[must_use]
pub fn judge(seen: &Seen) -> Picture {
    if !seen.back {
        return Picture::Failed;
    }
    let by_key = match seen.came {
        // No program ran, so there is only the lender's own answer to go by, which has the failed step in it.
        Came::NotLaunched { by_key } => by_key,
        Came::Silent(end) => seen.marked && ended_by_the_key(end, &seen.screen),
        Came::Drew { right, stayed, end } => {
            if end != End::Exited(DRAWN) || right == Some(false) {
                return Picture::Failed;
            }
            if stayed && right == Some(true) {
                return Picture::Worked;
            }
            seen.marked
        }
    };
    if by_key {
        Picture::TakenBack
    } else {
        Picture::Failed
    }
}

/// Whether `end` is what a correct program comes to that loses its screen before it has drawn.
fn ended_by_the_key(end: End, screen: &Screen) -> bool {
    match end {
        End::Exited(code) => code == NOT_MAPPED && screen.refused,
        End::Faulted {
            vector,
            error,
            address,
        } => {
            let inside = screen.at != 0
                && address
                    .checked_sub(screen.at)
                    .is_some_and(|offset| offset / PAGE < screen.pages);
            vector == PAGE_FAULT && error & PRESENT == 0 && inside && screen.taken == screen.pages
        }
        End::Other => false,
    }
}

#[cfg(test)]
mod tests;
