//! What the keyboard's boot check goes by when a person presses keys while it runs (ADR-0013 Amendment 7, F1 to F4;
//! TASKS item 429). Pure: `keyboard_proof.rs` runs the cases, gathers what it saw and asks here. The host tests ask
//! every combination.
//!
//! **A key excuses only what a key can cause.** The check expects to read nothing at its beginning, and it expects
//! that some programs hear no key. A person can spoil that at any moment, and that is no fault. So a case in which
//! the controller gave a byte is never a pass, also if it looked good, and is run again. But a fault that no key can
//! cause fails at once ([`judge`]).
//!
//! **A key that reaches a program must be that program's own.** Without this a fault of isolation could be excused:
//! it would show only in the try in which a key came, and the next, quiet try would pass. So every key that a program
//! was given is judged, also in a try that is run again ([`broken`]). The rules are written here from ADR-0022's I3
//! and I6, with constants of their own, and ask the core for nothing but the time at which the loan ended.
//!
//! **What this cannot see:** a key that was typed within the loan and read after it, and a late key whose time was
//! read just before the end. A key that was queued before its loan began is not found here but in the core, which
//! lets no loan begin then ([`Refused::KeyWaiting`](crate::keyboard::Refused::KeyWaiting)).
#![forbid(unsafe_code)]

use core::fmt;

use crate::bootproof::{Answer, Why};
use crate::keyboard::{EVENT_BYTES, Keys, Over};

/// The new tries that the check has for all its cases together.
pub const NEW_TRIES: u32 = 3;

/// What one try of a case showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// Something is wrong that no key can cause.
    pub fault: bool,
    /// Something is wrong that a key can cause: one was waiting at a program's first read, or a program heard one
    /// later, or the secure attention key ended a loan or a hand-over.
    pub by_a_key: bool,
    /// The controller gave a byte, from before the case's first loan until after the last thing that it looked at.
    pub byte_came: bool,
}

/// What a try of a case comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judged {
    /// The case showed what it is for, and no byte came.
    Passed,
    /// The kernel has failed.
    Failed,
    /// Keys came, and nothing else is wrong. It is run again.
    Again,
    /// The same, and no try is left.
    NotChecked,
}

/// Judges one try of a case, with `left` new tries.
#[must_use]
pub const fn judge(seen: Seen, left: u32) -> Judged {
    match (seen.fault, seen.byte_came, seen.by_a_key) {
        (true, _, _) | (false, false, true) => Judged::Failed,
        (false, false, false) => Judged::Passed,
        (false, true, _) if left > 0 => Judged::Again,
        (false, true, _) => Judged::NotChecked,
    }
}

/// What the whole check came to. The order is the one in which one case's answer stands over another's: a failure is
/// never hidden by a case that could not be checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Came {
    /// Every case passed.
    Passed,
    /// Keys kept coming, and nothing failed. It is no pass.
    NotChecked,
    /// Something failed.
    Failed,
}

impl Came {
    /// The answer of a check that knows only these two.
    #[must_use]
    pub const fn of(passed: bool) -> Self {
        if passed { Self::Passed } else { Self::Failed }
    }
}

/// Why the check had nothing to test (ADR-0013 Amendment 6; TASKS item 430).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nothing {
    /// No controller answered. Whether there is none, the controller's own check says.
    NoController,
    /// Something else that it needs did not work: the way of the controller's interrupt, the randomness or the screen.
    NotWorking,
}

/// What the boot's tally records of the check, given what the controller's own check came to. `None` where keys kept
/// coming, which is neither a pass nor a failure (ADR-0013 Amendment 7).
#[must_use]
pub const fn answer(came: Result<Came, Nothing>, controller: Answer) -> Option<Answer> {
    match came {
        Ok(Came::Passed) => Some(Answer::Passed),
        Ok(Came::NotChecked) => None,
        Ok(Came::Failed) => Some(Answer::Failed),
        Err(Nothing::NoController) => Some(Answer::NothingToTest(controller.handed_on())),
        Err(Nothing::NotWorking) => Some(Answer::NothingToTest(Why::DidNotWork)),
    }
}

/// The rule that a key broke which a test program was given, or that its loan has no end. As text, what the record
/// says of it: the rule, and never the key, its time or how long it was held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    /// The core has no end of this program's loan, though the loan is over.
    NoEnd,
    /// A field holds what ADR-0022's I3 does not allow.
    NotWellFormed,
    /// The key came after the loan had ended.
    AfterItsEnd,
    /// It is a Delete that carries a Control and an Alt, which no program ever gets (I4).
    SecureAttention,
    /// It is a repeat or a release, and the program had not heard that key's press.
    NoPress,
    /// Its modifiers are not those that the program had heard pressed and not released.
    Modifiers,
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoEnd => "a loan is over, but its end was not noted",
            Self::NotWellFormed => "a test program got a key event that is not well formed",
            Self::AfterItsEnd => "a test program got a key after its loan had ended",
            Self::SecureAttention => "the secure attention key reached a test program",
            Self::NoPress => "a test program got a key's repeat or release, but not its press",
            Self::Modifiers => {
                "a test program got a key whose modifiers do not fit the presses and releases it got"
            }
        })
    }
}

/// The usage page of a keyboard's keys, and the usages on it that are keys (I3).
const PAGE: u16 = 0x07;
const KEYS: core::ops::RangeInclusive<u16> = 0x04..=0xE7;
/// The three kinds of an event (I3).
const PRESSED: u8 = 1;
const RELEASED: u8 = 2;
const REPEATED: u8 = 3;
/// The flags that an event may have: bit 0, that events were dropped before it (I3).
const FLAGS: u8 = 0b1;
/// The secure attention key's Delete (I4). The keypad's is another key, and a program may get it with both.
const DELETE: u16 = 0x4C;
/// The bits of either Control and of either Alt in an event's modifiers.
const CONTROLS: u8 = 0b0001_0001;
const ALTS: u8 = 0b0100_0100;
/// The modifier keys, each with its bit (I3).
const MODIFIERS: [(u16, u8); 8] = [
    (0xE0, 1),
    (0xE1, 1 << 1),
    (0xE2, 1 << 2),
    (0xE3, 1 << 3),
    (0xE4, 1 << 4),
    (0xE5, 1 << 5),
    (0xE6, 1 << 6),
    (0xE7, 1 << 7),
];

/// Whether `keys`, which the process `holder` was given in this order, were all its own to get, now that its loan of
/// the screen is over and `end` is the last end that the core has: the first rule that is broken, or `None`.
///
/// A program that got no key is asked as well: its loan must have an end, whatever it heard.
#[must_use]
pub fn broken(holder: u64, keys: &[[u8; EVENT_BYTES]], end: Option<Over>) -> Option<Broken> {
    let Some(end) = end.filter(|end| end.holder == holder) else {
        return Some(Broken::NoEnd);
    };
    let mut down = Keys::EMPTY;
    keys.iter()
        .find_map(|key| broken_by(key, end.at, &mut down))
}

/// The rule that one key breaks, of a program whose loan ended at `end` and that has heard the keys in `down` pressed
/// and not yet released. `down` is as it must be after this key.
fn broken_by(key: &[u8; EVENT_BYTES], end: u64, down: &mut Keys) -> Option<Broken> {
    let [
        t0,
        t1,
        t2,
        t3,
        t4,
        t5,
        t6,
        t7,
        p0,
        p1,
        u0,
        u1,
        kind,
        modifiers,
        flags,
        reserved,
    ] = *key;
    let time = u64::from_le_bytes([t0, t1, t2, t3, t4, t5, t6, t7]);
    let page = u16::from_le_bytes([p0, p1]);
    let usage = u16::from_le_bytes([u0, u1]);
    let well_formed = page == PAGE
        && KEYS.contains(&usage)
        && matches!(kind, PRESSED | RELEASED | REPEATED)
        && flags & !FLAGS == 0
        && reserved == 0;
    if !well_formed {
        return Some(Broken::NotWellFormed);
    }
    // The same microsecond is within the loan: both times are rounded down.
    if time > end {
        return Some(Broken::AfterItsEnd);
    }
    if usage == DELETE && modifiers & CONTROLS != 0 && modifiers & ALTS != 0 {
        return Some(Broken::SecureAttention);
    }
    // A second press is allowed, since the byte of the release between the two can be lost.
    if kind != PRESSED && !down.contains(usage) {
        return Some(Broken::NoPress);
    }
    match kind {
        PRESSED => down.insert(usage),
        RELEASED => down.remove(usage),
        _ => {}
    }
    let heard = MODIFIERS
        .iter()
        .filter(|(usage, _)| down.contains(*usage))
        .fold(0, |bits, (_, bit)| bits | bit);
    (modifiers != heard).then_some(Broken::Modifiers)
}

/// How long the check waits between two tries at the most, in seconds.
pub const REST_SECONDS: u64 = 10;
/// After how many of them the alpha's first page asks the person to let go of all keys. A single key's wait is over
/// before that, and nobody could read a row that comes and goes in so short a time.
pub const ASK_SECONDS: u64 = 3;
/// How long nothing must have come for the next try to begin, in microseconds, once every key is up.
const QUIET: u64 = 1_000_000;
/// The same while a key counts as down. Its release was lost then: a key that is held repeats before that.
const QUIET_WITH_A_KEY_DOWN: u64 = 3_000_000;

/// Whether the next try may begin: `quiet` microseconds have passed since the last byte, and `a_key_is_down` says
/// whether a key counts as down.
#[must_use]
pub const fn at_rest(quiet: u64, a_key_is_down: bool) -> bool {
    quiet
        >= if a_key_is_down {
            QUIET_WITH_A_KEY_DOWN
        } else {
            QUIET
        }
}

#[cfg(test)]
mod tests;
