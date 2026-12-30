//! Memory objects and their mappings (ADR-0005 P3, P7 and P11 as C6, C7 and C8 decide; ADR-0011
//! N14 step 3, task S3-5b). The rules are [`crate::mapping`]'s, tested on the host; this module
//! applies them to the framework's address spaces (`intuence_frame::userspace`).
//!
//! - **An object** is its frames, zeroed and committed when it is made, and the charge they cost
//!   its creator's account. A mapping holds its object and each mapped page its frame
//!   (`SharedFrame`), so frames go with their last mapping and handle, and the charge with the
//!   object: mapping an object and closing its handle does not escape the quota.
//! - **Every call names the process whose space changes** and needs `write` on that handle, the
//!   caller's own included (C6). The address space's operations run with no lock of this module
//!   held, since they may wait for a shootdown (`UserSpace::unmap`): a mapping is reserved, busy,
//!   in the process's records first, and changed while it is busy.
//! - **Once a process has started, only it changes its own space** (ADR-0005 K4 (5)). A change asked
//!   for by another process is `access_denied` then, whatever its handle allows. The records say so,
//!   under their lock, before they say anything of what is mapped ([`crate::mapping`]). It is the
//!   calling process that counts and not the handle: a process changes its own space through any
//!   handle to itself.
//! - **An object that a processor may still reach** after an unmap that it did not answer is marked,
//!   for good (K4 (6)): its frames could be written through a mapping that no record holds any more.
//! - **A map's pages are entered all or none**, in one call to the address space, which refuses
//!   a run over any page it maps (`UserSpace::map_shared_run`). A refused map leaves no entry
//!   that was ever present, so it needs no shootdown and costs its caller's budget nothing.
//! - **Unmap and protect are priced before they run** against the caller's budget, and refused
//!   with `should_wait`, changing nothing, if it cannot pay (T15, T16); what each cost
//!   (`Change`) is charged afterwards. A mapping another call is making or changing at that
//!   moment is `should_wait` too, before anything is priced (the note on D5).
//! - **A map tells its caller the address before the mapping can be used by any other call.**
//!   If that fails, the mapping is taken back whatever the budget holds, and its cost charged
//!   afterwards: a mapping nobody was told of does not stay.
//! - **A sealed object is an image the boot loader verified** (K5): its pages as they lie, with no
//!   frames of its own and no charge. A map of it enters no page: each is compared with its hash at
//!   its first touch ([`crate::sealed`]). It is never writable, and executable only where the Code
//!   Integrity Table lists it, which is asked at every map (K6; [`Kind::Sealed`]).
//! - **The display is one more kind of object** (ADR-0005 Amendment 12; [`crate::display`]): the
//!   device's own memory, with no frames and no charge. It maps into its holder's own space, once
//!   at a time and whole, and the kernel can take it back at any moment.
#![forbid(unsafe_code)]

use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

use intuence_abi::{Error, Handle};
use intuence_frame::display::DisplayMemory;
use intuence_frame::objref::ObjectRef;
use intuence_frame::sealed::SealedImage;
use intuence_frame::userspace::{Change, ChangeError, SharedFrame, UserSpace};

use crate::cpu::without_interrupts;
use crate::display::Loan;
use crate::handles::Need;
use crate::ipc::Object;
use crate::mapping::{self, Allow, Asked, Kind, Place, Refused, Request};
use crate::paging::{Access, MapError};
use crate::process::{Account, Process};

/// A memory object (C7).
pub(crate) struct MemoryObject(Backing);

/// What a memory object stands for.
enum Backing {
    /// Its frames, committed at creation, and their charge.
    Frames {
        frames: Vec<SharedFrame>,
        /// An unmap of it ended without an answer from every processor, so one may still reach its
        /// frames ([`MemoryObject::mark_unconfirmed`]). Never cleared.
        unconfirmed: AtomicBool,
        _charge: Committed,
    },
    /// The display's own memory, as lent once (Amendment 12).
    Display {
        memory: &'static DisplayMemory,
        loan: Loan,
    },
    /// An image the boot loader verified (K5).
    Sealed(&'static SealedImage),
}

/// Bytes of committed memory charged to an account, given back when this is dropped.
struct Committed {
    account: ObjectRef<Account>,
    bytes: usize,
}

impl Drop for Committed {
    fn drop(&mut self) {
        self.account.refund_committed(self.bytes);
    }
}

impl MemoryObject {
    /// An object of `length` bytes, its frames zeroed and committed now and charged to
    /// `account` (C7). `InvalidArgs` unless `length` is a non-zero multiple of a page, `Limit`
    /// past the account's quota, `NoMemory` without frames; on any failure the charge goes back.
    pub(crate) fn create(account: &ObjectRef<Account>, length: u64) -> Result<Self, Error> {
        let pages = mapping::whole_pages(length)?;
        if pages == 0 {
            return Err(Error::InvalidArgs);
        }
        let bytes = usize::try_from(length).map_err(|_| Error::Limit)?;
        account.charge_committed(bytes)?;
        let charge = Committed {
            account: account.clone(),
            bytes,
        };
        let count = usize::try_from(pages).map_err(|_| Error::Limit)?;
        let mut frames = Vec::new();
        frames
            .try_reserve_exact(count)
            .map_err(|_| Error::NoMemory)?;
        for _ in 0..count {
            frames.push(SharedFrame::new().ok_or(Error::NoMemory)?);
        }
        Ok(Self(Backing::Frames {
            frames,
            unconfirmed: AtomicBool::new(false),
            _charge: charge,
        }))
    }

    /// Marks it, for good, once a mapping of it is gone and a processor has not confirmed that: that
    /// processor may still write its frames, and no record or handle says so. A process with a marked
    /// object mapped is not started (ADR-0005 K4 (6)).
    ///
    /// The caller marks it while it still holds its own reference, and gives that up afterwards. So
    /// whoever finds that all references are its own (`ObjectRef::are_all`, which reads the count with
    /// Acquire) **and reads the mark after that** sees every mark made before. That is why this needs no
    /// ordering of its own.
    ///
    /// Of a sealed image there is nothing to mark, since nobody writes it, nor of the display, with
    /// which no process starts.
    fn mark_unconfirmed(&self) {
        if let Backing::Frames { unconfirmed, .. } = &self.0 {
            unconfirmed.store(true, Ordering::Relaxed);
        }
    }

    /// The display, as `loan` lends it: nothing is allocated, zeroed or charged for it
    /// (Amendment 12). [`crate::display`]'s alone.
    pub(crate) const fn display(memory: &'static DisplayMemory, loan: Loan) -> Self {
        Self(Backing::Display { memory, loan })
    }

    /// `image`, which nothing writes: nothing is allocated, zeroed or charged for it (K5). No call
    /// makes one. A launch does, for the service that is to start that image (`launch::Given`), and so does
    /// a boot proof; the gate on listed names holds that.
    pub(crate) const fn of_sealed_image(image: &'static SealedImage) -> Self {
        Self(Backing::Sealed(image))
    }

    /// Its size in pages.
    pub(crate) fn pages(&self) -> u64 {
        match &self.0 {
            Backing::Frames { frames, .. } => frames.len() as u64,
            Backing::Display { memory, .. } => memory.pages(),
            Backing::Sealed(image) => u64::from(image.pages()),
        }
    }

    /// What kind of memory it stands for. Of an image it says what the Code Integrity Table says of
    /// it now, so each call asks the table.
    pub(crate) fn kind(&self) -> Kind {
        match self.0 {
            Backing::Frames { .. } => Kind::Frames,
            Backing::Display { .. } => Kind::Display,
            Backing::Sealed(image) => Kind::Sealed {
                executable: crate::cit::table().and_then(|table| table.executable(image.root())),
            },
        }
    }

    /// The loan of the display it stands for, if it does.
    pub(crate) const fn loan(&self) -> Option<Loan> {
        match self.0 {
            Backing::Frames { .. } | Backing::Sealed(_) => None,
            Backing::Display { loan, .. } => Some(loan),
        }
    }

    /// The display, if it stands for that.
    pub(crate) const fn display_memory(&self) -> Option<&'static DisplayMemory> {
        match self.0 {
            Backing::Frames { .. } | Backing::Sealed(_) => None,
            Backing::Display { memory, .. } => Some(memory),
        }
    }

    /// The verified image, if it stands for one.
    pub(crate) const fn sealed_image(&self) -> Option<&'static SealedImage> {
        match self.0 {
            Backing::Frames { .. } | Backing::Display { .. } => None,
            Backing::Sealed(image) => Some(image),
        }
    }

    /// Maps the pages `asked` names into `space` from `base`, all or none. `mapping::check` made
    /// `asked` from a program's offset and length, and kept its pages inside the object on a
    /// wrongly guessed path too (ADR-0017 Z9). `None` if the object has no such pages.
    fn enter(
        &self,
        space: &UserSpace,
        base: u64,
        asked: &Asked,
    ) -> Option<Result<(), ChangeError>> {
        match &self.0 {
            Backing::Frames { frames, .. } => {
                let run = frames.get(mapping::frames(asked)?)?;
                Some(space.map_shared_run(base, run, access(asked.allow)))
            }
            // `check` gives the whole of it, read and write, or nothing (`Kind::Display`).
            Backing::Display { memory, loan } => {
                Some(space.map_display(base, memory, || loan.is_open()))
            }
            Backing::Sealed(image) => {
                let first = u32::try_from(asked.first).ok()?;
                let pages = u32::try_from(asked.pages).ok()?;
                let execute = asked.allow == Allow::ReadExecute;
                Some(space.map_sealed(base, image, first, pages, execute))
            }
        }
    }
}

/// The process `handle` names in `caller`'s table, with what `need` asks of it.
pub(crate) fn process_of(
    caller: &Process,
    handle: Handle,
    need: Need,
) -> Result<ObjectRef<Process>, Error> {
    without_interrupts(|| match caller.handles.lock().get(handle, need)? {
        (Object::Process(process), _) => Ok(process.clone()),
        _ => Err(Error::WrongType),
    })
}

/// The memory object `handle` names in `caller`'s table, with what `need` asks of it, and the
/// rights the handle has.
pub(crate) fn object_of(
    caller: &Process,
    handle: Handle,
    need: Need,
) -> Result<(ObjectRef<MemoryObject>, u32), Error> {
    without_interrupts(|| match caller.handles.lock().get(handle, need)? {
        (Object::Memory(object), rights) => Ok((object.clone(), rights)),
        _ => Err(Error::WrongType),
    })
}

/// Whether a process may start with `object` in `known` of its mappings, and nothing else that names it:
/// what [`mapping::compare`] asks about each of them (ADR-0005 K4 (6)). `INVALID_ARGS` if something
/// else can still reach memory that it could write.
///
/// The count is read before the mark ([`ObjectRef::are_all_unmarked`]), so a mark made by whoever gave a
/// reference up just before is seen ([`MemoryObject::mark_unconfirmed`]).
pub(crate) fn alone(object: &ObjectRef<MemoryObject>, known: usize) -> Result<(), Error> {
    let held_alone = || match &object.0 {
        Backing::Frames { unconfirmed, .. } => {
            ObjectRef::are_all_unmarked(object, known, unconfirmed)
        }
        // Not asked: the kinds answer for these two by themselves.
        Backing::Display { .. } | Backing::Sealed(_) => false,
    };
    if object.kind().may_start(held_alone) {
        Ok(())
    } else {
        Err(Error::InvalidArgs)
    }
}

/// The access a mapping that allows `allow` has in the page tables.
const fn access(allow: Allow) -> Access {
    match allow {
        Allow::Read => Access::Read,
        Allow::ReadWrite => Access::ReadWrite,
        Allow::ReadExecute => Access::ReadExecute,
    }
}

/// Why the address space refused a run, in the rules' words ([`Refused::status`] has the status
/// of each).
const fn refused(e: ChangeError) -> Refused {
    match e {
        ChangeError::Map(MapError::AlreadyMapped(_)) => Refused::Mapped,
        ChangeError::Limit => Refused::Tables,
        ChangeError::Map(MapError::OutOfMemory) => Refused::Memory,
        ChangeError::Withheld => Refused::Withheld,
        // Not reached: the run's addresses were checked (`mapping::check`), and no frame of an object is
        // both mapped executable and writable. Entering a run can wait for processors, if a flush of the
        // space is owed (`UserSpace::map_display`), but one that does not answer fails no map.
        _ => Refused::Other,
    }
}

/// Whether `caller` changes its own space, `target` being itself (K4 (5)).
fn is_its_own(caller: &Process, target: &Process) -> bool {
    caller.id() == target.id()
}

/// `memory_map`: maps what `request` asks of `object`, held with the rights `held`, into
/// `target`'s address space, and returns where (C7, C8).
///
/// `report` tells the caller the address while the mapping is still reserved: until its caller
/// knows of it, no other call can change it or put another mapping in its place. If the report
/// fails the mapping goes again ([`withdraw`]), charged to `caller`, and the map fails with the
/// report's error. The report is a `dyn`, so the kernel holds this path once, whoever calls it.
///
/// The display maps into the caller's own space alone, whatever the handle to another process
/// allows (ADR-0021 G1 (c)): `access_denied`. Once `target` has started, so is every request that
/// is right in itself and that `target` doesn't make (ADR-0005 K4 (5)).
pub(crate) fn map(
    caller: &Process,
    target: &Process,
    object: &ObjectRef<MemoryObject>,
    held: u32,
    request: &Request,
    report: &dyn Fn(u64) -> Result<(), Error>,
) -> Result<u64, Error> {
    let asked = mapping::check(object.kind(), request, object.pages(), held)?;
    let by_itself = is_its_own(caller, target);
    if !object.kind().maps_into_others() && !by_itself {
        return Err(Error::AccessDenied);
    }
    let space = target.memory().ok_or(Error::InvalidArgs)?;
    let base = put(target, &space, &asked, object, by_itself)?;
    if let Err(e) = report(base) {
        withdraw(caller, target, &space, base, asked.pages);
        return Err(e);
    }
    without_interrupts(|| target.mappings.lock().made(base));
    if let Some(loan) = object.loan()
        && !loan.is_open()
    {
        // Taken back meanwhile, and the taker found this record busy, or will find it gone: it is this
        // call's to remove. The loan closes first, so the pages can still be on their way out of the
        // tables. Nothing can be mapped over one until it is, and whoever takes them out needs no
        // record (`UserSpace::take_display`). The map had succeeded.
        forget(target, loan);
    }
    Ok(base)
}

/// The change of `target`'s mapping at `base` was not made: it stays, and allows `allow`. Unless it is
/// the display's, and the kernel took that back meanwhile: its pages are out of the tables or on their way
/// out, and its record is this call's to remove if the taker found it busy ([`forget`]).
fn unchanged(target: &Process, base: u64, allow: Allow) {
    let loan = without_interrupts(|| {
        let mut mappings = target.mappings.lock();
        mappings.end(base, allow);
        mappings.object(base).and_then(|o| o.loan())
    });
    if let Some(loan) = loan
        && !loan.is_open()
    {
        forget(target, loan);
    }
}

/// Removes the record of the mapping `loan` gave, if there is one. `loan` is closed: its pages have gone
/// from the tables, or the kernel is taking them out. Not if another call is making or changing it: that
/// call then removes it.
pub(crate) fn forget(target: &Process, loan: Loan) {
    let object = without_interrupts(|| {
        let mut mappings = target.mappings.lock();
        match mappings.seize(|o| o.loan() == Some(loan)) {
            Some((base, true)) => mappings.remove(base),
            _ => None,
        }
    });
    drop(object);
}

/// Takes back the mapping reserved at `base` whose address its caller could not be told: a
/// mapping nobody knows of must not stay. Its pages go through a shootdown, since a thread of
/// `target` may already have touched them. The budget is not asked first, since a refusal
/// would leave the mapping; what the change cost is charged to `caller` afterwards, so its
/// next unmap or protect waits that much longer (T15, T16). A caller cannot make this happen
/// for nothing: the page its address goes to has to be unmapped or made read-only between the
/// call's check and its write, and that change is priced.
fn withdraw(caller: &Process, target: &Process, space: &UserSpace, base: u64, pages: u64) {
    let confirmed = match space.unmap(base, pages) {
        Ok(change) => {
            settle(caller, 0, change);
            true
        }
        // As in `unmap`: every page is out of the tables, and the frames a processor may still
        // reach are kept from reuse for good (T3).
        Err(ChangeError::Stalled { .. }) => false,
        // As in `unmap`, not reached in this version, and nothing changed: the record stays,
        // as a mapping its process can unmap; it goes with the process at the latest.
        Err(_) => {
            without_interrupts(|| target.mappings.lock().made(base));
            return;
        }
    };
    gone(target, base, confirmed);
}

/// The mapping of `target`'s at `base` is out of the tables: its record goes, and with it its
/// reference to the object. If not every processor `confirmed` it, the object is marked first
/// ([`MemoryObject::mark_unconfirmed`]).
fn gone(target: &Process, base: u64, confirmed: bool) {
    let object = without_interrupts(|| target.mappings.lock().remove(base));
    if let (Some(object), false) = (&object, confirmed) {
        object.mark_unconfirmed();
    }
    drop(object);
}

/// Puts `asked`'s pages of `object` into `target`'s space, at its fixed address or at a random
/// free place, and returns where. The mapping's record is reserved first and is still busy on
/// return. Its pages are then entered all or none, in one call to the address space
/// (`UserSpace::map_shared_run`).
///
/// The space refuses a run over any page it maps, from its own records. Those hold every user
/// page of the space: the program's own and its start record's (`UserSpace::map_page`), which
/// the mappings' records do not know, as well as every mapping's. So nothing looks at the page
/// tables first, and there is no time between a look and the map for another page to appear
/// in. A refused run was never entered: its record goes, and there is nothing to unmap and no
/// shootdown.
///
/// Whether `target` asks for it `by_itself` is asked again at every place that is tried, since the
/// process can start between two of them.
fn put(
    target: &Process,
    space: &UserSpace,
    asked: &Asked,
    object: &ObjectRef<MemoryObject>,
    by_itself: bool,
) -> Result<u64, Error> {
    // Whether the run went in at `base`: `Ok(false)` if that place is taken.
    let take = |base: u64| -> Result<bool, Error> {
        let reserved = without_interrupts(|| {
            let mut mappings = target.mappings.lock();
            // One mapping of the display at a time, in the same section as the record that counts
            // it (ADR-0021 G1 (c)): it maps into its holder's space only, so these are all.
            if object.loan().is_some() && mappings.any(|o| o.loan() == object.loan()) {
                return Err((Error::Limit, object.clone()));
            }
            mappings.reserve(base, asked.pages, asked.allow, object.clone(), by_itself)
        });
        match reserved {
            Ok(()) => {}
            // Over another mapping, unless the process has ended meanwhile.
            Err((Error::InvalidArgs, _)) => {
                return without_interrupts(|| target.mappings.lock().room(by_itself))
                    .map(|()| false);
            }
            Err((e, _)) => return Err(e),
        }
        let entered = object.enter(space, base, asked);
        if entered == Some(Ok(())) {
            return Ok(true);
        }
        let reserved = without_interrupts(|| target.mappings.lock().remove(base));
        drop(reserved);
        let Some(Err(e)) = entered else {
            // Not reached: `check` kept the pages inside the object.
            return Err(Error::InvalidArgs);
        };
        // Over a page of the program's own or its start record's, the place is taken.
        refused(e).status().map_or(Ok(false), Err)
    };
    match asked.place {
        // Never over a mapping, or any other page of the space (C7).
        Place::At(base) => take(base)?.then_some(base).ok_or(Error::InvalidArgs),
        Place::Anywhere => {
            // An ended process, then one that has started and is not the asker, then the mapping
            // limit, before the placement and its random draws (D5's order; K4 (5)). The draws are
            // the kernel's generator's (ADR-0016): with none, or with randomness withheld, a
            // kernel-chosen place is `not_supported`.
            without_interrupts(|| target.mappings.lock().room(by_itself))?;
            // Eight draws that all land on something mapped are `limit` (the note on D5).
            mapping::place_at_random(
                asked.pages,
                || intuence_frame::random::next_u64().ok(),
                take,
            )
        }
    }
}

/// What a change cost, in the budget's units: its shootdowns and the interrupts they sent.
fn cost(change: Change) -> u64 {
    u64::from(change.shootdowns) + u64::from(change.interrupts)
}

/// Prices a change of `pages` pages of `space` against `caller`'s budget, before it runs:
/// `ShouldWait` if the budget cannot pay now (T15, T16). Returns the price, to settle with
/// [`settle`] once the change has run.
fn pay(caller: &Process, space: &UserSpace, pages: u64) -> Result<u64, Error> {
    let price = mapping::price(pages, space.processors_loaded(), space.change_unconfirmed());
    let now = crate::time::monotonic_nanos();
    let paid = without_interrupts(|| caller.changes.lock().try_spend(now, price));
    paid.then_some(price).ok_or(Error::ShouldWait)
}

/// Charges `caller` what a change cost beyond the price it paid.
fn settle(caller: &Process, paid: u64, change: Change) {
    let beyond = cost(change).saturating_sub(paid);
    if beyond != 0 {
        let now = crate::time::monotonic_nanos();
        without_interrupts(|| caller.changes.lock().charge(now, beyond));
    }
}

/// `memory_unmap`: removes `target`'s whole mapping that is exactly `length` bytes from `base`
/// (C7), charged to `caller`. `AccessDenied` once `target` has started, unless it is `caller` itself
/// (K4 (5)). A mapping another call is making or changing at this moment is `ShouldWait`, before
/// anything is priced: nothing is changed and nothing spent (the note on D5).
pub(crate) fn unmap(
    caller: &Process,
    target: &Process,
    base: u64,
    length: u64,
) -> Result<(), Error> {
    let pages = mapping::whole_pages(length)?;
    let space = target.memory().ok_or(Error::InvalidArgs)?;
    // The address and the length are a program's, and the space walks its page tables by them.
    // `nospec` keeps the run in the user half on a wrongly guessed path too (ADR-0017 Z9). A run
    // it refuses is no mapping's, and the status is the one the records give for that.
    let (base, pages) = mapping::user_run(base, pages).ok_or(Error::InvalidArgs)?;
    let by_itself = is_its_own(caller, target);
    let allow = without_interrupts(|| target.mappings.lock().begin(base, pages, by_itself))?;
    let paid = match pay(caller, &space, pages) {
        Ok(paid) => paid,
        Err(e) => {
            unchanged(target, base, allow);
            return Err(e);
        }
    };
    let result = match space.unmap(base, pages) {
        Ok(change) => {
            settle(caller, paid, change);
            Ok(())
        }
        // A processor did not answer. The change is made all the same: every page of the
        // mapping is out of the tables, and the frames a processor may still reach are kept
        // from reuse for good (T3). The mapping is gone, as `timed_out` says (D5), and its object is
        // marked ([`gone`]). The display, whose memory is no frame of the allocator's, is kept from
        // its next holder when it goes back ([`forget`]).
        Err(ChangeError::Stalled { .. }) => Err(Error::TimedOut),
        Err(e) => {
            // Not reached in this version: the space refuses only a range it cannot have,
            // before anything changes, and a mapping's range was checked when it was made.
            // Nothing changed, so the mapping stays.
            unchanged(target, base, allow);
            return Err(match e {
                ChangeError::Map(MapError::OutOfMemory) => Error::NoMemory,
                _ => Error::InvalidArgs,
            });
        }
    };
    gone(target, base, result.is_ok());
    result
}

/// `memory_protect`: reduces what `target`'s whole mapping that is exactly `length` bytes from
/// `base` allows to `access` bits (C7), charged to `caller`. `AccessDenied` once `target` has
/// started, unless it is `caller` itself (K4 (5)), as in [`unmap`]. A busy mapping is `ShouldWait`, as
/// in [`unmap`], before `access` is compared with what the mapping allows: that is not settled
/// while another call changes it.
pub(crate) fn protect(
    caller: &Process,
    target: &Process,
    base: u64,
    length: u64,
    bits: u32,
) -> Result<(), Error> {
    let new = Allow::from_bits(bits)?;
    let pages = mapping::whole_pages(length)?;
    let space = target.memory().ok_or(Error::InvalidArgs)?;
    // As in `unmap`: the run is a program's, and `nospec` keeps it in the user half on a wrongly
    // guessed path too (ADR-0017 Z9).
    let (base, pages) = mapping::user_run(base, pages).ok_or(Error::InvalidArgs)?;
    let by_itself = is_its_own(caller, target);
    let old = without_interrupts(|| {
        let mut mappings = target.mappings.lock();
        // Before anything that is mapped is looked at (K4 (5)). `begin` asks it again.
        mappings.may_change(by_itself)?;
        // The display's one mapping is read and write and stays so (Amendment 12). Refused before
        // it is taken for the change, so a call that changes nothing never has it when the kernel
        // takes it away.
        let whole = mappings.get(base).is_some_and(|(p, ..)| p == pages);
        if whole
            && mappings
                .object(base)
                .is_some_and(|o| !o.kind().can_protect())
        {
            return Err(Error::AccessDenied);
        }
        mappings.begin(base, pages, by_itself)
    })?;
    let unchanged = |result: Result<(), Error>| {
        without_interrupts(|| target.mappings.lock().end(base, old));
        result
    };
    if !new.within(old) {
        return unchanged(Err(Error::AccessDenied));
    }
    // Already what was asked: no shootdown, nothing to pay.
    if new == old {
        return unchanged(Ok(()));
    }
    let paid = match pay(caller, &space, pages) {
        Ok(paid) => paid,
        Err(e) => return unchanged(Err(e)),
    };
    let result = match space.protect(base, pages, access(new)) {
        Ok(change) => {
            settle(caller, paid, change);
            Ok(())
        }
        // As in `unmap`: every page has its new permissions, and the mapping now allows `new`.
        Err(ChangeError::Stalled { .. }) => Err(Error::TimedOut),
        // Not reached: the new access is within the old one, and the range was checked when the
        // mapping was made.
        Err(_) => return unchanged(Err(Error::InvalidArgs)),
    };
    without_interrupts(|| target.mappings.lock().end(base, new));
    result
}
