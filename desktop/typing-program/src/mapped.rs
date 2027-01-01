//! The lent screen, mapped: the only file of this program that may hold `unsafe` (`cargo xtask
//! check`'s gate lists it).
//!
//! `first-frame` has these two functions too, word for word (`tests/kernel/first-frame`). The two
//! programs share no library that may call the kernel. Whoever changes one of them changes both.

use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::types::{MapAccess, MapFlags, MapRequest};
use intuence_kernel_client::vidl_rt::Handle;
use intuence_lent_screen::{CallFailed, Form, Screen};

/// Maps the first `length` bytes of `object` for this process, whose handle `own` is, to read and
/// write, where the kernel finds room.
fn map(own: Handle, object: Handle, length: u64) -> Result<*mut u32, CallFailed> {
    let request = MapRequest {
        access: Some(MapAccess::READ.union(MapAccess::WRITE)),
        flags: Some(MapFlags::NONE),
        offset: Some(0),
        length: Some(length),
        address: Some(0),
    };
    let at = client::memory_map(own, object, &request).map_err(|_| CallFailed)?;
    let at = usize::try_from(at).map_err(|_| CallFailed)?;
    Ok(core::ptr::with_exposed_provenance_mut(at))
}

/// Maps the whole display. A program calls this once, and maps nothing after it.
pub(crate) fn screen(own: Handle, display: Handle, form: &Form) -> Result<Screen, CallFailed> {
    let first = map(own, display, form.bytes())?;
    // SAFETY:
    // - The kernel has just mapped all `form.bytes()` bytes at `first`, to read and write, at the
    //   start of a page. `form.words()` words of four bytes are no more than that.
    // - It found the place free, so nothing else in the program refers to it. The address goes
    //   nowhere but into this value.
    // - The program unmaps nothing, and after this it maps nothing.
    // - The kernel may take the screen away. The screen lies outside of everything that Rust has
    //   allocated in this program, again since the place was free. And the program has one thread.
    Ok(unsafe { Screen::new(first, form.words()) })
}
