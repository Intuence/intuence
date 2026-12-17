//! A copy of the frame allocator's bitmap operations, from `framekernel/frame/src/frames.rs`, for
//! Verus (CLAUDE.md §73; owner items 366 and 561; TASKS item 149, stage 1).
//!
//! It is not part of any build. `.github/ci/verus.sh` checks it with Verus, in CI only (owner item
//! 366). `intuence-frame`'s drift test (`framekernel/frame/src/verus_drift.rs`), which
//! `cargo xtask check` runs on every change, fails when the copy's executable code, the struct's
//! fields, the constants or the error type differ from the real ones, once Verus's ghost code (its
//! clauses, proof blocks, asserts and spec and proof functions) is taken out by its fixed rule.
//!
//! Three items are outside Verus's verification, the closed list in `tests/verus/check.py`:
//! `allocatable`, whose answer stage 1 takes as an assumption (the specification's section 2),
//! and `kept` and `reserved_frames`, which only its body calls. Their bodies are the real ones.
use vstd::prelude::*;

verus! {

global layout usize is size == 8;

/// The parts of `intuence-boot-info` that the copied lines name (boot/info/src/lib.rs and cit.rs),
/// so that they name them as the real ones do. The drift test compares each with its original.
mod intuence_boot_info {
    pub const MAX_CIT_ROOTS: usize = 8;

    pub struct MemoryRegion {
        pub base: u64,
        pub pages: u64,
        pub kind: u32,
        pub reserved: u32,
    }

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

/// Frame size.
pub const FRAME: u64 = 4096;
const BITS: u64 = 64;

/// Why the allocator refused something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    /// Marks `frame` free or used, keeping the free count exact.
    fn set_free(&mut self, frame: u64, free: bool) {
        if frame >= self.frames {
            return;
        }
        let (word, bit) = ((frame / BITS) as usize, frame % BITS);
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
    }

    /// Free frames.
    pub const fn free_frames(&self) -> u64 {
        self.free
    }

    /// Allocates one frame and returns its physical address, or `None` when none is free.
    /// Next-fit: the search continues after the last allocation.
    pub fn allocate(&mut self) -> Option<u64> {
        if self.free == 0 {
            return None;
        }
        let words = self.frames.div_ceil(BITS);
        let start = self.next / BITS;
        for i in 0..words {
            let index = (start + i) % words;
            let Some(&word) = self.bitmap.get(index as usize) else {
                continue;
            };
            if word == u64::MAX {
                continue;
            }
            let frame = index * BITS + u64::from((!word).trailing_zeros());
            if frame >= self.frames {
                continue;
            }
            self.set_free(frame, false);
            self.next = frame + 1;
            return Some(frame * FRAME);
        }
        None
    }

    /// The ranges that [`Self::reclaim_except`] keeps.
    #[verifier::external]
    fn kept(&self) -> &[(u64, u64)] {
        self.kept.get(..self.kept_count).unwrap_or(&[])
    }

    /// Whether `frame` is one this allocator may ever hand out: inside a `Usable` region or a
    /// region of a kind [`Self::reclaim`] took over, not frame 0, not reserved and not kept.
    #[verifier::external_body]
    fn allocatable(&self, frame: u64) -> bool {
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
    fn is_free(&self, frame: u64) -> bool {
        frame < self.frames
            && matches!(
                self.bitmap.get((frame / BITS) as usize),
                Some(w) if w & (1 << (frame % BITS)) == 0
            )
    }

    /// Whether the frame at `addr` is allocatable and free right now.
    pub fn frame_is_free(&self, addr: u64) -> bool {
        addr.is_multiple_of(FRAME) && self.allocatable(addr / FRAME) && self.is_free(addr / FRAME)
    }

    /// Allocates exactly the frame at `addr`, if it is free: for a proof that needs one
    /// particular frame back. `false` otherwise, and nothing changes.
    pub fn claim(&mut self, addr: u64) -> bool {
        if !self.frame_is_free(addr) {
            return false;
        }
        self.set_free(addr / FRAME, false);
        true
    }

    /// Allocates `count` physically contiguous frames whose first frame number is a
    /// multiple of `align` (in frames; 0 or 1 means any), and returns the address of the
    /// first. First fit, scanning from frame 1; for the rare large allocations only.
    pub fn allocate_run(&mut self, count: u64, align: u64) -> Option<u64> {
        if count == 0 || count > self.free {
            return None;
        }
        let align = align.max(1);
        let mut start = align;
        while matches!(start.checked_add(count), Some(end) if end <= self.frames) {
            // The run's first used frame, or its end if every frame is free.
            let mut used = start;
            while used < start + count && self.is_free(used) {
                used += 1;
            }
            if used == start + count {
                for frame in start..start + count {
                    self.set_free(frame, false);
                }
                return Some(start * FRAME);
            }
            // Restart after the used frame, rounded up to the alignment.
            start = (used + 1).div_ceil(align) * align;
        }
        None
    }

    /// Returns a run from [`Self::allocate_run`]. Every frame is checked before any is
    /// freed, so a bad call changes nothing.
    pub fn free_run(&mut self, addr: u64, count: u64) -> Result<(), FrameError> {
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
        for frame in first..end {
            if !self.allocatable(frame) {
                return Err(FrameError::NotAllocatable(frame * FRAME));
            }
        }
        for frame in first..end {
            if self.is_free(frame) {
                return Err(FrameError::DoubleFree(frame * FRAME));
            }
        }
        for frame in first..end {
            self.set_free(frame, true);
        }
        Ok(())
    }

    /// Returns the frame at `addr` to the allocator.
    pub fn free(&mut self, addr: u64) -> Result<(), FrameError> {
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
