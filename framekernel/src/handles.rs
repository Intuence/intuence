//! Per-process handle tables (ADR-0005 P1–P2, Amendment 6 E1).
//!
//! A handle is a 64-bit value (E1): the slot index plus one in the top [`SLOT_BITS`] bits and
//! the slot's generation in the low [`GENERATION_BITS`], so a handle is never 0 and a stale
//! handle (its slot freed and reused) never names the new object. How the bits are divided is
//! the kernel's, not the ABI's. The slot is placed above bit 32 on purpose: a value cut to 32
//! bits anywhere names no slot and is `bad_handle`, so a path that still keeps 32 bits of a
//! handle fails at once instead of naming the wrong object. Each entry holds an object and its
//! rights; every lookup states what it needs ([`Need`]), and a duplicate can only remove
//! rights. What a system call needs comes from its definition (`docs/spec/VIDL.md` §6), through
//! the generated decoder: there is no second list of rights here.
//!
//! **A handle can be set aside** while `process_start` gives its object to a child (ADR-0005 K3 and
//! K4 (3); TASKS item 246). Its object leaves the table then, and is not doubled: an end of a
//! channel that counted two references for a moment could not be sent by a child that has just
//! begun. The handle names nothing, and its slot is kept for it with its rights, so that a start
//! that fails gives each handle back with the same value and the same rights, and cannot fail to.
//!
//! A slot whose generations are used up is retired rather than reused, so "a stale handle
//! never names a reused slot" holds however long a process runs. With 40 bits that takes about
//! a trillion uses of one slot, and a table has about 16 million slots, so no process meets the
//! limit in its life (E1). The table allocates only with `try_reserve`: a hostile process that
//! fills it gets [`Error::Limit`] or [`Error::NoMemory`], never an allocation failure that stops
//! the kernel.
//!
//! Generic over the object type, safe, tested on the host.

use alloc::vec::Vec;

use intuence_abi::{Error, Handle};
use intuence_frame::nospec;

/// Bits of a handle that hold its slot's index plus one: the top of the value.
pub const SLOT_BITS: u32 = 24;
/// Bits of a handle that hold its slot's generation: the rest, below the slot.
pub const GENERATION_BITS: u32 = 64 - SLOT_BITS;
/// The last generation a slot can have; a slot that reaches it is retired when it is freed.
/// The largest value shifted down, `(1 << GENERATION_BITS) - 1` written so that it cannot
/// overflow: Verus, which proves a copy of this table, refuses the subtraction (TASKS item 382).
const LAST_GENERATION: u64 = u64::MAX >> SLOT_BITS;
/// Most entries any table can have (the slot field's range, less the 0 that means none):
/// `(1 << SLOT_BITS) - 1`, written as [`LAST_GENERATION`] is.
pub const MAX_HANDLES: usize = (u32::MAX >> (32 - SLOT_BITS)) as usize;

/// What a lookup requires of a handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    /// Every right the handle must have.
    pub rights: u32,
    /// The object type it must name (a value of `ObjectType`), or 0 for any.
    pub object: u32,
}

impl Need {
    /// Nothing but that the handle is valid.
    pub const NOTHING: Self = Self {
        rights: 0,
        object: 0,
    };

    /// These rights, on an object of any type.
    pub const fn rights(rights: u32) -> Self {
        Self { rights, object: 0 }
    }
}

/// An object a table can hold: it says what type it is, for [`Need::object`].
pub trait Typed {
    /// Its object type, a value of `ObjectType`.
    fn object_type(&self) -> u32;
}

/// One slot: **full** with an object, **kept** for a handle that is set aside, or **free**. A free
/// slot's index is in the table's free list, unless the slot is retired. Nothing in the kernel
/// copies a slot or compares two.
struct Slot<T> {
    generation: u64,
    /// The object of a full slot, and nothing in any other: all that a lookup asks, beside the
    /// generation.
    object: Option<T>,
    /// The rights of a full slot's handle and of a kept one's. They stay here while the object is
    /// gone, so whoever brings it back brings no rights (ADR-0005 P2). In a free slot they mean
    /// nothing: `insert` writes them with the object.
    rights: u32,
    /// Kept ([`HandleTable::set_aside`]): it has no object, and it is not free.
    kept: bool,
}

/// One process's handles.
///
/// Its objects, and each handle's rights, are reached only through its methods: `insert` gives a
/// new object its rights, `duplicate` gives a copy no right its original lacks (ADR-0005 P2), and
/// `take_rights` alone changes the rights in a slot, where it can only take some away. Code outside
/// this module cannot reach a slot through the table's fields:
///
/// ```compile_fail,E0616
/// fn widen(table: &mut framekernel::handles::HandleTable<u32>) {
///     table.slots.clear();
/// }
/// ```
///
/// nor build a table with entries of its choosing:
///
/// ```compile_fail,E0451
/// let _table: framekernel::handles::HandleTable<u32> = framekernel::handles::HandleTable {
///     slots: Vec::new(),
///     free: Vec::new(),
///     limit: 1,
///     live: 0,
/// };
/// ```
///
/// nor name an entry's type:
///
/// ```compile_fail,E0603
/// let _ = core::mem::size_of::<framekernel::handles::Slot<u32>>();
/// ```
///
/// The first two are refused twice over: the fields are private, and so is the entry type
/// they hold. Inside the crate the same privacy is pinned by `cargo xtask kani-gate`.
/// (Rustdoc on stable does not check the error codes given; they say which refusal is meant.)
/// A handle itself is a plain `u64`, the ABI's value (E1), so anyone can write one; the table
/// answers only for the ones it issued and has not taken back (Kani's `handles::proofs`, for
/// tables within the bounds that module states).
pub struct HandleTable<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    limit: usize,
    live: usize,
}

impl<T> core::fmt::Debug for HandleTable<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("HandleTable")
            .field("live", &self.live)
            .field("limit", &self.limit)
            .finish_non_exhaustive()
    }
}

/// The slot index and generation a handle names; `None` for a handle with no slot.
fn split(handle: Handle) -> Option<(usize, u64)> {
    let index = (handle >> GENERATION_BITS).checked_sub(1)?;
    Some((usize::try_from(index).ok()?, handle & LAST_GENERATION))
}

/// The handle of `index` at `generation`. `index` is below [`MAX_HANDLES`] and `generation`
/// at most [`LAST_GENERATION`], as the table keeps them.
fn join(index: usize, generation: u64) -> Handle {
    ((index as u64 + 1) << GENERATION_BITS) | (generation & LAST_GENERATION)
}

impl<T> HandleTable<T> {
    /// The size and alignment of an element of each of the table's two growing lists: its slots,
    /// and the free list of their indexes. The kernel-wide bound counts both at the table's
    /// limit (ADR-0005 G5).
    pub const ELEMENTS: [(usize, usize); 2] = [
        (
            core::mem::size_of::<Slot<T>>(),
            core::mem::align_of::<Slot<T>>(),
        ),
        (core::mem::size_of::<u32>(), core::mem::align_of::<u32>()),
    ];

    /// An empty table that holds at most `limit` handles (the process's quota, P11).
    pub fn new(limit: usize) -> Self {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            limit: limit.min(MAX_HANDLES),
            live: 0,
        }
    }

    /// Handles in the table.
    pub const fn len(&self) -> usize {
        self.live
    }

    /// Whether the table is empty.
    pub const fn is_empty(&self) -> bool {
        self.live == 0
    }

    /// How many more handles fit.
    pub const fn free_slots(&self) -> usize {
        self.limit.saturating_sub(self.live)
    }

    /// Makes sure `count` further [`HandleTable::insert`]s cannot fail: a handle count over
    /// the quota is [`Error::Limit`], and memory for the slots is taken now.
    pub fn reserve(&mut self, count: usize) -> Result<(), Error> {
        if count > self.free_slots() {
            return Err(Error::Limit);
        }
        let fresh = count.saturating_sub(self.free.len());
        if self.slots.len().saturating_add(fresh) > MAX_HANDLES {
            return Err(Error::Limit);
        }
        if self.slots.try_reserve(fresh).is_err() {
            return Err(Error::NoMemory);
        }
        self.ensure_free_room(fresh)
    }

    /// Makes room in the free list for every slot, plus `fresh` more slots, so that
    /// [`HandleTable::remove`] never allocates.
    fn ensure_free_room(&mut self, fresh: usize) -> Result<(), Error> {
        let want = self.slots.len().saturating_add(fresh);
        let more = want.saturating_sub(self.free.len());
        if self.free.try_reserve(more).is_err() {
            return Err(Error::NoMemory);
        }
        Ok(())
    }

    /// Adds `object` with `rights`; on failure the object is handed back.
    pub fn insert(&mut self, object: T, rights: u32) -> Result<Handle, (Error, T)> {
        if self.live >= self.limit {
            return Err((Error::Limit, object));
        }
        let index = match self.free.pop() {
            Some(i) => i as usize,
            None => {
                if self.slots.len() >= MAX_HANDLES {
                    return Err((Error::Limit, object));
                }
                if self.slots.try_reserve(1).is_err() || self.ensure_free_room(1).is_err() {
                    return Err((Error::NoMemory, object));
                }
                self.slots.push(Slot {
                    generation: 1,
                    object: None,
                    rights: 0,
                    kept: false,
                });
                self.slots.len() - 1
            }
        };
        let Some(slot) = self.slots.get_mut(index) else {
            return Err((Error::Limit, object));
        };
        slot.object = Some(object);
        slot.rights = rights;
        self.live += 1;
        Ok(join(index, slot.generation))
    }

    /// Every object the table holds, once for each handle, and the table gone: for a process
    /// that has ended, whose bindings are cancelled object by object before its handles close
    /// (ADR-0005 Amendment 7, F11). The object of a handle set aside is not among them: the start
    /// that took it out has it. Allocates nothing.
    pub fn into_objects(self) -> impl Iterator<Item = T> {
        self.slots.into_iter().filter_map(|slot| slot.object)
    }

    /// Frees the slot `index`, which is full or kept: returns its object, if it is full, and moves
    /// the slot to its next generation, so that its handle names nothing again.
    fn empty(&mut self, index: usize) -> Option<T> {
        let slot = self.slots.get_mut(index)?;
        let object = slot.object.take();
        slot.kept = false;
        // A slot whose generations are used up is retired: reusing it would let a stale
        // handle name a later object, which P1 rules out.
        if slot.generation < LAST_GENERATION {
            slot.generation += 1;
            // Never grows: `insert` made room for every slot.
            self.free.push(index as u32);
        }
        self.live -= 1;
        object
    }

    /// The index of the slot kept for `handle`, if one is. The mark is asked by name: a free slot
    /// has no object either, and its next handle is one that a program can work out.
    fn kept(&self, handle: Handle) -> Option<usize> {
        let (index, generation) = split(handle)?;
        // As in `get`: the index stays in the table on a wrongly guessed path too (ADR-0017 Z9).
        let index = nospec::index(index, self.slots.len())?;
        let slot = self.slots.get(index)?;
        if slot.kept && slot.generation == generation {
            Some(index)
        } else {
            None
        }
    }

    /// Gives `object` back to `handle`, which is set aside: it names the object again, with the
    /// rights it had. For a start that failed. The object is the one that
    /// [`set_aside`](Self::set_aside) handed out for this handle: the table cannot tell. Allocates
    /// nothing.
    ///
    /// # Errors
    ///
    /// The object itself, if no slot is kept for `handle`, and the table is as it was: for the
    /// caller to drop outside the table's lock. A process that ended meanwhile has no slots.
    pub fn put_back(&mut self, handle: Handle, object: T) -> Result<(), T> {
        let Some(index) = self.kept(handle) else {
            return Err(object);
        };
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(object);
        };
        slot.object = Some(object);
        slot.kept = false;
        Ok(())
    }

    /// Frees the slot kept for `handle`, if one is, and returns whether one was. For a start that
    /// succeeded: the object is the child's. Allocates nothing, so it cannot fail.
    pub fn remove_aside(&mut self, handle: Handle) -> bool {
        let Some(index) = self.kept(handle) else {
            return false;
        };
        self.empty(index);
        true
    }
}

impl<T: Typed> HandleTable<T> {
    /// The object behind `handle` and its rights, if the handle is valid and meets `need`. The
    /// object type is checked before the rights, in the order a decoder checks a received
    /// handle (`docs/spec/VIDL.md` §7.5).
    pub fn get(&self, handle: Handle, need: Need) -> Result<(&T, u32), Error> {
        let (index, generation) = split(handle).ok_or(Error::BadHandle)?;
        // The index is a program's. `nospec` keeps it in the table on a wrongly guessed path
        // too (ADR-0017 Z9).
        let index = nospec::index(index, self.slots.len()).ok_or(Error::BadHandle)?;
        let slot = self.slots.get(index).ok_or(Error::BadHandle)?;
        match &slot.object {
            Some(object) if slot.generation == generation => {
                if need.object != 0 && object.object_type() != need.object {
                    Err(Error::WrongType)
                } else if slot.rights & need.rights == need.rights {
                    Ok((object, slot.rights))
                } else {
                    Err(Error::AccessDenied)
                }
            }
            _ => Err(Error::BadHandle),
        }
    }

    /// Removes `handle` if it meets `need`, returning its object and rights.
    pub fn remove(&mut self, handle: Handle, need: Need) -> Result<(T, u32), Error> {
        let (index, rights) = self.named(handle, need)?;
        let object = self.empty(index).ok_or(Error::BadHandle)?;
        Ok((object, rights))
    }

    /// The index of the full slot that `handle` names, which must meet `need`, and the handle's
    /// rights: for the methods that change the slot.
    fn named(&self, handle: Handle, need: Need) -> Result<(usize, u32), Error> {
        let (_, rights) = self.get(handle, need)?;
        let (index, _) = split(handle).ok_or(Error::BadHandle)?;
        let index = nospec::index(index, self.slots.len()).ok_or(Error::BadHandle)?;
        Ok((index, rights))
    }

    /// Takes the rights `away` from `handle`, which must meet `need`, where it stands: its value
    /// and its object stay. The creator's handle to a process loses `write` this way once the
    /// process has started (ADR-0005 K4 (5)).
    pub fn take_rights(&mut self, handle: Handle, need: Need, away: u32) -> Result<(), Error> {
        let (index, rights) = self.named(handle, need)?;
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(Error::BadHandle);
        };
        slot.rights = rights & !away;
        Ok(())
    }

    /// Whether every handle in `list` is valid, distinct and meets `need`. Changes nothing: a
    /// caller that also needs the objects can inspect them before it commits with
    /// [`HandleTable::take_all`]. Each handle in turn is looked up, then sought later in the list.
    ///
    /// Here and in the table's other methods the code walks lists with loops over indexes, and
    /// tests results with `is_err` and `match`, not with `enumerate`, `is_some_and` or closures:
    /// Verus, which proves a copy of this table, knows nothing of what those return (TASKS item
    /// 382).
    pub fn check_all(&self, list: &[Handle], need: Need) -> Result<(), Error> {
        for i in 0..list.len() {
            let Some(&handle) = list.get(i) else {
                break;
            };
            self.get(handle, need)?;
            for j in i + 1..list.len() {
                if matches!(list.get(j), Some(&later) if later == handle) {
                    return Err(Error::InvalidArgs);
                }
            }
        }
        Ok(())
    }

    /// Moves every handle in `list` out of the table, or none of them: each must be valid
    /// and distinct and meet `need`.
    pub fn take_all(&mut self, list: &[Handle], need: Need) -> Result<Vec<(T, u32)>, Error> {
        self.check_all(list, need)?;
        let mut taken = Vec::new();
        if taken.try_reserve_exact(list.len()).is_err() {
            return Err(Error::NoMemory);
        }
        for i in 0..list.len() {
            let Some(&handle) = list.get(i) else {
                break;
            };
            taken.push(self.remove(handle, need)?);
        }
        Ok(taken)
    }

    /// Sets `handle` aside, which must meet `need`: takes its object out, with a copy of its
    /// rights, and keeps its slot.
    fn keep(&mut self, handle: Handle, need: Need) -> Result<(T, u32), Error> {
        let (index, rights) = self.named(handle, need)?;
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(Error::BadHandle);
        };
        let object = slot.object.take().ok_or(Error::BadHandle)?;
        slot.kept = true;
        Ok((object, rights))
    }

    /// Sets every handle in `list` aside, or none of them, and hands out each one's object with a
    /// copy of its rights, in the list's order: what a start puts in the child's table (ADR-0005
    /// K3). Each handle must be valid and distinct and meet `need`.
    ///
    /// A handle set aside names nothing: every lookup returns [`Error::BadHandle`], whichever
    /// thread asks. It still counts toward the quota, and its slot is kept with its rights, so
    /// [`put_back`](Self::put_back) and [`remove_aside`](Self::remove_aside) find it: one of the
    /// two ends it, as the start failed or succeeded.
    pub fn set_aside(&mut self, list: &[Handle], need: Need) -> Result<Vec<(T, u32)>, Error> {
        self.check_all(list, need)?;
        let mut given = Vec::new();
        if given.try_reserve_exact(list.len()).is_err() {
            return Err(Error::NoMemory);
        }
        for i in 0..list.len() {
            let Some(&handle) = list.get(i) else {
                break;
            };
            // `check_all` found each handle good, and no two alike, so this refuses none.
            given.push(self.keep(handle, need)?);
        }
        Ok(given)
    }
}

impl<T: Typed + Clone> HandleTable<T> {
    /// A new handle to the same object with `new_rights`, which must be a subset of the
    /// original's; the original must meet `need` (the `duplicate` right, for a system call).
    pub fn duplicate(
        &mut self,
        handle: Handle,
        need: Need,
        new_rights: u32,
    ) -> Result<Handle, Error> {
        let (object, old) = self.get(handle, need)?;
        if new_rights & !old != 0 {
            return Err(Error::InvalidArgs);
        }
        let copy = object.clone();
        match self.insert(copy, new_rights) {
            Ok(new) => Ok(new),
            Err((e, _)) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Rng, cases};
    use intuence_abi::rights::{self, DUPLICATE, READ, TRANSFER, WRITE};
    use std::collections::HashMap;
    use std::rc::Rc;

    /// The object type every test object has.
    const KIND: u32 = 7;

    impl Typed for i32 {
        fn object_type(&self) -> u32 {
            KIND
        }
    }
    impl Typed for u32 {
        fn object_type(&self) -> u32 {
            KIND
        }
    }
    impl Typed for u64 {
        fn object_type(&self) -> u32 {
            KIND
        }
    }
    impl Typed for &str {
        fn object_type(&self) -> u32 {
            KIND
        }
    }

    /// An object that counts its references, as an end of a channel does.
    impl Typed for Rc<u32> {
        fn object_type(&self) -> u32 {
            KIND
        }
    }

    /// Every slot of `t`, whole. By name, so that a field added to `Slot` must be named here too.
    fn slots<T: Copy>(t: &HandleTable<T>) -> Vec<(u64, Option<T>, u32, bool)> {
        t.slots
            .iter()
            .map(|slot| {
                let Slot {
                    generation,
                    object,
                    rights,
                    kept,
                } = slot;
                (*generation, *object, *rights, *kept)
            })
            .collect()
    }

    fn r(rights: u32) -> Need {
        Need::rights(rights)
    }

    /// A duplicate needing [`DUPLICATE`], as the definition asks of `handle_duplicate`.
    fn dup<T: Typed + Clone>(
        t: &mut HandleTable<T>,
        h: Handle,
        new_rights: u32,
    ) -> Result<Handle, Error> {
        t.duplicate(h, r(DUPLICATE), new_rights)
    }

    #[test]
    fn handles_are_never_zero_and_name_their_object() {
        let mut t = HandleTable::new(8);
        let a = t.insert("a", READ).unwrap();
        let b = t.insert("b", READ | WRITE).unwrap();
        assert!(a != 0 && b != 0 && a != b);
        assert_eq!(t.get(a, r(READ)), Ok((&"a", READ)));
        assert_eq!(t.get(b, r(READ | WRITE)).map(|(o, _)| *o), Ok("b"));
        assert_eq!(t.len(), 2);
        assert_eq!(t.get(0, Need::NOTHING), Err(Error::BadHandle));
        assert_eq!(
            t.get(a + 1, Need::NOTHING),
            Err(Error::BadHandle),
            "wrong generation"
        );
        assert_eq!(
            t.get(a ^ (1 << 30), Need::NOTHING),
            Err(Error::BadHandle),
            "another bit of the generation"
        );
    }

    /// E1: a handle fills 64 bits, and its slot lies above bit 32, so a value cut to its low
    /// 32 bits names nothing, whatever the slot and generation.
    #[test]
    fn a_handle_s_low_32_bits_alone_name_nothing() {
        let mut t = HandleTable::new(MAX_HANDLES);
        let mut handles = Vec::new();
        for i in 0..300u32 {
            handles.push(t.insert(i, READ).unwrap());
        }
        for &h in &handles {
            assert!(h > u64::from(u32::MAX), "{h:#x} fits in 32 bits");
            assert_eq!(t.get(h & 0xFFFF_FFFF, Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.get(h >> 32, Need::NOTHING), Err(Error::BadHandle));
        }
        // The same holds for a slot reused many times: the generation never reaches the slot.
        let h = handles[7];
        t.remove(h, Need::NOTHING).unwrap();
        let again = t.insert(7, READ).unwrap();
        assert_eq!(
            again >> GENERATION_BITS,
            h >> GENERATION_BITS,
            "the slot is reused"
        );
        assert_eq!(
            t.get(again & 0xFFFF_FFFF, Need::NOTHING),
            Err(Error::BadHandle)
        );
    }

    /// The division E1 leaves to the kernel: about 16 million live handles, a trillion uses
    /// of each slot, and the two fields together fill the value.
    #[test]
    fn the_fields_fill_the_value_and_meet_e1() {
        assert_eq!(SLOT_BITS + GENERATION_BITS, 64);
        assert_eq!(MAX_HANDLES, 0xFF_FFFF);
        assert_eq!(LAST_GENERATION, 0xFF_FFFF_FFFF);
        const { assert!(MAX_HANDLES >= 16_000_000 && LAST_GENERATION >= 1_000_000_000_000) };
        // The first and last slot, at the first and last generation, round-trip.
        for (index, generation) in [(0, 1), (0, LAST_GENERATION), (MAX_HANDLES - 1, 1)] {
            let h = join(index, generation);
            assert_ne!(h, 0);
            assert_eq!(split(h), Some((index, generation)));
        }
        assert_eq!(join(MAX_HANDLES - 1, LAST_GENERATION), u64::MAX);
        assert_eq!(split(0), None);
        assert_eq!(split(LAST_GENERATION), None, "no slot");
    }

    #[test]
    fn rights_are_checked_and_only_shrink() {
        let mut t = HandleTable::new(8);
        let h = t.insert(7u32, READ | DUPLICATE).unwrap();
        assert_eq!(t.get(h, r(WRITE)), Err(Error::AccessDenied));
        assert_eq!(
            dup(&mut t, h, READ | WRITE),
            Err(Error::InvalidArgs),
            "cannot add"
        );
        let d = dup(&mut t, h, READ).unwrap();
        assert_eq!(t.get(d, r(READ)), Ok((&7, READ)));
        assert_eq!(
            dup(&mut t, d, READ),
            Err(Error::AccessDenied),
            "no DUPLICATE right"
        );
        assert_eq!(t.remove(h, r(TRANSFER)), Err(Error::AccessDenied));
        assert_eq!(t.remove(h, Need::NOTHING), Ok((7, READ | DUPLICATE)));
    }

    /// An object of one type, for the type checks.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Kinded(u32);

    impl Typed for Kinded {
        fn object_type(&self) -> u32 {
            self.0
        }
    }

    #[test]
    fn the_object_type_is_checked_and_before_the_rights() {
        let mut t = HandleTable::new(4);
        let h = t.insert(Kinded(4), READ).unwrap();
        let of = |object| Need { rights: 0, object };
        assert_eq!(t.get(h, of(4)).map(|(o, _)| *o), Ok(Kinded(4)));
        assert_eq!(t.get(h, of(1)), Err(Error::WrongType));
        assert!(t.get(h, Need::NOTHING).is_ok(), "0 means any type");
        // The wrong type and too few rights at once: the type is what is reported.
        assert_eq!(
            t.get(
                h,
                Need {
                    rights: WRITE,
                    object: 1
                }
            ),
            Err(Error::WrongType)
        );
        // The right type and too few rights.
        assert_eq!(
            t.get(
                h,
                Need {
                    rights: WRITE,
                    object: 4
                }
            ),
            Err(Error::AccessDenied)
        );
        // Every lookup goes through the same check.
        assert_eq!(t.remove(h, of(1)), Err(Error::WrongType));
        assert_eq!(t.check_all(&[h], of(1)), Err(Error::WrongType));
        assert_eq!(t.take_all(&[h], of(1)), Err(Error::WrongType));
        assert_eq!(t.duplicate(h, of(1), READ), Err(Error::WrongType));
        assert_eq!(t.len(), 1, "nothing was consumed");
    }

    #[test]
    fn stale_handles_never_reach_a_reused_slot() {
        let mut t = HandleTable::new(4);
        let old = t.insert(1, READ).unwrap();
        t.remove(old, Need::NOTHING).unwrap();
        let new = t.insert(2, READ).unwrap();
        assert_eq!(
            old >> GENERATION_BITS,
            new >> GENERATION_BITS,
            "the slot is reused"
        );
        assert_ne!(old, new, "with a new generation");
        assert_eq!(t.get(old, Need::NOTHING), Err(Error::BadHandle));
        assert_eq!(t.remove(old, Need::NOTHING), Err(Error::BadHandle));
        assert_eq!(t.get(new, Need::NOTHING), Ok((&2, READ)));
    }

    /// Past 2^16 generations, where 32-bit handles retired a slot (E1's reason), the slot is
    /// still in use, and no value repeats.
    #[test]
    fn a_slot_outlives_the_old_limit_of_2_16_generations() {
        let mut t = HandleTable::new(4);
        let mut seen = std::collections::HashSet::new();
        let first = t.insert(0, READ).unwrap();
        t.remove(first, Need::NOTHING).unwrap();
        for i in 1..0x1_0010u32 {
            let h = t.insert(i, READ).unwrap();
            assert_eq!(
                h >> GENERATION_BITS,
                first >> GENERATION_BITS,
                "use {i} took another slot: the first was retired"
            );
            assert!(seen.insert(h), "handle {h:#x} issued twice");
            assert_eq!(t.remove(h, Need::NOTHING), Ok((i, READ)));
            assert_eq!(t.get(h, Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.get(first, Need::NOTHING), Err(Error::BadHandle));
        }
        assert_eq!(t.len(), 0);
        assert_eq!(t.slots.len(), 1, "one slot served every use");
    }

    /// A slot whose generations are used up is retired, never reused, so no value can come
    /// back (H2). Driving one slot through 2^40 generations takes too long for a test, so the
    /// slot is set at its last generation and driven past it.
    #[test]
    fn a_slot_is_retired_when_its_generations_are_used_up() {
        let mut t = HandleTable::new(4);
        let h = t.insert(1u32, READ).unwrap();
        t.remove(h, Need::NOTHING).unwrap();
        t.slots[0].generation = LAST_GENERATION - 1;
        let before_last = t.insert(2, READ).unwrap();
        assert_eq!(split(before_last), Some((0, LAST_GENERATION - 1)));
        t.remove(before_last, Need::NOTHING).unwrap();
        let last = t.insert(3, READ).unwrap();
        assert_eq!(
            split(last),
            Some((0, LAST_GENERATION)),
            "the slot's last use"
        );
        t.remove(last, Need::NOTHING).unwrap();
        // The slot is retired: the next handle takes a new one, and neither old value works.
        let next = t.insert(4, READ).unwrap();
        assert_eq!(split(next), Some((1, 1)));
        for stale in [h, before_last, last] {
            assert_eq!(t.get(stale, Need::NOTHING), Err(Error::BadHandle));
        }
        assert_eq!(t.free.len(), 0, "a retired slot is never on the free list");
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn an_emptied_table_gives_each_handle_s_object_once() {
        let mut t = HandleTable::new(8);
        let closed = t.insert(1u32, READ).unwrap();
        let kept = t.insert(2, READ | DUPLICATE).unwrap();
        t.insert(3, READ).unwrap();
        t.remove(closed, Need::NOTHING).unwrap();
        // The duplicate takes the freed slot, which then holds it and not the closed object.
        dup(&mut t, kept, READ).unwrap();
        t.insert(4, READ).unwrap();
        let mut objects: Vec<u32> = t.into_objects().collect();
        objects.sort_unstable();
        assert_eq!(objects, vec![2, 2, 3, 4], "a duplicate is one more handle");
        assert_eq!(HandleTable::<u32>::new(4).into_objects().count(), 0);
    }

    #[test]
    fn the_limit_is_a_quota_and_returns_the_object() {
        let mut t = HandleTable::new(2);
        t.insert(1, 0).unwrap();
        let h = t.insert(2, 0).unwrap();
        assert_eq!(t.insert(3, 0), Err((Error::Limit, 3)));
        assert_eq!(t.free_slots(), 0);
        t.remove(h, Need::NOTHING).unwrap();
        assert_eq!(t.free_slots(), 1);
        assert!(t.insert(4, 0).is_ok());
    }

    #[test]
    fn reserve_guarantees_the_inserts_and_refuses_past_the_quota() {
        let mut t = HandleTable::new(3);
        assert_eq!(t.reserve(4), Err(Error::Limit));
        t.reserve(3).unwrap();
        assert_eq!(t.reserve(3), Ok(()));
        let hs: Vec<_> = (0..3).map(|i| t.insert(i, 0).unwrap()).collect();
        assert_eq!(t.reserve(1), Err(Error::Limit));
        t.remove(hs[1], Need::NOTHING).unwrap();
        assert_eq!(t.reserve(1), Ok(()));
        assert!(t.insert(9, 0).is_ok());
    }

    /// A list that grows moves its slots: a full one, a kept one and a retired one stay what they
    /// were. Here a slot's `None` lies in a spare value of its object, the layout that the proofs
    /// do not draw (`Obj` in `handles/proofs.rs`).
    #[test]
    fn reserve_keeps_every_slot_when_the_list_grows() {
        const { assert!(size_of::<Option<&str>>() == size_of::<&str>()) };
        let mut t = HandleTable::new(64);
        t.insert("full", READ).unwrap();
        let aside = t.insert("aside", TRANSFER).unwrap();
        t.insert("retired", READ).unwrap();
        t.set_aside(&[aside], r(TRANSFER)).unwrap();
        t.slots[2].generation = LAST_GENERATION;
        t.remove(join(2, LAST_GENERATION), Need::NOTHING).unwrap();
        let (before, room) = (slots(&t), t.slots.capacity());
        assert_eq!(before[0], (1, Some("full"), READ, false));
        assert_eq!(
            before[1],
            (1, None, TRANSFER, true),
            "kept, with its rights"
        );
        assert_eq!(before[2].0, LAST_GENERATION);
        assert_eq!(t.reserve(60), Ok(()));
        assert!(t.slots.capacity() > room, "the list grew");
        assert_eq!(slots(&t), before);
        assert_eq!((t.len(), t.free.len()), (2, 0), "the last one is retired");
    }

    #[test]
    fn a_batch_moves_entirely_or_not_at_all() {
        let mut t = HandleTable::new(8);
        let a = t.insert(1, TRANSFER | READ).unwrap();
        let b = t.insert(2, TRANSFER).unwrap();
        let no_transfer = t.insert(3, READ).unwrap();
        // One handle without the right, or one twice, or one bad: nothing moves.
        assert_eq!(
            t.take_all(&[a, no_transfer], r(TRANSFER)),
            Err(Error::AccessDenied)
        );
        assert_eq!(t.take_all(&[a, b, a], r(TRANSFER)), Err(Error::InvalidArgs));
        assert_eq!(
            t.take_all(&[a, 0x7777_0009_0000_0001], r(TRANSFER)),
            Err(Error::BadHandle)
        );
        assert_eq!(t.check_all(&[a, a], r(TRANSFER)), Err(Error::InvalidArgs));
        assert_eq!(t.len(), 3);
        assert_eq!(t.get(a, r(TRANSFER)).map(|(o, _)| *o), Ok(1));
        // Rights travel with the objects, unchanged.
        assert_eq!(
            t.take_all(&[b, a], r(TRANSFER)),
            Ok(vec![(2, TRANSFER), (1, TRANSFER | READ)])
        );
        assert_eq!(t.len(), 1);
        assert_eq!(t.get(a, Need::NOTHING), Err(Error::BadHandle));
    }

    /// A start's handles (ADR-0005 K3 and K4 (3)): set aside, they name nothing for anyone, and a
    /// start that fails gives each back with the value, object and rights it had.
    #[test]
    fn handles_set_aside_name_nothing_until_they_are_put_back() {
        let mut t = HandleTable::new(4);
        let a = t.insert("a", TRANSFER | READ | DUPLICATE).unwrap();
        let b = t.insert("b", TRANSFER | WRITE).unwrap();
        let other = t.insert("other", READ).unwrap();
        // A refused list sets nothing aside.
        for (list, refusal) in [
            (vec![a, other], Error::AccessDenied),
            (vec![a, b, a], Error::InvalidArgs),
            (vec![a, 0], Error::BadHandle),
        ] {
            assert_eq!(t.set_aside(&list, r(TRANSFER)), Err(refusal));
            assert!(t.get(a, Need::NOTHING).is_ok() && t.get(b, Need::NOTHING).is_ok());
        }
        // The objects come in the list's order, with the handles' own rights.
        let given = t.set_aside(&[b, a], r(TRANSFER)).unwrap();
        assert_eq!(
            given,
            vec![("b", TRANSFER | WRITE), ("a", TRANSFER | READ | DUPLICATE)]
        );
        // Whatever another thread tries with them, they name nothing.
        for h in [a, b] {
            assert_eq!(t.get(h, Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.remove(h, Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.check_all(&[h], Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.take_all(&[h], Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.set_aside(&[h], Need::NOTHING), Err(Error::BadHandle));
            assert_eq!(t.duplicate(h, Need::NOTHING, 0), Err(Error::BadHandle));
            assert_eq!(t.take_rights(h, Need::NOTHING, READ), Err(Error::BadHandle));
        }
        // They count toward the quota, so that they can come back, and no handle takes their slot.
        assert_eq!((t.len(), t.free_slots()), (3, 1));
        let new = t.insert("new", READ).unwrap();
        assert_eq!(t.insert("too many", READ), Err((Error::Limit, "too many")));
        assert!(![a, b, other].contains(&new));
        t.remove(other, Need::NOTHING).unwrap();

        // Each object goes back to the handle it came from. Nobody names the rights again.
        for (h, (object, _)) in [b, a].into_iter().zip(given) {
            assert_eq!(t.put_back(h, object), Ok(()));
        }
        assert_eq!(
            t.get(a, r(READ)),
            Ok((&"a", TRANSFER | READ | DUPLICATE)),
            "the same value, object and rights"
        );
        assert_eq!(t.get(b, r(WRITE)), Ok((&"b", TRANSFER | WRITE)));
        assert_eq!(t.len(), 3);
        // They can be given again, or used, as if the start had not been.
        assert!(t.set_aside(&[a], r(TRANSFER)).is_ok());
        assert_eq!(t.remove(b, Need::NOTHING), Ok(("b", TRANSFER | WRITE)));
    }

    /// A start that succeeded: the creator's handles are gone, as if each had been moved.
    #[test]
    fn a_handle_set_aside_goes_for_good_and_once() {
        let mut t = HandleTable::new(4);
        let given = t.insert(1u32, TRANSFER).unwrap();
        let kept = t.insert(2, TRANSFER).unwrap();
        t.set_aside(&[given], r(TRANSFER)).unwrap();
        assert!(!t.remove_aside(kept), "a handle in use is not touched");
        assert!(!t.remove_aside(0));
        assert!(t.remove_aside(given));
        assert_eq!(t.len(), 1);
        assert!(!t.remove_aside(given), "once");
        // What finds no slot kept for it comes back to its caller.
        assert_eq!(t.put_back(given, 8), Err(8));
        assert_eq!(t.put_back(kept, 9), Err(9));
        assert_eq!(t.get(given, Need::NOTHING), Err(Error::BadHandle));
        assert_eq!(t.get(kept, r(TRANSFER)), Ok((&2, TRANSFER)));
        let next = t.insert(3, READ).unwrap();
        assert_eq!(
            split(next),
            Some((0, 2)),
            "its slot, at the next generation"
        );
        assert!(!t.remove_aside(next), "the mark went with the start");
        // If the process ends while a start of it runs, the start alone has the object, and finds
        // no slot to put it back in.
        assert_eq!(t.set_aside(&[kept], r(TRANSFER)), Ok(vec![(2, TRANSFER)]));
        let ended = core::mem::replace(&mut t, HandleTable::new(0));
        assert_eq!(ended.into_objects().collect::<Vec<u32>>(), vec![3]);
        assert_eq!(t.put_back(kept, 2), Err(2));
        assert!(!t.remove_aside(kept));
    }

    /// A start doubles no object, however it ends: an end of a channel can be sent only while it
    /// has one reference, and a child may send the ones it was given as its first act.
    #[test]
    fn a_handle_set_aside_leaves_no_reference_behind() {
        let (one, two) = (Rc::new(1u32), Rc::new(2u32));
        let counts = || (Rc::strong_count(&one), Rc::strong_count(&two));
        let mut t = HandleTable::new(4);
        let a = t.insert(Rc::clone(&one), TRANSFER | READ).unwrap();
        let b = t.insert(Rc::clone(&two), TRANSFER | WRITE).unwrap();
        // This test's own reference, and the one in the table.
        assert_eq!(counts(), (2, 2));
        let given = t.set_aside(&[a, b], r(TRANSFER)).unwrap();
        assert_eq!(counts(), (2, 2), "the table kept a reference");
        drop(given);
        assert_eq!(counts(), (1, 1), "the start had the only one");
        // The slot of the first is freed, and the second gets its object again.
        assert!(t.remove_aside(a));
        assert_eq!(t.put_back(b, Rc::clone(&two)), Ok(()));
        assert_eq!(counts(), (1, 2));
        drop(t);
        assert_eq!(counts(), (1, 1));
    }

    /// Only a slot kept for a start is filled or freed as the start ends. A free slot has no object
    /// either, and a program can work out the handle that its next use will have: if that handle
    /// were taken for one set aside, the slot would stand in the free list twice, or be filled
    /// while it stands there, and two handles would share it.
    #[test]
    fn a_free_slot_is_not_taken_for_one_that_is_kept() {
        let mut t = HandleTable::new(4);
        let gone = t.insert(1u32, TRANSFER).unwrap();
        let used = t.insert(2, TRANSFER).unwrap();
        t.remove(gone, Need::NOTHING).unwrap();
        let next = join(0, 2);
        let before = slots(&t);
        for h in [next, gone, used, 0, join(7, 1)] {
            assert!(!t.remove_aside(h), "{h:#x}");
            assert_eq!(t.put_back(h, 9), Err(9), "{h:#x}");
        }
        assert_eq!(slots(&t), before);
        assert_eq!((t.len(), t.free.as_slice()), (1, &[0][..]));
        // The slot is used once, and the handle after it has another.
        assert_eq!(t.insert(3, READ), Ok(next));
        assert_eq!(t.insert(4, READ).ok().and_then(split), Some((2, 1)));
        assert_eq!(t.get(next, Need::NOTHING), Ok((&3, READ)));
    }

    #[test]
    fn rights_taken_away_are_gone_from_that_handle_alone() {
        let mut t = HandleTable::new(4);
        let h = t.insert(7u32, READ | WRITE | DUPLICATE).unwrap();
        let copy = dup(&mut t, h, READ | WRITE).unwrap();
        assert_eq!(
            t.take_rights(h, r(TRANSFER), WRITE),
            Err(Error::AccessDenied)
        );
        assert_eq!(t.get(h, r(WRITE)), Ok((&7, READ | WRITE | DUPLICATE)));
        // `TRANSFER` is not there to take, and is not added.
        assert_eq!(t.take_rights(h, r(WRITE), WRITE | TRANSFER), Ok(()));
        assert_eq!(t.get(h, Need::NOTHING), Ok((&7, READ | DUPLICATE)));
        assert_eq!(t.get(h, r(WRITE)), Err(Error::AccessDenied));
        assert_eq!(dup(&mut t, h, READ | WRITE), Err(Error::InvalidArgs));
        assert_eq!(t.get(copy, r(WRITE)), Ok((&7, READ | WRITE)));
        assert_eq!(
            t.take_rights(0, Need::NOTHING, WRITE),
            Err(Error::BadHandle)
        );
    }

    /// Any sequence of operations, against a map of what should be there. Rights only
    /// shrink, stale values stay dead, a handle set aside names nothing and keeps what it had, and
    /// the live count and quota agree.
    #[test]
    fn a_random_operation_sequence_matches_a_model() {
        const LIMIT: usize = 24;
        for seed in 1..=cases(40) as u64 {
            let mut rng = Rng::new(seed);
            let mut table = HandleTable::new(LIMIT);
            let mut model: HashMap<Handle, (u64, u32)> = HashMap::new();
            let mut aside: HashMap<Handle, (u64, u32)> = HashMap::new();
            let mut dead: Vec<Handle> = Vec::new();
            let mut next = 0u64;
            for _ in 0..2000 {
                let live: Vec<Handle> = model.keys().copied().collect();
                let pick = (!live.is_empty()).then(|| live[rng.below(live.len())]);
                match rng.below(12) {
                    0..=2 => {
                        let r = rng.next() as u32 & rights::ALL;
                        next += 1;
                        match table.insert(next, r) {
                            Ok(h) => {
                                assert!(model.insert(h, (next, r)).is_none());
                                assert!(!dead.contains(&h), "a stale value came back");
                            }
                            Err((e, v)) => {
                                assert_eq!((e, v), (Error::Limit, next));
                                assert_eq!(model.len() + aside.len(), LIMIT);
                            }
                        }
                    }
                    3 => {
                        if let Some(h) = pick {
                            let (obj, r) = model[&h];
                            let need = rng.next() as u32 & rights::ALL;
                            let got = table.get(h, Need::rights(need));
                            if r & need == need {
                                assert_eq!(got, Ok((&obj, r)));
                            } else {
                                assert_eq!(got, Err(Error::AccessDenied));
                            }
                        }
                    }
                    4 | 5 => {
                        if let Some(h) = pick {
                            let (obj, r) = model.remove(&h).unwrap();
                            assert_eq!(table.remove(h, Need::NOTHING), Ok((obj, r)));
                            dead.push(h);
                        }
                    }
                    6 => {
                        if let Some(h) = pick {
                            let (obj, r) = model[&h];
                            let wanted = rng.next() as u32 & rights::ALL;
                            let got = dup(&mut table, h, wanted);
                            match got {
                                Ok(d) => {
                                    assert!(r & DUPLICATE != 0);
                                    assert_eq!(wanted & !r, 0, "a duplicate added a right");
                                    assert!(model.insert(d, (obj, wanted)).is_none());
                                }
                                Err(Error::AccessDenied) => assert_eq!(r & DUPLICATE, 0),
                                Err(Error::InvalidArgs) => assert_ne!(wanted & !r, 0),
                                Err(Error::Limit) => {
                                    assert_eq!(model.len() + aside.len(), LIMIT);
                                }
                                Err(e) => panic!("unexpected {e:?}"),
                            }
                        }
                    }
                    7 => {
                        // Two handles, which may be one twice, a stale one, or one set aside.
                        let mut any = live.clone();
                        any.extend(aside.keys().copied());
                        any.extend(dead.last().copied());
                        if !any.is_empty() {
                            let list = [any[rng.below(any.len())], any[rng.below(any.len())]];
                            let need = rights::TRANSFER & rng.next() as u32;
                            let wanted: Vec<_> =
                                list.iter().filter_map(|h| model.get(h).copied()).collect();
                            match table.set_aside(&list, Need::rights(need)) {
                                Ok(given) => {
                                    assert!(list[0] != list[1]);
                                    assert!(given.iter().all(|&(_, r)| r & need == need));
                                    assert_eq!(given, wanted, "in the list's order");
                                    for h in list {
                                        aside.insert(h, model.remove(&h).unwrap());
                                    }
                                }
                                Err(Error::BadHandle) => {
                                    assert!(list.iter().any(|h| !model.contains_key(h)));
                                }
                                Err(Error::AccessDenied) => {
                                    assert!(wanted.iter().any(|&(_, r)| r & need != need));
                                }
                                Err(Error::InvalidArgs) => assert_eq!(list[0], list[1]),
                                Err(e) => panic!("unexpected {e:?}"),
                            }
                        }
                    }
                    8 | 9 => {
                        let held: Vec<Handle> = aside.keys().copied().collect();
                        if !held.is_empty() {
                            let h = held[rng.below(held.len())];
                            assert_eq!(table.get(h, Need::NOTHING), Err(Error::BadHandle));
                            let had = aside.remove(&h).unwrap();
                            if rng.below(2) == 0 {
                                assert_eq!(table.put_back(h, had.0), Ok(()));
                                assert_eq!(table.get(h, Need::NOTHING), Ok((&had.0, had.1)));
                                model.insert(h, had);
                            } else {
                                assert!(table.remove_aside(h));
                                dead.push(h);
                            }
                        }
                    }
                    10 => {
                        if let Some(h) = pick {
                            let away = rng.next() as u32;
                            assert!(!table.remove_aside(h));
                            assert_eq!(table.put_back(h, 0), Err(0));
                            assert_eq!(table.take_rights(h, Need::NOTHING, away), Ok(()));
                            let (obj, r) = model[&h];
                            model.insert(h, (obj, r & !away));
                            assert_eq!(table.get(h, Need::NOTHING), Ok((&obj, r & !away)));
                        }
                    }
                    _ => {
                        if let Some(&h) = dead.get(rng.below(dead.len().max(1))) {
                            assert_eq!(
                                table.get(h, Need::NOTHING),
                                Err(Error::BadHandle),
                                "stale {h:#x}"
                            );
                            assert_eq!(table.remove(h, Need::NOTHING), Err(Error::BadHandle));
                            // Nor is the slot kept for it, or for its next handle, unless that is
                            // in use by now.
                            for h in [h, h + 1] {
                                if !model.contains_key(&h) && !aside.contains_key(&h) {
                                    assert!(!table.remove_aside(h), "{h:#x}");
                                    assert_eq!(table.put_back(h, 0), Err(0), "{h:#x}");
                                }
                            }
                        }
                    }
                }
                let held = model.len() + aside.len();
                assert_eq!(table.len(), held);
                assert_eq!(table.free_slots(), LIMIT - held);
            }
        }
    }
}

/// Kani's proofs of the handle table (TASKS item 143, step 4): `cargo xtask kani`.
#[cfg(kani)]
mod proofs;
