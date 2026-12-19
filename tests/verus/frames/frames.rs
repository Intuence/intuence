//! A copy of the frame allocator's bitmap operations, from `framekernel/frame/src/frames.rs`, with
//! Verus's proofs of them for every size (CLAUDE.md §73; owner items 366 and 561; TASKS item 149,
//! stage 1, to the specification the Founder session accepted on 2026-12-17).
//!
//! It is not part of any build. `.github/ci/verus.sh` checks it with Verus, in CI only (owner item
//! 366), with `--no-cheating`. `intuence-frame`'s drift test (`framekernel/frame/src/verus_drift.rs`),
//! which `cargo xtask check` runs on every change, fails when the copy's executable code, the
//! struct's fields, the constants, the error type or the stubs differ from the real ones, once
//! Verus's ghost code (clauses, `proof` blocks, ghost bindings, `#[verifier::…]` attributes, and
//! spec and proof functions) is taken out by its fixed rule.
//!
//! **The trusted base** (`#[verus::trusted]`, and the closed list in `tests/verus/check.py`):
//! - `allocatable`'s body: stage 1 takes its answer, A(f), as an assumption (the specification's
//!   section 2); `owned`, A's uninterpreted part, states nothing about it. Stage 2 proves it.
//! - `u64::div_ceil`'s specification, as the Rust documentation states it (D1). The drift test's
//!   host test checks it against the real function.
//! - `kept` and `reserved_frames` are outside Verus (`external`): only `allocatable`'s body calls them.
//! Beside them, Verus's own trusted base: Verus, Z3, and vstd's specifications of the standard
//! functions the code calls.
//!
//! **What is proved:** for every size, the invariant (I1 cover, I2 accounting, I3 ownership) is kept
//! by every method below, and each method's contract holds, with no overflow, no index out of bounds,
//! no panic, and every loop ending.
use vstd::prelude::*;
use vstd::arithmetic::div_mod::{
    lemma_fundamental_div_mod, lemma_mod_bound, lemma_mod_multiples_basic, lemma_mod_multiples_vanish,
    lemma_small_mod,
};
use vstd::arithmetic::mul::{lemma_mul_inequality, lemma_mul_strict_inequality_converse};

verus! {

/// The parts of `intuence-boot-info` that the copied lines name (boot/info/src/lib.rs and cit.rs),
/// so that they name them as the real ones do. The drift test compares each with its original.
mod intuence_boot_info {
    pub const MAX_CIT_ROOTS: usize = 8;

    #[verus::trusted]
    pub struct MemoryRegion {
        pub base: u64,
        pub pages: u64,
        pub kind: u32,
        pub reserved: u32,
    }

    #[verus::trusted]
    #[repr(u32)]
    pub enum RegionKind {
        Usable = 1,
        Reserved = 2,
        AcpiReclaimable = 3,
        AcpiNvs = 4,
        Mmio = 5,
        KernelImage = 6,
        BootInfo = 7,
        KernelStack = 8,
        LoaderReclaimable = 9,
        RuntimeCode = 10,
        RuntimeData = 11,
        Unusable = 12,
        Persistent = 13,
        SpecificPurpose = 14,
        HotPluggable = 15,
        Unaccepted = 16,
        FirmwareOther = 17,
    }
}

use intuence_boot_info::{MemoryRegion, RegionKind};

// ------------------------------------------------------------------ the trusted base

/// The standard library's `u64::div_ceil`, as its documentation states it: the quotient rounded up,
/// and a panic for a divisor of zero, which this `requires` refuses (TASKS item 149, D1). The drift
/// test's host test checks it against the real function.
#[verus::trusted]
pub assume_specification[ u64::div_ceil ](x: u64, y: u64) -> (r: u64)
    requires
        y > 0,
    ensures
        r as int == (x as int + y as int - 1) / (y as int),
;

/// A's part that stage 1 leaves unknown: a predicate of what `allocatable` reads, with no axiom
/// about it (the specification's section 2).
#[verus::trusted]
pub uninterp spec fn owned(
    regions: Seq<MemoryRegion>,
    reclaimed: u32,
    reserved: Seq<(u64, u64)>,
    kept: Seq<(u64, u64)>,
    kept_count: usize,
    frame: int,
) -> bool;

// ------------------------------------------------------------------ the model

/// Bit `c` of word `j` of `w` is set: frame `64 j + c` is used.
pub open spec fn bit_of(w: Seq<u64>, j: int, c: int) -> bool {
    w[j] & (1u64 << (c as u64)) != 0u64
}

/// Frame `f` is free in the bitmap `w` of an allocator of `frames` frames: below `frames`, inside
/// the bitmap, and its bit clear. A frame at or past `frames` is never free, whatever its bit.
pub open spec fn free_in(w: Seq<u64>, frames: int, f: int) -> bool {
    0 <= f < frames && f / 64 < w.len() && !bit_of(w, f / 64, f % 64)
}

/// How many frames below `n` are free.
pub open spec fn count_free(w: Seq<u64>, frames: int, n: int) -> nat
    decreases n,
{
    if n <= 0 {
        0
    } else {
        count_free(w, frames, n - 1) + if free_in(w, frames, n - 1) {
            1nat
        } else {
            0nat
        }
    }
}

/// `b` is `a` with every bit of frames `lo..hi` set (`used`) or clear, and every other bit as it
/// was, the bits past the last frame and past the last word's frames included.
pub open spec fn bits_set(a: Seq<u64>, b: Seq<u64>, lo: int, hi: int, used: bool) -> bool {
    &&& a.len() == b.len()
    &&& forall|j: int, c: int|
        0 <= j < a.len() && 0 <= c < 64 ==> #[trigger] bit_of(b, j, c) == if lo <= j * 64 + c < hi {
            used
        } else {
            bit_of(a, j, c)
        }
}

/// Word `j` holds no free frame.
pub open spec fn no_free_word(w: Seq<u64>, frames: int, j: int) -> bool {
    forall|f: int| f / 64 == j ==> !#[trigger] free_in(w, frames, f)
}

/// The word index a scan of `m` words reaches at its `k`th step from word `start`.
pub open spec fn rot(start: int, k: int, m: int) -> int {
    (start + k) % m
}

/// Every frame of `s..s + c` is free.
pub open spec fn run_free(w: Seq<u64>, frames: int, s: int, c: int) -> bool {
    forall|f: int| s <= f < s + c ==> #[trigger] free_in(w, frames, f)
}

/// `allocate_run`'s alignment, in frames: `align.max(1)`.
pub open spec fn step(align: u64) -> int {
    if align == 0 {
        1
    } else {
        align as int
    }
}

// ------------------------------------------------------------------ lemmas

/// Setting or clearing bit `b` of `w` changes bit `b` alone.
proof fn lemma_bit_change(w: u64, b: u64, c: u64)
    by (bit_vector)
    requires
        b < 64,
        c < 64,
    ensures
        ((w | (1u64 << b)) & (1u64 << c) != 0u64) == (c == b || w & (1u64 << c) != 0u64),
        ((w & !(1u64 << b)) & (1u64 << c) != 0u64) == (c != b && w & (1u64 << c) != 0u64),
{
}

/// A word with every bit set has none clear.
proof fn lemma_full(c: u64)
    by (bit_vector)
    requires
        c < 64,
    ensures
        u64::MAX & (1u64 << c) != 0u64,
{
}

/// A word that is not all ones has a clear bit, and `(!w >> j) & 1` is 1 exactly when bit `j` of
/// `w` is clear.
proof fn lemma_not_bits(w: u64, j: u64)
    by (bit_vector)
    requires
        j < 64,
    ensures
        (((!w) >> j) & 1u64 == 1u64) == (w & (1u64 << j) == 0u64),
        (((!w) >> j) & 1u64 == 0u64) == (w & (1u64 << j) != 0u64),
{
}

proof fn lemma_not_full(w: u64)
    by (bit_vector)
    requires
        w != u64::MAX,
    ensures
        !w != 0u64,
{
}

/// The count changes only by what changes at frame `g`.
proof fn lemma_count_one(a: Seq<u64>, b: Seq<u64>, frames: int, n: int, g: int)
    requires
        forall|f: int| 0 <= f < n && f != g ==> #[trigger] free_in(a, frames, f) == free_in(b, frames, f),
    ensures
        count_free(b, frames, n) as int == count_free(a, frames, n) as int - (if 0 <= g < n && free_in(a, frames, g) {
            1int
        } else {
            0int
        }) + (if 0 <= g < n && free_in(b, frames, g) {
            1int
        } else {
            0int
        }),
    decreases n,
{
    if n > 0 {
        lemma_count_one(a, b, frames, n - 1, g);
    }
}

/// No more frames below `n` are free than there are.
proof fn lemma_count_bound(w: Seq<u64>, frames: int, n: int)
    requires
        0 <= n,
    ensures
        count_free(w, frames, n) <= n,
    decreases n,
{
    if n > 0 {
        lemma_count_bound(w, frames, n - 1);
    }
}

/// A free frame below `n` is counted.
proof fn lemma_count_pos(w: Seq<u64>, frames: int, n: int, f: int)
    requires
        0 <= f < n,
        free_in(w, frames, f),
    ensures
        count_free(w, frames, n) >= 1,
    decreases n,
{
    if f < n - 1 {
        lemma_count_pos(w, frames, n - 1, f);
    }
}

/// A count of 0 means no frame below `n` is free.
proof fn lemma_count_zero(w: Seq<u64>, frames: int, n: int, f: int)
    requires
        count_free(w, frames, n) == 0,
        0 <= f < n,
    ensures
        !free_in(w, frames, f),
{
    if free_in(w, frames, f) {
        lemma_count_pos(w, frames, n, f);
    }
}

/// A run of `c` free frames below `n` means at least `c` frames below `n` are free.
proof fn lemma_count_run(w: Seq<u64>, frames: int, n: int, s: int, c: int)
    requires
        0 <= s,
        0 <= c,
        s + c <= n,
        run_free(w, frames, s, c),
    ensures
        count_free(w, frames, n) >= c,
    decreases n,
{
    if n > 0 && c > 0 {
        if n - 1 < s + c {
            // Frame n - 1 is the run's last: the rest of the run is below it.
            assert(free_in(w, frames, n - 1));
            assert forall|f: int| s <= f < s + (c - 1) implies #[trigger] free_in(w, frames, f) by {
                assert(free_in(w, frames, f));
            }
            lemma_count_run(w, frames, n - 1, s, c - 1);
        } else {
            lemma_count_run(w, frames, n - 1, s, c);
        }
    }
}

/// Every index below `m` is `(start + k) % m` for some `k` below `m`: a scan of `m` words from any
/// word visits each.
proof fn lemma_rotation(start: int, m: int, j: int) -> (k: int)
    requires
        0 <= start,
        0 < m,
        0 <= j < m,
    ensures
        0 <= k < m,
        rot(start, k, m) == j,
{
    let q = start / m;
    let s = start % m;
    lemma_fundamental_div_mod(start, m);
    lemma_mod_bound(start, m);
    lemma_small_mod(j as nat, m as nat);
    if j >= s {
        let k = j - s;
        assert(start + k == m * q + j);
        lemma_mod_multiples_vanish(q, j, m);
        k
    } else {
        let k = j + m - s;
        assert(m * (q + 1) == m * q + m) by (nonlinear_arith);
        assert(start + k == m * (q + 1) + j);
        lemma_mod_multiples_vanish(q + 1, j, m);
        k
    }
}

/// The first multiple of `a` above `u`, `ceil((u + 1) / a) * a`, is above `u` and at most `u + a`;
/// it is `a` itself when `a` is above `u`.
proof fn lemma_next_aligned(u: int, a: int)
    requires
        0 <= u,
        1 <= a,
    ensures
        u < (u + a) / a * a <= u + a,
        u < a ==> (u + a) / a * a == a,
{
    let n = (u + a) / a;
    let r = (u + a) % a;
    lemma_fundamental_div_mod(u + a, a);
    lemma_mod_bound(u + a, a);
    assert(n * a == a * n) by (nonlinear_arith);
    if u < a {
        assert(n == 1) by (nonlinear_arith)
            requires
                u + a == a * n + r,
                0 <= r < a,
                0 <= u < a,
        ;
    }
}

/// A multiple of `a` below the first multiple of `a` above `u` is at most `u`.
proof fn lemma_aligned_below(u: int, a: int, s: int)
    requires
        0 <= u,
        1 <= a,
        0 <= s,
        s % a == 0,
        s < (u + a) / a * a,
    ensures
        s <= u,
{
    let n = (u + a) / a;
    lemma_fundamental_div_mod(u + a, a);
    lemma_mod_bound(u + a, a);
    lemma_fundamental_div_mod(s, a);
    let t = s / a;
    assert(t * a == a * t) by (nonlinear_arith);
    assert(n * a == a * n) by (nonlinear_arith);
    lemma_mul_strict_inequality_converse(t, n, a);
    lemma_mul_inequality(t, n - 1, a);
    assert((n - 1) * a == n * a - a) by (nonlinear_arith);
}

/// `free_in` after a change of bits `lo..hi`.
proof fn lemma_free_after(a: Seq<u64>, b: Seq<u64>, frames: int, lo: int, hi: int, used: bool, f: int)
    requires
        bits_set(a, b, lo, hi, used),
    ensures
        lo <= f < hi ==> free_in(b, frames, f) == (0 <= f < frames && f / 64 < a.len() && !used),
        !(lo <= f < hi) ==> free_in(b, frames, f) == free_in(a, frames, f),
{
    if 0 <= f && f / 64 < a.len() {
        assert(bit_of(b, f / 64, f % 64) == if lo <= (f / 64) * 64 + f % 64 < hi {
            used
        } else {
            bit_of(a, f / 64, f % 64)
        });
    }
}

/// Two changes of neighbouring frames' bits make one.
proof fn lemma_bits_join(a: Seq<u64>, b: Seq<u64>, c: Seq<u64>, lo: int, mid: int, hi: int, used: bool)
    requires
        lo <= mid <= hi,
        bits_set(a, b, lo, mid, used),
        bits_set(b, c, mid, hi, used),
    ensures
        bits_set(a, c, lo, hi, used),
{
    assert forall|j: int, k: int| 0 <= j < a.len() && 0 <= k < 64 implies #[trigger] bit_of(c, j, k) == if lo <= j * 64 + k < hi {
        used
    } else {
        bit_of(a, j, k)
    } by {
        assert(bit_of(c, j, k) == if mid <= j * 64 + k < hi {
            used
        } else {
            bit_of(b, j, k)
        });
        assert(bit_of(b, j, k) == if lo <= j * 64 + k < mid {
            used
        } else {
            bit_of(a, j, k)
        });
    }
}

/// No change of bits at all.
proof fn lemma_bits_none(a: Seq<u64>, lo: int, used: bool)
    ensures
        bits_set(a, a, lo, lo, used),
{
}

/// Frame `lowest` is the first of `lo..hi` that `p` refuses, or `hi` if none does.
pub open spec fn first_not_owned(al: &FrameAllocator, lo: int, hi: int) -> int
    decreases hi - lo,
{
    if lo >= hi {
        hi
    } else if !al.a(lo) {
        lo
    } else {
        first_not_owned(al, lo + 1, hi)
    }
}

/// The first free frame of `lo..hi`, or `hi` if none is.
pub open spec fn first_free(al: &FrameAllocator, lo: int, hi: int) -> int
    decreases hi - lo,
{
    if lo >= hi {
        hi
    } else if al.is_free_spec(lo) {
        lo
    } else {
        first_free(al, lo + 1, hi)
    }
}

proof fn lemma_first_not_owned(al: &FrameAllocator, lo: int, hi: int, x: int)
    requires
        lo <= x <= hi,
        forall|g: int| lo <= g < x ==> #[trigger] al.a(g),
        x < hi ==> !al.a(x),
    ensures
        first_not_owned(al, lo, hi) == x,
    decreases x - lo,
{
    if lo < x {
        lemma_first_not_owned(al, lo + 1, hi, x);
    }
}

proof fn lemma_first_free(al: &FrameAllocator, lo: int, hi: int, x: int)
    requires
        lo <= x <= hi,
        forall|g: int| lo <= g < x ==> !#[trigger] al.is_free_spec(g),
        x < hi ==> al.is_free_spec(x),
    ensures
        first_free(al, lo, hi) == x,
    decreases x - lo,
{
    if lo < x {
        lemma_first_free(al, lo + 1, hi, x);
    }
}

// ------------------------------------------------------------------ the copied code

/// Frame size.
#[verus::trusted]
pub const FRAME: u64 = 4096;
const BITS: u64 = 64;

/// Why the allocator refused something.
pub enum FrameError {
    /// The bitmap has fewer words than the usable memory needs.
    BitmapTooSmall {
        /// Words needed.
        needed: u64,
        /// Words provided.
        provided: u64,
    },
    /// An address is not 4 KiB aligned.
    Misaligned(u64),
    /// An address is frame 0, which is never handed out (so no allocation is the null address)
    /// and is refused before its ownership is checked, or lies beyond the memory the bitmap
    /// covers. For a run: its first address, when the run starts at frame 0, its end overflows,
    /// or it ends past the bitmap.
    OutOfRange(u64),
    /// The frame is already free.
    DoubleFree(u64),
    /// A run of zero frames was asked for.
    EmptyRun,
    /// The frame lies inside the bitmap but was never allocatable (outside every `Usable`
    /// region and every region [`FrameAllocator::reclaim`] took over, or reserved, or kept by
    /// [`FrameAllocator::reclaim_except`]), so freeing it would hand out memory the allocator does
    /// not own. Frame 0 is [`Self::OutOfRange`].
    NotAllocatable(u64),
    /// More reserved ranges than [`MAX_RESERVED`].
    TooManyReserved,
}

/// Most reserved ranges [`FrameAllocator::new`] accepts.
pub const MAX_RESERVED: usize = 8;
/// Most ranges [`FrameAllocator::reclaim_except`] keeps: an image and its page hashes for each
/// entry the boot info may have.
pub const MAX_KEPT: usize = 2 * intuence_boot_info::MAX_CIT_ROOTS;

/// The frames a reserved range `(base, pages)` touches: from the frame holding `base` to the
/// frame holding its last byte. A range need not start on a frame boundary, and every frame
/// it touches is reserved whole, so no byte of it is ever handed out (TASKS item 143, F-2).
/// A range of no pages touches none.
#[verus::trusted]
#[verifier::external]
const fn reserved_frames(base: u64, pages: u64) -> core::ops::Range<u64> {
    if pages == 0 {
        return 0..0;
    }
    let end = base.saturating_add(pages.saturating_mul(FRAME));
    base / FRAME..end.div_ceil(FRAME)
}

/// A bitmap allocator of 4 KiB physical frames.
pub struct FrameAllocator<'a> {
    bitmap: &'a mut [u64],
    regions: &'a [MemoryRegion],
    /// Region kinds, besides `Usable`, returned by [`Self::reclaim`] (bit = kind value).
    reclaimed: u32,
    reserved: [(u64, u64); MAX_RESERVED],
    /// What [`Self::reclaim_except`] keeps: the first `kept_count` ranges.
    kept: [(u64, u64); MAX_KEPT],
    kept_count: usize,
    frames: u64,
    next: u64,
    free: u64,
}

impl<'a> FrameAllocator<'a> {
    /// The bitmap's words, the free count, the next-fit cursor and the frames: the fields, for the
    /// public methods' clauses, which may not name private fields.
    pub closed spec fn words(&self) -> Seq<u64> {
        self.bitmap@
    }

    pub closed spec fn free_spec(&self) -> u64 {
        self.free
    }

    pub closed spec fn next_spec(&self) -> u64 {
        self.next
    }

    pub closed spec fn frames_spec(&self) -> u64 {
        self.frames
    }

    /// Frame `f` is free (the specification's section 0).
    pub closed spec fn is_free_spec(&self, f: int) -> bool {
        free_in(self.bitmap@, self.frames as int, f)
    }

    /// A(f): what `allocatable` answers (the specification's section 2). Its unknown part is
    /// `owned`; frame 0 is never A's.
    #[verus::trusted]
    pub closed spec fn a(&self, f: int) -> bool {
        f != 0 && owned(self.regions@, self.reclaimed, self.reserved@, self.kept@, self.kept_count, f)
    }

    /// I1, cover: a bit for every frame, and every frame's address within 64 bits. The bitmap's
    /// length fits a `usize`, as every slice's does, so that a word's index cast to `usize` is
    /// exact.
    pub closed spec fn cover(&self) -> bool {
        &&& self.frames as int * 4096 <= u64::MAX as int
        &&& self.frames as int <= self.bitmap@.len() * 64
        &&& self.bitmap@.len() <= usize::MAX as int
    }

    /// I1 and I2, accounting: `free` counts the free frames.
    pub closed spec fn counts(&self) -> bool {
        &&& self.cover()
        &&& self.free as int == count_free(self.bitmap@, self.frames as int, self.frames as int)
    }

    /// The invariant: I1, I2, and I3, ownership: every free frame is A's.
    pub closed spec fn inv(&self) -> bool {
        &&& self.counts()
        &&& forall|f: int| #[trigger] free_in(self.bitmap@, self.frames as int, f) ==> self.a(f)
    }

    /// What every stage-1 method leaves as it found it: what `allocatable` reads, `frames`, and the
    /// bitmap's length.
    pub closed spec fn fixed_as(&self, other: &Self) -> bool {
        &&& self.regions@ == other.regions@
        &&& self.reclaimed == other.reclaimed
        &&& self.reserved@ == other.reserved@
        &&& self.kept@ == other.kept@
        &&& self.kept_count == other.kept_count
        &&& self.frames == other.frames
        &&& self.bitmap@.len() == other.bitmap@.len()
    }

    /// What `free_run(addr, count)` must answer (the specification's section 3.9).
    pub closed spec fn free_run_answer(&self, addr: u64, count: u64) -> Result<(), FrameError> {
        let first = addr as int / 4096;
        let end = first + count as int;
        if count == 0 {
            Err(FrameError::EmptyRun)
        } else if addr % 4096 != 0 {
            Err(FrameError::Misaligned(addr))
        } else if first == 0 || end > self.frames as int {
            Err(FrameError::OutOfRange(addr))
        } else if first_not_owned(self, first, end) < end {
            Err(FrameError::NotAllocatable((first_not_owned(self, first, end) * 4096) as u64))
        } else if first_free(self, first, end) < end {
            Err(FrameError::DoubleFree((first_free(self, first, end) * 4096) as u64))
        } else {
            Ok(())
        }
    }

    /// What `free(addr)` must answer (the specification's section 3.8).
    pub closed spec fn free_answer(&self, addr: u64) -> Result<(), FrameError> {
        let frame = addr as int / 4096;
        if addr % 4096 != 0 {
            Err(FrameError::Misaligned(addr))
        } else if frame >= self.frames as int || frame == 0 {
            Err(FrameError::OutOfRange(addr))
        } else if !self.a(frame) {
            Err(FrameError::NotAllocatable(addr))
        } else if self.is_free_spec(frame) {
            Err(FrameError::DoubleFree(addr))
        } else {
            Ok(())
        }
    }

    /// Marks `frame` free or used, keeping the free count exact.
    fn set_free(&mut self, frame: u64, free: bool)
        requires
            self.counts(),
        ensures
            final(self).counts(),
            final(self).fixed_as(old(self)),
            final(self).next == old(self).next,
            frame >= old(self).frames ==> final(self).bitmap@ == old(self).bitmap@,
            frame < old(self).frames ==> bits_set(old(self).bitmap@, final(self).bitmap@, frame as int, frame as int + 1, !free),
            frame < old(self).frames && free && !old(self).is_free_spec(frame as int) ==> final(self).free == old(self).free + 1,
            frame < old(self).frames && !free && old(self).is_free_spec(frame as int) ==> final(self).free + 1 == old(self).free,
            frame >= old(self).frames || free == old(self).is_free_spec(frame as int) ==> final(self).free == old(self).free,
            old(self).inv() && (!free || old(self).a(frame as int)) ==> final(self).inv(),
    {
        if frame >= self.frames {
            return;
        }
        let (word, bit) = ((frame / BITS) as usize, frame % BITS);
        proof {
            assert(frame as int / 64 < self.bitmap@.len()) by (nonlinear_arith)
                requires
                    frame < self.frames,
                    self.frames as int <= self.bitmap@.len() * 64,
            ;
            lemma_count_bound(self.bitmap@, self.frames as int, self.frames as int);
            if self.is_free_spec(frame as int) {
                lemma_count_pos(self.bitmap@, self.frames as int, self.frames as int, frame as int);
            }
        }
        if let Some(w) = self.bitmap.get_mut(word) {
            let was_free = *w & (1 << bit) == 0;
            if free && !was_free {
                *w &= !(1 << bit);
                self.free += 1;
            } else if !free && was_free {
                *w |= 1 << bit;
                self.free -= 1;
            }
        }
        proof {
            let a = old(self).bitmap@;
            let b = self.bitmap@;
            let j0 = frame as int / 64;
            assert forall|j: int, c: int| 0 <= j < a.len() && 0 <= c < 64 implies #[trigger] bit_of(b, j, c) == if frame as int <= j * 64 + c < frame as int + 1 {
                !free
            } else {
                bit_of(a, j, c)
            } by {
                if j == j0 {
                    lemma_bit_change(a[j], bit, c as u64);
                }
            }
            assert forall|f: int| 0 <= f < self.frames as int && f != frame as int implies #[trigger] free_in(a, self.frames as int, f) == free_in(b, self.frames as int, f) by {
                lemma_free_after(a, b, self.frames as int, frame as int, frame as int + 1, !free, f);
            }
            lemma_free_after(a, b, self.frames as int, frame as int, frame as int + 1, !free, frame as int);
            lemma_count_one(a, b, self.frames as int, self.frames as int, frame as int);
            if old(self).inv() && (!free || old(self).a(frame as int)) {
                assert forall|f: int| #[trigger] free_in(b, self.frames as int, f) implies self.a(f) by {
                    lemma_free_after(a, b, self.frames as int, frame as int, frame as int + 1, !free, f);
                }
            }
        }
    }

    /// Free frames.
    pub const fn free_frames(&self) -> (r: u64)
        ensures
            r == self.free_spec(),
    {
        self.free
    }

    /// Allocates one frame and returns its physical address, or `None` when none is free.
    /// Next-fit: the search continues after the last allocation.
    #[verifier::loop_isolation(false)]
    pub fn allocate(&mut self) -> (r: Option<u64>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            final(self).fixed_as(old(self)),
            r is Some ==> r->0 % 4096 == 0 && old(self).is_free_spec(r->0 as int / 4096) && old(self).a(r->0 as int / 4096),
            r is Some ==> bits_set(old(self).words(), final(self).words(), r->0 as int / 4096, r->0 as int / 4096 + 1, true),
            r is Some ==> final(self).free_spec() + 1 == old(self).free_spec() && final(self).next_spec() == r->0 / 4096 + 1,
            r is None ==> forall|f: int| !#[trigger] old(self).is_free_spec(f),
            r is None ==> final(self).words() == old(self).words() && final(self).free_spec() == old(self).free_spec() && final(self).next_spec() == old(self).next_spec(),
    {
        if self.free == 0 {
            proof {
                assert forall|f: int| !#[trigger] old(self).is_free_spec(f) by {
                    if 0 <= f < self.frames as int {
                        lemma_count_zero(self.bitmap@, self.frames as int, self.frames as int, f);
                    }
                }
            }
            return None;
        }
        let words = self.frames.div_ceil(BITS);
        let start = self.next / BITS;
        proof {
            lemma_count_bound(self.bitmap@, self.frames as int, self.frames as int);
            assert(words as int <= self.bitmap@.len()) by (nonlinear_arith)
                requires
                    words as int == (self.frames as int + 63) / 64,
                    self.frames as int <= self.bitmap@.len() * 64,
            ;
            assert(self.frames as int <= words as int * 64) by (nonlinear_arith)
                requires
                    words as int == (self.frames as int + 63) / 64,
            ;
        }
        for i in 0..words
            invariant
                self.inv(),
                self.fixed_as(old(self)),
                self.bitmap@ == old(self).bitmap@,
                self.free == old(self).free,
                self.next == old(self).next,
                0 < self.free,
                0 < words,
                words as int <= self.bitmap@.len(),
                self.frames as int <= words as int * 64,
                start == old(self).next / 64,
                forall|k: int| 0 <= k < i ==> #[trigger] no_free_word(self.bitmap@, self.frames as int, rot(start as int, k, words as int)),
        {
            let index = (start + i) % words;
            proof {
                assert(rot(start as int, i as int, words as int) == index as int);
            }
            let Some(&word) = self.bitmap.get(index as usize) else {
                continue;
            };
            if word == u64::MAX {
                proof {
                    assert forall|f: int| f / 64 == index as int implies !#[trigger] free_in(self.bitmap@, self.frames as int, f) by {
                        if 0 <= f {
                            lemma_full((f % 64) as u64);
                        }
                    }
                }
                continue;
            }
            let frame = index * BITS + u64::from((!word).trailing_zeros());
            proof {
                lemma_not_full(word);
                vstd::std_specs::bits::axiom_u64_trailing_zeros(!word);
                let tz = (frame - index * 64) as u64;
                assert(tz < 64);
                lemma_not_bits(word, tz);
                assert(((!word) >> tz) & 1u64 == 1u64);
                assert forall|j: u64| j < tz implies #[trigger] (word & (1u64 << j)) != 0u64 by {
                    assert(((!word) >> j) & 1u64 == 0u64);
                    lemma_not_bits(word, j);
                }
                assert forall|f: int| f / 64 == index as int && f < frame as int implies !#[trigger] free_in(self.bitmap@, self.frames as int, f) by {
                    if 0 <= f {
                        assert(word & (1u64 << ((f % 64) as u64)) != 0u64);
                    }
                }
            }
            if frame >= self.frames {
                continue;
            }
            proof {
                assert(free_in(self.bitmap@, self.frames as int, frame as int));
            }
            self.set_free(frame, false);
            self.next = frame + 1;
            return Some(frame * FRAME);
        }
        proof {
            assert forall|f: int| !#[trigger] old(self).is_free_spec(f) by {
                if free_in(self.bitmap@, self.frames as int, f) {
                    let k = lemma_rotation(start as int, words as int, f / 64);
                    assert(no_free_word(self.bitmap@, self.frames as int, rot(start as int, k, words as int)));
                }
            }
        }
        None
    }

    /// The ranges that [`Self::reclaim_except`] keeps.
    #[verus::trusted]
    #[verifier::external]
    fn kept(&self) -> &[(u64, u64)] {
        self.kept.get(..self.kept_count).unwrap_or(&[])
    }

    /// Whether `frame` is one this allocator may ever hand out: inside a `Usable` region or a
    /// region of a kind [`Self::reclaim`] took over, not frame 0, not reserved and not kept.
    #[verus::trusted]
    #[verifier::external_body]
    fn allocatable(&self, frame: u64) -> (r: bool)
        ensures
            r == self.a(frame as int),
    {
        let addr = frame.saturating_mul(FRAME);
        let inside = |base: u64, pages: u64| {
            addr >= base && addr < base.saturating_add(pages.saturating_mul(FRAME))
        };
        let owned = |kind: u32| {
            kind == RegionKind::Usable as u32 || (kind < 32 && self.reclaimed & (1 << kind) != 0)
        };
        frame != 0
            && self
                .regions
                .iter()
                .any(|r| owned(r.kind) && inside(r.base, r.pages))
            && !self
                .reserved
                .iter()
                .chain(self.kept())
                .any(|&(base, pages)| reserved_frames(base, pages).contains(&frame))
    }

    /// Whether `frame` is free.
    ///
    /// Here and in [`Self::allocate_run`] and [`Self::free_run`] the code tests options with
    /// `matches!` and searches with loops, not with `is_some_and` or `find`: Verus, which proves a
    /// copy of these methods, knows nothing of what those return (TASKS item 149, D1).
    fn is_free(&self, frame: u64) -> (r: bool)
        requires
            self.cover(),
        ensures
            r == self.is_free_spec(frame as int),
    {
        proof {
            if frame < self.frames {
                assert(frame as int / 64 < self.bitmap@.len()) by (nonlinear_arith)
                    requires
                        frame < self.frames,
                        self.frames as int <= self.bitmap@.len() * 64,
                ;
            }
        }
        frame < self.frames
            && matches!(
                self.bitmap.get((frame / BITS) as usize),
                Some(w) if w & (1 << (frame % BITS)) == 0
            )
    }

    /// Whether the frame at `addr` is allocatable and free right now.
    pub fn frame_is_free(&self, addr: u64) -> (r: bool)
        requires
            self.cover(),
        ensures
            r == (addr % 4096 == 0 && self.a(addr as int / 4096) && self.is_free_spec(addr as int / 4096)),
    {
        addr.is_multiple_of(FRAME) && self.allocatable(addr / FRAME) && self.is_free(addr / FRAME)
    }

    /// Allocates exactly the frame at `addr`, if it is free: for a proof that needs one
    /// particular frame back. `false` otherwise, and nothing changes.
    pub fn claim(&mut self, addr: u64) -> (r: bool)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            final(self).fixed_as(old(self)),
            final(self).next_spec() == old(self).next_spec(),
            r == (addr % 4096 == 0 && old(self).a(addr as int / 4096) && old(self).is_free_spec(addr as int / 4096)),
            r ==> bits_set(old(self).words(), final(self).words(), addr as int / 4096, addr as int / 4096 + 1, true) && final(self).free_spec() + 1 == old(self).free_spec(),
            !r ==> final(self).words() == old(self).words() && final(self).free_spec() == old(self).free_spec(),
    {
        if !self.frame_is_free(addr) {
            return false;
        }
        self.set_free(addr / FRAME, false);
        true
    }

    /// Allocates `count` physically contiguous frames whose first frame number is a
    /// multiple of `align` (in frames; 0 or 1 means any), and returns the address of the
    /// first. First fit, scanning from frame 1; for the rare large allocations only.
    #[verifier::loop_isolation(false)]
    pub fn allocate_run(&mut self, count: u64, align: u64) -> (r: Option<u64>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            final(self).fixed_as(old(self)),
            final(self).next_spec() == old(self).next_spec(),
            r is Some ==> count >= 1 && r->0 % 4096 == 0 && r->0 as int / 4096 >= 1 && (r->0 as int / 4096) % step(align) == 0 && r->0 as int / 4096 + count as int <= old(self).frames_spec() as int,
            r is Some ==> run_free(old(self).words(), old(self).frames_spec() as int, r->0 as int / 4096, count as int),
            r is Some ==> bits_set(old(self).words(), final(self).words(), r->0 as int / 4096, r->0 as int / 4096 + count as int, true),
            r is Some ==> final(self).free_spec() as int == old(self).free_spec() as int - count as int,
            r is None ==> final(self).words() == old(self).words() && final(self).free_spec() == old(self).free_spec(),
            r is None && count > 0 ==> forall|s: int| 0 < s && s % step(align) == 0 && s + count as int <= old(self).frames_spec() as int ==> !#[trigger] run_free(old(self).words(), old(self).frames_spec() as int, s, count as int),
    {
        if count == 0 || count > self.free {
            proof {
                if count > 0 {
                    assert forall|s: int| 0 < s && s % step(align) == 0 && s + count as int <= self.frames as int implies !#[trigger] run_free(self.bitmap@, self.frames as int, s, count as int) by {
                        if run_free(self.bitmap@, self.frames as int, s, count as int) {
                            lemma_count_run(self.bitmap@, self.frames as int, self.frames as int, s, count as int);
                        }
                    }
                }
            }
            return None;
        }
        let ghost align0 = align;
        let align = align.max(1);
        let mut start = align;
        proof {
            assert forall|s: int| 0 < s < start && s % (align as int) == 0 && s + count as int <= self.frames as int implies !#[trigger] run_free(self.bitmap@, self.frames as int, s, count as int) by {
                lemma_small_mod(s as nat, align as nat);
            }
        }
        while matches!(start.checked_add(count), Some(end) if end <= self.frames)
            invariant
                self.inv(),
                self.fixed_as(old(self)),
                self.bitmap@ == old(self).bitmap@,
                self.free == old(self).free,
                self.next == old(self).next,
                0 < count <= self.free,
                align as int == step(align0),
                1 <= align,
                align <= start,
                start % align == 0,
                forall|s: int| 0 < s < start && s % (align as int) == 0 && s + count as int <= self.frames as int ==> !#[trigger] run_free(self.bitmap@, self.frames as int, s, count as int),
            decreases self.frames as int + align as int - start as int,
        {
            // The run's first used frame, or its end if every frame is free.
            let mut used = start;
            while used < start + count && self.is_free(used)
                invariant
                    self.inv(),
                    start + count <= self.frames,
                    start <= used <= start + count,
                    forall|f: int| start <= f < used ==> #[trigger] self.is_free_spec(f),
                decreases start + count - used,
            {
                used += 1;
            }
            if used == start + count {
                proof {
                    lemma_bits_none(self.bitmap@, start as int, true);
                    assert forall|f: int| start as int <= f < start as int + count as int implies #[trigger] free_in(old(self).bitmap@, self.frames as int, f) by {
                        assert(self.is_free_spec(f));
                    }
                }
                for frame in start..start + count
                    invariant
                        self.inv(),
                        self.fixed_as(old(self)),
                        self.next == old(self).next,
                        start + count <= self.frames,
                        run_free(old(self).bitmap@, self.frames as int, start as int, count as int),
                        bits_set(old(self).bitmap@, self.bitmap@, start as int, frame as int, true),
                        self.free as int == old(self).free as int - (frame - start),
                {
                    proof {
                        lemma_free_after(old(self).bitmap@, self.bitmap@, self.frames as int, start as int, frame as int, true, frame as int);
                        assert(free_in(old(self).bitmap@, self.frames as int, frame as int));
                    }
                    let ghost before = self.bitmap@;
                    self.set_free(frame, false);
                    proof {
                        lemma_bits_join(old(self).bitmap@, before, self.bitmap@, start as int, frame as int, frame as int + 1, true);
                    }
                }
                proof {
                    assert(start as int * 4096 <= self.frames as int * 4096) by (nonlinear_arith)
                        requires
                            start <= self.frames,
                    ;
                }
                return Some(start * FRAME);
            }
            proof {
                lemma_next_aligned(used as int, align as int);
                assert forall|s: int| 0 < s < (used as int + align as int) / (align as int) * (align as int) && s % (align as int) == 0 && s + count as int <= self.frames as int implies !#[trigger] run_free(self.bitmap@, self.frames as int, s, count as int) by {
                    if s >= start as int {
                        // s <= used < start + count <= s + count: the used frame is in s's run.
                        lemma_aligned_below(used as int, align as int, s);
                        assert(!free_in(self.bitmap@, self.frames as int, used as int));
                    }
                }
                // The new start fits in 64 bits: `align` itself when it is above `used`, else at
                // most `used + align`, both below 2^53.
                assert((used as int + align as int) / (align as int) * (align as int) <= u64::MAX as int);
                lemma_mod_multiples_basic((used as int + align as int) / (align as int), align as int);
            }
            // Restart after the used frame, rounded up to the alignment.
            start = (used + 1).div_ceil(align) * align;
        }
        None
    }

    /// Returns a run from [`Self::allocate_run`]. Every frame is checked before any is
    /// freed, so a bad call changes nothing.
    #[verifier::loop_isolation(false)]
    pub fn free_run(&mut self, addr: u64, count: u64) -> (r: Result<(), FrameError>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            final(self).fixed_as(old(self)),
            final(self).next_spec() == old(self).next_spec(),
            r == old(self).free_run_answer(addr, count),
            r is Ok ==> bits_set(old(self).words(), final(self).words(), addr as int / 4096, addr as int / 4096 + count as int, false),
            r is Ok ==> final(self).free_spec() as int == old(self).free_spec() as int + count as int,
            r is Err ==> final(self).words() == old(self).words() && final(self).free_spec() == old(self).free_spec(),
    {
        if count == 0 {
            return Err(FrameError::EmptyRun);
        }
        if !addr.is_multiple_of(FRAME) {
            return Err(FrameError::Misaligned(addr));
        }
        let first = addr / FRAME;
        let end = first
            .checked_add(count)
            .ok_or(FrameError::OutOfRange(addr))?;
        if first == 0 || end > self.frames {
            return Err(FrameError::OutOfRange(addr));
        }
        // Every frame is checked for each fault, the lowest named, before any is freed.
        for frame in first..end
            invariant
                self.inv(),
                self.bitmap@ == old(self).bitmap@,
                self.free == old(self).free,
                self.fixed_as(old(self)),
                self.next == old(self).next,
                first as int == addr as int / 4096,
                end as int == first + count,
                1 <= first,
                end <= self.frames,
                addr % 4096 == 0,
                count > 0,
                forall|g: int| first <= g < frame ==> #[trigger] self.a(g),
        {
            if !self.allocatable(frame) {
                proof {
                    lemma_first_not_owned(&*old(self), first as int, end as int, frame as int);
                }
                return Err(FrameError::NotAllocatable(frame * FRAME));
            }
        }
        proof {
            lemma_first_not_owned(&*old(self), first as int, end as int, end as int);
        }
        for frame in first..end
            invariant
                self.inv(),
                self.bitmap@ == old(self).bitmap@,
                self.free == old(self).free,
                self.fixed_as(old(self)),
                self.next == old(self).next,
                first as int == addr as int / 4096,
                end as int == first + count,
                1 <= first,
                end <= self.frames,
                addr % 4096 == 0,
                count > 0,
                first_not_owned(&*old(self), first as int, end as int) == end,
                forall|g: int| first <= g < end ==> #[trigger] self.a(g),
                forall|g: int| first <= g < frame ==> !#[trigger] self.is_free_spec(g),
        {
            if self.is_free(frame) {
                proof {
                    lemma_first_free(&*old(self), first as int, end as int, frame as int);
                }
                return Err(FrameError::DoubleFree(frame * FRAME));
            }
        }
        proof {
            lemma_first_free(&*old(self), first as int, end as int, end as int);
            lemma_bits_none(self.bitmap@, first as int, false);
        }
        for frame in first..end
            invariant
                self.inv(),
                self.fixed_as(old(self)),
                self.next == old(self).next,
                first as int == addr as int / 4096,
                end as int == first + count,
                end <= self.frames,
                forall|g: int| first <= g < end ==> #[trigger] old(self).a(g),
                forall|g: int| first <= g < end ==> !#[trigger] old(self).is_free_spec(g),
                bits_set(old(self).bitmap@, self.bitmap@, first as int, frame as int, false),
                self.free as int == old(self).free as int + (frame - first),
        {
            proof {
                lemma_free_after(old(self).bitmap@, self.bitmap@, self.frames as int, first as int, frame as int, false, frame as int);
                assert(!old(self).is_free_spec(frame as int));
                assert(old(self).a(frame as int));
                assert(self.a(frame as int));
                assert(!self.is_free_spec(frame as int));
            }
            let ghost before = self.bitmap@;
            self.set_free(frame, true);
            proof {
                lemma_bits_join(old(self).bitmap@, before, self.bitmap@, first as int, frame as int, frame as int + 1, false);
            }
        }
        Ok(())
    }

    /// Returns the frame at `addr` to the allocator.
    pub fn free(&mut self, addr: u64) -> (r: Result<(), FrameError>)
        requires
            self.inv(),
        ensures
            final(self).inv(),
            final(self).fixed_as(old(self)),
            final(self).next_spec() == old(self).next_spec(),
            r == old(self).free_answer(addr),
            r is Ok ==> bits_set(old(self).words(), final(self).words(), addr as int / 4096, addr as int / 4096 + 1, false) && final(self).free_spec() == old(self).free_spec() + 1,
            r is Err ==> final(self).words() == old(self).words() && final(self).free_spec() == old(self).free_spec(),
    {
        if !addr.is_multiple_of(FRAME) {
            return Err(FrameError::Misaligned(addr));
        }
        let frame = addr / FRAME;
        if frame >= self.frames || frame == 0 {
            return Err(FrameError::OutOfRange(addr));
        }
        if !self.allocatable(frame) {
            return Err(FrameError::NotAllocatable(addr));
        }
        if self.is_free(frame) {
            return Err(FrameError::DoubleFree(addr));
        }
        self.set_free(frame, true);
        Ok(())
    }
}

} // verus!
