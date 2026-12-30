//! How many page tables a program can need, wherever its pieces come to lie.
//!
//! A process may have a fixed number of them (`intuence_frame::userspace::MAX_TABLES`). An address
//! goes through four levels: one table at the top, and below it tables of 512 entries each, for
//! 512 GiB, 1 GiB and 2 MiB. How many a piece needs depends on where it lies: one that crosses a
//! border of 2 MiB needs a table more than the same piece beside the border.
//!
//! The image is one piece, whose parts have fixed distances. The stack, `system.core` and the start
//! record are pieces of their own, and each is counted as if it shared no table with another.
//!
//! **What isn't counted:** a place that was drawn and dropped again. The kernel keeps a process's
//! empty page tables until the process ends, so each such place can have cost as many more as that
//! piece needs by itself. If several of them use up what a program near the limit has left, the kernel
//! refuses the next mapping with `limit`, the service ends with the number of that step, and nothing
//! runs. The next start draws other places.
//!
//! How rare that is: the kernel draws from 96 TiB, which are 25,769,803,776 pages. An image is dropped
//! if the one page of `system.core` lies among its pages behind the lowest part. Of an image with
//! 1,537 pages, which can need 28 tables, those are 1,536 at the most, so one start in 16.8 million
//! drops a place of its image, and one in 281 million million drops two. The stack is dropped if it
//! lies right beside the image or `system.core`, which are four places if the image has no gap: one
//! start in 6.4 thousand million.

use intuence_loader_outcome::{CORE_PAGES, PAGE, RECORD_PAGES, SCREEN_PAGE_TABLES};

/// Entries in a page table.
const ENTRIES: u64 = 512;

/// Pages that a table of the level above the last one covers: 1 GiB.
const GIB: u64 = ENTRIES * ENTRIES;

/// The most page tables that a program can need: with these parts, each as its first page and its
/// number of pages, ascending and apart, and with a stack of `stack` pages.
pub(crate) fn at_most(parts: impl Iterator<Item = (u64, u64)> + Clone, stack: u64) -> u64 {
    [
        1, // the one at the top
        piece(parts),
        piece([(0, stack)].into_iter()),
        piece([(0, CORE_PAGES)].into_iter()),
        piece([(0, RECORD_PAGES)].into_iter()),
        SCREEN_PAGE_TABLES,
    ]
    .into_iter()
    .fold(0, u64::saturating_add)
}

/// The most tables below the top one that these runs of pages can need together. They keep their
/// distances and may start anywhere.
///
/// Exact for a piece of at most 1 GiB from its first page to its last, and never too few.
fn piece(runs: impl Iterator<Item = (u64, u64)> + Clone) -> u64 {
    let pages = runs.clone().fold(0, |end, (first, pages)| {
        first.saturating_add(pages).max(end)
    });
    // From its first page to its last it can lie across this many tables of 1 GiB at most.
    let wide = pages.saturating_sub(1).div_ceil(GIB).saturating_add(1);
    let mut most = 0u64;
    for shift in 0..ENTRIES {
        let last = last_level(runs.clone(), shift);
        // Each table of a level holds at least one of the level below. And if there are two of a level,
        // the border between them can be one of the level above, too.
        let middle = last.min(wide);
        let upper = middle.min(2);
        let all = last.saturating_add(middle).saturating_add(upper);
        most = most.max(all);
    }
    most
}

/// How many tables of the last level the runs need if the piece starts `shift` pages behind a
/// border of 2 MiB.
fn last_level(runs: impl Iterator<Item = (u64, u64)>, shift: u64) -> u64 {
    let table = |page: u64| shift.saturating_add(page).checked_div(ENTRIES).unwrap_or(0);
    let mut count = 0u64;
    // The first table that no run has needed yet.
    let mut free = 0u64;
    for (first, pages) in runs {
        let Some(last) = pages.checked_sub(1).map(|more| first.saturating_add(more)) else {
            continue;
        };
        let from = table(first).max(free);
        let end = table(last).saturating_add(1);
        count = count.saturating_add(end.saturating_sub(from));
        free = end.max(free);
    }
    count
}

/// The first page and the number of pages of a run that starts `at` bytes behind the base.
pub(crate) const fn run(at: u64, pages: u64) -> (u64, u64) {
    (at.div_ceil(PAGE), pages)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Counted by making each table: the tables below the top one that `runs` need at `base`.
    fn made(runs: &[(u64, u64)], base: u64) -> u64 {
        let mut tables = BTreeSet::new();
        for &(first, pages) in runs {
            let (from, to) = (base + first, base + first + pages - 1);
            for bits in [9, 18, 27] {
                tables.extend((from >> bits..=to >> bits).map(|table| (bits, table)));
            }
        }
        tables.len() as u64
    }

    /// The most over every place that can make a difference: each distance from a border of 2 MiB,
    /// before a border of 512 GiB, of 1 GiB, and of none.
    fn worst(runs: &[(u64, u64)]) -> u64 {
        let end = runs
            .iter()
            .map(|(first, pages)| first + pages)
            .max()
            .unwrap();
        let mut most = 0;
        for border in [1 << 27, 1 << 18, 3 << 9] {
            for back in 0..=end {
                most = most.max(made(runs, border + (1 << 28) - back));
            }
        }
        most
    }

    #[test]
    fn a_piece_needs_as_many_as_its_worst_place_does() {
        for runs in [
            &[(0, 1)][..],
            &[(0, 2)],
            &[(0, 32)],
            &[(0, 512)],
            &[(0, 513)],
            &[(0, 514)],
            &[(0, 1025)],
            &[(0, 1026)],
            // A gap that a border fits into, and one that a whole table fits into.
            &[(0, 1), (2, 1)],
            &[(0, 10), (300, 20)],
            &[(0, 1), (1000, 1)],
            &[(0, 1), (1030, 1)],
            &[(3, 7), (12, 130), (150, 4), (160, 1280)],
        ] {
            assert_eq!(piece(runs.iter().copied()), worst(runs), "{runs:?}");
        }
    }

    #[test]
    fn a_piece_wider_than_a_gibibyte_is_never_counted_too_low() {
        // Two pages with a distance of 1 GiB and a bit, and three over 2 GiB.
        for (runs, least) in [
            (&[(0, 1), (GIB + 5, 1)][..], 2 + 2 + 2),
            (&[(0, 1), (GIB, 1), (2 * GIB - 1, 1)], 3 + 3 + 2),
        ] {
            let said = piece(runs.iter().copied());
            assert!(said >= least, "{runs:?}: {said}");
            for base in [0, 1, GIB - 1, GIB - 5, (1 << 27) - 1, (1 << 27) - GIB] {
                assert!(said >= made(runs, base), "{runs:?} at {base}: {said}");
            }
        }
    }

    /// A program with as much data and as large a stack as it may have, worked out by hand. Up to
    /// 1,537 pages its image needs four tables of the last level at the worst, and two of each of the
    /// two above; the stack needs two of each; `system.core` and the start record one of each. With
    /// the seven for the screen and the one at the top that is 28. One page more in the image, and it
    /// is 29.
    #[test]
    fn a_large_program_needs_this_many() {
        let program = |read_only: u64| {
            // Read-only data, code, what is read-only after relocation, and data.
            let mut at = 0;
            let parts = [read_only, 49, 4, 1280].map(|pages| {
                let part = (at, pages);
                at += pages;
                part
            });
            (at, at_most(parts.into_iter(), 32))
        };
        assert_eq!(program(130), (1463, 28));
        assert_eq!(program(204), (1537, 28));
        assert_eq!(program(205), (1538, 29));
    }

    /// The least that a program can need: one page of code, and one of stack.
    #[test]
    fn a_small_program_needs_twenty() {
        assert_eq!(at_most([(0, 1)].into_iter(), 1), 1 + 4 * 3 + 7);
    }

    #[test]
    fn nothing_clamps_into_a_small_number() {
        assert!(piece([(0, u64::MAX)].into_iter()) > 1 << 32);
        assert!(piece([(u64::MAX - 1, 1)].into_iter()) >= 3);
        assert_eq!(last_level([(0, 0)].into_iter(), 0), 0);
    }
}
