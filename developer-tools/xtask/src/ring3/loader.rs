//! The Loader Service, and the program that it starts from a file (VNBF §8.3; TASKS item 247): the order in
//! which the build makes the two.
//!
//! 1. Both are linked against `system.core`, with the programs that the kernel carries (`ring3::programs`).
//! 2. The program is packed as an EXE image. The boot medium gets this very image, signed.
//! 3. The service's own planner lays the image out. If the service would refuse it, the build stops here and
//!    says why. Otherwise it says what the program costs the service, beside what it may cost. The planner takes
//!    a signed file alone, so the image is signed for it, as the boot medium's is. That takes fixed bytes, for the
//!    test keys only, so a host that gives no random numbers builds this too (TASKS item 275).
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
use vnbf_pack::loader::{self, Abi, Known, LoaderError, Plan, PlanError};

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

/// Packs the program with `stack` and the declared `cpu_features`, of which a real one has none. It has been
/// linked, and so has `system.core`, whose exports are listed in `exports`.
fn packed(
    target: Option<&Path>,
    exports: &Path,
    stack: Stack,
    cpu_features: u64,
) -> Result<(PackedExe, Listing)> {
    let listing = read_listing(exports)?;
    let options = ExeOptions {
        cpu_features,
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
    let (image, listing) = packed(target, exports, STACK, 0)?;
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

/// What `words` says of the service's plan for `signed`, the file of the program `made`.
fn planned(made: &Made, signed: &[u8], words: fn(&Plan<'_>) -> String) -> Result<String> {
    loader::plan(signed, &made.known, &made.core, ABI)
        .map(|plan| words(&plan))
        .map_err(|e| failed(FILE_PROGRAM.package, &e))
}

/// The build's line on the program: the figures that `look` gives for the file that `sign` made. If the program
/// can't be signed, or `look` refuses the file, that is the build's end.
fn line(
    sign: impl FnOnce() -> Result<Vec<u8>>,
    look: impl FnOnce(&[u8]) -> Result<String>,
) -> Result<String> {
    let signed = sign()?;
    let figures = look(&signed)?;
    Ok(format!(
        "the Loader Service takes {}: {figures}",
        FILE_PROGRAM.package
    ))
}

/// Packs the program, and describes a service that knows it into `out`. Both have been linked, and so has
/// `system.core`, whose exports are listed in `exports`.
pub(super) fn build(target: Option<&Path>, exports: &Path, out: &Path) -> Result {
    let made = made(target, exports)?;
    write_if_changed(&image_path(target), &made.image)?;
    let line = line(
        || crate::first_program::sign(&made.image),
        |file| planned(&made, file, loader::figures),
    )?;
    println!("vnbf-pack: {line}");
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
    let made = made(target, exports)?;
    let signed = crate::first_program::sign(&made.image)?;
    planned(&made, &signed, loader::mapped)
}

/// The image of another good program, with no signature yet: [`FILE_PROGRAM`] with a stack of one page less.
/// This build's service doesn't know it. All else is the same, so every other check of the boot has the file
/// that it needs, and only the digest tells the two apart.
pub(super) fn another(target: Option<&Path>, exports: &Path) -> Result<Vec<u8>> {
    let stack = Stack {
        reserve: STACK.reserve - 0x1000,
        ..STACK
    };
    Ok(packed(target, exports, stack, 0)?.0.bytes)
}

/// The processor feature that [`with_a_feature`]'s program declares: the first of VNBF's registry. No program
/// of ours needs one.
const FEATURE: u64 = 1;

/// [`FILE_PROGRAM`] with a declared processor feature, and `kernel`, this build's linked kernel, whose Loader
/// Service knows that program in place of the good one (TASKS item 248).
///
/// The build makes no such kernel, because the planner refuses the program here already. So the service in it
/// is told of the program behind the planner's back, or it would refuse the file as another one, and never
/// come to what the program declares. Not one other byte of the kernel changes.
///
/// # Errors
///
/// The planner takes the program, or gives another reason: then the boot would show nothing.
pub(super) fn with_a_feature(
    target: Option<&Path>,
    exports: &Path,
    kernel: &[u8],
) -> Result<(Vec<u8>, Vec<u8>)> {
    let made = made(target, exports)?;
    let (image, _) = packed(target, exports, STACK, FEATURE)?;
    let known = loader::known(&image.bytes, &image.imports, &made.core)
        .map_err(|e| failed(FILE_PROGRAM.package, &e))?;
    let signed = crate::first_program::sign(&image.bytes)?;
    match loader::plan(&signed, &known, &made.core, ABI) {
        Err(LoaderError::Plan(PlanError::CpuFeatures(FEATURE))) => {}
        Err(other) => return Err(failed("a program with a processor feature", &other)),
        Ok(_) => {
            return Err(
                "vnbf-pack: the planner takes a program that needs a processor feature".into(),
            );
        }
    }
    let kernel = told_of(kernel, &made.known, &known)?;
    Ok((image.bytes, kernel))
}

/// `kernel`, whose Loader Service was told `old`, with `new` in its place.
fn told_of(kernel: &[u8], old: &Known, new: &Known) -> Result<Vec<u8>> {
    let held = |kernel: &[u8], known| {
        loader::check_kernel(kernel, known).map_err(|e| failed("the linked kernel", &e))
    };
    held(kernel, old)?;
    let (before, after) = (old.write(), new.write());
    let at = kernel
        .windows(before.len())
        .position(|there| there == before.as_slice())
        .ok_or("vnbf-pack: the linked kernel has no such block")?;
    let mut kernel = kernel.to_vec();
    kernel[at..at + after.len()].copy_from_slice(&after);
    held(&kernel, new)?;
    Ok(kernel)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A kernel's service is told of another program in one place, and no other byte changes. A kernel that
    /// was told of a third program, that has the block twice or that has none is refused, and so is one that has
    /// the new program's digest in a second place.
    #[test]
    fn a_service_is_told_of_another_program_in_one_place() {
        let known = |byte| Known::new([byte; 64], [9; 32], &[]).unwrap();
        let (old, new) = (known(1), known(2));
        let kernel = |blocks: &[&Known]| {
            let mut bytes = vec![0xCC; 100];
            for block in blocks {
                bytes.extend(block.write());
                bytes.extend([0xDD; 50]);
            }
            bytes
        };
        assert_eq!(told_of(&kernel(&[&old]), &old, &new), Ok(kernel(&[&new])));
        for wrong in [vec![], vec![&new], vec![&old, &old], vec![&old, &new]] {
            assert!(told_of(&kernel(&wrong), &old, &new).is_err());
        }
        // Those are refused before anything is written. This one is right for the old program, and has the new
        // one's digest outside the block, so only the look at the finished kernel can refuse it.
        let mut twice = kernel(&[&old]);
        twice.extend([2; 64]);
        assert_eq!(loader::check_kernel(&twice, &old), Ok(()));
        let refused = told_of(&twice, &old, &new).expect_err("the new digest is there twice");
        assert!(
            refused.contains("the program's digest 2 times"),
            "{refused}"
        );
    }

    /// A kernel with the service has its program signed and looked at, and the look is at the very file that was
    /// signed. The build has three ends: the line carries the figures of the look, the program can't be signed,
    /// and then nothing is looked at, or the look refuses the file.
    #[test]
    fn a_kernel_with_the_service_is_refused_without_a_signed_program() {
        let signs = || Ok(vec![7]);
        let figures = |file: &[u8]| Ok(format!("{file:?}"));
        assert_eq!(
            line(signs, figures).as_deref(),
            Ok("the Loader Service takes file-program: [7]")
        );

        let mut looked = false;
        let unsigned = line(
            || Err("no signature".into()),
            |file| {
                looked = true;
                figures(file)
            },
        );
        assert_eq!(unsigned, Err("no signature".into()));
        assert!(!looked, "there is no file to look at");

        let refused = line(signs, |_| Err("another program".into()));
        assert_eq!(refused, Err("another program".into()));
    }
}
