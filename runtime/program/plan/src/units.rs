//! What unmapping can cost the service until the program runs.
//!
//! The kernel lets a process unmap only so much at once and counts that in units (ADR-0005 D4). A
//! round takes [`PAGES_PER_ROUND`] pages out. It costs one unit, and one more for each processor
//! that has the address space loaded at that moment.
//!
//! | What the service unmaps | How often | A round costs |
//! |---|---|---|
//! | The file's first page | once | 2: its own space, and it has one thread |
//! | The filled pages of each part that it makes | once each | 2 |
//! | The stack, where it had no room | up to 7 times | 1: the program's space is loaded nowhere |
//! | The program's lowest part, where the image had no room | up to 7 times | 1 |
//!
//! A start whose sum is above the service's budget could be refused by the kernel in the middle, in
//! some boots and not in others. So the planner refuses such a program, and the build finds it.
//!
//! **What isn't counted:** the round more that a change costs behind one that a processor didn't
//! answer in time, and the unit that the budget gets back each second. An eighth place that is dropped
//! isn't counted either: there is no program then.
//!
//! **The dropped places are counted here and not among the page tables** ([`crate::tables`]): there
//! they would cost every program room that hardly any start needs, and here they cost one unit each as
//! long as the lowest part has no more than 128 pages.

use crate::parts::{Kind, Part};
use intuence_loader_outcome::{MAX_PLACE_DRAWS, PAGES_PER_ROUND};

/// What a round costs in the service's own address space.
const OWN: u64 = 2;

/// What a round costs in the program's before it runs, for every place that a start can drop and
/// still go on.
const DROPPED: u64 = (MAX_PLACE_DRAWS - 1) as u64;

/// What the service unmaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmapped {
    /// The file's first page.
    Header,
    /// The filled pages of one part.
    Filled,
    /// The stack, from the places that had no room for it.
    Stack,
    /// The program's lowest part, from the places that had no room for the image.
    Lowest,
}

/// What one of them can cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// Which one.
    pub what: Unmapped,
    /// How many pages it has.
    pub pages: u64,
    /// How many units it can cost, however often it is unmapped.
    pub units: u64,
}

/// What all of them can cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Units {
    /// The most units together.
    pub most: u64,
    /// The one that can cost the most, for whoever has to make a program cheaper.
    pub largest: Item,
}

impl Units {
    /// For a program with these parts, of which `lowest` is the lowest one, and with a stack of
    /// `stack` pages.
    pub(crate) fn of<'p>(parts: impl Iterator<Item = &'p Part>, lowest: &Part, stack: u64) -> Self {
        let item = |what, pages: u64, round: u64| Item {
            what,
            pages,
            units: pages.div_ceil(PAGES_PER_ROUND).saturating_mul(round),
        };
        let header = item(Unmapped::Header, 1, OWN);
        let dropped = [
            item(Unmapped::Stack, stack, DROPPED),
            item(Unmapped::Lowest, lowest.pages, DROPPED),
        ];
        let filled = parts.map(|part| match part.kind {
            Kind::File { .. } => item(Unmapped::Filled, 0, OWN),
            Kind::Made { filled } => item(Unmapped::Filled, filled, OWN),
        });
        let only_header = Self {
            most: header.units,
            largest: header,
        };
        dropped
            .into_iter()
            .chain(filled)
            .fold(only_header, |all, item| Self {
                most: all.most.saturating_add(item.units),
                largest: if item.units > all.largest.units {
                    item
                } else {
                    all.largest
                },
            })
    }
}
