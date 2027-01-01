//! This program's two mappings: the frame that it draws, in an object of its own, and the display.
//! It is the only file of the program that may hold `unsafe` (`cargo xtask check`'s gate lists it).
//!
//! The typing program has `map` and `screen` too, word for word (`desktop/typing-program`). The two
//! programs share no library that may call the kernel. Whoever changes one of them changes both.

use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::types::{
    MapAccess, MapFlags, MapRequest, ObjectRequest,
};
use intuence_kernel_client::vidl_rt::Handle;
use intuence_lent_screen::{CallFailed, Form, Screen};

use crate::Step;

/// Bytes of a page.
const PAGE: u64 = 4096;
/// Bytes of a pixel.
const WORD: u64 = size_of::<u32>() as u64;

/// Memory of this program's own for `pixels` pixels, all zero.
pub(crate) fn canvas(own: Handle, pixels: usize) -> Result<&'static mut [u32], Step> {
    let bytes = (pixels as u64)
        .checked_mul(WORD)
        .and_then(|bytes| bytes.checked_next_multiple_of(PAGE))
        .ok_or(Step::Create)?;
    let request = ObjectRequest {
        length: Some(bytes),
    };
    let object = client::memory_object_create(&request).map_err(|_| Step::Create)?;
    let first = map(own, object, bytes).map_err(|CallFailed| Step::MapOwn)?;
    // SAFETY: `own` is this process's own handle, which `main` takes from the entry its start record
    // has for that. So `memory_map` has just put all `bytes` bytes of a new object into this
    // program's memory, at the start of a page, to read and write, in a place that was free: no
    // other reference of this program is to any of it. They hold `pixels` words, and each has a
    // value, since the kernel zeroes an object's pages. Nobody else has the object, whose handle
    // stays here, and nothing unmaps it, so the memory is this slice's for as long as the program
    // lives.
    Ok(unsafe { core::slice::from_raw_parts_mut(first, pixels) })
}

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
