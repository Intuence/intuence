//! A program's mappings as memory Rust can use: the frame it draws, in an object of its own, and the display. Each
//! function here makes the mapping it gives out, so what it says of that memory it has asked for itself.
//!
//! Two programs compile this file, each for itself: first-frame, which uses both mappings and only writes to the
//! display, and typed-keys, which maps the display alone, writes to it and reads back what it wrote (TASKS item
//! 427). "This program", below, is the one that it is compiled into. It is the only file of either that may hold
//! `unsafe` (`cargo xtask check`'s gate lists it), and neither maps anything after the display.
//!
//! A program that compiles it has a `Step` at its root, which says what it was doing when a call failed, with
//! `MapDisplay`, and with `Create` and `MapOwn` for [`canvas`].

use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::types::{
    MapAccess, MapFlags, MapRequest, ObjectRequest,
};
use intuence_kernel_client::vidl_rt::Handle;

use crate::Step;

/// Bytes of a page.
const PAGE: u64 = 4096;
/// Bytes of a pixel, and of a word of the display.
const WORD: u64 = size_of::<u32>() as u64;

/// Maps the first `length` bytes of `object` for this process, whose handle `own` is, to read and write, where
/// the kernel finds room.
fn map(own: Handle, object: Handle, length: u64, step: Step) -> Result<*mut u32, Step> {
    let request = MapRequest {
        access: Some(MapAccess::READ.union(MapAccess::WRITE)),
        flags: Some(MapFlags::NONE),
        offset: Some(0),
        length: Some(length),
        address: Some(0),
    };
    let at = client::memory_map(own, object, &request).map_err(|_| step)?;
    usize::try_from(at)
        .map(core::ptr::with_exposed_provenance_mut)
        .map_err(|_| step)
}

/// Memory of this program's own for `pixels` pixels, all zero.
#[allow(dead_code)] // typed-keys has no frame of its own.
pub(crate) fn canvas(own: Handle, pixels: usize) -> Result<&'static mut [u32], Step> {
    let bytes = (pixels as u64)
        .checked_mul(WORD)
        .and_then(|bytes| bytes.checked_next_multiple_of(PAGE))
        .ok_or(Step::Create)?;
    let request = ObjectRequest {
        length: Some(bytes),
    };
    let object = client::memory_object_create(&request).map_err(|_| Step::Create)?;
    let first = map(own, object, bytes, Step::MapOwn)?;
    // SAFETY: `own` is this process's own handle, which `main` takes from the entry its start record has for that,
    // so `memory_map` has just put all `bytes` bytes of a new object into this program's memory, at the start of a
    // page, to read and write, in a place that was free: no other reference of this program is to any of it. They
    // hold `pixels` words, and each has a value, since the kernel zeroes an object's pages. Nobody else has the
    // object, whose handle stays here, and nothing unmaps it, so the memory is this slice's for as long as the
    // program lives.
    Ok(unsafe { core::slice::from_raw_parts_mut(first, pixels) })
}

/// The display's memory, mapped. Every access is volatile: it is a device's memory, which the kernel maps
/// write-combining (ADR-0021 Amendment 1) and may take away at any time, and then the next access ends the
/// program. Its writes may wait in the processor's write-combining buffers until [`Screen::fence`].
pub(crate) struct Screen {
    first: *mut u32,
    words: usize,
}

impl Screen {
    /// Maps the display behind `display`, all `length` bytes of it.
    pub(crate) fn map(own: Handle, display: Handle, length: u64) -> Result<Self, Step> {
        let words = usize::try_from(length / WORD).map_err(|_| Step::MapDisplay)?;
        let first = map(own, display, length, Step::MapDisplay)?;
        Ok(Self { first, words })
    }

    /// Writes `line`'s pixels, `0xXXRRGGBB` each, from word `first` on, with red and blue changed over if
    /// `swapped`. What would lie past the display's end is not written.
    pub(crate) fn write(&mut self, first: usize, line: &[u32], swapped: bool) {
        for (pixel, word) in line.iter().zip(first..self.words) {
            let value = if swapped { swap(*pixel) } else { *pixel };
            let at = self.first.wrapping_add(word);
            // SAFETY: `word` is under `self.words`, so `at` is a word of the mapping [`Self::map`] made, whole, to
            // read and write. This value alone refers to that memory, and gives out no reference to it.
            unsafe { at.write_volatile(value) };
        }
    }

    /// Word `word` as the display has it, or `None` past its end. For what this program wrote itself, call
    /// [`Self::fence`] first. It is slow, since the display's memory is not cached.
    #[allow(dead_code)] // first-frame reads nothing back.
    pub(crate) fn read(&self, word: usize) -> Option<u32> {
        if word >= self.words {
            return None;
        }
        let at = self.first.wrapping_add(word);
        // SAFETY: `word` is under `self.words`, so `at` is a word of the mapping [`Self::map`] made, whole. It can be
        // read, since `map` asks for reading and writing, and any 32 bits are a `u32`. This gives out no reference to
        // that memory. If the loan of the display is over by now, its pages are gone from this program, and nothing
        // else lies there, since nothing is mapped after the display: the access faults and the kernel ends the
        // program, and nothing else happens.
        Some(unsafe { at.read_volatile() })
    }

    /// Makes every write so far reach the display before any later store of this program's (SFENCE): before
    /// it says that it drew, so whoever reads the display then sees the frame (ADR-0021 Amendment 1, the
    /// fence rule).
    pub(crate) fn fence(&self) {
        // SAFETY: SFENCE needs SSE, which every x86-64 processor has and this program's target
        // (`x86-64-v3`) includes. It only orders this program's own stores.
        unsafe { core::arch::x86_64::_mm_sfence() };
    }
}

/// `pixel` with its red and its blue changed over.
const fn swap(pixel: u32) -> u32 {
    pixel & 0xFF00_FF00 | pixel >> 16 & 0xFF | (pixel & 0xFF) << 16
}
