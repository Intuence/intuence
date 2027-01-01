//! The first frame a program draws on the screen (ADR-0021 G2 and G4; TASKS item 240): a boot proof that
//! the kernel carries in its image, lends the display and judges (`framekernel/src/frame_proof.rs`).
//!
//! It reaches the screen as every program will: through `system.core` alone, with a handle its launcher gave
//! it before its first instruction, which it finds in its start record under the role DISPLAY (owner item
//! 454). It:
//!
//! 1. reports, with `debug_report`, each entry of its start record;
//! 2. looks for the display, and ends with [`NO_DISPLAY`] if it was not lent it;
//! 3. asks what the screen is (`display_info`), and ends with [`UNKNOWN_SCREEN`] if it is not one it can draw
//!    on: a program never guesses at a format it does not know (ADR-0021 G3);
//! 4. draws the frame into a memory object of its own. Blending reads what it draws on, and the display's
//!    memory is not cached (write-combining: ADR-0021 Amendment 1), so reading it is slow. Nobody sees a frame that is half drawn, either;
//! 5. maps the display, and copies the frame to it line by line, in the display's order of the colours, as
//!    the programs do that a person sees (`intuence-lent-screen`);
//! 6. says on BOOTSTRAP how long each took, and waits until its launcher answers;
//! 7. ends with [`DRAWN`]. It unmaps nothing: the kernel takes the display back from a process that ends.
//!
//! What it reports and says, and its exit codes, are a contract with the proof, which keeps its own copy of
//! every constant below.
#![no_std]
#![no_main]
#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod mapped;
// The typing program's own file: how it reads what the kernel says of the screen. Its tests are in
// `desktop/typing/tests/program.rs`.
#[path = "../../../../desktop/typing-program/src/shape.rs"]
mod shape;

use intuence_abi::start::role;
use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::types::Signals;
use intuence_kernel_client::vidl_rt::Handle;
use intuence_lent_screen::{CallFailed, Form};
use intuence_rendering::{Rect, Surface, first_frame};
use intuence_rt::Start;

use crate::mapped::{canvas, screen};

intuence_rt::main!(main);

/// It drew the frame, said so and was answered.
const DRAWN: u64 = 0x4452_4157;
/// It was not lent the display.
const NO_DISPLAY: u64 = 0x4E4F_4E45;
/// The screen is not one it can draw on.
const UNKNOWN_SCREEN: u64 = 0x464F_524D;
/// Its start record has no entry for its own process, or none for its launcher.
const NO_RECORD: u64 = 0x4D49_5353;
/// A call it needs failed: its low bits say which ([`Step`]).
const FAILED: u64 = 0x4641_0000;

/// What it was doing when a call failed.
#[derive(Clone, Copy)]
pub(crate) enum Step {
    Info = 1,
    Create = 2,
    MapOwn = 3,
    MapDisplay = 4,
    Clock = 5,
    Say = 6,
    Wait = 7,
}

fn main(start: &Start) -> u64 {
    for entry in start.record.entries() {
        report(u64::from(entry.role) << 32 | u64::from(entry.object_type));
        report(u64::from(entry.rights) | u64::from(entry.handle != 0) << 32);
    }
    let found = |role| {
        start
            .record
            .find(role)
            .map(|entry| Handle::from_abi(entry.handle))
    };
    let Some(display) = found(role::DISPLAY) else {
        return NO_DISPLAY;
    };
    let (Some(own), Some(launcher)) = (found(role::SELF_PROCESS), found(role::BOOTSTRAP)) else {
        return NO_RECORD;
    };
    match draw(display, own, launcher) {
        Ok(()) => DRAWN,
        Err(code) => code,
    }
}

/// Reports one value. A program the kernel launched as a boot proof may (its limits allow the developer
/// calls); a failure is ignored, since the proof then finds a value missing.
fn report(value: u64) {
    let _ = client::debug_report(value);
}

/// Draws the frame, says so to `launcher` and waits for its answer. The exit code of whatever went wrong.
fn draw(display: Handle, own: Handle, launcher: Handle) -> Result<(), u64> {
    let failed = |step: Step| FAILED | step as u64;
    let clock = || client::clock_read().map_err(|_| failed(Step::Clock));
    let info = client::display_info(display).map_err(|_| failed(Step::Info))?;
    let form = Form::of(&shape::reported(&info)).ok_or(UNKNOWN_SCREEN)?;
    let (width, height) = (form.width(), form.height());
    let side = |pixels| usize::try_from(pixels).map_err(|_| UNKNOWN_SCREEN);
    let pixels = side(width)? * side(height)?;

    // The frame, in memory of this program's own.
    let frame = canvas(own, pixels).map_err(failed)?;
    let began = clock()?;
    let mut surface = Surface::new(frame, width, height, width).ok_or(UNKNOWN_SCREEN)?;
    first_frame(&mut surface);
    let drawn = clock()?.saturating_sub(began);

    // The screen.
    let mut shown = screen(own, display, &form).map_err(|CallFailed| failed(Step::MapDisplay))?;
    let began = clock()?;
    shown.show(&form, frame, Rect::new(0, 0, width, height));
    let copied = clock()?.saturating_sub(began);

    let said = u128::from(drawn) | u128::from(copied) << 64;
    client::channel_write(launcher, &said.to_le_bytes(), &[]).map_err(|_| failed(Step::Say))?;
    // Its answer, or that it is gone: either way there is nothing more to do.
    let answered = Signals::READABLE.union(Signals::PEER_CLOSED);
    client::wait_one(launcher, answered, u64::MAX).map_err(|_| failed(Step::Wait))?;
    Ok(())
}
