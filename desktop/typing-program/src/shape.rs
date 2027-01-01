//! What the kernel says of the screen, in the words of `intuence-lent-screen`.
//!
//! Nothing here calls the kernel. So the tests in `desktop/typing/tests/program.rs` compile this
//! file too, with the types of the same interface. `first-frame` compiles it as well
//! (`tests/kernel/first-frame`): it reads the screen as this program does.

use intuence_kernel_client::system_kernel::types::{DisplayInfo, PixelFormat};
use intuence_kernel_client::vidl_rt::Reported;
use intuence_lent_screen::{Colours, ReportedScreen};

/// A number that the kernel leaves out is 0 here, and `Form::of` refuses that.
///
/// A format that has no name here is an order of colours that the program doesn't know, whatever
/// its number is. `Form::of` refuses that as well: a program never guesses (ADR-0021 G3).
pub(crate) fn reported(info: &DisplayInfo) -> ReportedScreen {
    ReportedScreen {
        width: info.width.unwrap_or(0),
        height: info.height.unwrap_or(0),
        stride: info.stride.unwrap_or(0),
        length: info.length.unwrap_or(0),
        colours: match info.format {
            Some(Reported::Known(PixelFormat::Bgrx)) => Some(Colours::BlueFirst),
            Some(Reported::Known(PixelFormat::Rgbx)) => Some(Colours::RedFirst),
            _ => None,
        },
    }
}
