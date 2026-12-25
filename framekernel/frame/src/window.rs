//! Addresses given out once: the window that device registers are mapped into (ADR-0004 H2;
//! `vm::map_mmio`).
//!
//! A [`Window`] hands out each address at most once, whatever becomes of the mapping it was handed
//! out for: the next free address moves before the mapping starts. That is one of three reasons why
//! a mapping that fails halfway needs no TLB flush for what it takes back, though a processor may
//! have cached a translation of it. [`Window::map`] gives all three, and each is needed. Pure, no
//! `unsafe`; host-tested on real tables.
#![forbid(unsafe_code)]

use intuence_paging::{AddressSpace, Attributes, LARGE_PAGE, MapError, TableMemory};

/// A stretch of kernel addresses for device registers, given out from its bottom up.
#[derive(Debug)]
pub struct Window {
    /// The next free address.
    next: u64,
    /// The address after the last one.
    end: u64,
}

impl Window {
    /// The window `[base, end)`, with nothing given out.
    pub const fn new(base: u64, end: u64) -> Self {
        Self { next: base, end }
    }

    /// Maps the `bytes` (a multiple of 4 KiB) of device registers at physical `first` uncached,
    /// read/write and never executable, at addresses never given out before, and returns the first
    /// of them. It keeps `first`'s offset within 2 MiB, so aligned ranges get 2 MiB pages.
    ///
    /// Refused, with nothing changed, if the window has no room left for it.
    ///
    /// If the tables refuse the mapping, no leaf of it remains, and its addresses are spent all the
    /// same. No flush is needed for what was mapped for a moment, for three reasons:
    ///
    /// 1. Its addresses are never given out again.
    /// 2. The tables made on the way stay where they are, empty, since no [`TableMemory`] takes a
    ///    table back, so what a processor remembers of the way down still leads to a table.
    /// 3. The registers are mapped uncached ([`Attributes::mmio`]): a processor doesn't read such
    ///    memory speculatively, so a translation that it still holds causes no read by itself.
    ///    This rests on entry 3 of the PAT, and four kinds of mapping don't wait for its check
    ///    (`cpu::check_pat`): the UART's, the HPET's, the I/O APIC's and those of Intel's IOMMU
    ///    units. Where that entry is wrong, registers that were mapped successfully can be read
    ///    speculatively too, so a flush here wouldn't put it right.
    ///
    /// **If one of the three stops being true, the flush has to come back** (Intel SDM 325384-093
    /// Vol. 3A §5.10.4.4 and §14.3; AMD APM Vol. 2 r3.46 §5.5.3 and §7.4).
    ///
    /// Such a failure costs the 2 MiB pieces of the window that the range touches, and the tables
    /// made on the way. For registers of up to 1 GiB those are at most four, two page directories
    /// and two page tables, since every top-level entry of the kernel's half has its table from the
    /// start (`AddressSpace::reserve_upper_half`). A larger BAR is refused (`pci::MAX_BAR_SIZE`).
    /// Whoever raises that limit has to look at that number: the kernel's table pool has a fixed
    /// size.
    pub fn map(
        &mut self,
        space: &mut AddressSpace,
        tables: &mut impl TableMemory,
        first: u64,
        bytes: u64,
    ) -> Result<u64, MapError> {
        let start = self
            .next
            .checked_next_multiple_of(LARGE_PAGE)
            .and_then(|v| v.checked_add(first % LARGE_PAGE))
            .ok_or(MapError::Overflow)?;
        let stop = start.checked_add(bytes).ok_or(MapError::Overflow)?;
        if stop > self.end {
            return Err(MapError::OutOfMemory);
        }
        self.next = stop;
        space.map_range(tables, start, first, bytes, Attributes::mmio())?;
        Ok(start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicU64, Ordering};
    use intuence_paging::layout::{FRAMEBUFFER_WINDOW, FRAMEBUFFER_WINDOW_SIZE};
    use intuence_paging::{PAGE, Table, TablePool};

    /// The kernel's window begins here (`vm::MMIO_BASE`).
    const BASE: u64 = FRAMEBUFFER_WINDOW + FRAMEBUFFER_WINDOW_SIZE;
    const END: u64 = BASE + (1 << 30);
    const ARENA: u64 = 0x100_0000;
    /// Four pages of registers, two on each side of a multiple of 2 MiB: they need two page tables.
    const FIRST: u64 = 0xFE20_0000 - 2 * PAGE;
    const BYTES: u64 = 4 * PAGE;

    fn arena(tables: usize) -> Vec<Table> {
        (0..tables)
            .map(|_| core::array::from_fn(|_| AtomicU64::new(0xDEAD_BEEF)))
            .collect()
    }

    /// The entries of the pool's table `number`, in the order it handed them out.
    fn entries(pool: &TablePool<'_>, number: u64) -> Vec<u64> {
        pool.table(ARENA + number * PAGE)
            .unwrap()
            .iter()
            .map(|entry| entry.load(Ordering::Relaxed))
            .collect()
    }

    /// Each page of the range at `virt` leads to its register page, as `Attributes::mmio` says.
    fn is_mapped(space: &AddressSpace, pool: &TablePool<'_>, virt: u64) -> bool {
        (0..BYTES).step_by(PAGE as usize).all(|at| {
            space.translate(pool, virt + at).is_some_and(|t| {
                t.phys == FIRST + at && t.writable && !t.executable && !t.user && t.uncached
            })
        })
    }

    #[test]
    fn a_mapping_that_fails_halfway_spends_its_addresses_and_the_next_gets_others() {
        // The PML4, and for the first half a PDPT, a page directory and a page table. The second
        // page table can't be had.
        let (few, more) = (arena(4), arena(2));
        let mut pool = TablePool::new(&few, ARENA);
        let mut space = AddressSpace::new(&mut pool).unwrap();
        let mut window = Window::new(BASE, END);
        assert_eq!(
            window.map(&mut space, &mut pool, FIRST, BYTES),
            Err(MapError::OutOfMemory)
        );
        // No leaf remains, and the tables made on the way are still the pool's to show.
        let offset = FIRST % LARGE_PAGE;
        let spent = BASE + offset;
        for at in (0..BYTES).step_by(PAGE as usize) {
            assert_eq!(space.translate(&pool, spent + at), None);
        }
        assert_eq!((pool.used(), pool.remaining()), (4, 0));
        assert!(entries(&pool, 3).iter().all(|&entry| entry == 0));

        // Now there are tables for it. None of the first attempt's addresses is given out again.
        assert!(pool.extend(&more, ARENA + 4 * PAGE));
        let virt = window.map(&mut space, &mut pool, FIRST, BYTES).unwrap();
        assert!(virt >= spent + BYTES, "{virt:#x} was given out before");
        assert_eq!(virt % LARGE_PAGE, offset);
        assert!(is_mapped(&space, &pool, virt));
        // It made two page tables of its own, and left the first attempt's as it was.
        assert_eq!((pool.used(), pool.remaining()), (6, 0));
        assert!(entries(&pool, 3).iter().all(|&entry| entry == 0));
        for at in (0..BYTES).step_by(PAGE as usize) {
            assert_eq!(space.translate(&pool, spent + at), None);
        }
    }

    #[test]
    fn a_refusal_for_want_of_room_changes_nothing() {
        let tables = arena(8);
        let mut pool = TablePool::new(&tables, ARENA);
        let mut space = AddressSpace::new(&mut pool).unwrap();
        let mut window = Window::new(BASE, BASE + LARGE_PAGE);
        assert_eq!(
            window.map(&mut space, &mut pool, 0xFE00_0000, LARGE_PAGE + PAGE),
            Err(MapError::OutOfMemory)
        );
        assert_eq!(
            window.map(&mut space, &mut pool, 0xFE00_0000, 0u64.wrapping_sub(PAGE)),
            Err(MapError::Overflow)
        );
        assert_eq!(pool.used(), 1, "the PML4 alone");
        // The whole window is still there to be had, as one 2 MiB page, and then nothing is.
        assert_eq!(
            window.map(&mut space, &mut pool, 0xFE00_0000, LARGE_PAGE),
            Ok(BASE)
        );
        assert_eq!(pool.used(), 3, "a PDPT and a page directory alone");
        assert_eq!(
            window.map(&mut space, &mut pool, 0xFE40_0000, PAGE),
            Err(MapError::OutOfMemory)
        );
    }

    #[test]
    fn mappings_that_succeed_follow_each_other() {
        let tables = arena(8);
        let mut pool = TablePool::new(&tables, ARENA);
        let mut space = AddressSpace::new(&mut pool).unwrap();
        let mut window = Window::new(BASE, END);
        let one = window.map(&mut space, &mut pool, FIRST, BYTES).unwrap();
        let two = window.map(&mut space, &mut pool, FIRST, BYTES).unwrap();
        assert_eq!(one, BASE + FIRST % LARGE_PAGE);
        assert!(two >= one + BYTES);
        assert!(is_mapped(&space, &pool, one));
        assert!(is_mapped(&space, &pool, two));
    }
}
