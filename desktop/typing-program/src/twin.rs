//! The typing program's twin: the same program, with a strip below its page that says which keys
//! arrived and when (`strip.rs`). **It is for tests alone, and no package that leaves a test has
//! it.**
//!
//! It has the program's own files for everything else, and the same handles.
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
mod strip;

use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::kernel::server::WaitOneError;
use intuence_kernel_client::system_kernel::types::Signals;
use intuence_kernel_client::vidl_rt::CallError;
use intuence_lent_screen::CallFailed;
use intuence_rt::Start;

use crate::calls::{Calls, Lent};
use crate::program::Store;
use crate::strip::WaitUntil;

intuence_rt::main!(main);

fn main(start: &Start) -> u64 {
    let Ok(began) = client::clock_read() else {
        return program::CALL_FAILED;
    };
    let Some(lent) = Lent::of(&start.record) else {
        return program::NO_RECORD;
    };
    strip::run(lent, Store::take(), program::FONT, began)
}

impl WaitUntil for Calls {
    fn wait_until(&mut self, deadline: u64) -> Result<(), CallFailed> {
        match client::wait_one(self.keyboard, Signals::READABLE, deadline) {
            Ok(_) => Ok(()),
            Err(CallError::Method(refused)) if refused.error == WaitOneError::TimedOut => Ok(()),
            Err(_) => Err(CallFailed),
        }
    }
}
