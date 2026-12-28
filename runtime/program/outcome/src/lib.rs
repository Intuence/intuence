//! What the Loader Service and the kernel have to agree on (VNBF §8.3; ADR-0005 Amendment 13; TASKS
//! item 247): the number that the service ends with ([`Outcome`]), and what the service and the
//! program that it starts may hold ([`SERVICE`], [`PROGRAM`]).
//!
//! The service has no channel to the kernel. It ends its one thread with a number, and the kernel
//! prints words for it. A number that no [`Outcome`] has is "another reason": the runtime's own three
//! are among those.
//!
//! **The limits are fixed figures, and nothing works them out from the program.** The service asks
//! for them, and the kernel compares what was made against them. Both take them from here, so a wrong
//! figure would pass both. The tests have both columns written out a second time for that reason:
//! whoever changes one changes it twice, and says why.
//!
//! It parses nothing, so the kernel can use it without a reader of VNBF. A plain library: no `alloc`,
//! no `unsafe`, no dependency.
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

mod limits;
mod outcome;

pub use limits::{
    CORE_PAGES, LOWEST, Limits, MAX_COPIED_PAGES, MAX_PAGE_TABLES, MAX_PLACE_DRAWS,
    MAX_RELRO_PAGES, MAX_STACK_PAGES, MAX_WRITABLE_PAGES, PAGE, PAGES_PER_ROUND, PROGRAM,
    RECORD_PAGES, SCREEN_PAGE_TABLES, SERVICE, USER_END,
};
pub use outcome::{Outcome, Refusal, Step};
