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
//! So a service knows one image, and each target directory has a pair of its own. Which program that is follows from
//! the directory: the one of the medium that its kernel starts from ([`Medium::of`]; TASKS item 444).

use std::path::{Path, PathBuf};

use vnbf_pack::carried;
use vnbf_pack::corelib::{self, CoreLib, Listing};
use vnbf_pack::exe::{self, ExeOptions, PackedExe, Stack};
use vnbf_pack::loader::{self, Abi, Known, LoaderError, Plan, PlanError};

use super::{
    CarriedFile, CarriedKind, Medium, Program, USERSPACE_CONFIG, core_linked, linked, read_listing,
    ring3_dir, write_carried, write_if_changed,
};
use crate::{Result, read_file, repo_root};

/// The service: a program that the kernel carries.
pub(super) const SERVICE: Program = Program {
    package: "intuence-loader-service",
    bin: "intuence-loader-service",
    name: "loader_service",
    entry: None,
};

/// The program that it starts from a medium of our own boots. The kernel carries neither this one nor the next two.
pub(super) const FILE_PROGRAM: Program = Program {
    package: "file-program",
    bin: "file-program",
    name: "file_program",
    entry: None,
};

/// The program that a person types into, which it starts from the package's medium (ADR-0024 T12; TASKS item 444).
pub(super) const TYPING_PROGRAM: Program = Program {
    package: "typing-program",
    bin: "typing-program",
    name: "typing_program",
    entry: None,
};

/// That program's twin, which shows each key as it arrives: for our typing tests alone, in a package of its own that says
/// so ([`Medium::Twin`]).
const TYPING_TWIN: Program = Program {
    package: "typing-program",
    bin: "typing-twin",
    name: "typing_twin",
    entry: None,
};

/// [`FILE_PROGRAM`]'s stack: 32 pages, the most that the service maps. `tests/kernel/file-program` uses it down
/// to nearly its end.
const STACK: Stack = Stack {
    reserve: 0x2_0000,
    commit: 0x1_0000,
};

/// [`TYPING_PROGRAM`]'s stack, and its twin's: 16 pages. The program's deepest calls were counted to need 7, before it had
/// its font.
const TYPING_STACK: Stack = Stack {
    reserve: 0x1_0000,
    commit: 0x1_0000,
};

/// The program that `medium` has.
pub(super) const fn program_of(medium: Medium) -> &'static Program {
    match medium {
        Medium::Ours => &FILE_PROGRAM,
        Medium::Package => &TYPING_PROGRAM,
        Medium::Twin => &TYPING_TWIN,
    }
}

/// That program's stack.
const fn stack_of(medium: Medium) -> Stack {
    match medium {
        Medium::Ours => STACK,
        Medium::Package | Medium::Twin => TYPING_STACK,
    }
}

/// The program that the build in `target` makes for its Loader Service.
pub(super) fn on_the_medium(target: Option<&Path>) -> &'static Program {
    program_of(Medium::of(target))
}

/// What the release serves a program. The kernel says the same in each start record, and there the service
/// has it from: at major 0 a program runs with its own minor alone (`intuence_abi::start::ABI_MIN_MINOR`).
const ABI: Abi = Abi {
    major: intuence_version::USER_ABI_MAJOR,
    oldest_minor: intuence_version::USER_ABI_MINOR,
    newest_minor: intuence_version::USER_ABI_MINOR,
};

/// The file name of the image of `medium`'s program.
fn image_name(medium: Medium) -> String {
    format!("{}.program", program_of(medium).bin)
}

/// Where [`build`] puts the program's image, which has no signature yet.
pub(super) fn image_path(target: Option<&Path>) -> PathBuf {
    ring3_dir(target).join(image_name(Medium::of(target)))
}

/// The program as one build made it, and what its service is told of it.
struct Made {
    /// The program's binary, for what is said of it.
    bin: &'static str,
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

/// Packs `medium`'s program with `stack` and the declared `cpu_features`, of which a real one has none. It has been
/// linked in `target`, and so has `system.core`, whose exports are listed in `exports`.
fn packed(
    medium: Medium,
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
    let program = program_of(medium);
    let elf = read_file(&linked(target, program))?;
    let image = exe::pack(&elf, &options).map_err(|e| failed(program.bin, &e))?;
    Ok((image, listing))
}

/// Packs the program and works out what its service is told. The same input gives the same bytes, so this
/// can be asked again after the build.
fn made(target: Option<&Path>, exports: &Path) -> Result<Made> {
    let medium = Medium::of(target);
    let bin = program_of(medium).bin;
    let (image, listing) = packed(medium, target, exports, stack_of(medium), 0)?;
    let core = corelib::describe(&read_file(&core_linked(target))?, &listing)
        .map_err(|e| failed("system.core", &e))?;
    let known = loader::known(&image.bytes, &image.imports, &core).map_err(|e| failed(bin, &e))?;
    Ok(Made {
        bin,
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
        .map_err(|e| failed(made.bin, &e))
}

/// The build's line on the program `bin`: the figures that `look` gives for the file that `sign` made. If the program
/// can't be signed, or `look` refuses the file, that is the build's end.
fn line(
    bin: &str,
    sign: impl FnOnce() -> Result<Vec<u8>>,
    look: impl FnOnce(&[u8]) -> Result<String>,
) -> Result<String> {
    let signed = sign()?;
    let figures = look(&signed)?;
    Ok(format!("the Loader Service takes {bin}: {figures}"))
}

/// Packs the program, and describes a service that knows it into `out`. Both have been linked, and so has
/// `system.core`, whose exports are listed in `exports`.
pub(super) fn build(target: Option<&Path>, exports: &Path, out: &Path) -> Result {
    let made = made(target, exports)?;
    write_if_changed(&image_path(target), &made.image)?;
    let line = line(
        made.bin,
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

/// The program's image, with no signature yet, packed once more from what the linker left. [`build`] wrote the file at
/// [`image_path`] from the same.
pub(super) fn again(target: Option<&Path>, exports: &Path) -> Result<Vec<u8>> {
    let medium = Medium::of(target);
    let (image, _) = packed(medium, target, exports, stack_of(medium), 0)?;
    Ok(image.bytes)
}

/// The two files of `medium`'s program as it was linked in `target`, whatever medium that folder goes with: what the
/// linker wrote, and the image packed from it, with no signature yet, which this puts beside the build's own.
pub(super) fn files_of(
    medium: Medium,
    target: Option<&Path>,
    exports: &Path,
) -> Result<Vec<CarriedFile>> {
    let program = program_of(medium);
    let (image, _) = packed(medium, target, exports, stack_of(medium), 0)?;
    let file = |kind, file: String, path| CarriedFile {
        program: program.name,
        kind,
        file,
        path,
    };
    let packed_to = ring3_dir(target).join(image_name(medium));
    write_if_changed(&packed_to, &image.bytes)?;
    Ok(vec![
        file(
            CarriedKind::Linked,
            program.bin.to_owned(),
            linked(target, program),
        ),
        file(CarriedKind::Image, image_name(medium), packed_to),
    ])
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
    let medium = Medium::of(target);
    let right = stack_of(medium);
    let less = Stack {
        reserve: right.reserve - 0x1000,
        ..right
    };
    let (image, _) = packed(medium, target, exports, less, 0)?;
    Ok(image.bytes)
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
    let medium = Medium::of(target);
    let (image, _) = packed(medium, target, exports, stack_of(medium), FEATURE)?;
    let known = loader::known(&image.bytes, &image.imports, &made.core)
        .map_err(|e| failed(made.bin, &e))?;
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
        program: on_the_medium(target).name,
        kind: CarriedKind::Image,
        file: image_name(Medium::of(target)),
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
            line("file-program", signs, figures).as_deref(),
            Ok("the Loader Service takes file-program: [7]")
        );

        let mut looked = false;
        let unsigned = line(
            "file-program",
            || Err("no signature".into()),
            |file| {
                looked = true;
                figures(file)
            },
        );
        assert_eq!(unsigned, Err("no signature".into()));
        assert!(!looked, "there is no file to look at");

        let refused = line("file-program", signs, |_| Err("another program".into()));
        assert_eq!(refused, Err("another program".into()));
    }

    /// Each build packs the program of its own medium, with that program's stack, into a file with its name. So a kernel
    /// of ours never gets the program that a person types into, and the package's never gets the one for our boots. The
    /// twin is in the build of its own package alone, and its file has its own name there.
    #[test]
    fn a_build_packs_the_program_of_its_medium() {
        let packages = [
            crate::alpha::target(),
            crate::target_dir().join("open-record"),
        ];
        let others = [
            crate::target_dir(),
            crate::target_dir().join("alpha-panic"),
            crate::target_dir().join("typed-keys"),
            crate::target_dir().join("alpha").join("alpha-twin"),
        ];
        let of = |target: Option<&Path>| {
            let file = image_path(target);
            let file = file.file_name().and_then(|name| name.to_str());
            let program = on_the_medium(target);
            (
                (program.package, program.bin),
                image_file(target).program,
                stack_of(Medium::of(target)).reserve,
                file.map(str::to_owned),
            )
        };
        for target in &packages {
            let file = Some("typing-program.program".to_owned());
            let binary = ("typing-program", "typing-program");
            let meant = (binary, "typing_program", 16 * 4096, file);
            assert_eq!(of(Some(target)), meant, "{target:?}");
        }
        let twin = crate::target_dir().join("alpha-twin");
        let file = Some("typing-twin.program".to_owned());
        let binary = ("typing-program", "typing-twin");
        let meant = (binary, "typing_twin", 16 * 4096, file);
        assert_eq!(of(Some(&twin)), meant);
        for target in others.iter().map(|path| Some(path.as_path())).chain([None]) {
            let file = Some("file-program.program".to_owned());
            let binary = ("file-program", "file-program");
            let meant = (binary, "file_program", 32 * 4096, file);
            assert_eq!(of(target), meant, "{target:?}");
        }
        for stack in [STACK, TYPING_STACK] {
            assert!(stack.commit <= stack.reserve);
        }
    }
}
