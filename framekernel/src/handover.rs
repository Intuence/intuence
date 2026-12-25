//! The order in which the screen is handed to a program (ADR-0021 G1; ADR-0022 I4, Amendment 2; TASKS
//! item 427): nine steps, and what follows if one of them fails. Pure: what each step does is its caller's
//! ([`Steps`]). The kernel's are in `display.rs`. The host tests give it steps on the real keyboard core
//! and the real word of `lending.rs`, and let the secure attention key and the screen's other takers in
//! before each one. So what they show is this order, and not a copy of it. The Loom model of the last
//! question runs this file too (`intuence-sync`'s `models.rs`).
//!
//! **What the order holds.** From step 1 on, the core knows of the loan, so the secure attention key finds
//! it whenever it is pressed. Until step 6 nothing can be taken back, since there is no loan to close. So
//! after step 6 comes the last question, step 8. If the key was pressed before the core answers it, the
//! lender takes the screen back itself. If it is pressed after that, the keyboard's thread finds an open
//! loan and takes it back. Step 7 stands there for the same reason, for a check of the screen that failed
//! meanwhile.

use crate::keyboard::NotBegun;

/// Why a lender takes back a screen that it was still handing over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Early {
    /// The screen's check failed since the hand-over began.
    Withheld,
    /// The loan was over before the program had the screen.
    Over,
    /// The program could not be given the handle.
    NoHandle,
}

/// Why the screen was not handed over. Nothing of the loan is left, or it is on its way back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped<R, F> {
    /// Step 1: nothing has changed.
    NotBegun(NotBegun<R>),
    /// Step 2: the console was still drawing. It has the screen again.
    StillDrawing,
    /// Step 4: a report that ends the kernel has the screen.
    Seized,
    /// Step 7: the screen's check has failed since step 1.
    Withheld,
    /// Step 8: somebody else ended the loan, and it was not the secure attention key.
    TakenBack,
    /// Step 9.
    Failed(F),
    /// The secure attention key ended the loan, at whichever step.
    Escaped {
        /// A step had failed by itself, so without the key too the program would not have the screen.
        step_failed: bool,
    },
}

/// The nine steps, and what follows if one fails.
pub trait Steps {
    /// What the program is given.
    type Handle;
    /// Why the console did not let the screen go.
    type Refused;
    /// Why the program could not be given its handle.
    type Failed;

    /// 1. In one hold of the core's lock: the process may have the screen, no loan of it is there, it
    ///    leaves the console, and the loan's record goes in.
    fn begin(&mut self) -> Result<(), NotBegun<Self::Refused>>;
    /// 2. The console stops drawing. `false` if it was still at it once the lender's patience was over.
    fn stop_drawing(&mut self) -> bool;
    /// 3. The screen is cleared.
    fn clear(&mut self);
    /// 4. The word says "lent". `false` if a report that ends the kernel has the screen.
    fn say_lent(&mut self) -> bool;
    /// 5. The holder is written.
    fn write_holder(&mut self);
    /// 6. The loan opens: from here on it can be mapped, and taken back.
    fn open(&mut self);
    /// 7. Whether the screen's check has failed meanwhile.
    fn withheld(&mut self) -> bool;
    /// 8. The last question, in one hold of the core's lock: this loan's record is there, and nothing has
    ///    ended it. Then the screen counts as given.
    fn give(&mut self) -> bool;
    /// 9. The handle.
    fn grant(&mut self) -> Result<Self::Handle, Self::Failed>;

    /// The loan never opened: its record goes out, as at any end.
    fn end_record(&mut self);
    /// The console has the screen again, where it was.
    fn console_goes_on(&mut self);
    /// The loan is taken back, as anybody takes it, unless somebody has.
    fn take_back(&mut self, why: Early);
    /// Whether the secure attention key ended a loan of this process in this boot: asked of the record and
    /// of the process's flag, in one hold of the core's lock. Somebody else can have closed the loan before
    /// the lender could, and the record still be there: it goes out in the hold that sets the flag, so one
    /// of the two says it.
    fn escaped(&mut self) -> bool;
}

/// Hands the screen over.
///
/// # Errors
///
/// [`Stopped`]: that the secure attention key ended the loan if it did, and otherwise the real reason.
pub fn hand_over<S: Steps>(steps: &mut S) -> Result<S::Handle, Stopped<S::Refused, S::Failed>> {
    steps.begin().map_err(Stopped::NotBegun)?;
    if !steps.stop_drawing() {
        // First the record, as at any end, and only then the console, so that the next lender finds none.
        steps.end_record();
        steps.console_goes_on();
        return Err(answer(steps, Stopped::StillDrawing));
    }
    steps.clear();
    if !steps.say_lent() {
        steps.end_record();
        return Err(answer(steps, Stopped::Seized));
    }
    steps.write_holder();
    steps.open();
    if steps.withheld() {
        steps.take_back(Early::Withheld);
        return Err(answer(steps, Stopped::Withheld));
    }
    if !steps.give() {
        steps.take_back(Early::Over);
        return Err(answer(steps, Stopped::TakenBack));
    }
    match steps.grant() {
        Ok(handle) => Ok(handle),
        Err(why) => {
            steps.take_back(Early::NoHandle);
            Err(answer(steps, Stopped::Failed(why)))
        }
    }
}

/// What the lender is told after an end at a step that had `why`.
fn answer<S: Steps>(
    steps: &mut S,
    why: Stopped<S::Refused, S::Failed>,
) -> Stopped<S::Refused, S::Failed> {
    if steps.escaped() {
        Stopped::Escaped {
            step_failed: !matches!(why, Stopped::TakenBack),
        }
    } else {
        why
    }
}

// Named by `path` so that it resolves the same where `intuence-sync`'s Loom build compiles this file by `path`,
// and left out of that build.
#[cfg(all(test, not(loom)))]
#[path = "handover/tests.rs"]
mod tests;
