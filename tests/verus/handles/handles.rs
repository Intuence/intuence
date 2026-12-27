//! A copy of the per-process handle table, from `framekernel/src/handles.rs`, with Verus's proofs of
//! it for every table size and every list length (CLAUDE.md §73; owner items 366, 561 and 571;
//! TASKS item 382, to the specification the coordinating session accepted on 2026-12-17).
//!
//! It is not part of any build. `.github/ci/verus.sh` checks it with Verus, in CI only, with
//! `--no-cheating`. Its drift test, in the host-only test crate under `tests/verus/`, fails when the
//! copy's executable code, the types, the constants or the stubs differ from the real ones, once
//! Verus's ghost code is taken out by its fixed rule.
//!
//! **The trusted base** (`#[verus::trusted]`, and the closed list in `settings.py` beside this file):
//! - `nospec::index`'s specification: `Some(i)` exactly when `i < len`. The function is another
//!   crate's, its Fence form assembly on the target; a host test checks the real function in both
//!   of its forms against this specification.
//! - The assumption that an object's `object_type` is fixed for that object, which the copy's
//!   `Typed` states as a promise: a check over every kernel implementation guards it.
//! Beside them, Verus's own trusted base: Verus, Z3, and vstd's specifications of the standard
//! functions the code calls (`Vec`'s `try_reserve`, `push`, `pop`, `get` and `get_mut` among them).
//!
//! **What is proved:** for every table size and list length, the invariant (I1 to I4) is kept by
//! every method, and each method's contract holds, with no overflow, no index out of bounds, no
//! panic, and every loop ending.
//!
//! **Handles set aside for a start** (TASKS item 246; ADR-0005 K3 and K4): `set_aside` takes the
//! objects of all the handles in its list out of the table, or changes nothing, and no refusal can
//! come once it has taken one; each object is the handle's own, given with the handle's rights, in
//! the list's order; the slot stays, kept with its rights; a handle set aside is `bad_handle` to
//! every lookup; `put_back` makes one valid again with the rights it had, and with the object that
//! it is given; `remove_aside` frees exactly a kept slot; and `take_rights` only takes rights away.
//! **Not proved:** that the object `put_back` is given is the one that `set_aside` took out. The
//! table cannot tell, and its caller has to.
use vstd::prelude::*;

verus! {

/// The parts of `intuence-abi` that the copied lines name (runtime/abi/src/lib.rs). The drift test
/// compares each with its original.
mod intuence_abi {
    /// A handle: a 64-bit name for a kernel object in one process's handle table (P1, Amendment 6
    /// E1). It is opaque: how the kernel divides its bits is not part of the ABI.
    pub type Handle = u64;

    /// Every failure a system call can report (P5). The values are part of the C ABI.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[repr(i64)]
    pub enum Error {
        InvalidArgs = -1,
        BadHandle = -2,
        WrongType = -3,
        AccessDenied = -4,
        NoMemory = -5,
        Fault = -6,
        ShouldWait = -7,
        TimedOut = -8,
        PeerClosed = -9,
        Canceled = -10,
        NotSupported = -11,
        Limit = -12,
        BufferTooSmall = -13,
        NotFound = -14,
        LoanEnded = -15,
    }
}

/// The part of `intuence-frame` that the copied lines name (framekernel/frame/src/nospec.rs).
mod intuence_frame {
    pub mod nospec {
        use vstd::prelude::*;

        /// `index` if it is below `len`, and nothing if it is not: the result on the path the
        /// processor takes when its guess is right, which is all this specification states. The
        /// real function is another crate's, and its Fence form is assembly on the target, so this
        /// is trusted; a host test checks the real function in both forms against it. This body
        /// stands in for the real one and is not compared with it, and its first parameter is
        /// `i`, not the real `index`, which Verus cannot take beside a function of that name.
        #[verus::trusted]
        #[verifier::external_body]
        pub fn index(i: usize, len: usize) -> (r: Option<usize>)
            ensures
                i < len ==> r == Some(i),
                i >= len ==> r is None,
        {
            if i < len {
                Some(i)
            } else {
                None
            }
        }
    }
}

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

// ------------------------------------------------------------------ the encoding, as values

/// The constants' values, which the proofs below use by number.
proof fn lemma_constants()
    ensures
        GENERATION_BITS == 40,
        LAST_GENERATION == 0xFF_FFFF_FFFFu64,
        MAX_HANDLES == 0xFF_FFFFusize,
{
    assert(LAST_GENERATION == 0xFF_FFFF_FFFFu64) by (compute);
    assert(MAX_HANDLES == 0xFF_FFFFusize) by (compute);
}

/// What `split` reads from a handle: its slot and generation, or none for a handle with no slot.
pub open spec fn spec_split(h: u64) -> Option<(usize, u64)> {
    if (h >> 40u64) == 0 {
        None
    } else {
        Some((((h >> 40u64) - 1) as usize, h & 0xFF_FFFF_FFFFu64))
    }
}

/// What `join` makes of a slot and a generation.
pub open spec fn spec_join(i: usize, g: u64) -> u64 {
    ((((i as u64) + 1) as u64) << 40u64) | (g & 0xFF_FFFF_FFFFu64)
}

/// The slot a handle names, as an integer (-1 for none).
pub open spec fn slot_of(h: u64) -> int {
    (h >> 40u64) as int - 1
}

/// A handle's slot field and generation, by bits.
proof fn lemma_split_bits(h: u64)
    ensures
        (h >> 40u64) <= 0xFF_FFFFu64,
        (h & 0xFF_FFFF_FFFFu64) <= 0xFF_FFFF_FFFFu64,
        h < 0x100_0000_0000u64 ==> (h >> 40u64) == 0,
{
    assert((h >> 40u64) <= 0xFF_FFFFu64) by (bit_vector);
    assert((h & 0xFF_FFFF_FFFFu64) <= 0xFF_FFFF_FFFFu64) by (bit_vector);
    assert(h < 0x100_0000_0000u64 ==> (h >> 40u64) == 0) by (bit_vector);
}

/// E1: a joined handle is never 0 and splits back into what made it, for a slot field `j` (the
/// slot plus one) from 1 to 2^24 - 1.
proof fn lemma_join_split(j: u64, g: u64)
    requires
        1 <= j <= 0xFF_FFFFu64,
        1 <= g <= 0xFF_FFFF_FFFFu64,
    ensures
        (j << 40u64) | (g & 0xFF_FFFF_FFFFu64) != 0,
        ((j << 40u64) | (g & 0xFF_FFFF_FFFFu64)) >> 40u64 == j,
        ((j << 40u64) | (g & 0xFF_FFFF_FFFFu64)) & 0xFF_FFFF_FFFFu64 == g,
{
    assert((j << 40u64) | (g & 0xFF_FFFF_FFFFu64) != 0) by (bit_vector)
        requires
            1 <= j <= 0xFF_FFFFu64,
    ;
    assert(((j << 40u64) | (g & 0xFF_FFFF_FFFFu64)) >> 40u64 == j) by (bit_vector)
        requires
            j <= 0xFF_FFFFu64,
    ;
    assert(((j << 40u64) | (g & 0xFF_FFFF_FFFFu64)) & 0xFF_FFFF_FFFFu64 == g) by (bit_vector)
        requires
            g <= 0xFF_FFFF_FFFFu64,
    ;
}

/// A handle with a slot is the join of what it splits into: so two different handles that both
/// split name different slots, or different generations.
proof fn lemma_split_join(h: u64)
    requires
        (h >> 40u64) != 0,
    ensures
        h == (((h >> 40u64) << 40u64) | (h & 0xFF_FFFF_FFFFu64)),
{
    assert(h == (((h >> 40u64) << 40u64) | (h & 0xFF_FFFF_FFFFu64))) by (bit_vector);
}

/// Splitting the join of a slot and a generation gives them back.
proof fn lemma_join_spec(i: usize, g: u64)
    requires
        i < 0xFF_FFFF,
        1 <= g <= 0xFF_FFFF_FFFFu64,
    ensures
        spec_join(i, g) != 0,
        spec_split(spec_join(i, g)) == Some((i, g)),
        slot_of(spec_join(i, g)) == i as int,
{
    lemma_join_split(((i as u64) + 1) as u64, g);
}

/// Two handles that split to the same slot and generation are one handle.
proof fn lemma_same_split(h1: u64, h2: u64)
    requires
        spec_split(h1) is Some,
        spec_split(h1) == spec_split(h2),
    ensures
        h1 == h2,
{
    lemma_split_bits(h1);
    lemma_split_bits(h2);
    lemma_split_join(h1);
    lemma_split_join(h2);
}

// ------------------------------------------------------------------ the copied code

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
    pub const fn rights(rights: u32) -> (r: Self)
        ensures
            r.rights == rights && r.object == 0,
    {
        Self { rights, object: 0 }
    }
}

/// An object a table can hold: it says what type it is, for [`Need::object`]. The promise that
/// `object_type` answers `spec_type`, a function of the object alone, is the assumption the
/// closed list names: the copy cannot see the kernel's types, and a check over every kernel
/// implementation guards it.
pub trait Typed {
    /// Its object type, as the proofs see it.
    spec fn spec_type(&self) -> u32;

    /// Its object type, a value of `ObjectType`.
    fn object_type(&self) -> (r: u32)
        ensures
            r == self.spec_type(),
    ;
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
pub struct HandleTable<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    limit: usize,
    live: usize,
}

/// The slot index and generation a handle names; `None` for a handle with no slot.
fn split(handle: Handle) -> (r: Option<(usize, u64)>)
    ensures
        r == spec_split(handle),
{
    proof {
        lemma_constants();
        lemma_split_bits(handle);
    }
    let index = (handle >> GENERATION_BITS).checked_sub(1)?;
    Some((usize::try_from(index).ok()?, handle & LAST_GENERATION))
}

/// The handle of `index` at `generation`. `index` is below [`MAX_HANDLES`] and `generation`
/// at most [`LAST_GENERATION`], as the table keeps them.
fn join(index: usize, generation: u64) -> (r: Handle)
    requires
        index < MAX_HANDLES,
        1 <= generation <= LAST_GENERATION,
    ensures
        r == spec_join(index, generation),
        r != 0,
        spec_split(r) == Some((index, generation)),
{
    proof {
        lemma_constants();
        lemma_join_spec(index, generation);
    }
    ((index as u64 + 1) << GENERATION_BITS) | (generation & LAST_GENERATION)
}

// ------------------------------------------------------------------ the model

/// A handle has this slot: it is full, or kept for a handle that is set aside.
spec fn taken<T>(slot: Slot<T>) -> bool {
    slot.object is Some || slot.kept
}

/// Slots that a handle has among the first `n` of `s`.
spec fn count_taken<T>(s: Seq<Slot<T>>, n: int) -> nat
    decreases n,
{
    if n <= 0 {
        0
    } else {
        count_taken(s, n - 1) + if taken(s[n - 1]) {
            1nat
        } else {
            0nat
        }
    }
}

/// Changing one slot changes the count by what that slot was and is.
proof fn lemma_count_update<T>(s: Seq<Slot<T>>, i: int, x: Slot<T>, n: int)
    requires
        0 <= i < s.len(),
        0 <= n <= s.len(),
    ensures
        count_taken(s.update(i, x), n) as int == count_taken(s, n) as int - (if i < n && taken(s[i]) {
            1int
        } else {
            0int
        }) + (if i < n && taken(x) {
            1int
        } else {
            0int
        }),
    decreases n,
{
    if n > 0 {
        lemma_count_update(s, i, x, n - 1);
    }
}

/// A prefix that two sequences share has one count.
proof fn lemma_count_prefix<T>(a: Seq<Slot<T>>, b: Seq<Slot<T>>, n: int)
    requires
        0 <= n <= a.len(),
        n <= b.len(),
        forall|j: int| 0 <= j < n ==> #[trigger] a[j] == b[j],
    ensures
        count_taken(a, n) == count_taken(b, n),
    decreases n,
{
    if n > 0 {
        lemma_count_prefix(a, b, n - 1);
    }
}

/// A taken slot below `n` is counted.
proof fn lemma_count_pos<T>(s: Seq<Slot<T>>, i: int, n: int)
    requires
        0 <= i < n <= s.len(),
        taken(s[i]),
    ensures
        count_taken(s, n) >= 1,
    decreases n,
{
    if i < n - 1 {
        lemma_count_pos(s, i, n - 1);
    }
}

/// No more slots are taken than there are.
proof fn lemma_count_bound<T>(s: Seq<Slot<T>>, n: int)
    requires
        0 <= n,
    ensures
        count_taken(s, n) <= n,
    decreases n,
{
    if n > 0 {
        lemma_count_bound(s, n - 1);
    }
}

/// One of the first `n` handles of `list` names slot `j`.
pub open spec fn names_slot(list: Seq<Handle>, n: int, j: int) -> bool {
    exists|k: int| 0 <= k < n && slot_of(#[trigger] list[k]) == j
}

/// A slot that none of the first `i + 1` handles of `list` names is named by none of the first `i`,
/// nor by the one after them.
proof fn lemma_other_slot(list: Seq<Handle>, i: int, j: int)
    requires
        0 <= i < list.len(),
        !names_slot(list, i + 1, j),
    ensures
        !names_slot(list, i, j),
        slot_of(list[i]) != j,
{
    if names_slot(list, i, j) {
        let k = choose|k: int| 0 <= k < i && slot_of(#[trigger] list[k]) == j;
        assert(0 <= k < i + 1 && slot_of(list[k]) == j);
    }
}

/// P2: taking rights away adds none.
proof fn lemma_away(rights: u32, away: u32)
    ensures
        (rights & !away) & !rights == 0,
{
    assert((rights & !away) & !rights == 0) by (bit_vector);
}

/// Slot `i`, which a handle has, may become any other that a handle has, at the generation it had:
/// the count and the free list stay right.
proof fn lemma_changed_in_place<T>(before: &HandleTable<T>, after: &HandleTable<T>, i: int)
    requires
        before.inv(),
        before.taken_at(i),
        after.slots@ == before.slots@.update(i, after.slots@[i]),
        after.taken_at(i),
        !(after.slots@[i].object is Some && after.slots@[i].kept),
        after.slots@[i].generation == before.slots@[i].generation,
        after.free@ == before.free@,
        after.limit == before.limit,
        after.live == before.live,
    ensures
        after.inv(),
{
    lemma_count_update(before.slots@, i, after.slots@[i], before.slots@.len() as int);
    assert forall|k: int| 0 <= k < after.free@.len() implies (#[trigger] after.free@[k] as int)
        < after.slots@.len() && !taken(after.slots@[after.free@[k] as int]) by {
        assert(!taken(before.slots@[before.free@[k] as int]));
        assert(before.free@[k] as int != i);
    }
    assert forall|j: int| 0 <= j < after.slots@.len() && !taken(#[trigger] after.slots@[j])
        && after.slots@[j].generation < LAST_GENERATION implies after.free@.contains(j as u32) by {
        assert(j != i);
        assert(before.slots@[j] == after.slots@[j]);
    }
}

/// Two different handles that the table holds name different slots: a slot has one generation at a
/// time.
proof fn lemma_held_distinct_slots<T>(t: &HandleTable<T>, h1: u64, h2: u64)
    requires
        t.held(h1),
        t.held(h2),
        h1 != h2,
    ensures
        slot_of(h1) != slot_of(h2),
{
    if slot_of(h1) == slot_of(h2) {
        lemma_split_bits(h1);
        lemma_split_bits(h2);
        assert(spec_split(h1) == spec_split(h2));
        lemma_same_split(h1, h2);
    }
}

/// A slot's step, taken from `before` to `a`, is still taken in `b` when `b` is `a` with another
/// slot `i` removed: the slot is as it was, and the free list kept its old entries and gained at
/// most `i`.
proof fn lemma_stepped_kept<T>(a: &HandleTable<T>, b: &HandleTable<T>, before: &HandleTable<T>, j: int, i: int)
    requires
        a.stepped(before, j),
        b.keeps_others(a, i),
        b.free_grows(a),
        b.free@.len() <= a.free@.len() + 1,
        b.free@.len() == a.free@.len() + 1 ==> b.free@.last() == i as u32,
        j != i,
        0 <= i < 0x1_0000_0000,
        0 <= j < 0x1_0000_0000,
    ensures
        b.stepped(before, j),
{
    assert(b.slots@[j] == a.slots@[j]);
    if a.free@.contains(j as u32) {
        let m = choose|m: int| 0 <= m < a.free@.len() && a.free@[m] == j as u32;
        assert(b.free@[m] == j as u32);
    } else {
        assert forall|m: int| 0 <= m < b.free@.len() implies b.free@[m] != j as u32 by {
            if m < a.free@.len() {
                assert(b.free@[m] == a.free@[m]);
            } else {
                assert(b.free@[m] == i as u32);
            }
        }
    }
}

impl<T> HandleTable<T> {
    /// The invariant, Kani's own (the specification's section 1), for every size.
    pub closed spec fn inv(&self) -> bool {
        // I1, P11.
        &&& self.live <= self.limit
        &&& self.limit <= MAX_HANDLES
        &&& self.slots@.len() <= MAX_HANDLES
        // I2, E1.
        &&& forall|i: int|
            0 <= i < self.slots@.len() ==> 1 <= (#[trigger] self.slots@[i]).generation <= LAST_GENERATION
        // No slot is full and kept at once.
        &&& forall|i: int|
            0 <= i < self.slots@.len() ==> !((#[trigger] self.slots@[i]).object is Some && self.slots@[i].kept)
        // I3: the full slots and the kept ones.
        &&& self.live == count_taken(self.slots@, self.slots@.len() as int)
        // I4, the free list: slots that no handle has, none twice, and every such slot below the
        // last generation on it.
        &&& forall|k: int|
            0 <= k < self.free@.len() ==> (#[trigger] self.free@[k] as int) < self.slots@.len()
                && !taken(self.slots@[self.free@[k] as int])
        &&& forall|k: int, l: int|
            #![trigger self.free@[k], self.free@[l]]
            0 <= k < l < self.free@.len() ==> self.free@[k] != self.free@[l]
        &&& forall|i: int|
            0 <= i < self.slots@.len() && !taken(#[trigger] self.slots@[i])
                && self.slots@[i].generation < LAST_GENERATION ==> self.free@.contains(i as u32)
    }

    /// How many handles the table may hold.
    pub closed spec fn limit_spec(&self) -> usize {
        self.limit
    }

    /// How many handles it holds, those set aside among them.
    pub closed spec fn live_spec(&self) -> usize {
        self.live
    }

    /// How many slots it has.
    pub closed spec fn slot_count(&self) -> int {
        self.slots@.len() as int
    }

    /// How many slots are on the free list.
    pub closed spec fn free_count(&self) -> int {
        self.free@.len() as int
    }

    /// Slot `i`'s generation.
    pub closed spec fn generation_at(&self, i: int) -> u64 {
        self.slots@[i].generation
    }

    /// Slot `i` is on the free list.
    pub closed spec fn on_free_list(&self, i: int) -> bool {
        self.free@.contains(i as u32)
    }

    /// Slot `i` is retired: no handle has it, it is at the last generation, and it is off the free
    /// list, for good.
    pub closed spec fn retired(&self, i: int) -> bool {
        &&& 0 <= i < self.slots@.len()
        &&& !taken(self.slots@[i])
        &&& self.slots@[i].generation == LAST_GENERATION
        &&& !self.free@.contains(i as u32)
    }

    /// The table holds `h`, set aside or not: `h` names a slot that is full or kept, at that slot's
    /// generation.
    pub closed spec fn held(&self, h: Handle) -> bool {
        match spec_split(h) {
            None => false,
            Some((i, g)) => (i as int) < self.slots@.len() && taken(self.slots@[i as int])
                && self.slots@[i as int].generation == g,
        }
    }

    /// `h` is valid: the table holds it, and its slot is full.
    pub closed spec fn valid(&self, h: Handle) -> bool {
        self.held(h) && self.slots@[slot_of(h)].object is Some
    }

    /// `h` is set aside (ADR-0005 K3 and K4 (3)): the table holds it, its slot is kept, and it names
    /// nothing.
    pub closed spec fn is_aside(&self, h: Handle) -> bool {
        self.held(h) && self.slots@[slot_of(h)].kept
    }

    /// The object and the rights of a valid handle.
    pub closed spec fn entry_of(&self, h: Handle) -> (T, u32) {
        (self.slots@[slot_of(h)].object->0, self.slots@[slot_of(h)].rights)
    }

    /// The rights of a handle the table holds, set aside or not.
    pub closed spec fn rights_of(&self, h: Handle) -> u32 {
        self.slots@[slot_of(h)].rights
    }

    /// Slot `i` is there and full.
    pub closed spec fn full_at(&self, i: int) -> bool {
        0 <= i < self.slots@.len() && self.slots@[i].object is Some
    }

    /// Slot `i` is there, and full or kept.
    pub closed spec fn taken_at(&self, i: int) -> bool {
        0 <= i < self.slots@.len() && taken(self.slots@[i])
    }

    /// Nothing changes: the slots, the free list, the quota and the count.
    pub closed spec fn same_as(&self, other: &Self) -> bool {
        &&& self.slots@ == other.slots@
        &&& self.free@ == other.free@
        &&& self.limit == other.limit
        &&& self.live == other.live
    }

    /// Every slot of `other` but slot `i` is here as it was, and so is the quota (P2: no step touches
    /// a slot it does not name).
    pub closed spec fn keeps_others(&self, other: &Self, i: int) -> bool {
        &&& self.slots@.len() >= other.slots@.len()
        &&& self.limit == other.limit
        &&& forall|j: int| 0 <= j < other.slots@.len() && j != i ==> #[trigger] self.slots@[j] == other.slots@[j]
    }

    /// `reserve(count)` answers Limit: the quota, or the slots' bound, leaves no room for `count`
    /// (the specification's 3.10).
    pub closed spec fn reserve_refused(&self, count: usize) -> bool {
        ||| count as int > self.limit as int - self.live as int
        ||| self.slots@.len() + (if count as int > self.free@.len() {
            count as int - self.free@.len()
        } else {
            0int
        }) > MAX_HANDLES as int
    }

    /// What `insert` did when it answered `h` (the specification's 3.5): no handle had the slot that
    /// `h` names, and it was at its own generation, or new at the end; it now holds the object and
    /// the rights; nothing else changed but the count.
    pub closed spec fn inserted(&self, prev: &Self, h: Handle, object: T, rights: u32) -> bool {
        &&& self.valid(h)
        &&& self.entry_of(h) == (object, rights)
        &&& (slot_of(h) >= prev.slots@.len() || !taken(prev.slots@[slot_of(h)]))
        &&& (slot_of(h) < prev.slots@.len() ==> self.slots@[slot_of(h)].generation
            == prev.slots@[slot_of(h)].generation)
        &&& self.live == prev.live + 1
        &&& self.keeps_others(prev, slot_of(h))
        &&& self.slots@.len() <= prev.slots@.len() + 1
    }

    /// Slot `i` took 3.6's step from `prev` to here: no handle has it, and its generation moved to
    /// exactly the next and it is on the free list, or it is retired (P1: no handle to it at the
    /// generation it had is valid again).
    pub closed spec fn stepped(&self, prev: &Self, i: int) -> bool {
        &&& 0 <= i < prev.slots@.len()
        &&& i < self.slots@.len()
        &&& !taken(self.slots@[i])
        &&& prev.slots@[i].generation < LAST_GENERATION ==> self.slots@[i].generation == prev.slots@[i].generation
            + 1 && self.free@.contains(i as u32)
        &&& prev.slots@[i].generation == LAST_GENERATION ==> self.retired(i)
    }

    /// The free list as it was, with at most more after it.
    pub closed spec fn free_grows(&self, prev: &Self) -> bool {
        &&& self.free@.len() >= prev.free@.len()
        &&& forall|k: int| 0 <= k < prev.free@.len() ==> #[trigger] self.free@[k] == prev.free@[k]
    }

    /// Every slot but slot `i` is as it was, no slot has come or gone, and the free list, the quota
    /// and the count are as they were.
    pub closed spec fn changed_slot(&self, prev: &Self, i: int) -> bool {
        &&& self.slots@.len() == prev.slots@.len()
        &&& self.keeps_others(prev, i)
        &&& self.free@ == prev.free@
        &&& self.live == prev.live
    }

    /// Every slot that none of the first `n` handles of `list` names is as it was, no slot has come
    /// or gone, and the free list, the quota and the count are as they were.
    pub closed spec fn changed_slots(&self, prev: &Self, list: Seq<Handle>, n: int) -> bool {
        &&& self.slots@.len() == prev.slots@.len()
        &&& self.free@ == prev.free@
        &&& self.limit == prev.limit
        &&& self.live == prev.live
        &&& forall|j: int|
            0 <= j < prev.slots@.len() && !names_slot(list, n, j) ==> #[trigger] self.slots@[j] == prev.slots@[j]
    }

    /// What `keep` did when it succeeded (ADR-0005 K3): `h`, which was valid, is set aside with the
    /// rights it had, and nothing else changed.
    pub closed spec fn kept_for(&self, prev: &Self, h: Handle) -> bool {
        &&& prev.valid(h)
        &&& self.is_aside(h)
        &&& self.rights_of(h) == prev.rights_of(h)
        &&& self.changed_slot(prev, slot_of(h))
    }

    /// What `put_back` did when it succeeded (ADR-0005 K4 (3)): `h`, which was set aside, is valid
    /// with `object` and the rights it had (P2: none has come), and nothing else changed.
    pub closed spec fn gave_back(&self, prev: &Self, h: Handle, object: T) -> bool {
        &&& self.valid(h)
        &&& self.entry_of(h) == (object, prev.rights_of(h))
        &&& self.changed_slot(prev, slot_of(h))
    }

    /// What `take_rights` did when it succeeded (P2; ADR-0005 K4 (5)): `h` is valid still and names
    /// the object it named, exactly the rights `away` are gone from it, and nothing else changed.
    pub closed spec fn took_rights(&self, prev: &Self, h: Handle, away: u32) -> bool {
        &&& self.valid(h)
        &&& self.entry_of(h).0 == prev.entry_of(h).0
        &&& self.entry_of(h).1 == prev.entry_of(h).1 & !away
        &&& self.entry_of(h).1 & !prev.entry_of(h).1 == 0
        &&& self.changed_slot(prev, slot_of(h))
    }

    /// What `empty` did to slot `i`, which was full or kept (the specification's 3.6): no handle has
    /// it, and its generation moved to exactly the next and it went on the free list, or it is
    /// retired; nothing else changed but the count.
    pub closed spec fn emptied(&self, prev: &Self, i: int) -> bool {
        &&& 0 <= i < prev.slots@.len()
        &&& self.slots@.len() == prev.slots@.len()
        &&& !taken(self.slots@[i])
        &&& prev.slots@[i].generation < LAST_GENERATION ==> self.slots@[i].generation == prev.slots@[i].generation
            + 1 && self.free@.contains(i as u32)
        &&& prev.slots@[i].generation == LAST_GENERATION ==> self.retired(i)
        &&& self.live + 1 == prev.live
        &&& self.keeps_others(prev, i)
        &&& self.stepped(prev, i)
        &&& self.free_grows(prev)
        &&& self.free@.len() <= prev.free@.len() + 1
        &&& self.free@.len() == prev.free@.len() + 1 ==> self.free@.last() == i as u32
    }

    /// What `remove` and `remove_aside` did to the slot `h` named: it was emptied, so the table never
    /// holds `h` again.
    pub closed spec fn removed(&self, prev: &Self, h: Handle) -> bool {
        &&& self.emptied(prev, slot_of(h))
        &&& !self.held(h)
    }

    /// An empty table that holds at most `limit` handles (the process's quota, P11).
    pub fn new(limit: usize) -> (r: Self)
        ensures
            r.inv(),
            limit <= MAX_HANDLES ==> r.limit_spec() == limit,
            limit > MAX_HANDLES ==> r.limit_spec() == MAX_HANDLES,
            r.live_spec() == 0,
            r.slot_count() == 0,
            r.free_count() == 0,
    {
        Self {
            slots: Vec::new(),
            free: Vec::new(),
            limit: limit.min(MAX_HANDLES),
            live: 0,
        }
    }

    /// Handles in the table.
    pub const fn len(&self) -> (r: usize)
        ensures
            r == self.live_spec(),
    {
        self.live
    }

    /// Whether the table is empty.
    pub const fn is_empty(&self) -> (r: bool)
        ensures
            r == (self.live_spec() == 0),
    {
        self.live == 0
    }

    /// How many more handles fit.
    pub const fn free_slots(&self) -> (r: usize)
        ensures
            self.limit_spec() >= self.live_spec() ==> r == self.limit_spec() - self.live_spec(),
            self.limit_spec() < self.live_spec() ==> r == 0,
    {
        self.limit.saturating_sub(self.live)
    }

    /// Makes sure `count` further [`HandleTable::insert`]s cannot fail: a handle count over
    /// the quota is [`Error::Limit`], and memory for the slots is taken now.
    pub fn reserve(&mut self, count: usize) -> (r: Result<(), Error>)
        requires
            self.inv(),
        ensures
            final(self).same_as(old(self)),
            final(self).inv(),
            (r == Err::<(), Error>(Error::Limit)) <==> old(self).reserve_refused(count),
            r is Err ==> r->Err_0 == Error::Limit || r->Err_0 == Error::NoMemory,
    {
        proof {
            lemma_constants();
        }
        if count > self.free_slots() {
            return Err(Error::Limit);
        }
        proof {
            assert(count as int <= self.limit as int - self.live as int);
        }
        let fresh = count.saturating_sub(self.free.len());
        proof {
            assert(count as int > self.free@.len() ==> fresh as int == count as int - self.free@.len());
            assert(count as int <= self.free@.len() ==> fresh == 0);
        }
        if self.slots.len().saturating_add(fresh) > MAX_HANDLES {
            return Err(Error::Limit);
        }
        proof {
            assert(self.slots@.len() + fresh as int <= MAX_HANDLES as int);
            assert(!self.reserve_refused(count));
        }
        if self.slots.try_reserve(fresh).is_err() {
            return Err(Error::NoMemory);
        }
        self.ensure_free_room(fresh)
    }

    /// Makes room in the free list for every slot, plus `fresh` more slots, so that
    /// [`HandleTable::remove`] never allocates.
    fn ensure_free_room(&mut self, fresh: usize) -> (r: Result<(), Error>)
        requires
            self.inv(),
        ensures
            final(self).same_as(old(self)),
            final(self).inv(),
            r is Err ==> r->Err_0 == Error::NoMemory,
    {
        let want = self.slots.len().saturating_add(fresh);
        let more = want.saturating_sub(self.free.len());
        if self.free.try_reserve(more).is_err() {
            return Err(Error::NoMemory);
        }
        Ok(())
    }

    /// Adds `object` with `rights`; on failure the object is handed back.
    pub fn insert(&mut self, object: T, rights: u32) -> (r: Result<Handle, (Error, T)>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            old(self).live_spec() >= old(self).limit_spec() ==> r is Err && r->Err_0.0 == Error::Limit,
            old(self).live_spec() < old(self).limit_spec() && old(self).free_count() > 0 ==> r is Ok,
            old(self).live_spec() < old(self).limit_spec() && old(self).free_count() == 0
                && old(self).slot_count() >= MAX_HANDLES as int ==> r is Err && r->Err_0.0 == Error::Limit,
            r is Err ==> final(self).same_as(old(self)) && r->Err_0.1 == object
                && (r->Err_0.0 == Error::Limit || (r->Err_0.0 == Error::NoMemory && old(self).free_count() == 0)),
            r is Ok ==> final(self).inserted(old(self), r->Ok_0, object, rights),
    {
        proof {
            lemma_constants();
        }
        if self.live >= self.limit {
            return Err((Error::Limit, object));
        }
        let ghost before = *self;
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
                proof {
                    lemma_count_prefix(before.slots@, self.slots@, before.slots@.len() as int);
                    // No handle has the new slot, so the count is the old one.
                    assert(count_taken(self.slots@, self.slots@.len() as int) == count_taken(
                        self.slots@,
                        before.slots@.len() as int,
                    ));
                }
                self.slots.len() - 1
            },
        };
        proof {
            // No handle has the slot, it is below the end, and nothing left on the free list names it.
            if before.free@.len() > 0 {
                assert(before.free@[before.free@.len() - 1] == index as u32);
                assert(self.free@ == before.free@.drop_last());
            }
            assert(index < self.slots@.len());
            assert(!taken(self.slots@[index as int]));
        }
        let ghost mid = *self;
        let ghost filled = Slot {
            generation: mid.slots@[index as int].generation,
            object: Some(object),
            rights,
            // Not kept, since no handle has the slot.
            kept: mid.slots@[index as int].kept,
        };
        proof {
            // The table once the slot is filled, proved before the slot is borrowed (no proof may
            // read the slots while `get_mut`'s borrow lives): its count, its free list, and the
            // handle's encoding.
            let after = mid.slots@.update(index as int, filled);
            lemma_count_update(mid.slots@, index as int, filled, mid.slots@.len() as int);
            lemma_count_bound(after, after.len() as int);
            assert forall|k: int| 0 <= k < mid.free@.len() implies (#[trigger] mid.free@[k] as int) < after.len()
                && !taken(after[mid.free@[k] as int]) by {
                if before.free@.len() > 0 {
                    assert(mid.free@[k] == before.free@[k]);
                    assert(before.free@[k] != before.free@[before.free@.len() - 1]);
                }
            }
            assert forall|i: int| 0 <= i < after.len() && !taken(#[trigger] after[i])
                && after[i].generation < LAST_GENERATION implies mid.free@.contains(i as u32) by {
                assert(i != index as int);
                assert(i < before.slots@.len());
                assert(before.slots@[i] == mid.slots@[i]);
                assert(after[i] == mid.slots@[i]);
                assert(before.free@.contains(i as u32));
                let k = choose|k: int| 0 <= k < before.free@.len() && before.free@[k] == i as u32;
                if before.free@.len() > 0 {
                    assert(k != before.free@.len() - 1);
                    assert(mid.free@[k] == i as u32);
                }
            }
            lemma_join_spec(index, filled.generation);
        }
        let Some(slot) = self.slots.get_mut(index) else {
            return Err((Error::Limit, object));
        };
        slot.object = Some(object);
        slot.rights = rights;
        self.live += 1;
        Ok(join(index, slot.generation))
    }

    /// Frees the slot `index`, which is full or kept: returns its object, if it is full, and moves
    /// the slot to its next generation, so that its handle names nothing again.
    fn empty(&mut self, index: usize) -> (r: Option<T>)
        requires
            self.inv(),
            self.taken_at(index as int),
        ensures
            final(self).inv(),
            final(self).emptied(old(self), index as int),
            r == old(self).slots@[index as int].object,
    {
        let ghost before = *self;
        proof {
            lemma_constants();
            // A handle has the slot, so the count is at least 1.
            lemma_count_pos(before.slots@, index as int, before.slots@.len() as int);
        }
        let slot = self.slots.get_mut(index)?;
        let object = slot.object.take();
        slot.kept = false;
        // A slot whose generations are used up is retired: reusing it would let a stale
        // handle name a later object, which P1 rules out.
        if slot.generation < LAST_GENERATION {
            slot.generation += 1;
            proof {
                assert forall|k: int| 0 <= k < self.free@.len() implies self.free@[k] != index as u32 by {
                    assert(taken(before.slots@[index as int]));
                }
            }
            // Never grows: `insert` made room for every slot.
            self.free.push(index as u32);
        }
        self.live -= 1;
        proof {
            if before.slots@[index as int].generation < LAST_GENERATION {
                assert(self.free@[self.free@.len() - 1] == index as u32);
                assert(self.free@.contains(index as u32));
            }
            lemma_count_update(before.slots@, index as int, self.slots@[index as int], before.slots@.len() as int);
            assert(self.slots@ == before.slots@.update(index as int, self.slots@[index as int]));
            assert(!taken(self.slots@[index as int]));
            assert forall|k: int| 0 <= k < self.free@.len() implies (#[trigger] self.free@[k] as int)
                < self.slots@.len() && !taken(self.slots@[self.free@[k] as int]) by {
                if k < before.free@.len() {
                    assert(self.free@[k] == before.free@[k]);
                }
            }
            assert forall|k: int, l: int|
                #![trigger self.free@[k], self.free@[l]]
                0 <= k < l < self.free@.len() implies self.free@[k] != self.free@[l] by {
                if l < before.free@.len() {
                    assert(self.free@[k] == before.free@[k]);
                    assert(self.free@[l] == before.free@[l]);
                } else {
                    assert(self.free@[k] == before.free@[k]);
                    assert(taken(before.slots@[index as int]));
                }
            }
            assert forall|i: int| 0 <= i < self.slots@.len() && !taken(#[trigger] self.slots@[i])
                && self.slots@[i].generation < LAST_GENERATION implies self.free@.contains(i as u32) by {
                if i != index as int {
                    assert(before.slots@[i] == self.slots@[i]);
                    assert(before.free@.contains(i as u32));
                    let k = choose|k: int| 0 <= k < before.free@.len() && before.free@[k] == i as u32;
                    assert(self.free@[k] == i as u32);
                } else {
                    assert(self.free@[self.free@.len() - 1] == index as u32);
                }
            }
        }
        object
    }

    /// The index of the slot kept for `handle`, if one is. The mark is asked by name: a free slot
    /// has no object either, and its next handle is one that a program can work out.
    fn kept(&self, handle: Handle) -> (r: Option<usize>)
        requires
            self.inv(),
        ensures
            r is Some <==> self.is_aside(handle),
            r is Some ==> r->0 as int == slot_of(handle) && self.taken_at(r->0 as int),
    {
        proof {
            lemma_split_bits(handle);
        }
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
    pub fn put_back(&mut self, handle: Handle, object: T) -> (r: Result<(), T>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r is Ok <==> old(self).is_aside(handle),
            r is Err ==> final(self).same_as(old(self)) && r->Err_0 == object,
            r is Ok ==> final(self).gave_back(old(self), handle, object),
    {
        let ghost before = *self;
        proof {
            lemma_split_bits(handle);
        }
        let Some(index) = self.kept(handle) else {
            return Err(object);
        };
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(object);
        };
        slot.object = Some(object);
        slot.kept = false;
        proof {
            assert(self.slots@ == before.slots@.update(index as int, self.slots@[index as int]));
            lemma_changed_in_place(&before, self, index as int);
        }
        Ok(())
    }

    /// Frees the slot kept for `handle`, if one is, and returns whether one was. For a start that
    /// succeeded: the object is the child's. Allocates nothing, so it cannot fail.
    pub fn remove_aside(&mut self, handle: Handle) -> (r: bool)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r <==> old(self).is_aside(handle),
            !r ==> final(self).same_as(old(self)),
            r ==> final(self).removed(old(self), handle),
    {
        proof {
            lemma_split_bits(handle);
        }
        let Some(index) = self.kept(handle) else {
            return false;
        };
        self.empty(index);
        true
    }
}

impl<T: Typed> HandleTable<T> {
    /// What `get(h, need)` refuses, in its order (the specification's 3.4); none if it answers.
    pub closed spec fn get_error(&self, h: Handle, need: Need) -> Option<Error> {
        if !self.valid(h) {
            Some(Error::BadHandle)
        } else if need.object != 0 && self.entry_of(h).0.spec_type() != need.object {
            Some(Error::WrongType)
        } else if self.entry_of(h).1 & need.rights == need.rights {
            None
        } else {
            Some(Error::AccessDenied)
        }
    }

    /// Position `k` of `list` fails: its handle is refused, or it appears again later.
    pub closed spec fn bad_at(&self, list: Seq<Handle>, need: Need, k: int) -> bool {
        ||| self.get_error(list[k], need) is Some
        ||| exists|j: int| k < j < list.len() && list[j] == list[k]
    }

    /// What `check_all` answers (the specification's 3.8): the first failing position's error.
    pub closed spec fn first_bad_error(&self, list: Seq<Handle>, need: Need, k: int) -> Error {
        if self.get_error(list[k], need) is Some {
            self.get_error(list[k], need)->0
        } else {
            Error::InvalidArgs
        }
    }

    /// What `take_all` did when it answered `entries` (the specification's 3.9): every handle
    /// passed, each is gone, its entry given back in the list's order, and only the count moved.
    pub closed spec fn took_all(&self, prev: &Self, list: Seq<Handle>, need: Need, entries: Seq<(T, u32)>) -> bool {
        &&& forall|k: int| 0 <= k < list.len() ==> !#[trigger] prev.bad_at(list, need, k)
        &&& entries.len() == list.len()
        &&& forall|k: int| 0 <= k < list.len() ==> #[trigger] entries[k] == prev.entry_of(list[k])
        &&& forall|k: int| 0 <= k < list.len() ==> !self.held(#[trigger] list[k])
        &&& forall|k: int| 0 <= k < list.len() ==> #[trigger] self.stepped(prev, slot_of(list[k]))
        &&& self.live + list.len() == prev.live
        &&& self.slots@.len() == prev.slots@.len()
        &&& self.limit == prev.limit
    }

    /// The object behind `handle` and its rights, if the handle is valid and meets `need`. The
    /// object type is checked before the rights, in the order a decoder checks a received
    /// handle (`docs/spec/VIDL.md` §7.5).
    pub fn get(&self, handle: Handle, need: Need) -> (r: Result<(&T, u32), Error>)
        requires
            self.inv(),
        ensures
            r is Err ==> self.get_error(handle, need) == Some(r->Err_0),
            r is Ok ==> self.get_error(handle, need) is None && *r->Ok_0.0 == self.entry_of(handle).0
                && r->Ok_0.1 == self.entry_of(handle).1,
    {
        proof {
            lemma_split_bits(handle);
        }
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
            },
            _ => Err(Error::BadHandle),
        }
    }

    /// Removes `handle` if it meets `need`, returning its object and rights.
    pub fn remove(&mut self, handle: Handle, need: Need) -> (r: Result<(T, u32), Error>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r is Err ==> old(self).get_error(handle, need) == Some(r->Err_0) && final(self).same_as(old(self)),
            r is Ok ==> old(self).get_error(handle, need) is None && r->Ok_0 == old(self).entry_of(handle)
                && final(self).removed(old(self), handle),
    {
        proof {
            lemma_split_bits(handle);
        }
        let (index, rights) = self.named(handle, need)?;
        let object = self.empty(index).ok_or(Error::BadHandle)?;
        Ok((object, rights))
    }

    /// The index of the full slot that `handle` names, which must meet `need`, and the handle's
    /// rights: for the methods that change the slot.
    fn named(&self, handle: Handle, need: Need) -> (r: Result<(usize, u32), Error>)
        requires
            self.inv(),
        ensures
            r is Err ==> self.get_error(handle, need) == Some(r->Err_0),
            r is Ok ==> self.get_error(handle, need) is None && r->Ok_0.0 as int == slot_of(handle) && self.full_at(
                r->Ok_0.0 as int,
            ) && r->Ok_0.1 == self.rights_of(handle),
    {
        proof {
            lemma_split_bits(handle);
        }
        let (_, rights) = self.get(handle, need)?;
        let (index, _) = split(handle).ok_or(Error::BadHandle)?;
        let index = nospec::index(index, self.slots.len()).ok_or(Error::BadHandle)?;
        Ok((index, rights))
    }

    /// Takes the rights `away` from `handle`, which must meet `need`, where it stands: its value
    /// and its object stay. The creator's handle to a process loses `write` this way once the
    /// process has started (ADR-0005 K4 (5)).
    pub fn take_rights(&mut self, handle: Handle, need: Need, away: u32) -> (r: Result<(), Error>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r is Err ==> old(self).get_error(handle, need) == Some(r->Err_0) && final(self).same_as(old(self)),
            r is Ok ==> old(self).get_error(handle, need) is None && final(self).took_rights(
                old(self),
                handle,
                away,
            ),
    {
        let ghost before = *self;
        proof {
            lemma_split_bits(handle);
        }
        let (index, rights) = self.named(handle, need)?;
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(Error::BadHandle);
        };
        slot.rights = rights & !away;
        proof {
            lemma_away(rights, away);
            assert(self.slots@ == before.slots@.update(index as int, self.slots@[index as int]));
            lemma_changed_in_place(&before, self, index as int);
        }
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
    #[verifier::loop_isolation(false)]
    pub fn check_all(&self, list: &[Handle], need: Need) -> (r: Result<(), Error>)
        requires
            self.inv(),
        ensures
            r is Ok <==> forall|k: int| 0 <= k < list@.len() ==> !#[trigger] self.bad_at(list@, need, k),
            r is Err ==> exists|k: int|
                0 <= k < list@.len() && #[trigger] self.bad_at(list@, need, k) && (forall|k2: int|
                    0 <= k2 < k ==> !#[trigger] self.bad_at(list@, need, k2)) && r->Err_0
                    == self.first_bad_error(list@, need, k),
    {
        for i in 0..list.len()
            invariant
                forall|k: int| 0 <= k < i ==> !#[trigger] self.bad_at(list@, need, k),
        {
            let Some(&handle) = list.get(i) else {
                break;
            };
            proof {
                if self.get_error(handle, need) is Some {
                    assert(self.bad_at(list@, need, i as int));
                }
            }
            self.get(handle, need)?;
            for j in i + 1..list.len()
                invariant
                    i < list@.len(),
                    handle == list@[i as int],
                    self.get_error(handle, need) is None,
                    forall|k: int| 0 <= k < i ==> !#[trigger] self.bad_at(list@, need, k),
                    forall|j2: int| i < j2 < j ==> list@[j2] != handle,
            {
                if matches!(list.get(j), Some(&later) if later == handle) {
                    proof {
                        assert(self.bad_at(list@, need, i as int));
                    }
                    return Err(Error::InvalidArgs);
                }
            }
            proof {
                assert(!self.bad_at(list@, need, i as int));
            }
        }
        Ok(())
    }

    /// Moves every handle in `list` out of the table, or none of them: each must be valid
    /// and distinct and meet `need`.
    #[verifier::loop_isolation(false)]
    pub fn take_all(&mut self, list: &[Handle], need: Need) -> (r: Result<Vec<(T, u32)>, Error>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r is Err ==> final(self).same_as(old(self)),
            r is Err && r->Err_0 != Error::NoMemory ==> exists|k: int|
                0 <= k < list@.len() && #[trigger] old(self).bad_at(list@, need, k),
            r is Ok ==> final(self).took_all(old(self), list@, need, r->Ok_0@),
    {
        self.check_all(list, need)?;
        let mut taken = Vec::new();
        if taken.try_reserve_exact(list.len()).is_err() {
            return Err(Error::NoMemory);
        }
        let ghost before = *self;
        proof {
            assert forall|k: int| 0 <= k < list@.len() implies before.valid(#[trigger] list@[k]) && before.slots@[slot_of(
                list@[k],
            )] == before.slots@[slot_of(list@[k])] by {
                assert(!before.bad_at(list@, need, k));
            }
        }
        for i in 0..list.len()
            invariant
                self.inv(),
                forall|k: int| 0 <= k < list@.len() ==> !#[trigger] before.bad_at(list@, need, k),
                taken@.len() == i,
                forall|k: int| 0 <= k < i ==> #[trigger] taken@[k] == before.entry_of(list@[k]),
                forall|k: int| 0 <= k < i ==> !self.held(#[trigger] list@[k]),
                forall|k: int| 0 <= k < i ==> #[trigger] self.stepped(&before, slot_of(list@[k])),
                forall|k: int|
                    i <= k < list@.len() ==> self.valid(#[trigger] list@[k]) && self.entry_of(list@[k])
                        == before.entry_of(list@[k]) && self.slots@[slot_of(list@[k])] == before.slots@[slot_of(
                        list@[k],
                    )],
                self.live_spec() + i == before.live_spec(),
                self.slot_count() == before.slot_count(),
                self.limit_spec() == before.limit_spec(),
        {
            let Some(&handle) = list.get(i) else {
                break;
            };
            let ghost prior = *self;
            proof {
                lemma_split_bits(handle);
                assert(!before.bad_at(list@, need, i as int));
                assert(prior.get_error(handle, need) == before.get_error(handle, need));
            }
            taken.push(self.remove(handle, need)?);
            proof {
                assert forall|k: int| i < k < list@.len() implies self.valid(#[trigger] list@[k])
                    && self.entry_of(list@[k]) == before.entry_of(list@[k]) && self.slots@[slot_of(list@[k])]
                    == before.slots@[slot_of(list@[k])] by {
                    lemma_split_bits(list@[k]);
                    assert(!before.bad_at(list@, need, i as int));
                    assert(list@[k] != handle);
                    lemma_held_distinct_slots(&prior, list@[k], handle);
                }
                assert forall|k: int| 0 <= k <= i implies !self.held(#[trigger] list@[k]) by {
                    if k < i && slot_of(list@[k]) != slot_of(handle) {
                        assert(!prior.held(list@[k]));
                    }
                }
                assert forall|k: int| 0 <= k <= i implies #[trigger] self.stepped(&before, slot_of(list@[k])) by {
                    if k < i {
                        // An earlier slot: another slot than this one, which the remove left alone.
                        assert(!before.bad_at(list@, need, k));
                        assert(list@[k] != handle);
                        lemma_held_distinct_slots(&before, list@[k], handle);
                        lemma_split_bits(list@[k]);
                        assert(prior.stepped(&before, slot_of(list@[k])));
                        lemma_stepped_kept(&prior, self, &before, slot_of(list@[k]), slot_of(handle));
                    } else {
                        // This one: 3.6's step from `prior`, whose slot is `before`'s.
                        assert(prior.slots@[slot_of(handle)] == before.slots@[slot_of(handle)]);
                    }
                }
            }
        }
        Ok(taken)
    }

    /// What `set_aside` did when it answered `given` (ADR-0005 K3): every handle passed, each is set
    /// aside with the rights it had, `given` holds each one's object and rights in the list's order,
    /// and nothing else changed.
    pub closed spec fn put_aside(&self, prev: &Self, list: Seq<Handle>, need: Need, given: Seq<(T, u32)>) -> bool {
        &&& forall|k: int| 0 <= k < list.len() ==> !#[trigger] prev.bad_at(list, need, k)
        &&& given.len() == list.len()
        &&& forall|k: int| 0 <= k < list.len() ==> #[trigger] given[k] == prev.entry_of(list[k])
        &&& forall|k: int|
            0 <= k < list.len() ==> self.is_aside(#[trigger] list[k]) && self.rights_of(list[k]) == prev.rights_of(
                list[k],
            )
        &&& self.changed_slots(prev, list, list.len() as int)
    }

    /// Sets `handle` aside, which must meet `need`: takes its object out, with a copy of its
    /// rights, and keeps its slot.
    fn keep(&mut self, handle: Handle, need: Need) -> (r: Result<(T, u32), Error>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r is Err ==> old(self).get_error(handle, need) == Some(r->Err_0) && final(self).same_as(old(self)),
            r is Ok ==> old(self).get_error(handle, need) is None && r->Ok_0 == old(self).entry_of(handle)
                && final(self).kept_for(old(self), handle),
    {
        let ghost before = *self;
        proof {
            lemma_split_bits(handle);
        }
        let (index, rights) = self.named(handle, need)?;
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(Error::BadHandle);
        };
        let object = slot.object.take().ok_or(Error::BadHandle)?;
        slot.kept = true;
        proof {
            assert(self.slots@ == before.slots@.update(index as int, self.slots@[index as int]));
            lemma_changed_in_place(&before, self, index as int);
        }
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
    #[verifier::loop_isolation(false)]
    pub fn set_aside(&mut self, list: &[Handle], need: Need) -> (r: Result<Vec<(T, u32)>, Error>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            r is Err ==> final(self).same_as(old(self)),
            r is Err && r->Err_0 != Error::NoMemory ==> exists|k: int|
                0 <= k < list@.len() && #[trigger] old(self).bad_at(list@, need, k),
            r is Ok ==> final(self).put_aside(old(self), list@, need, r->Ok_0@),
    {
        self.check_all(list, need)?;
        let mut given = Vec::new();
        if given.try_reserve_exact(list.len()).is_err() {
            return Err(Error::NoMemory);
        }
        let ghost before = *self;
        proof {
            assert forall|k: int| 0 <= k < list@.len() implies before.valid(#[trigger] list@[k]) by {
                assert(!before.bad_at(list@, need, k));
            }
        }
        for i in 0..list.len()
            invariant
                self.inv(),
                forall|k: int| 0 <= k < list@.len() ==> !#[trigger] before.bad_at(list@, need, k),
                self.changed_slots(&before, list@, i as int),
                given@.len() == i,
                forall|k: int| 0 <= k < i ==> #[trigger] given@[k] == before.entry_of(list@[k]),
                forall|k: int|
                    0 <= k < i ==> self.is_aside(#[trigger] list@[k]) && self.rights_of(list@[k]) == before.rights_of(
                        list@[k],
                    ),
                forall|k: int|
                    i <= k < list@.len() ==> self.valid(#[trigger] list@[k]) && self.entry_of(list@[k])
                        == before.entry_of(list@[k]),
        {
            let Some(&handle) = list.get(i) else {
                break;
            };
            let ghost prior = *self;
            proof {
                lemma_split_bits(handle);
                assert(!before.bad_at(list@, need, i as int));
                // So `keep` does not refuse: with some handles set aside already, none is refused.
                assert(prior.get_error(handle, need) == before.get_error(handle, need));
            }
            // `check_all` found each handle good, and no two alike, so this refuses none.
            given.push(self.keep(handle, need)?);
            proof {
                assert forall|k: int| 0 <= k <= i implies self.is_aside(#[trigger] list@[k])
                    && self.rights_of(list@[k]) == before.rights_of(list@[k]) by {
                    if k < i {
                        assert(!before.bad_at(list@, need, k));
                        assert(list@[k] != handle);
                        lemma_split_bits(list@[k]);
                        lemma_held_distinct_slots(&prior, list@[k], handle);
                    }
                }
                assert forall|k: int| i < k < list@.len() implies self.valid(#[trigger] list@[k])
                    && self.entry_of(list@[k]) == before.entry_of(list@[k]) by {
                    assert(!before.bad_at(list@, need, i as int));
                    assert(list@[k] != handle);
                    lemma_split_bits(list@[k]);
                    lemma_held_distinct_slots(&prior, list@[k], handle);
                }
                assert forall|j: int|
                    0 <= j < before.slots@.len() && !names_slot(list@, i + 1, j) implies #[trigger] self.slots@[j]
                    == before.slots@[j] by {
                    lemma_other_slot(list@, i as int, j);
                    assert(prior.slots@[j] == before.slots@[j]);
                }
            }
        }
        Ok(given)
    }
}

impl<T: Typed + Clone> HandleTable<T> {
    /// What `duplicate` did when it answered `h` (the specification's 3.7): a new handle with
    /// `new_rights`, a subset of the original's (P2), the original as it was, and nothing else
    /// changed but the count.
    pub closed spec fn duplicated(&self, prev: &Self, handle: Handle, h: Handle, new_rights: u32) -> bool {
        &&& self.valid(h)
        &&& self.entry_of(h).1 == new_rights
        &&& new_rights & prev.entry_of(handle).1 == new_rights
        &&& self.valid(handle)
        &&& self.entry_of(handle) == prev.entry_of(handle)
        &&& self.live == prev.live + 1
        &&& self.keeps_others(prev, slot_of(h))
    }

    /// A new handle to the same object with `new_rights`, which must be a subset of the
    /// original's; the original must meet `need` (the `duplicate` right, for a system call).
    pub fn duplicate(&mut self, handle: Handle, need: Need, new_rights: u32) -> (r: Result<Handle, Error>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            old(self).get_error(handle, need) is Some ==> r == Err::<Handle, Error>(
                old(self).get_error(handle, need)->0,
            ) && final(self).same_as(old(self)),
            old(self).get_error(handle, need) is None && new_rights & !old(self).entry_of(handle).1 != 0
                ==> r == Err::<Handle, Error>(Error::InvalidArgs) && final(self).same_as(old(self)),
            r is Err ==> final(self).same_as(old(self)),
            r is Ok ==> old(self).get_error(handle, need) is None && final(self).duplicated(
                old(self),
                handle,
                r->Ok_0,
                new_rights,
            ),
    {
        proof {
            lemma_split_bits(handle);
        }
        let (object, old) = self.get(handle, need)?;
        if new_rights & !old != 0 {
            return Err(Error::InvalidArgs);
        }
        proof {
            assert(new_rights & !old == 0u32 ==> new_rights & old == new_rights) by (bit_vector);
        }
        let copy = object.clone();
        match self.insert(copy, new_rights) {
            Ok(new) => Ok(new),
            Err((e, _)) => Err(e),
        }
    }
}

} // verus!
