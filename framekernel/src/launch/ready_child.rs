//! A child that a program has made ready, and that the kernel alone starts or gives up: a start in the form
//! `Ready` (ADR-0005 K1, K3 and the notes of 2026-12-23; TASKS item 246).
//!
//! The kernel makes one [`Place`] for such a child when it starts the program that is to make it, and gives
//! that program the right to launch with it (`Launches::Ready`). The program's `process_start` does all of
//! a start but the thread, and its last step puts the child into the place. From then on nobody but the
//! kernel can change the child or let it run.
//!
//! When the kernel stops waiting for the program, for whatever reason, it makes one call, [`wait_over`],
//! which closes the place for good. If a child was there, the kernel has it now, and ends it in one of two
//! ways:
//!
//! - [`ReadyChild::start`] lends it what it is to have, writes its start record and queues its first
//!   thread. If any of that fails, the child is given up. [`ReadyChild::try_start`] is the same with a last
//!   look at the child between the loans and the record, and it hands a child that isn't started back to its
//!   caller.
//! - [`ReadyChild::give_up`] ends it before it has begun. Whoever waits for it sees that it has terminated,
//!   and its creator has its money back once nobody has a handle to it any more.
//!
//! Boot checks do both by themselves. The one place outside of them is in the package's kernel, and starts the
//! program a person types into (`first_file::run::typing`; TASKS item 444). It calls `try_start`, and has a kernel
//! thread give a child up ([`super::given_up`]).
//!
//! **What the kernel keeps itself.** The entry point and the stack pointer are the ones that the start has
//! checked. No memory that a program can write is read for them again.
//!
//! **Money.** The place is the kernel's own, one for each program that it starts this way. What a ready
//! child keeps for its record until it runs is what a start holds for a moment (`by_a_program`), and that
//! fits in what the child's own first thread has paid for one of its calls. It makes none before it runs,
//! and by then all of it is gone.
#![forbid(unsafe_code)]

use core::mem;

use intuence_abi::{Error, Handle};
use intuence_frame::objref::ObjectRef;
use intuence_frame::sync::stage::{self, Place};
use intuence_frame::userspace::UserFrame;

use super::by_a_program::Lists;
use super::{LendDisplay, lend_to};
use crate::cpu::{CpuIndex, without_interrupts};
use crate::process::{Placement, Process, ThreadObject};
use crate::start_request::no_thread;

/// A child at [`stage::Stage::Ready`]: it has its image, its stack, its handles and an empty page for its
/// record, and nothing has run in it.
///
/// **It is never dropped under a lock,** since a child that is given up closes its handles and unmaps its
/// memory. Whoever has one ends it by name, with [`start`](Self::start) or [`give_up`](Self::give_up).
///
/// **The net.** One that is dropped is given up as well. The kernel ends its wait by one call,
/// [`wait_over`], which takes the child out. The net behind it doesn't replace that call: a child can hold a
/// channel whose queue leads back to its creator, and then neither of them ever goes.
///
/// Interrupts can be off where one is given up, as in the boot flow. Nothing here waits for another processor
/// then, as long as the child has no loan of the display. One that nobody has tried to start has none.
///
/// **A failed try can leave a child with that loan.** [`start`](Self::start) gives it up with the loan still
/// out. The display goes back on the way (`display::ended`), and for that every other processor has to answer
/// with a fence, although nothing in the child had mapped it. Whoever has a child from
/// [`try_start`](Self::try_start) can take the loan back first (`display::recall`), and then giving the child up
/// waits for nobody.
pub(crate) struct ReadyChild {
    child: ObjectRef<Process>,
    /// Its first thread, which its own table names already.
    first_thread: ObjectRef<ThreadObject>,
    /// What that thread starts with.
    entry: u64,
    stack: u64,
    /// Where its record will be, and the frame that is mapped there.
    record: u64,
    frame: UserFrame,
    /// The handles that it has so far, and the room for the record.
    lists: Lists,
    /// It has neither been started nor given up, nor gone back to its creator.
    waits: bool,
    /// Somebody has tried to start it. There is one try.
    tried: bool,
}

/// What came of a try to start a child ([`ReadyChild::try_start`]).
#[must_use = "a child that was refused still waits, and is given up where this is dropped"]
pub(crate) enum Tried {
    /// It is started, and nobody has it to give up any more.
    Started(ObjectRef<Process>),
    /// It isn't started, for this reason. It is its caller's again and still waits, so that its caller ends it.
    /// It can't be tried again.
    Refused(ReadyChild, Error),
}

/// A place for one ready child, open. For the kernel, when it starts a program that is to fill it.
///
/// # Errors
///
/// `NO_MEMORY` without the memory for it.
pub(crate) fn open_place() -> Result<ObjectRef<Place<ReadyChild>>, Error> {
    ObjectRef::try_new(Place::new()).map_err(|_| Error::NoMemory)
}

/// The end of the kernel's wait for the program that `place` was made for: the child that it has made ready,
/// or none. The program's right to launch ends here, if a child hasn't ended it before.
pub(crate) fn wait_over(place: &Place<ReadyChild>) -> Option<ReadyChild> {
    without_interrupts(|| place.take())
}

/// Puts `ready` into `place`, the last step of a start in the form `Ready`. On `ACCESS_DENIED` the place
/// is not open any more, nothing has changed, and the child is still the start's to undo.
pub(super) fn fill(place: &Place<ReadyChild>, ready: ReadyChild) -> Result<(), Error> {
    let refused = without_interrupts(|| place.fill(ready, |ready| &*ready.child).err());
    let Some(mut refused) = refused else {
        return Ok(());
    };
    // It isn't given up: it is its creator's again as soon as the start is undone.
    refused.waits = false;
    Err(Error::AccessDenied)
}

impl ReadyChild {
    /// `child`, whose space a start has closed and whose table has its handles, with all that starting its
    /// thread `first_thread` at `entry` with the stack pointer `stack` needs. Its record's page is mapped
    /// at `record`, and is `frame`. `lists` names the handles that it has.
    pub(super) fn new(
        child: ObjectRef<Process>,
        first_thread: ObjectRef<ThreadObject>,
        (entry, stack): (u64, u64),
        (record, frame): (u64, UserFrame),
        lists: Lists,
    ) -> Self {
        Self {
            child,
            first_thread,
            entry,
            stack,
            record,
            frame,
            lists,
            waits: true,
            tried: false,
        }
    }

    /// The child, for the kernel to compare what it is before it starts it.
    pub(crate) const fn process(&self) -> &ObjectRef<Process> {
        &self.child
    }

    /// Its first thread, which has not been started.
    pub(crate) const fn first_thread(&self) -> &ObjectRef<ThreadObject> {
        &self.first_thread
    }

    /// The handles that it has so far, each with its role, in the order that its record will have.
    pub(crate) fn handles(&self) -> &[(Handle, u32)] {
        self.lists.handles()
    }

    /// Where its first thread starts, that thread's stack pointer, and where its record will be.
    pub(crate) const fn places(&self) -> [u64; 3] {
        [self.entry, self.stack, self.record]
    }

    /// Starts the child on processor `cpu`: `display` and `keyboard` lend it those, if it is to have them,
    /// then its record is written from its own table as it is then, and then its first thread is queued.
    ///
    /// # Errors
    ///
    /// A loan's own error; `WRONG_TYPE` for a loan that isn't one; `LIMIT` if the processor's queue has no
    /// room; `NO_MEMORY`. After any of them the child has been given up.
    pub(crate) fn start(
        self,
        cpu: CpuIndex,
        display: Option<&LendDisplay<'_>>,
        keyboard: Option<&LendDisplay<'_>>,
    ) -> Result<ObjectRef<Process>, Error> {
        match self.try_start(cpu, display, keyboard, |_, _| Ok(())) {
            Tried::Started(child) => Ok(child),
            Tried::Refused(child, why) => {
                child.give_up();
                Err(why)
            }
        }
    }

    /// As [`start`](Self::start), but a child that isn't started goes back to the caller, which ends it.
    ///
    /// It takes the child, so nothing is left of one that was started: nobody can give a running program up with
    /// it, or hold on to that program without knowing it.
    ///
    /// `look` is asked once the loans are made and before the record is written, with the child and each handle
    /// that its record will name, the loans' among them. A handle that the child's table has and this list hasn't
    /// is for the look to find, so it asks the table as well. If it says no, nothing is started (ADR-0021 Amendment
    /// 2, P4).
    ///
    /// The reasons for [`Tried::Refused`] are those of [`start`](Self::start), what `look` says, and
    /// `INVALID_ARGS` for a second try. There is one try: after a failure the child may have been lent something,
    /// and what the start has for its record is gone. So [`handles`](Self::handles) is empty after a try, and
    /// nobody compares the child then.
    pub(crate) fn try_start(
        mut self,
        cpu: CpuIndex,
        display: Option<&LendDisplay<'_>>,
        keyboard: Option<&LendDisplay<'_>>,
        look: impl FnOnce(&ObjectRef<Process>, &[(Handle, u32)]) -> Result<(), Error>,
    ) -> Tried {
        if mem::replace(&mut self.tried, true) {
            return Tried::Refused(self, Error::InvalidArgs);
        }
        if let Err(why) = self.run(cpu, display, keyboard, look) {
            return Tried::Refused(self, why);
        }
        self.waits = false;
        Tried::Started(self.child.clone())
    }

    fn run(
        &mut self,
        cpu: CpuIndex,
        display: Option<&LendDisplay<'_>>,
        keyboard: Option<&LendDisplay<'_>>,
        look: impl FnOnce(&ObjectRef<Process>, &[(Handle, u32)]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        // Gone before the thread can run (the module's text on money).
        {
            let mut lists = mem::take(&mut self.lists);
            lend_to(&self.child, display, keyboard, lists.granted())?;
            look(&self.child, lists.handles())?;
            lists.write(&self.child, self.frame)?;
        }
        if !stage::start_ready(&*self.child) {
            // Nobody else can take the space of a child that is ready.
            return Err(Error::InvalidArgs);
        }
        Process::start_thread_as(
            &self.child,
            cpu,
            self.entry,
            self.stack,
            self.record,
            self.first_thread.clone(),
            Placement::Movable,
        )
        .map(drop)
        .map_err(no_thread)
    }

    /// Ends the child before it has begun ([`Process::give_up`]).
    ///
    /// It is the net's own act, by name: one place decides whether the child still waits, and so whether there is
    /// anything to give up.
    pub(crate) fn give_up(self) {
        drop(self);
    }
}

impl Drop for ReadyChild {
    fn drop(&mut self) {
        if self.waits {
            self.child.give_up();
        }
    }
}
