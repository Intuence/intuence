//! The part of the Loader Service that makes no system call (VNBF §8.3; ADR-0005 Amendment 13; VNBF
//! errata EX1, EX3 and EX5; TASKS item 247).
//!
//! The service starts one program, the one that it was built for. [`Known`] is what it knows of that
//! program. [`Plan::new`] takes the program's file and gives the parts that have to be mapped, or one
//! reason why the service doesn't start it. [`Plan::draw_image`] and [`Plan::draw_stack`] choose
//! places among those that the kernel draws. [`Plan::fill`] writes the contents of a part.
//!
//! **What the file has behind it.** The boot loader verified it, signature and all, and the kernel
//! gives the service a mapping whose pages cannot change and are checked against that when they are
//! first touched. So nothing here hashes anything: neither the content digest nor `build_id` nor a
//! section's own digest is worked out again (errata EX5). What is compared is the digest field, first
//! of all, with the one that the service was built with.
//!
//! **Nothing here trusts the file for that.** Each rule that the later steps rest on is checked, and a
//! file that breaks one is refused with a reason of its own. The build runs the same code on the same
//! image, so a program that doesn't fit is found there and not at a boot.
//!
//! A plain library: no `alloc`, no `unsafe`, and it takes the mapping calls from its caller.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(
    not(test),
    deny(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::cast_possible_truncation
    )
)]
#![forbid(unsafe_code)]

mod fill;
mod known;
mod parts;
mod place;
mod plan;
mod tables;
mod units;

#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;

pub use fill::FillError;
pub use known::{EMPTY, Known, KnownFault, MARK, MAX_SLOTS, SIZE, Slot};
pub use parts::{Access, Kind, MAX_PARTS, Part};
pub use place::DrawError;
pub use plan::{Abi, ImportFault, Limit, Plan, PlanError};
pub use units::{Item, Units, Unmapped};
