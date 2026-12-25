//! What was taken out of the page tables and may still be reached: a processor can hold a
//! translation of it until a shootdown has completed on every processor (CLAUDE.md §28).
//!
//! [`Leaving`] holds it from the unmap to that shootdown, for a holder that waits for its own
//! flush: the boot proofs' pages. (The kernel stacks have the same rule for a whole region, in
//! [`slots`](crate::slots).) It is generic over what is held, so the host tests run the code the
//! kernel runs.
//!
//! - **Only a request that completes releases it.** On a stall it stays held, and the stall is
//!   handed back. The holder may ask again, with a fresh request.
//! - **That the processor which stalled has served something since is no such proof**
//!   ([`Shootdown::answered`](crate::shootdown::Shootdown::answered)): it says only that asking it
//!   again is worth an interrupt.
//! - **Dropped while it still holds something, it keeps that for good,** and what is held is never
//!   dropped: a processor may still reach it.
#![forbid(unsafe_code)]

use crate::shootdown::{Completed, Stalled};

/// Something that has left the page tables, until no processor can reach it.
#[derive(Debug)]
pub struct Leaving<T> {
    /// What was taken out; `None` once a request has completed.
    held: Option<T>,
    /// The last request's stall, if it stalled.
    stall: Option<Stalled>,
}

impl<T> Leaving<T> {
    /// Holds `taken`, which the caller has just taken out of the page tables. No request has been
    /// sent for it.
    pub const fn new(taken: T) -> Self {
        Self {
            held: Some(taken),
            stall: None,
        }
    }

    /// Sends a request with `shoot`, which must drop every translation of what is held from every
    /// processor and be published only now, after the unmap. If it completes, `release` gets what
    /// was held; if it stalls, that stays here. Once it has been released, a further request
    /// releases nothing.
    pub fn ask(
        &mut self,
        shoot: impl FnOnce() -> Result<Completed, Stalled>,
        release: impl FnOnce(T),
    ) -> Result<Completed, Stalled> {
        let outcome = shoot();
        self.stall = outcome.err();
        if outcome.is_ok()
            && let Some(held) = self.held.take()
        {
            release(held);
        }
        outcome
    }

    /// Whether a request is worth sending now: none has stalled, or the processor that stalled
    /// the last one has served something since, by `answered`. Never a proof that nothing can
    /// reach what is held.
    pub fn worth_asking(&self, answered: impl FnOnce(Stalled) -> bool) -> bool {
        self.stall.is_none_or(answered)
    }
}

impl<T> Drop for Leaving<T> {
    fn drop(&mut self) {
        if let Some(held) = self.held.take() {
            // A processor may still reach it, so nothing may use it again.
            core::mem::forget(held);
        }
    }
}

// Plain state, with no atomic and no lock: there is nothing for a Loom model to explore.
#[cfg(all(test, not(loom)))]
mod tests {
    use super::*;
    use std::cell::Cell;

    const DONE: Completed = Completed {
        processors: 1,
        ticks: 7,
    };

    const fn stall(generation: u64) -> Stalled {
        Stalled { cpu: 1, generation }
    }

    /// Something that says when it is dropped.
    struct Page<'a>(&'a Cell<u32>);

    impl Drop for Page<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn a_request_that_completes_releases_what_is_held_once() {
        let (dropped, released) = (Cell::new(0), Cell::new(0));
        let mut leaving = Leaving::new(Page(&dropped));
        assert!(leaving.worth_asking(|_| panic!("nothing has stalled")));
        let release = |page| {
            released.set(released.get() + 1);
            drop(page);
        };
        assert_eq!(leaving.ask(|| Ok(DONE), release), Ok(DONE));
        assert_eq!((released.get(), dropped.get()), (1, 1));
        // A further request is sent, and releases nothing.
        assert_eq!(leaving.ask(|| Ok(DONE), release), Ok(DONE));
        assert_eq!((released.get(), dropped.get()), (1, 1));
        drop(leaving);
        assert_eq!(dropped.get(), 1);
    }

    #[test]
    fn a_stall_keeps_what_is_held_until_a_fresh_request_completes() {
        let (dropped, released) = (Cell::new(0), Cell::new(0));
        let mut leaving = Leaving::new(Page(&dropped));
        let release = |page| {
            released.set(released.get() + 1);
            drop(page);
        };
        for generation in [3, 5, 8] {
            let outcome = leaving.ask(|| Err(stall(generation)), release);
            assert_eq!(outcome, Err(stall(generation)));
            assert_eq!((released.get(), dropped.get()), (0, 0));
            // It is asked about the last stall and no earlier one.
            assert!(!leaving.worth_asking(|s| s != stall(generation)));
        }
        assert_eq!(leaving.ask(|| Ok(DONE), release), Ok(DONE));
        assert_eq!((released.get(), dropped.get()), (1, 1));
    }

    #[test]
    fn an_answer_since_the_stall_releases_nothing_by_itself() {
        let (dropped, released) = (Cell::new(0), Cell::new(0));
        let mut leaving = Leaving::new(Page(&dropped));
        let release = |_| released.set(released.get() + 1);
        assert_eq!(leaving.ask(|| Err(stall(3)), release), Err(stall(3)));
        assert!(!leaving.worth_asking(|_| false));
        assert!(leaving.worth_asking(|_| true));
        assert_eq!((released.get(), dropped.get()), (0, 0));
        // The request after it stalls too: only one that completes counts.
        assert_eq!(leaving.ask(|| Err(stall(4)), release), Err(stall(4)));
        assert_eq!((released.get(), dropped.get()), (0, 0));
    }

    #[test]
    fn what_is_still_held_at_the_drop_is_kept_for_good() {
        let (dropped, released) = (Cell::new(0), Cell::new(0));
        // Never asked for.
        drop(Leaving::new(Page(&dropped)));
        assert_eq!(dropped.get(), 0);
        // Asked for in vain.
        let mut leaving = Leaving::new(Page(&dropped));
        for generation in 1..=4 {
            let outcome = leaving.ask(
                || Err(stall(generation)),
                |_| released.set(released.get() + 1),
            );
            assert!(outcome.is_err());
        }
        drop(leaving);
        assert_eq!((released.get(), dropped.get()), (0, 0));
    }
}
