//! The keyboard core's record of the screen's loan (ADR-0022 I4, Amendment 2 and its note on who came
//! first; TASKS item 427). Pure, as the core is, and only ever read or changed under its lock.
//!
//! The secure attention key takes back the screen, whoever has the keyboard, so the core must know of the
//! screen's loan from its first step on. A record goes in as the screen leaves the console, and goes out at the
//! loan's end. It says whose loan it is, whether the screen has been given, and what ended the loan first.
//!
//! **What ended it is written once.** Each change of the cause works only from [`Cause::Running`], and every one
//! is made under the core's lock, so the first one stays. [`Cause::KeysCame`] is the mark (I4): it exists only
//! while its record does, and names the same process. No order of events can part the two.
//!
//! **The cause outlives the record:** the last loan that is over is kept, with its number, its holder's process
//! ID, its cause and the time of its end, until the next one ends.
//!
//! **When it ended** (ADR-0013 Amendment 7, F1; TASKS item 429). The keyboard's check compares every key that a
//! program got with this time. It is the time of the secure attention key's Delete, if that asked for the loan's
//! end, and otherwise the clock where the record goes out. The first of the two stays. It is not where the
//! keyboard's loan ends: if a fault ended that too late, the check would then not see it.

/// What ended a loan of the screen: the first thing that did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Nothing has yet: the loan is on, or the screen is on its way to the program.
    Running,
    /// The secure attention key. This is the mark: the process is lent nothing more in this boot (I4).
    KeysCame,
    /// The program ended: its last thread was counted out.
    ProgramEnded,
    /// The program closed its handle to the screen.
    GaveItBack,
    /// The kernel took the screen back, or never gave it. Only the last loan that is over says so, never a
    /// record: so an answer other than [`Cause::Running`] is final for a process's loan.
    KernelTookIt,
}

/// The loan of the screen that is not over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Out {
    /// The loan's number (`display::Loan`), never used twice in a boot.
    pub loan: u64,
    /// The holder's process ID, never used twice in a boot.
    pub holder: u64,
    /// The lender has asked its last question: the program may have the screen.
    pub given: bool,
    /// What ended it, while it is still on its way back.
    pub cause: Cause,
    /// When the secure attention key asked for its end, in microseconds: the time of the first Delete that did.
    /// It has nothing more to end here, whatever ended the loan first, so its repeats say nothing again (I4).
    asked: Option<u64>,
}

/// The last loan of the screen that is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Over {
    /// The loan's number.
    pub loan: u64,
    /// The process that had it, or was to have it.
    pub holder: u64,
    /// What ended it first.
    pub cause: Cause,
    /// When it ended, in microseconds of the monotonic clock: when the secure attention key asked for that, or
    /// else when its record went out. No key that came later belongs to its holder.
    pub at: u64,
}

/// Why the screen's loan does not begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotBegun<E> {
    /// The secure attention key ended a loan of this process in this boot (I4).
    Escaped,
    /// Another loan of the screen is not over. A record is never written over.
    Out,
    /// The console did not let the screen go.
    Console(E),
}

/// The record, and the last end.
#[derive(Clone, Copy)]
#[cfg_attr(test, derive(PartialEq, Eq))]
pub(super) struct Screen {
    out: Option<Out>,
    over: Option<Over>,
}

impl Screen {
    pub(super) const NONE: Self = Self {
        out: None,
        over: None,
    };

    pub(super) const fn out(&self) -> Option<Out> {
        self.out
    }

    pub(super) const fn over(&self) -> Option<Over> {
        self.over
    }

    /// The process that the secure attention key marked, while its loan's record is there.
    pub(super) fn mark(&self) -> Option<u64> {
        self.out
            .filter(|out| out.cause == Cause::KeysCame)
            .map(|out| out.holder)
    }

    /// Whether `holder` may be lent the keyboard: the record is its own, the screen was given to it, and nothing
    /// has ended the loan.
    pub(super) fn is_held_by(&self, holder: u64) -> bool {
        self.out
            .is_some_and(|out| out.holder == holder && out.given && out.cause == Cause::Running)
    }

    /// Whether there is a loan whose end the secure attention key has not asked for yet.
    pub(super) fn has_one_to_end(&self) -> bool {
        self.out.is_some_and(|out| out.asked.is_none())
    }

    /// As [`Keyboard::begin_screen`](super::Keyboard::begin_screen), once the process may have it.
    pub(super) fn begin<E>(
        &mut self,
        loan: u64,
        holder: u64,
        leave: impl FnOnce() -> Result<(), E>,
    ) -> Result<(), NotBegun<E>> {
        if self.out.is_some() {
            return Err(NotBegun::Out);
        }
        leave().map_err(NotBegun::Console)?;
        self.out = Some(Out {
            loan,
            holder,
            given: false,
            cause: Cause::Running,
            asked: None,
        });
        Ok(())
    }

    /// The lender's last question: the record of `loan` is there and nothing has ended it. Then the screen
    /// counts as given.
    pub(super) fn give(&mut self, loan: u64) -> bool {
        match &mut self.out {
            Some(out) if out.loan == loan && out.cause == Cause::Running => {
                out.given = true;
                true
            }
            _ => false,
        }
    }

    /// The secure attention key, whose Delete came at `time` microseconds: the process whose loan it ends now, if
    /// there is one that it has not ended before. It marks that process only if nothing else came first.
    pub(super) fn keys_came(&mut self, time: u64) -> Option<u64> {
        let out = self.out.as_mut().filter(|out| out.asked.is_none())?;
        out.asked = Some(time);
        if out.cause == Cause::Running {
            out.cause = Cause::KeysCame;
        }
        Some(out.holder)
    }

    /// `holder`'s last thread was counted out: if the record is its own and nothing came first, that ended the
    /// loan.
    pub(super) fn program_ended(&mut self, holder: u64) {
        if let Some(out) = &mut self.out
            && out.holder == holder
            && out.cause == Cause::Running
        {
            out.cause = Cause::ProgramEnded;
        }
    }

    /// Takes the record of `loan` out at `now` microseconds, and keeps what ended it. If nothing came first, that
    /// is now the program, which gave the screen back (`gave_back`), or else the kernel. `None`, with nothing
    /// changed, if there is no record of that loan.
    pub(super) fn end(&mut self, loan: u64, gave_back: bool, now: u64) -> Option<Over> {
        let out = self.out.take_if(|out| out.loan == loan)?;
        let over = Over {
            loan: out.loan,
            holder: out.holder,
            cause: match out.cause {
                Cause::Running if gave_back => Cause::GaveItBack,
                Cause::Running => Cause::KernelTookIt,
                first => first,
            },
            at: out.asked.unwrap_or(now),
        };
        self.over = Some(over);
        Some(over)
    }

    /// What ended `holder`'s loan: from its record, or from the last end if its record has gone. `None` for a
    /// process that neither names.
    pub(super) fn cause_of(&self, holder: u64) -> Option<Cause> {
        self.out
            .filter(|out| out.holder == holder)
            .map(|out| out.cause)
            .or_else(|| {
                self.over
                    .filter(|over| over.holder == holder)
                    .map(|over| over.cause)
            })
    }
}

// Named by `path`, and left out of the Loom build of `intuence-sync`, as `handover.rs`'s are.
#[cfg(all(test, not(loom)))]
#[path = "screen/tests.rs"]
mod tests;
