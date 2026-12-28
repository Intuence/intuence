//! What the build tells the Loader Service of its one program (TASKS item 247; ADR-0005 Amendment 13;
//! VNBF errata EX3).
//!
//! The service starts one program from its file, and no other. It holds a block with what it has to know of
//! it ([`Known`]): the content digest of the image, the release of `system.core` that the program was bound
//! against, and its import slots, which an EXE image has no section for yet. The compiler sees that block
//! empty. Only this module writes it.
//!
//! 1. The program and the service are linked, and [`crate::exe::pack`] makes the program's image.
//! 2. [`known`] makes of the image what the service is told.
//! 3. [`plan`] runs the service's own planner over the signed image. A program that the service would refuse
//!    is found here, by the build, and not by a boot.
//! 4. [`write_into`] writes the block into the description of the service that the kernel carries.
//! 5. [`check_kernel`] looks at the finished kernel image: it has the block once, with those contents.
//!
//! Signing changes neither the digest nor anything else that the block says, so step 2 may come before it.
//! The kernel's signature covers the block, as it covers the rest of the service.

use core::fmt;

use intuence_loader_outcome::{MAX_PAGE_TABLES, MAX_STACK_PAGES, SERVICE};
pub use intuence_loader_plan::{Abi, Known, Plan, PlanError};
use intuence_loader_plan::{Access as PartAccess, EMPTY, MARK, MAX_PARTS, SIZE, Slot};
use vnbf_format::{Image, ParseOptions};

use crate::carried::{Access, Carried};
use crate::corelib::CoreLib;
use crate::exe::{self, Imports};
use crate::krn::VerifyError;

/// Why the service can't be told of the program, or doesn't have what it was told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoaderError {
    /// The image isn't one that [`crate::exe::verify`] accepts.
    Image(VerifyError),
    /// The table of import slots is another image's.
    AnotherImage,
    /// The program was bound against another `system.core`.
    Core,
    /// `system.core` has no such export at the place that the table names.
    Export(String),
    /// The block has no room for this many import slots.
    Slots(usize),
    /// The service would refuse the program.
    Plan(PlanError),
    /// The service has this many blocks, and not one.
    Blocks(usize),
    /// The service could write over its block, or run it: it is mapped like this.
    Place(Access),
    /// The service's block isn't empty, or its end is missing: it isn't as the compiler leaves it.
    Written,
    /// The kernel image has this many blocks, and not one.
    KernelBlocks(usize),
    /// The kernel image has the block as the compiler left it.
    KernelEmpty,
    /// The kernel image's block says something else.
    KernelBlock,
    /// The kernel image has the program's digest this many times, and not once, or somewhere else than in
    /// the block.
    KernelDigest(usize),
    /// The kernel image has this many blocks, and is to have none.
    KernelService(usize),
}

impl fmt::Display for LoaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Image(e) => write!(f, "the program's image: {e}"),
            Self::AnotherImage => {
                f.write_str("the table of import slots was made for another image")
            }
            Self::Core => f.write_str("the program was bound against another system.core"),
            Self::Export(symbol) => {
                write!(f, "system.core has no export `{symbol}` where the program's table says")
            }
            Self::Slots(count) => write!(
                f,
                "the program has {count} import slots, more than the Loader Service has room for"
            ),
            // The words say what is wrong, and the error itself has the figures.
            Self::Plan(e) => write!(
                f,
                "the Loader Service would refuse the program: it ends with {:?} ({e:?})",
                e.outcome()
            ),
            Self::Blocks(count) => write!(
                f,
                "the Loader Service has {count} blocks for what it knows of its program; it has to have one"
            ),
            Self::Place(access) => write!(
                f,
                "the Loader Service's block is in memory that is mapped as {access:?}, and not read-only"
            ),
            Self::Written => f.write_str(
                "the Loader Service's block isn't whole and empty, as the compiler leaves it",
            ),
            Self::KernelBlocks(count) => write!(
                f,
                "the kernel image has {count} blocks of a Loader Service; it has to have one"
            ),
            Self::KernelEmpty => f.write_str(
                "the kernel image has a Loader Service that wasn't told of a program: its block is empty",
            ),
            Self::KernelBlock => f.write_str(
                "the kernel image has a Loader Service that was told of another program",
            ),
            Self::KernelDigest(count) => write!(
                f,
                "the kernel image has the program's digest {count} times; it has to have it once, in the \
                 Loader Service's block"
            ),
            Self::KernelService(count) => write!(
                f,
                "the kernel image has {count} blocks of a Loader Service; this kernel is to carry none"
            ),
        }
    }
}

impl std::error::Error for LoaderError {}

/// What the service is told of the program whose image is `image`, signed or not. `imports` is the table
/// that [`crate::exe::pack`] gave beside the image, and `core` the `system.core` that the service will bind
/// it to.
///
/// # Errors
///
/// [`LoaderError`]: the three don't belong together, or the block has no room.
pub fn known(image: &[u8], imports: &Imports, core: &CoreLib) -> Result<Known, LoaderError> {
    let verified = exe::verify(image).map_err(LoaderError::Image)?;
    if verified.build_id != imports.build_id {
        return Err(LoaderError::AnotherImage);
    }
    // A program that was read with no library has no imports, so it runs beside any.
    if imports.core.is_some_and(|bound| bound != core.release)
        || (imports.core.is_none() && !imports.slots.is_empty())
    {
        return Err(LoaderError::Core);
    }
    let slots = imports
        .slots
        .iter()
        .map(|import| {
            core.exports
                .get(import.export)
                .filter(|export| export.name == import.symbol)
                .map(|export| Slot {
                    at: import.slot,
                    export: export.offset,
                })
                .ok_or_else(|| LoaderError::Export(import.symbol.clone()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let developer = ParseOptions {
        developer_mode: true,
        ..ParseOptions::default()
    };
    let digest = Image::parse(image, developer)
        .map_err(|e| LoaderError::Image(VerifyError::Container(e)))?
        .header()
        .content_digest;
    Known::new(digest, core.release, &slots).ok_or(LoaderError::Slots(slots.len()))
}

/// What the service will do with the signed image `file`, by its own planner. `abi` is what the release
/// serves (`intuence_abi`).
///
/// # Errors
///
/// [`LoaderError::Plan`], with the figure that is too large where it is one.
pub fn plan<'a>(
    file: &'a [u8],
    known: &'a Known,
    core: &CoreLib,
    abi: Abi,
) -> Result<Plan<'a>, LoaderError> {
    Plan::new(file, known, &core.release, abi).map_err(LoaderError::Plan)
}

/// What the program costs the service, beside what it may cost, in words for whoever builds it. The page
/// tables are counted for the places that need the most, with those for the screen among them.
#[must_use]
pub fn figures(plan: &Plan<'_>) -> String {
    format!(
        "{} parts of at most {MAX_PARTS}, {} pages of stack of at most {MAX_STACK_PAGES}, up to {} page tables \
         of at most {MAX_PAGE_TABLES}, up to {} units for unmapping of at most {}",
        plan.parts().count(),
        plan.stack_pages(),
        plan.page_tables(),
        plan.unmapping().most,
        SERVICE.change_burst
    )
}

/// The mappings that the program has once the service has made it ready, and their pages, by what they allow:
/// the words of the kernel's line on them (`framekernel/src/first_file.rs`), which a test compares. Each part
/// of the plan is one mapping, and the stack is one more.
#[must_use]
pub fn mapped(plan: &Plan<'_>) -> String {
    let share = |access| {
        plan.parts()
            .filter(|part| part.access == access)
            .fold((0_u64, 0_u64), |(count, pages), part| {
                (count.saturating_add(1), pages.saturating_add(part.pages))
            })
    };
    let (read, read_pages) = share(PartAccess::Read);
    let (write, write_pages) = share(PartAccess::ReadWrite);
    let (execute, execute_pages) = share(PartAccess::ReadExecute);
    format!(
        "mappings and pages: read {read} and {read_pages}, read and write {} and {}, read and execute {execute} \
         and {execute_pages}; none to write and to execute",
        write.saturating_add(1),
        write_pages.saturating_add(plan.stack_pages())
    )
}

/// Writes the block into `service`, the description of the linked Loader Service.
///
/// # Errors
///
/// [`LoaderError`]: `service` doesn't have exactly one block, in memory that is only ever read, and empty.
/// Then nothing was written.
pub fn write_into(service: &mut Carried, known: &Known) -> Result<(), LoaderError> {
    let count: usize = service
        .segments
        .iter()
        .map(|segment| places(&segment.bytes, &MARK).count())
        .sum();
    let found = service.segments.iter_mut().find_map(|segment| {
        let at = places(&segment.bytes, &MARK).next()?;
        Some((segment.access, segment.bytes.get_mut(at..)?))
    });
    let (access, rest) = match found {
        Some(found) if count == 1 => found,
        _ => return Err(LoaderError::Blocks(count)),
    };
    if access != Access::Read {
        return Err(LoaderError::Place(access));
    }
    // A description may leave out the zeros at the end of a segment. The block is no such end: its count
    // and its slots have to be in the file, to be written.
    let block = rest
        .first_chunk_mut::<SIZE>()
        .filter(|block| **block == EMPTY)
        .ok_or(LoaderError::Written)?;
    *block = known.write();
    Ok(())
}

/// Looks at the finished `kernel` image, as it lies on the disk: it has one block, which says `known`, and
/// the program's digest nowhere else.
///
/// # Errors
///
/// [`LoaderError`], one of those that name the kernel image.
pub fn check_kernel(kernel: &[u8], known: &Known) -> Result<(), LoaderError> {
    let blocks: Vec<usize> = places(kernel, &MARK).collect();
    let &[at] = blocks.as_slice() else {
        return Err(LoaderError::KernelBlocks(blocks.len()));
    };
    let expected = known.write();
    match kernel.get(at..).and_then(<[u8]>::first_chunk::<SIZE>) {
        Some(block) if *block == expected => {}
        Some(block) if *block == EMPTY => return Err(LoaderError::KernelEmpty),
        _ => return Err(LoaderError::KernelBlock),
    }
    // The digest comes first behind the mark, as `Known::write` puts it.
    let digest = expected
        .get(MARK.len()..)
        .and_then(<[u8]>::first_chunk::<64>)
        .ok_or(LoaderError::KernelBlock)?;
    let digests: Vec<usize> = places(kernel, digest).collect();
    if digests != [at.saturating_add(MARK.len())] {
        return Err(LoaderError::KernelDigest(digests.len()));
    }
    Ok(())
}

/// Looks at the finished image of a `kernel` that is to carry no Loader Service: it has no block, empty or
/// not.
///
/// # Errors
///
/// [`LoaderError::KernelService`].
pub fn check_no_service(kernel: &[u8]) -> Result<(), LoaderError> {
    match places(kernel, &MARK).count() {
        0 => Ok(()),
        count => Err(LoaderError::KernelService(count)),
    }
}

/// Where `what` begins in `bytes`, each time.
fn places<'a>(bytes: &'a [u8], what: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    bytes
        .windows(what.len().max(1))
        .enumerate()
        .filter_map(move |(at, there)| (there == what).then_some(at))
}
