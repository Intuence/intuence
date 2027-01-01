//! The display's memory, mapped: the only file of this program that may hold `unsafe` (`cargo xtask check`'s gate
//! lists it).
//!
//! This program reads back what it wrote (TASKS item 427). `intuence-lent-screen`, which the programs use that a
//! person sees, never reads the screen. So this program has a form of its own, for its proof alone.

use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::types::{MapAccess, MapFlags, MapRequest};
use intuence_kernel_client::vidl_rt::Handle;

use crate::Step;

/// Bytes of a word of the display.
const WORD: u64 = size_of::<u32>() as u64;

/// The display's memory, mapped. Every access is volatile: it is a device's memory, which the kernel maps
/// write-combining (ADR-0021 Amendment 1) and may take away at any time, and then the next access ends the
/// program. Its writes may wait in the processor's write-combining buffers until [`Screen::fence`].
pub(crate) struct Screen {
    first: *mut u32,
    words: usize,
}

impl Screen {
    /// Maps the display behind `display`, all `length` bytes of it, for this process, whose handle `own` is, to
    /// read and write, where the kernel finds room. The program maps nothing after it.
    pub(crate) fn map(own: Handle, display: Handle, length: u64) -> Result<Self, Step> {
        let words = usize::try_from(length / WORD).map_err(|_| Step::MapDisplay)?;
        let request = MapRequest {
            access: Some(MapAccess::READ.union(MapAccess::WRITE)),
            flags: Some(MapFlags::NONE),
            offset: Some(0),
            length: Some(length),
            address: Some(0),
        };
        let at = client::memory_map(own, display, &request).map_err(|_| Step::MapDisplay)?;
        let at = usize::try_from(at).map_err(|_| Step::MapDisplay)?;
        let first = core::ptr::with_exposed_provenance_mut(at);
        Ok(Self { first, words })
    }

    /// Writes `line`'s pixels, `0xXXRRGGBB` each, from word `first` on. What would lie past the display's end is
    /// not written.
    pub(crate) fn write(&mut self, first: usize, line: &[u32]) {
        for (pixel, word) in line.iter().zip(first..self.words) {
            let at = self.first.wrapping_add(word);
            // SAFETY: `word` is under `self.words`, so `at` is a word of the mapping [`Self::map`] made, whole, to
            // read and write. This value alone refers to that memory, and gives out no reference to it. If the loan
            // of the display is over by now, the access faults and the kernel ends the program, as in
            // [`Self::read`].
            unsafe { at.write_volatile(*pixel) };
        }
    }

    /// Word `word` as the display has it, or `None` past its end. For what this program wrote itself, call
    /// [`Self::fence`] first. It is slow, since the display's memory is not cached.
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
