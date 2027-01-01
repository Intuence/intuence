//! The first typing program (ADR-0024 T12): a page with one text field, on a screen and a keyboard
//! that the kernel lent it.
//!
//! What the page says and does is in `intuence-typing-rules`. How it gets onto the screen is in
//! `intuence-lent-screen`. What is left for the program: its handles, its memory, the calls of the
//! kernel (`calls.rs`), and its exit code (`program.rs`).
//!
//! **It writes nothing down,** and it passes nothing on that somebody typed. Its own exit codes are
//! five fixed numbers, and the runtime has three more, for a program that can't go on.
//!
//! It has one thread. The kernel ends the thread whose write to the screen fails once the screen is
//! taken back, and so it ends the program ([`intuence_lent_screen::Screen::new`]).
#![no_std]
#![no_main]
#![deny(unsafe_code)]
#![deny(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::cast_possible_truncation
)]

mod calls;
#[allow(unsafe_code)]
mod mapped;
mod program;
mod shape;

use intuence_rt::Start;

use crate::calls::Lent;
use crate::program::Store;

intuence_rt::main!(main);

fn main(start: &Start) -> u64 {
    let Some(lent) = Lent::of(&start.record) else {
        return program::NO_RECORD;
    };
    program::run(lent, Store::take(), program::FONT, |page, engine, layer| {
        page.run(engine, layer)
    })
}
