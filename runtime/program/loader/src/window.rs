//! What the service reaches through raw memory: its own mappings, and the block that the build writes
//! into it. The one file of this program that may hold `unsafe` (`cargo xtask check`'s gate lists it).
//!
//! A mapping is made and read in one function here, so what a function says of its memory it has asked
//! for itself. Nothing outside this file gets a pointer.
//!
//! | Mapping | Who sees it | For how long |
//! |---|---|---|
//! | The file's first page | The function given to [`File::first_page`] | The call |
//! | The whole file | Everybody, to read | Until the service ends |
//! | New memory | The function given to [`Memory::fill`], to write | The call |

use intuence_abi::start::role;
use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::types::{
    MapAccess, MapFlags, MapRequest, ObjectRequest,
};
use intuence_kernel_client::vidl_rt::Handle;
use intuence_loader_outcome::{Outcome, PAGE, Step};
use intuence_loader_plan::{EMPTY, SIZE};
use intuence_rt::Start;

use crate::failed;

/// What the build knows of the program, in this program's read-only data. The compiler sees it empty.
/// The build writes it into the linked bytes, and refuses a service that hasn't exactly one of them.
static KNOWN: [u8; SIZE] = EMPTY;

/// The block as the build left it.
///
/// This is the only place that reads it. A plain read could be answered by the compiler, with the empty
/// block that it knows.
pub(crate) fn block() -> [u8; SIZE] {
    // SAFETY: the pointer is to a static of this very type, whose bytes are all there and are never
    // written while the program runs. Any byte is a `u8`, whatever the build wrote.
    unsafe { (&raw const KNOWN).read_volatile() }
}

/// This process, whose own address space the functions below change.
pub(crate) struct Own(Handle);

impl Own {
    /// From the start record that the runtime gave to `main`.
    pub(crate) fn of(start: &Start) -> Option<Self> {
        start
            .record
            .find(role::SELF_PROCESS)
            .map(|entry| Self(Handle::from_abi(entry.handle)))
    }

    /// Maps the first `bytes` bytes of `object`, a whole number of pages, where the kernel finds room.
    fn map(
        &self,
        object: Handle,
        bytes: u64,
        access: MapAccess,
        step: Step,
    ) -> Result<*mut u8, Outcome> {
        let request = MapRequest {
            access: Some(access),
            flags: Some(MapFlags::NONE),
            offset: Some(0),
            length: Some(bytes),
            address: Some(0),
        };
        let at =
            client::memory_map(self.0, object, &request).map_err(|error| failed(step, error))?;
        // An address of this program is a `usize`, since it is a 64-bit program.
        let at = usize::try_from(at).map_err(|_| Outcome::failed(step, 0))?;
        Ok(core::ptr::with_exposed_provenance_mut(at))
    }

    /// Unmaps what [`map`](Self::map) mapped at `at`.
    fn unmap(&self, at: *mut u8, bytes: u64, step: Step) -> Result<(), Outcome> {
        client::memory_unmap(self.0, at.addr() as u64, bytes).map_err(|error| failed(step, error))
    }
}

/// The program's file: a sealed image, which the boot loader verified.
pub(crate) struct File(Handle);

impl File {
    /// From the start record that the runtime gave to `main`. `None` if the kernel had no file.
    pub(crate) fn of(start: &Start) -> Option<Self> {
        start
            .record
            .find(role::IMAGE)
            .map(|entry| Self(Handle::from_abi(entry.handle)))
    }

    /// The object, to map it into the program.
    pub(crate) const fn object(&self) -> Handle {
        self.0
    }

    /// Lets `read` see the first page, and takes the mapping away again.
    pub(crate) fn first_page<T>(
        &self,
        own: &Own,
        read: impl FnOnce(&[u8; PAGE as usize]) -> T,
    ) -> Result<T, Outcome> {
        let first = own.map(self.0, PAGE, MapAccess::READ, Step::MapHeader)?;
        // SAFETY: the kernel has just mapped a page there for this process, to read, and `own` is the
        // handle of this process, by `Own::of`. It stays mapped until the line below, which `read`'s
        // borrow doesn't outlive. The object is a sealed image: nobody can write its pages, and one
        // that isn't what the boot loader verified ends this thread when it is touched and is never
        // read.
        let result = read(unsafe { &*first.cast_const().cast::<[u8; PAGE as usize]>() });
        own.unmap(first, PAGE, Step::UnmapHeader)?;
        Ok(result)
    }

    /// Maps the whole file, which has `length` bytes by its header, until the service ends.
    pub(crate) fn whole(&self, own: &Own, length: u64) -> Result<&'static [u8], Outcome> {
        // A length that is too large to be rounded up is refused by the kernel, as each one is that the
        // object doesn't have.
        let bytes = length.checked_next_multiple_of(PAGE).unwrap_or(u64::MAX);
        let first = own.map(self.0, bytes, MapAccess::READ, Step::MapFile)?;
        let length = usize::try_from(length).map_err(|_| Outcome::failed(Step::MapFile, 0))?;
        // SAFETY: the kernel has just mapped `bytes` bytes there for this process, to read, and those are
        // at least `length`. Nothing here unmaps them, and nobody else can: from the beginning of its
        // start on, only the process itself changes its address space. Nobody can write the pages, as in
        // `first_page`. The mapping lies in the user half, so its length is no more than an `isize`.
        Ok(unsafe { core::slice::from_raw_parts(first, length) })
    }
}

/// New memory for the program: pages of zeros that nobody else has.
pub(crate) struct Memory {
    object: Handle,
}

impl Memory {
    /// Makes `pages` pages.
    pub(crate) fn new(pages: u64, step: Step) -> Result<Self, Outcome> {
        let request = ObjectRequest {
            length: Some(pages.saturating_mul(PAGE)),
        };
        client::memory_object_create(&request)
            .map(|object| Self { object })
            .map_err(|error| failed(step, error))
    }

    /// The object, to map it into the program.
    pub(crate) const fn object(&self) -> Handle {
        self.object
    }

    /// Lets `fill` write the first `pages` pages, and takes the mapping away again.
    pub(crate) fn fill<T>(
        &mut self,
        own: &Own,
        pages: u64,
        fill: impl FnOnce(&mut [u8]) -> T,
    ) -> Result<T, Outcome> {
        let bytes = pages.saturating_mul(PAGE);
        let access = MapAccess::READ.union(MapAccess::WRITE);
        let first = own.map(self.object, bytes, access, Step::MapToFill)?;
        let length = usize::try_from(bytes).map_err(|_| Outcome::failed(Step::MapToFill, 0))?;
        // SAFETY: the kernel has just mapped `bytes` bytes there for this process, to read and to write,
        // in a place that was free, so no other reference here is to that memory: this file makes none to
        // new memory but this one, and it ends before the line below. Each byte has a value, since the
        // kernel zeroes an object's pages. The program has the same pages mapped, or gets them, but it has
        // no thread yet, and nobody else has the object, whose handle stays here. The mapping lies in the
        // user half, so its length is no more than an `isize`.
        let result = fill(unsafe { core::slice::from_raw_parts_mut(first, length) });
        own.unmap(first, bytes, Step::UnmapFilled)?;
        Ok(result)
    }

    /// Closes the handle. The memory is then the program's alone, as far as it is mapped there.
    pub(crate) fn close(self) -> Result<(), Outcome> {
        client::handle_close(self.object).map_err(|error| failed(Step::CloseHandle, error))
    }
}
