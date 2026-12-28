//! The Loader Service, and the program that it starts from a file (VNBF §8.3; TASKS item 247): the order in
//! which the build makes the two.
//!
//! 1. Both are linked against `system.core`, with the programs that the kernel carries (`ring3::programs`).
//! 2. The program is packed as an EXE image. The boot medium gets this very image, signed.
//! 3. The service's own planner lays the image out. If the service would refuse it, the build stops here and
//!    says why. Otherwise it says what the program costs the service, beside what it may cost.
//! 4. What the service has to know of the image is written into it: the content digest, the release of
//!    `system.core` and the import slots (`vnbf_pack::loader`).
//! 5. The service is described for the kernel, like each program that the kernel carries.
//! 6. The finished kernel is held to it ([`check_kernel`]), and a boot's line on what the program has mapped
//!    to the plan ([`mapped`]).
//!
//! So a service knows one image, and each target directory has a pair of its own.

use std::path::{Path, PathBuf};

use vnbf_pack::carried;
use vnbf_pack::corelib::{self, CoreLib, Listing};
use vnbf_pack::exe::{self, ExeOptions, PackedExe, Stack};
use vnbf_pack::loader::{self, Abi, Known, Plan};

use super::{
    CarriedFile, CarriedKind, Program, USERSPACE_CONFIG, core_linked, linked, read_listing,
    ring3_dir, write_carried, write_if_changed,
};
use crate::{Result, read_file, repo_root};

/// The service: a program that the kernel carries.
pub(super) const SERVICE: Program = Program {
    package: "intuence-loader-service",
    name: "loader_service",
    entry: None,
};

/// The program that it starts. The kernel doesn't carry this one.
pub(super) const FILE_PROGRAM: Program = Program {
    package: "file-program",
    name: "file_program",
    entry: None,
};

/// The program's stack: 32 pages, the most that the service maps. `tests/kernel/file-program` uses it down
/// to nearly its end.
const STACK: Stack = Stack {
    reserve: 0x2_0000,
    commit: 0x1_0000,
};

/// What the release serves a program. The kernel says the same in each start record, and there the service
/// has it from: at major 0 a program runs with its own minor alone (`intuence_abi::start::ABI_MIN_MINOR`).
const ABI: Abi = Abi {
    major: intuence_version::USER_ABI_MAJOR,
    oldest_minor: intuence_version::USER_ABI_MINOR,
    newest_minor: intuence_version::USER_ABI_MINOR,
};

/// The file name of the program's image.
const IMAGE: &str = "file-program.program";

/// Where [`build`] puts the program's image, which has no signature yet.
pub(super) fn image_path(target: Option<&Path>) -> PathBuf {
    ring3_dir(target).join(IMAGE)
}

/// The program as one build made it, and what its service is told of it.
struct Made {
    /// The image, with no signature yet.
    image: Vec<u8>,
    known: Known,
    core: CoreLib,
    listing: Listing,
}

/// An error of the packer's about `what`, in words.
fn failed(what: &str, error: &dyn core::fmt::Display) -> String {
    format!("vnbf-pack: {what}: {error}")
}

/// Packs the program with `stack`. It has been linked, and so has `system.core`, whose exports are listed in
/// `exports`.
fn packed(target: Option<&Path>, exports: &Path, stack: Stack) -> Result<(PackedExe, Listing)> {
    let listing = read_listing(exports)?;
    let options = ExeOptions {
        cpu_features: 0,
        flags: String::from_utf8(read_file(&repo_root().join(USERSPACE_CONFIG))?)
            .map_err(|_| format!("{USERSPACE_CONFIG} is not UTF-8"))?,
        toolchain: crate::toolchain::toolchain()?.krn.clone(),
        stack,
        core: Some(&listing),
    };
    let elf = read_file(&linked(target, &FILE_PROGRAM))?;
    let image = exe::pack(&elf, &options).map_err(|e| failed(FILE_PROGRAM.package, &e))?;
    Ok((image, listing))
}

/// Packs the program and works out what its service is told. The same input gives the same bytes, so this
/// can be asked again after the build.
fn made(target: Option<&Path>, exports: &Path) -> Result<Made> {
    let (image, listing) = packed(target, exports, STACK)?;
    let core = corelib::describe(&read_file(&core_linked(target))?, &listing)
        .map_err(|e| failed("system.core", &e))?;
    let known = loader::known(&image.bytes, &image.imports, &core)
        .map_err(|e| failed(FILE_PROGRAM.package, &e))?;
    Ok(Made {
        image: image.bytes,
        known,
        core,
        listing,
    })
}

/// What `words` says of the service's plan for `made`.
fn planned(made: &Made, words: fn(&Plan<'_>) -> String) -> Result<String> {
    // The planner takes a signed file alone. This signature goes nowhere else.
    let signed = crate::first_program::sign(&made.image)?;
    loader::plan(&signed, &made.known, &made.core, ABI)
        .map(|plan| words(&plan))
        .map_err(|e| failed(FILE_PROGRAM.package, &e))
}

/// Packs the program, and describes a service that knows it into `out`. Both have been linked, and so has
/// `system.core`, whose exports are listed in `exports`.
pub(super) fn build(target: Option<&Path>, exports: &Path, out: &Path) -> Result {
    let made = made(target, exports)?;
    write_if_changed(&image_path(target), &made.image)?;
    println!(
        "vnbf-pack: the Loader Service takes {}: {}",
        FILE_PROGRAM.package,
        planned(&made, loader::figures)?
    );
    let elf = read_file(&linked(target, &SERVICE))?;
    let mut service = carried::describe_program(&elf, Some(&made.listing))
        .map_err(|e| failed(SERVICE.package, &e))?;
    loader::write_into(&mut service, &made.known).map_err(|e| failed(SERVICE.package, &e))?;
    write_carried(&service, SERVICE.name, out)
}

/// Holds the finished `kernel` image, named `what`, to the program that [`build`] made: see
/// `vnbf_pack::loader::check_kernel`.
pub(super) fn check_kernel(
    target: Option<&Path>,
    exports: &Path,
    what: &str,
    kernel: &[u8],
) -> Result {
    let made = made(target, exports)?;
    loader::check_kernel(kernel, &made.known).map_err(|e| failed(what, &e))
}

/// What the program has mapped once the service has made it ready, in the words of the kernel's line on it
/// (`framekernel/src/first_file.rs`), by the service's own plan.
pub(super) fn mapped(target: Option<&Path>, exports: &Path) -> Result<String> {
    planned(&made(target, exports)?, loader::mapped)
}

/// The image of another good program, with no signature yet: [`FILE_PROGRAM`] with a stack of one page less.
/// This build's service doesn't know it. All else is the same, so every other check of the boot has the file
/// that it needs, and only the digest tells the two apart.
pub(super) fn another(target: Option<&Path>, exports: &Path) -> Result<Vec<u8>> {
    let stack = Stack {
        reserve: STACK.reserve - 0x1000,
        ..STACK
    };
    Ok(packed(target, exports, stack)?.0.bytes)
}

/// The program's image, as a file that one build wrote.
pub(super) fn image_file(target: Option<&Path>) -> CarriedFile {
    CarriedFile {
        program: FILE_PROGRAM.name,
        kind: CarriedKind::Image,
        file: IMAGE.to_string(),
        path: image_path(target),
    }
}
