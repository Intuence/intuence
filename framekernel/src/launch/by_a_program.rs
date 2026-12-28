//! A process that a program makes and starts: `process_create` and `process_start` (ADR-0005 K1 to K4;
//! TASKS item 246). What the two calls accept is in [`crate::start_request`], who may change the child's
//! address space is `intuence_sync::stage`'s, and what the kernel's own launches do alike is the parent
//! module's.
//!
//! [`create`] makes a child that has `system.core` and nothing else. Its creator's purse has paid for all
//! that its limits let it hold and for what the kernel maps into it, its start record's page among that.
//! Its creator then maps the image and the stack into it, with the memory calls.
//!
//! [`start`] takes the child's address space from its creator, gives the child its handles, and starts its
//! first thread or makes it ready. **All of it or none:** after a failed start all is as before, but for what
//! the next one uses again: room in the child's table, the record's place, its page tables. The order:
//!
//! 1. What can be refused without a change is asked first: the request, the handles, the memory for the
//!    start's own lists. Then the space is closed, so nothing of another process can change it any more, and
//!    the kernel compares the objects mapped there with all that can still reach them (K4 (6)).
//! 2. Then come the steps that can be undone ([`Attempt`]): room in the child's table, the record's page,
//!    the handles, the record. Whatever one of them refuses undoes those before it, in full, and only then
//!    is the space the creator's again.
//! 3. The last step can still be refused, and that is undone the same way. It is one of two, as the
//!    caller's right to launch has it (K1): the first thread is queued, or the child goes into the kernel's
//!    place, whole and at rest ([`ready_child`]). There its record isn't written yet, since the kernel adds
//!    to it.
//! 4. After it, only steps that can't fail are left: the caller loses the handles that it gave, and its
//!    handle to the child keeps `wait` alone.
//!
//! **The handles given are set aside meanwhile** ([`HandleTable::set_aside`]): the caller's other threads
//! get `bad_handle` for them. No waiter is woken and no binding made through one is cancelled before the
//! start has succeeded, since neither could be taken back.
//!
//! **Locks:** the two tables are never held at once, and nothing is mapped, dropped or queued under
//! either. So the objects in this file stand in an `Option` that the table fills or empties, and are
//! dropped when no lock is held and interrupts are on.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::slice;

use intuence_abi::start::{self, Entry, role};
use intuence_abi::{Error, Handle, ObjectType, rights};
use intuence_frame::objref::ObjectRef;
use intuence_frame::random;
use intuence_frame::sync::stage::{self, Place};
use intuence_frame::userspace::UserFrame;

use super::ready_child::{self, ReadyChild};
use super::{map_refused, place_core, read_entries, write_record};
use crate::core_image;
use crate::cpu::{self, without_interrupts, without_interrupts_here};
use crate::handles::{HandleTable, Need};
use crate::ipc::{Gone, Object};
use crate::mapping;
use crate::memory_object::{self, process_of};
use crate::paging::PAGE;
use crate::port::Owner;
use crate::process::{Launches, Limits, Placement, Process, RecordPage, ThreadObject};
use crate::quota::{Element, footprint};
use crate::start_request::{
    self, Form, MOST_GIVEN, no_thread, not_closed, paid_ahead, record_place,
};

/// `process_create`: makes a child of `creator` that acts for the same principal (C1), under `limits`, puts
/// `system.core` into it at a random place, and gives `creator` a handle to it with
/// [`rights::CHILD_PROCESS`]. `tell` is told the handle and where `system.core` starts, for the caller to
/// write them where it was asked to. If it fails, the handle is closed and its error is the call's.
///
/// On any failure nothing of the child is left and its money is back, unless another thread starts it.
///
/// # Errors
///
/// - `LIMIT` if the creator can't pay for the child, or its handle table is full.
/// - `NO_MEMORY` without the memory for it.
/// - `NOT_SUPPORTED` without a random number for `system.core`'s place.
pub(crate) fn create(
    creator: &Process,
    limits: Limits,
    tell: &dyn Fn(Handle, u64) -> Result<(), Error>,
) -> Result<(), Error> {
    let pages = core_image::image().span / PAGE;
    let mut child = Process::created_by(creator, limits, paid_ahead(pages))?;
    let core = place_core(&mut child, pages)?;
    let child = ObjectRef::try_new(child).map_err(|_| Error::NoMemory)?;
    let handle = creator.grant(Object::Process(child), rights::CHILD_PROCESS)?;
    tell(handle, core).inspect_err(|_| {
        let _ = crate::ipc::handle_close(creator, handle, Need::NOTHING);
    })
}

/// What a program asks of a start, copied out of its memory once.
pub(crate) struct Asked<'a> {
    /// The child, by the caller's handle.
    pub(crate) process: Handle,
    /// What the interface asks of that handle.
    pub(crate) process_need: Need,
    /// The first thread's registers.
    pub(crate) entry: u64,
    pub(crate) stack: u64,
    pub(crate) thread_pointer: u64,
    /// The handles the child gets.
    pub(crate) handles: &'a [Handle],
    /// The rights that the interface asks of each of them.
    pub(crate) handles_need: Need,
    /// What each of them is for, in the same order.
    pub(crate) roles: &'a [u32],
}

/// `process_start`: starts the child that `asked` names, for `caller`, or makes it ready, as the caller's
/// right to launch has it.
///
/// # Errors
///
/// In this order, and after any of them all is as before, but for what the head of this file names:
///
/// - `INVALID_ARGS` or `NOT_SUPPORTED` for what [`start_request::roles`] and
///   [`start_request::registers`] refuse.
/// - A handle's own error: first the child's, then those of the handles given, each of which has to be a
///   channel.
/// - `INVALID_ARGS` for a child that is being started, has started or has ended, `SHOULD_WAIT` while one of
///   its mappings is being changed, and `INVALID_ARGS` for an object mapped in it that something else can
///   still reach.
/// - `LIMIT` if the child's table, its page tables or the processor's queue have no room, or no free place
///   was found for the record. `NOT_SUPPORTED` without a random number for it.
///
/// `NO_MEMORY` can come at any step that needs some. `ACCESS_DENIED` without the right to launch comes
/// before all of them: the decoder asks for it, and this function again. It comes last of all if the right
/// has ended meanwhile: another thread of the caller has filled the place, or the kernel has stopped
/// waiting.
pub(crate) fn start(caller: &Process, asked: &Asked<'_>) -> Result<(), Error> {
    let launches = caller.launches().ok_or(Error::AccessDenied)?;
    let form = launches.form();
    start_request::roles(asked.handles.len(), asked.roles)?;
    start_request::registers(asked.entry, asked.stack, asked.thread_pointer)?;
    let child = process_of(caller, asked.process, asked.process_need)?;
    // Both roles that a program can give are a channel's ([`start_request::roles`]).
    let need = Need {
        rights: asked.handles_need.rights,
        object: ObjectType::Channel as u32,
    };
    without_interrupts(|| caller.handles.lock().check_all(asked.handles, need))?;

    let thread = ObjectRef::try_new(ThreadObject::new()).map_err(|_| Error::NoMemory)?;
    let mut lists = Lists::with_room(form, asked.handles.len())?;
    let mut attempt = Attempt {
        caller,
        child: &child,
        moved: room(asked.handles.len())?,
        itself: None,
        first_thread: None,
        page: None,
    };

    stage::close(&*child, || {
        mapping::compare(&*child, ObjectRef::same, memory_object::alone)
    })
    .map_err(not_closed)?;
    let (record, frame) = match attempt.prepare(form, asked, need, &thread, &mut lists) {
        Ok(page) => page,
        Err(refused) => {
            stage::open(&*child, || attempt.undo());
            return Err(refused);
        }
    };
    match launches {
        Launches::Start => attempt.run(asked, record, thread)?,
        Launches::Ready(place) => {
            let registers = (asked.entry, asked.stack);
            let ready = ReadyChild::new(child.clone(), thread, registers, (record, frame), lists);
            attempt.rest_in(place, ready)?;
        }
    }
    attempt.done(asked.process);
    Ok(())
}

/// An empty list with room for `count`, which therefore grows no more.
fn room<T>(count: usize) -> Result<Vec<T>, Error> {
    let mut list = Vec::new();
    list.try_reserve_exact(count).map_err(|_| Error::NoMemory)?;
    Ok(list)
}

/// What a start makes the child's record from.
#[derive(Default)]
pub(super) struct Lists {
    /// Each of the child's handles, with its role.
    granted: Vec<(Handle, u32)>,
    /// The record's entry for each of them.
    entries: Vec<Entry>,
    /// Room for the record's bytes: as many as it can have, all zero.
    bytes: Vec<u8>,
}

impl Lists {
    /// Room for all that a start in the form `form` writes when `given` handles are given.
    fn with_room(form: Form, given: usize) -> Result<Self, Error> {
        let handles = form.handles(given);
        let size = start::size_of(handles, &[], &[]).map_err(|_| Error::Limit)?;
        let mut bytes = room(size)?;
        bytes.resize(size, 0);
        Ok(Self {
            granted: room(handles)?,
            entries: room(handles)?,
            bytes,
        })
    }

    /// The handles that the child has so far, for the loans that are still to come: there is room for as
    /// many as the form allows for.
    pub(super) const fn granted(&mut self) -> &mut Vec<(Handle, u32)> {
        &mut self.granted
    }

    /// The same, for whoever only looks at them.
    pub(super) fn handles(&self) -> &[(Handle, u32)] {
        &self.granted
    }

    /// Writes the record into `frame`, the page that `child` has for it, with an entry for each handle that
    /// it has been granted, as its own table has it now. The rest of the page stays zero.
    pub(super) fn write(&mut self, child: &Process, frame: UserFrame) -> Result<(), Error> {
        read_entries(child, &self.granted, &mut self.entries)?;
        // Not every loan that there was room for has to be made.
        let size = start::size_of(self.entries.len(), &[], &[]).map_err(|_| Error::Limit)?;
        self.bytes.truncate(size);
        let frames = slice::from_ref(&frame);
        write_record(child, frames, &self.entries, &[], &[], &mut self.bytes)
    }
}

/// A handle that the start moves from its caller into the child. The handle and its object stay a pair from
/// the moment it is set aside, so that no object can go back into another handle's slot, which has other
/// rights.
struct Moved {
    /// Its value in the caller's table.
    handle: Handle,
    /// Its object, while neither table has it.
    object: Option<Object>,
    /// Its rights, which the child gets as they are.
    rights: u32,
    /// What it is for.
    role: u32,
    /// Its value in the child's table, once it is there.
    in_child: Option<Handle>,
    /// What follows it out of the caller's table if the start succeeds. Made while the object is here,
    /// since by then it is the child's.
    gone: Gone,
}

/// Puts the object in `place` into `table`. A refused one stays in its place: nothing may be dropped here,
/// under the table's lock.
fn put(
    table: &mut HandleTable<Object>,
    place: &mut Option<Object>,
    rights: u32,
) -> Result<Handle, Error> {
    let object = place.take().ok_or(Error::BadHandle)?;
    table.insert(object, rights).map_err(|(refused, object)| {
        *place = Some(object);
        refused
    })
}

/// Takes `handle`'s object out of `table`, if there is one.
fn take(table: &mut HandleTable<Object>, handle: Option<Handle>) -> Option<Object> {
    let (object, _) = table.remove(handle?, Need::NOTHING).ok()?;
    Some(object)
}

/// A start whose child is closed: what it has done to the child and to its caller so far. It ends in
/// [`undo`](Self::undo) or in [`done`](Self::done).
struct Attempt<'a> {
    caller: &'a Process,
    child: &'a ObjectRef<Process>,
    /// The handles given, in their order, from the moment they are set aside.
    moved: Vec<Moved>,
    /// The child's handle to itself.
    itself: Option<Handle>,
    /// The child's handle to its first thread.
    first_thread: Option<Handle>,
    /// The record's page.
    page: Option<RecordPage>,
}

impl Attempt<'_> {
    /// All that can be undone before the last step: room in the child's table, the record's page, the
    /// handles, and the record, if the child runs at once. Returns where the record is, and its frame.
    fn prepare(
        &mut self,
        form: Form,
        asked: &Asked<'_>,
        need: Need,
        thread: &ObjectRef<ThreadObject>,
        lists: &mut Lists,
    ) -> Result<(u64, UserFrame), Error> {
        let handles = form.handles(asked.handles.len());
        without_interrupts(|| self.child.handles.lock().reserve(handles))?;
        let record = self.map_record()?;
        self.set_aside(asked, need)?;
        self.fill(thread, &mut lists.granted)?;
        let frame = self.page.as_ref().ok_or(Error::NoMemory)?.frame;
        match form {
            Form::Start => lists.write(self.child, frame)?,
            // The kernel writes it when it starts the child, once it has made the loans.
            Form::Ready => {}
        }
        Ok((record, frame))
    }

    /// The last step in the form `Start`: the child's space becomes its own, and its first thread is
    /// queued. A thread that the scheduler refuses undoes the start.
    fn run(
        &mut self,
        asked: &Asked<'_>,
        record: u64,
        thread: ObjectRef<ThreadObject>,
    ) -> Result<(), Error> {
        let child = self.child;
        let Some(own) = stage::hand_over(&**child) else {
            // Nobody else can take the space from the start that closed it.
            self.undo();
            return Err(Error::InvalidArgs);
        };
        // The caller may be on another processor by the time this is used. Any would do: the thread may
        // run anywhere.
        let here = without_interrupts_here(|here| cpu::this_cpu(here).index());
        let queued = Process::start_thread_as(
            child,
            here,
            asked.entry,
            asked.stack,
            record,
            thread,
            Placement::Movable,
        );
        if let Err(refused) = queued {
            own.back(|| self.undo());
            return Err(no_thread(refused));
        }
        own.runs();
        Ok(())
    }

    /// The last step in the form `Ready`: the child goes into the kernel's `place`, at rest. A place that
    /// isn't open any more undoes the start.
    fn rest_in(&mut self, place: &Place<ReadyChild>, ready: ReadyChild) -> Result<(), Error> {
        ready_child::fill(place, ready).inspect_err(|_| {
            let child = self.child;
            stage::open(&**child, || self.undo());
        })
    }

    /// Maps the record's page: where the last start of this child that failed had it, or else at a random
    /// place, which is kept for the next one.
    fn map_record(&mut self) -> Result<u64, Error> {
        // The child is closed, so no other start uses its kept place meanwhile.
        let mut kept = without_interrupts(|| *self.child.record_at.lock());
        let record = record_place(
            &mut kept,
            || random::next_u64().ok(),
            |at| {
                self.page = self.child.map_record_page(at).map_err(map_refused)?;
                Ok(self.page.is_some())
            },
        );
        without_interrupts(|| *self.child.record_at.lock() = kept);
        record
    }

    /// Sets the handles given aside in the caller's table, all in one hold, and pairs each with its object.
    fn set_aside(&mut self, asked: &Asked<'_>, need: Need) -> Result<(), Error> {
        let objects =
            without_interrupts(|| self.caller.handles.lock().set_aside(asked.handles, need))?;
        let given = asked.handles.iter().zip(asked.roles).zip(objects);
        for ((&handle, &role), (object, rights)) in given {
            let owner = Owner {
                process: self.caller.id(),
                handle,
            };
            self.moved.push(Moved {
                handle,
                gone: Gone::of(&object, owner),
                object: Some(object),
                rights,
                role,
                in_child: None,
            });
        }
        Ok(())
    }

    /// Gives the child its handles, all in one hold: to itself, to its first thread, and those given.
    fn fill(
        &mut self,
        thread: &ObjectRef<ThreadObject>,
        granted: &mut Vec<(Handle, u32)>,
    ) -> Result<(), Error> {
        let mut itself = Some(Object::Process(self.child.clone()));
        let mut first_thread = Some(Object::Thread(thread.clone()));
        without_interrupts(|| {
            let mut table = self.child.handles.lock();
            let handle = put(&mut table, &mut itself, rights::PROCESS)?;
            self.itself = Some(handle);
            granted.push((handle, role::SELF_PROCESS));
            let handle = put(&mut table, &mut first_thread, rights::THREAD)?;
            self.first_thread = Some(handle);
            granted.push((handle, role::SELF_THREAD));
            for moved in &mut self.moved {
                let handle = put(&mut table, &mut moved.object, moved.rights)?;
                moved.in_child = Some(handle);
                granted.push((handle, moved.role));
            }
            Ok(())
        })
    }

    /// Undoes everything, for a start that failed: the child's table is empty again, each handle given
    /// names its own object by its old value, and the record's page is gone. While the space is still
    /// closed, and with no lock held.
    ///
    /// An object whose handle has no slot kept for it any more stays in its place, and is dropped with this
    /// value. That can't happen while a thread of the caller is in the call: only the end of its process
    /// empties a slot that is set aside.
    fn undo(&mut self) {
        let _own = without_interrupts(|| {
            let mut table = self.child.handles.lock();
            for moved in &mut self.moved {
                if let Some(object) = take(&mut table, moved.in_child.take()) {
                    moved.object = Some(object);
                }
            }
            [
                take(&mut table, self.itself.take()),
                take(&mut table, self.first_thread.take()),
            ]
        });
        without_interrupts(|| {
            let mut table = self.caller.handles.lock();
            for moved in &mut self.moved {
                if let Some(object) = moved.object.take() {
                    moved.object = table.put_back(moved.handle, object).err();
                }
            }
        });
        if let Some(page) = self.page.take() {
            self.child.unmap_record_page(page);
        }
    }

    /// The child's thread is queued, or the child is ready, and may even have been started or given up by
    /// now: nothing here touches it. What was set aside leaves the caller's table for good, and the caller's
    /// handle to the child, `process`, keeps `wait` alone (K4 (5)). Then what follows a handle that is gone:
    /// its waiters wake, and the bindings made through it are cancelled (F16).
    fn done(self, process: Handle) {
        without_interrupts(|| {
            let mut table = self.caller.handles.lock();
            for moved in &self.moved {
                table.remove_aside(moved.handle);
            }
            // The one refusal is that another thread of the caller has closed it, and then it has no right.
            let _ = table.take_rights(process, Need::NOTHING, rights::WRITE | rights::MANAGE);
        });
        for moved in self.moved {
            moved.gone.finish();
        }
    }
}

/// The most that one of the two calls makes the kernel hold at once and no quota charges: the lists of a
/// start that gives as many handles as it may. The child's `threads` have paid for one thread's object. If
/// several threads of a creator start one child, each holds one for a moment: that isn't counted, and no
/// call starts a second thread yet. `process_create` pays before it makes anything. A child made ready needs
/// the most: the lists have room for its loans, and it keeps the last three until its start ([`ready_child`]).
const fn temporaries() -> Option<u64> {
    const HANDLES: usize = Form::Ready.handles(MOST_GIVEN);
    const RECORD: usize = start::HEADER + HANDLES * start::ENTRY;
    const fn element<T>() -> Element {
        Element {
            size: size_of::<T>(),
            align: align_of::<T>(),
        }
    }
    let lists = [
        (MOST_GIVEN, element::<Moved>()),
        // What `HandleTable::set_aside` hands out.
        (MOST_GIVEN, element::<(Object, u32)>()),
        (HANDLES, element::<(Handle, u32)>()),
        (HANDLES, element::<Entry>()),
        (RECORD, element::<u8>()),
    ];
    let mut sum = 0u64;
    let mut i = 0;
    while i < lists.len() {
        let (count, element) = lists[i];
        let Some(list) = footprint(count * element.size, element.align) else {
            return None;
        };
        sum += list;
        i += 1;
    }
    Some(sum)
}

// So the part of every thread's figure that pays for one call pays for these two as well.
const _: () = assert!(
    match (temporaries(), crate::ipc::call_temporaries()) {
        (Some(start), Some(paid)) => start <= paid,
        _ => false,
    },
    "a start's lists fit in what each thread has paid for a call"
);
