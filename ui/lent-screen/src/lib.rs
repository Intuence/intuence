//! The thin layer between Intuence UI's controls and a screen that the kernel lent (ADR-0021 G1;
//! ADR-0024 T10): it turns the keyboard's keys into events, and copies what changed to the screen.
//!
//! - **It knows the kernel by three calls alone** ([`Kernel`]): wait, read the keys, and read the
//!   clock. A program passes them in. So this crate's tests run on any computer.
//! - **A program can't forget to ask whether a call failed.** The layer exists only inside
//!   [`LentScreen::run`], and that gives a [`Result`].
//! - **It never reads the screen,** and it writes nothing to it once the loan has ended.
//! - **[`GivenOnce`]** is how a program gets at memory that lies in its own data.
//!
//! No SDK interface, no `alloc`, and nothing here depends on the kernel. One file, `memory.rs`, may
//! hold `unsafe`: the screen's memory, the fence, and [`GivenOnce`].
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
#![deny(unsafe_code)]

mod layer;
#[allow(unsafe_code)]
mod memory;
mod probe;
mod screen;
#[cfg(test)]
mod tests;

pub use layer::{CallFailed, KEYS, Kernel, LentLayer, LentScreen, RawKey, Read};
pub use memory::{GivenOnce, Screen};
pub use probe::no_panic_probe;
pub use screen::{Colours, Form, ReportedScreen};
