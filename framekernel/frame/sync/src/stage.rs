//! Who may change a process's address space, and how a start makes sure that the process holds its
//! memory alone (ADR-0005 K4 (2), (5) and (6); TASKS item 246).
//!
//! A process is built by its creator: whoever holds `write` on it maps, unmaps and protects there.
//! When it starts, its space becomes its own, and nobody else may change it again. Before that, the
//! kernel compares each object mapped there with the references to it, and refuses the start if
//! anyone but the process has one.
//!
//! **The order is what makes the comparison hold** ([`close`]): the space is closed first, and
//! compared after. Closing it under the lock of the mapping records means that every change by
//! another process has ended, or is refused, or has left a busy record that refuses the start. So
//! what is compared is all there is. The other way round, another thread of the creator could map an
//! object between the two, and the process would start with memory its creator can still write.
//!
//! What was equal stays equal: a reference is only made from another one, and after the comparison
//! every one of them is the process's, which has no thread yet.
//!
//! **How a start ends** (the notes of 2026-12-23 to K1 and K4). In the form `Start` it hands the
//! space over ([`hand_over`]) and then queues the first thread, which can still be refused. So the
//! hand-over returns a value, [`HandedOver`], which says that nothing has run in the process yet. It
//! is the one way back to the creator from there. In the form `Ready` the start ends in a [`Place`]:
//! the process is whole and at rest, and the kernel alone starts it ([`start_ready`]) or gives it up.
//!
//! **A space goes back last.** Another thread of the creator may start the process in the moment in
//! which its space is the creator's again. So both ways back, [`open`] and [`HandedOver::back`], take
//! what undoes the failed start, and do it first: later it would undo what the next start has done.
//!
//! A type of this crate so that the Loom models run it (`models.rs`), with the kernel's own lock and
//! count.
#![forbid(unsafe_code)]

use core::mem;

use crate::SpinLock;

/// Whose an address space is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// Its creator's, which fills it. Nothing runs in it.
    #[default]
    Building,
    /// Nobody's: a start has closed it, and is checking or preparing. Nothing runs in it.
    Starting,
    /// The kernel's: a start in the form `Ready` is done. Nothing runs in it. The process waits in a
    /// [`Place`] until the kernel starts it or gives it up, and no start or failure of one leads out
    /// of this.
    Ready,
    /// The process's own, from the moment it starts until it ends. A process that the kernel builds
    /// itself is at this stage from the beginning, since no other process ever changes it.
    Own,
}

impl Stage {
    /// Whether a change to the mappings may begin, asked for by the process itself (`by_itself`) or
    /// by another one through a handle. The caller decides, and not the handle: a started process
    /// may change its own space through any handle to itself.
    #[must_use]
    pub const fn may_change(self, by_itself: bool) -> bool {
        match self {
            Self::Building => true,
            Self::Starting => false,
            Self::Ready => false,
            Self::Own => by_itself,
        }
    }

    /// Whether a thread of the process may be started: only in a space of its own. Before that nobody
    /// has compared what is mapped there, or a start is still at it.
    ///
    /// That is all a start of the *first* thread has to ask, since it is the start itself that has just
    /// handed the space over. A call that starts further threads has to ask for the first one too: the
    /// space is the process's own a moment before its first thread is there ([`HandedOver`]).
    #[must_use]
    pub const fn may_run(self) -> bool {
        match self {
            Self::Building | Self::Starting | Self::Ready => false,
            Self::Own => true,
        }
    }
}

/// The records of a process's mappings, as [`close`] needs them.
pub trait Records {
    /// The space's stage, which they carry, so that their lock guards it.
    fn stage(&mut self) -> &mut Stage;

    /// Whether a change to a mapping is in progress.
    fn any_busy(&self) -> bool;
}

/// A process's address space, by the lock on its mapping records.
pub trait Space {
    /// What the lock guards.
    type Records: Records;

    /// Runs `f` on the records, under their lock.
    fn locked<T>(&self, f: impl FnOnce(&mut Self::Records) -> T) -> T;
}

/// Why a space was not closed for a start. It is as it was before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused<E> {
    /// The process has been started or is ready, or another start of it is in progress (K4 (2)).
    Started,
    /// A change to one of its mappings is in progress (D5).
    Busy,
    /// The comparison said no.
    Shared(E),
}

/// Closes `space` to every other process, and then asks `alone` whether the process holds its
/// memory alone, as the start of a process does (K4 (6)). If it does, the space is left at
/// [`Stage::Starting`], and the caller ends that in one of three ways: with [`open`] if the start
/// fails, with [`hand_over`] as the last thing before the first thread is queued, or with
/// [`Place::fill`] in the form `Ready`.
///
/// # Errors
///
/// [`Refused`], with the space as it was: still the creator's, unless it was not before.
pub fn close<S: Space, E>(
    space: &S,
    alone: impl FnOnce() -> Result<(), E>,
) -> Result<(), Refused<E>> {
    space.locked(|records| {
        if *records.stage() != Stage::Building {
            return Err(Refused::Started);
        }
        if records.any_busy() {
            return Err(Refused::Busy);
        }
        *records.stage() = Stage::Starting;
        Ok(())
    })?;
    alone().map_err(|shared| {
        open(space, || {});
        Refused::Shared(shared)
    })
}

/// Moves `space` from the stage `from` to the stage `to`, and says whether it stood at `from`. If
/// not, nothing changes. Every change of a stage is made here, but for [`close`]'s own.
fn step(space: &impl Space, from: Stage, to: Stage) -> bool {
    space.locked(|records| {
        let stood = *records.stage() == from;
        if stood {
            *records.stage() = to;
        }
        stood
    })
}

/// Gives a space that [`close`] closed back to its creator, after a start that failed before its
/// hand-over. `clean_up` undoes what that start has done, and runs before the space goes back (the
/// module's text). Leads out of [`Stage::Starting`] alone.
pub fn open(space: &impl Space, clean_up: impl FnOnce()) {
    clean_up();
    step(space, Stage::Starting, Stage::Building);
}

/// Makes a space that [`close`] closed the process's own, just before its first thread is queued.
///
/// `None`, with the space as it was, if it doesn't stand at [`Stage::Starting`]. So a process whose
/// memory nobody has compared isn't handed over, and one that runs isn't handed over again.
#[must_use = "it says whether the space was handed over, and is the one way back"]
pub fn hand_over<S: Space>(space: &S) -> Option<HandedOver<'_, S>> {
    step(space, Stage::Starting, Stage::Own).then_some(HandedOver { space })
}

/// A space that a start has handed over, before its process's first thread is queued: nothing has
/// run in it. [`hand_over`] alone makes one, and a space has one at most at a time.
///
/// The call that queues the thread takes it, and gives it back only with its error. Until then no
/// other call may start a thread in the process, although its space is its own already: that call
/// asks for the first thread too. If the value is lost, the space stays closed to the creator, and
/// never comes open.
#[derive(Debug)]
#[must_use = "without it the space can't go back to its creator"]
pub struct HandedOver<'a, S: Space> {
    space: &'a S,
}

impl<S: Space> HandedOver<'_, S> {
    /// The first thread is queued, so there is no way back.
    pub fn runs(self) {}

    /// The first thread was refused: gives the space back to its creator. `clean_up` undoes what the
    /// start has done, and runs before that (the module's text).
    pub fn back(self, clean_up: impl FnOnce()) {
        clean_up();
        step(self.space, Stage::Own, Stage::Building);
    }
}

/// Makes a ready space the process's own, just before the kernel queues its first thread, and says
/// whether it was ready. There is no way back: if the thread is refused, the kernel gives the process
/// up.
#[must_use]
pub fn start_ready(space: &impl Space) -> bool {
    step(space, Stage::Ready, Stage::Own)
}

/// The one place that a launcher in the form `Ready` has for the process that it makes ready
/// (ADR-0005, the notes of 2026-12-23 to K1). The kernel makes it when it starts that launcher, and
/// takes a ready process from there alone.
///
/// It is open until something is put there or the kernel stops waiting, and never again. The
/// launcher has its right to launch as long as it is open: both calls of a launch ask.
///
/// In the kernel each call is made with interrupts off, so that nobody waits for a thread that was
/// switched out with the lock.
#[derive(Debug)]
pub struct Place<T>(SpinLock<Held<T>>);

/// What a [`Place`] holds.
#[derive(Debug)]
enum Held<T> {
    /// Nothing yet.
    Open,
    /// A process whose space is at [`Stage::Ready`].
    Filled(T),
    /// Nothing any more, for good.
    Closed,
}

impl<T> Place<T> {
    /// An open place.
    #[must_use]
    pub fn new() -> Self {
        Self(SpinLock::new(Held::Open))
    }

    /// Whether a process can still be put here.
    #[must_use]
    pub fn is_open(&self) -> bool {
        matches!(*self.0.lock(), Held::Open)
    }

    /// Ends a start in the form `Ready`, as its last step: puts `process` here and makes its space,
    /// which `space` finds in it, ready. Both happen under this place's lock, so nobody finds a
    /// process here that isn't ready, or a ready one that is nowhere.
    ///
    /// # Errors
    ///
    /// `process` again, with its space and this place as they were, if the place isn't open or if
    /// the space isn't at [`Stage::Starting`]. The start has failed then, and ends with [`open`].
    pub fn fill<S: Space>(&self, process: T, space: impl FnOnce(&T) -> &S) -> Result<(), T> {
        let mut held = self.0.lock();
        if !matches!(*held, Held::Open) || !step(space(&process), Stage::Starting, Stage::Ready) {
            return Err(process);
        }
        *held = Held::Filled(process);
        Ok(())
    }

    /// The end of the wait for the launcher (ADR-0005, "K1, the end of the wait"): takes the ready
    /// process, if there is one, for the kernel to start it or to give it up. The kernel makes this
    /// one call for whatever reason it stops waiting. The place is closed from then on, filled or
    /// not, so a launcher that is late gets its start refused, and no process becomes ready that the
    /// kernel doesn't look for any more.
    #[must_use]
    pub fn take(&self) -> Option<T> {
        let mut held = self.0.lock();
        match mem::replace(&mut *held, Held::Closed) {
            Held::Filled(process) => Some(process),
            Held::Open | Held::Closed => None,
        }
    }
}

impl<T> Default for Place<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Not under Loom: its locks exist only inside a model.
#[cfg(all(test, not(loom)))]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    struct Mapped {
        stage: Stage,
        busy: bool,
    }

    impl Records for Mapped {
        fn stage(&mut self) -> &mut Stage {
            &mut self.stage
        }

        fn any_busy(&self) -> bool {
            self.busy
        }
    }

    impl Space for SpinLock<Mapped> {
        type Records = Mapped;

        fn locked<T>(&self, f: impl FnOnce(&mut Mapped) -> T) -> T {
            f(&mut self.lock())
        }
    }

    fn stage(space: &SpinLock<Mapped>) -> Stage {
        space.locked(|r| r.stage)
    }

    #[test]
    fn a_space_is_its_creator_s_until_a_start_and_then_the_process_s() {
        for (stage, another, itself, runs) in [
            (Stage::Building, true, true, false),
            (Stage::Starting, false, false, false),
            (Stage::Ready, false, false, false),
            (Stage::Own, false, true, true),
        ] {
            assert_eq!(stage.may_change(false), another, "{stage:?}");
            assert_eq!(stage.may_change(true), itself, "{stage:?}");
            assert_eq!(stage.may_run(), runs, "{stage:?}");
        }
        assert_eq!(Stage::default(), Stage::Building);
    }

    /// The order that K4 (6) rests on: nobody else can change the space while it is compared.
    #[test]
    fn the_space_is_closed_before_it_is_compared() {
        let space = SpinLock::new(Mapped::default());
        let compared = Cell::new(false);
        let closed = close(&space, || {
            assert_eq!(stage(&space), Stage::Starting);
            compared.set(true);
            Ok::<_, ()>(())
        });
        assert_eq!(closed, Ok(()));
        assert!(compared.get());
        assert_eq!(stage(&space), Stage::Starting, "until the start is done");
        hand_over(&space).unwrap().runs();
        assert_eq!(stage(&space), Stage::Own);
    }

    #[test]
    fn a_refused_start_leaves_the_space_to_its_creator() {
        let space = SpinLock::new(Mapped::default());
        assert_eq!(close(&space, || Err(7)), Err(Refused::Shared(7)));
        assert_eq!(stage(&space), Stage::Building);
        // A change in progress refuses it, before anything is compared.
        space.locked(|r| r.busy = true);
        let never = || -> Result<(), ()> { panic!("compared with a change in progress") };
        assert_eq!(close(&space, never), Err(Refused::Busy));
        assert_eq!(stage(&space), Stage::Building);
        space.locked(|r| r.busy = false);
        // A start that fails later gives it back, and it can be started again.
        assert_eq!(close(&space, || Ok::<_, ()>(())), Ok(()));
        let cleaned = Cell::new(false);
        open(&space, || {
            assert_eq!(stage(&space), Stage::Starting, "opened before the clean-up");
            cleaned.set(true);
        });
        assert!(cleaned.get(), "opened without the clean-up");
        assert_eq!(stage(&space), Stage::Building);
        assert_eq!(close(&space, || Ok::<_, ()>(())), Ok(()));
    }

    /// K4 (2): a start works once, and nothing opens a process's own space again.
    #[test]
    fn a_space_is_closed_once() {
        let space = SpinLock::new(Mapped::default());
        let never = || -> Result<(), ()> { panic!("compared twice") };
        assert_eq!(close(&space, || Ok::<_, ()>(())), Ok(()));
        assert_eq!(close(&space, never), Err(Refused::Started), "in progress");
        assert_eq!(stage(&space), Stage::Starting);
        hand_over(&space).unwrap().runs();
        assert_eq!(close(&space, never), Err(Refused::Started));
        open(&space, || {});
        assert_eq!(stage(&space), Stage::Own, "a late failure opens nothing");
    }

    /// A space that a start has closed.
    fn closed() -> SpinLock<Mapped> {
        let space = SpinLock::new(Mapped::default());
        assert_eq!(close(&space, || Ok::<_, ()>(())), Ok(()));
        space
    }

    /// A space at `at`.
    fn space_at(at: Stage) -> SpinLock<Mapped> {
        SpinLock::new(Mapped {
            stage: at,
            busy: false,
        })
    }

    /// K4 (5), a start that fails at its last step: the space goes back, and only once the rest is
    /// undone, since another start may come in that moment.
    #[test]
    fn a_first_thread_that_is_refused_gives_the_space_back_last() {
        let space = closed();
        let handed = hand_over(&space).unwrap();
        assert_eq!(stage(&space), Stage::Own);
        let cleaned = Cell::new(false);
        handed.back(|| {
            assert_eq!(stage(&space), Stage::Own, "back before the clean-up");
            assert_eq!(
                close(&space, || Ok::<_, ()>(())),
                Err(Refused::Started),
                "another start came in before the clean-up"
            );
            cleaned.set(true);
        });
        assert!(cleaned.get());
        assert_eq!(stage(&space), Stage::Building);
        assert_eq!(close(&space, || Ok::<_, ()>(())), Ok(()), "the next try");
    }

    /// Losing the value is the safe failure: nobody gets the space back.
    #[test]
    fn a_hand_over_that_is_lost_opens_nothing() {
        let space = closed();
        let _ = hand_over(&space);
        assert_eq!(stage(&space), Stage::Own);
        open(&space, || {});
        assert_eq!(stage(&space), Stage::Own);
        assert!(hand_over(&space).is_none(), "a second value");
    }

    /// Each way out of a stage leads out of that one alone.
    #[test]
    fn a_step_leaves_every_other_stage_as_it_was() {
        for at in [Stage::Building, Stage::Starting, Stage::Ready, Stage::Own] {
            let space = space_at(at);
            open(&space, || {});
            let opened = if at == Stage::Starting {
                Stage::Building
            } else {
                at
            };
            assert_eq!(stage(&space), opened, "opened at {at:?}");

            let space = space_at(at);
            let handed = hand_over(&space).is_some();
            assert_eq!(handed, at == Stage::Starting, "handed over at {at:?}");
            assert_eq!(stage(&space), if handed { Stage::Own } else { at });

            let space = space_at(at);
            let started = start_ready(&space);
            assert_eq!(started, at == Stage::Ready, "started as ready at {at:?}");
            assert_eq!(stage(&space), if started { Stage::Own } else { at });

            let space = space_at(at);
            let filled = Place::new().fill(&space, |space| *space).is_ok();
            assert_eq!(filled, at == Stage::Starting, "made ready at {at:?}");
            assert_eq!(stage(&space), if filled { Stage::Ready } else { at });

            let space = space_at(at);
            let closed = close(&space, || Ok::<_, ()>(())).is_ok();
            assert_eq!(closed, at == Stage::Building, "closed at {at:?}");
            assert_eq!(stage(&space), if closed { Stage::Starting } else { at });
        }
    }

    /// The form `Ready`: one process, once, and the kernel alone goes on with it.
    #[test]
    fn a_place_holds_one_ready_process_once() {
        let (first, second) = (closed(), closed());
        let place = Place::new();
        assert!(place.is_open());
        assert!(place.fill(&first, |space| *space).is_ok());
        assert!(!place.is_open());
        assert_eq!(stage(&first), Stage::Ready);

        let refused = place.fill(&second, |space| *space).unwrap_err();
        assert!(
            core::ptr::eq(refused, &raw const second),
            "the wrong one back"
        );
        assert_eq!(stage(&second), Stage::Starting, "its start undoes it");
        open(&second, || {});
        assert_eq!(stage(&second), Stage::Building);

        let taken = place.take().unwrap();
        assert!(core::ptr::eq(taken, &raw const first), "the wrong one");
        assert_eq!(stage(&first), Stage::Ready, "taking starts nothing");
        assert!(start_ready(&first));
        assert_eq!(stage(&first), Stage::Own);
        assert!(!start_ready(&first), "started twice");

        assert!(place.take().is_none(), "taken twice");
        assert!(!place.is_open(), "a taken place is open again");
        assert!(place.fill(&closed(), |space| *space).is_err());
    }

    /// A place that refused a process for its stage alone still takes another one.
    #[test]
    fn a_process_that_no_start_has_closed_does_not_use_up_the_place() {
        let place = Place::new();
        let unclosed = SpinLock::new(Mapped::default());
        assert!(place.fill(&unclosed, |space| *space).is_err());
        assert_eq!(stage(&unclosed), Stage::Building);
        assert!(place.is_open());
        assert!(place.fill(&closed(), |space| *space).is_ok());
    }

    /// Once the kernel has looked, no process becomes ready that it doesn't look for any more.
    #[test]
    fn a_place_that_the_kernel_found_empty_takes_nothing_later() {
        let place = Place::new();
        assert!(place.take().is_none());
        assert!(!place.is_open());
        let late = closed();
        assert!(place.fill(&late, |space| *space).is_err());
        assert_eq!(stage(&late), Stage::Starting);
        assert!(place.take().is_none());
    }
}
