//! The userspace build of CLAUDE.md §11, `system.core`, and the programs the kernel carries
//! (task S4-1, TASKS item 41, and task S4-2, TASKS item 47; ADR-0011 Amendment 2, L1 to L6).
//!
//! - [`generate`] writes the code for `system.kernel` (the `vidl` library's full output, what
//!   `vidl generate` writes with no mode) under the target directory: the client and its imports for `runtime/kernel-client` to include, and
//!   the stubs, with the list of what they export, for `runtime/core`. Nothing generated is
//!   committed, so no committed crate holds a shim.
//! - Every ring-3 build names `--target x86_64-unknown-linux-gnu` and passes
//!   `.cargo/userspace.toml` with `--config`; nothing else reads that file.
//! - [`intuence_core`] links `runtime/core` as the shared object `system.core` and has
//!   `vnbf-pack corelib` describe it for the kernel, which refuses an image that is anything
//!   but the listed stubs.
//! - [`programs`] does that, then links each carried program against `system.core`, so that
//!   the program holds no stub and the linker names each of its imports; has `vnbf-pack
//!   carried` describe it, imports and all; and returns the directory every kernel build names
//!   in [`CARRIED_ENV`].
//! - [`loader`] makes the image of the program on the boot medium, and the Loader Service that
//!   knows this one program ([`file_image`]; TASKS item 247). [`programs`] runs it last. The kernel
//!   carries the service like the other programs, and never the program on the medium.
//! - [`carried_files`] lists what one build wrote for `system.core` and for each carried
//!   program, for the reproducible-build gate to read (TASKS item 32), and
//!   [`files_beside_the_kernel`] what it wrote for the program on the medium.
//!
//! Each of these takes the target directory to build into, or `None` for Cargo's own: the gate
//! builds the programs from nothing in two directories of its own, and each directory's kernel
//! carries that directory's programs.
//! - [`clippy`] runs clippy over the ring-3 crates on their own target.
//!
//! Generated files are rewritten only when their bytes change, so a build that changed nothing
//! leaves the stubs crate and the kernel as they were.
//!
//! The generator and the describing run in process, through the `vidl` and `vnbf-pack`
//! libraries (ADR-0011 Amendment 4, T1): `xtask` starts no first-party program. What each
//! wrote and printed as a program is what it writes and prints here.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use vidl::codegen::{self, Output};
use vnbf_pack::{carried, corelib};

use crate::{Result, cargo, read_file, run_step, target_dir};

mod loader;

/// The triple the system's userspace uses as a code generator only (§11).
pub(crate) const USERSPACE_TARGET: &str = "x86_64-unknown-linux-gnu";
/// The userspace flags, passed with `--config` to the ring-3 builds alone.
pub(crate) const USERSPACE_CONFIG: &str = ".cargo/userspace.toml";
/// The variable `runtime/kernel-client` reads for the generated client's directory.
const CLIENT_ENV: &str = "INTUENCE_KERNEL_CLIENT";
/// The variable `runtime/core` reads for the generated stubs' directory.
const CORE_STUBS_ENV: &str = "INTUENCE_CORE_STUBS";
/// `system.core`'s package, the name its linker output has, its `DT_SONAME`, and the name its
/// description has in the kernel.
pub(crate) const CORE_PACKAGE: &str = "intuence-core";
const CORE_LINKED: &str = "libintuence_core.so";
pub(crate) const CORE_SONAME: &str = "system.core";
pub(crate) const CORE_NAME: &str = "intuence_core";
/// The generated stubs' directory, under a build's own.
const CORE_STUBS: &str = "vidl-core";
/// The stubs' file and the list of what they export, under the generated stubs' directory.
const CORE_STUBS_FILE: &str = "system_kernel/kernel.rs";
const CORE_EXPORTS: &str = "system_kernel.exports";
/// Where a program's link finds `system.core`, as the linker is told: a path from the
/// repository's root, where Cargo runs the compiler of a workspace's package. The same text in
/// every build, in every target directory and on every machine: Cargo hashes a package's
/// compiler arguments into what it builds, so a path of one build's own would make that
/// build's programs its own too (CLAUDE.md §75). [`intuence_core`] puts a copy of the library
/// there before any program is linked.
const CORE_LINK: &str = "target/xtask/core-link/libintuence_core.so";
/// The variable the kernel's `program.rs` reads for the carried programs' descriptions.
pub(crate) const CARRIED_ENV: &str = "INTUENCE_CARRIED_PROGRAMS";
/// The definition the stubs are generated from.
const KERNEL_DEFINITION: &str = "sdk/interfaces/system.kernel.iface";

/// Every ring-3 crate, for clippy.
pub(crate) const CRATES: &[&str] = &[
    CORE_PACKAGE,
    "intuence-kernel-client",
    "intuence-rt",
    "intuence-rt-mem",
    "intuence-loader-service",
    "file-program",
    "first-frame",
    "first-program",
    "pin-program",
    "typed-keys",
    "example-isolation",
    "example-messages",
    "typing-program",
];
/// The bodies of the runtime's `mem*` functions: a ring-3 crate the host tests too (S4-1's
/// review, finding F6).
pub(crate) const MEM_PACKAGE: &str = "intuence-rt-mem";

/// A program that is linked against `system.core`: its package, its binary in that package, its name in the kernel or
/// in what this build prints, and its entry if that is not the runtime's `_start`. A package can have a second binary, as
/// the typing program's has its twin (TASKS item 444). So each names both, and a file goes by its binary.
struct Program {
    package: &'static str,
    bin: &'static str,
    name: &'static str,
    entry: Option<&'static str>,
}

/// Every program that the kernel carries as it was linked: its two proof programs, then the SDK's
/// examples (TASKS item 256). `pin-program` starts at an entry of its own, which reads RFLAGS before the
/// runtime's runs (ADR-0005 Amendment 9, H1). The Loader Service isn't here, since [`loader`] writes into
/// it first what it knows: see [`carried_programs`].
const PROGRAMS: &[Program] = &[
    Program {
        package: "first-program",
        bin: "first-program",
        name: "first_program",
        entry: None,
    },
    Program {
        package: "pin-program",
        bin: "pin-program",
        name: "pin_program",
        entry: Some("intuence_pin_entry"),
    },
    Program {
        package: "example-isolation",
        bin: "example-isolation",
        name: "example_isolation",
        entry: None,
    },
    Program {
        package: "example-messages",
        bin: "example-messages",
        name: "example_messages",
        entry: None,
    },
    Program {
        package: "first-frame",
        bin: "first-frame",
        name: "first_frame",
        entry: None,
    },
    Program {
        package: "typed-keys",
        bin: "typed-keys",
        name: "typed_keys",
        entry: None,
    },
];

/// Every program that the kernel carries, the Loader Service last (VNBF §8.3; TASKS item 247). Every build of the
/// kernel carries them all, the alpha's too since its package has a file for the service (TASKS item 275).
fn carried_programs() -> impl Iterator<Item = &'static Program> {
    PROGRAMS.iter().chain([&loader::SERVICE])
}

/// Every program that the build in `target` links: those the kernel carries, then the one that its Loader Service starts
/// from a file ([`loader`]).
fn every_program(target: Option<&Path>) -> impl Iterator<Item = &'static Program> {
    carried_programs().chain([loader::on_the_medium(target)])
}

/// The package of each ring-3 image the kernel carries: `system.core`, then each program.
pub(crate) fn carried_packages() -> impl Iterator<Item = &'static str> {
    core::iter::once(CORE_PACKAGE).chain(carried_programs().map(|program| program.package))
}

/// The packages of the two programs that a build links and no kernel carries: the one on the medium of our own boots, and
/// the one on the package's. The twin is in neither list: only its own package's build links it ([`Medium::Twin`]).
pub(crate) const MEDIUM_PACKAGES: [&str; 2] =
    [loader::FILE_PROGRAM.package, loader::TYPING_PROGRAM.package];
/// The same two by the names that their files have in a build ([`CarriedFile::program`]).
pub(crate) const MEDIUM_PROGRAMS: [&str; 2] =
    [loader::FILE_PROGRAM.name, loader::TYPING_PROGRAM.name];

/// A boot medium, by whose kernel starts from it. A Loader Service knows one program, and each target folder has a pair
/// of its own ([`loader`]). So a medium takes its program from the folder that its kernel was built into: `file-program`
/// on ours, and the program that a person types into on the package's (TASKS item 444).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Medium {
    /// Every medium of our own boots.
    Ours,
    /// The package's, and that of the boots of the package's kernel and of the one whose record stays open.
    Package,
    /// That of the package around the typing program's twin, for our typing tests alone. Its kernel is the package's, but
    /// for the program that its Loader Service knows.
    Twin,
}

impl Medium {
    /// The medium for a kernel that was built into `target`. Two folders go with [`Self::Package`]: the one of the
    /// package's kernel, and the one of the kernel whose record stays open, which is the same but for that. One goes with
    /// [`Self::Twin`]. Every other one goes with [`Self::Ours`], also one that nobody thought of. A kernel refuses another
    /// program than its own.
    pub(crate) fn of(target: Option<&Path>) -> Self {
        let is = |folder: PathBuf| target == Some(folder.as_path());
        if is(crate::alpha::target()) || is(crate::open_record::target()) {
            Self::Package
        } else if is(crate::alpha::twin_target()) {
            Self::Twin
        } else {
            Self::Ours
        }
    }

    /// The folder that its program comes from, or none for Cargo's own.
    pub(crate) fn target(self) -> Option<PathBuf> {
        match self {
            Self::Ours => None,
            Self::Package => Some(crate::alpha::target()),
            Self::Twin => Some(crate::alpha::twin_target()),
        }
    }
}

/// `target`, or Cargo's own target directory.
fn base_dir(target: Option<&Path>) -> PathBuf {
    target.map_or_else(target_dir, Path::to_path_buf)
}

/// `ring3` under the target directory.
fn ring3_dir(target: Option<&Path>) -> PathBuf {
    base_dir(target).join("xtask").join("ring3")
}

/// Writes `bytes` to `path` unless it already holds exactly them.
fn write_if_changed(path: &Path, bytes: &[u8]) -> Result {
    if fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The files under `dir`, as paths relative to it.
fn files_under(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    crate::collect_files(dir, &|_| false, &|_| true, &mut found)
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(found
        .into_iter()
        .filter_map(|p| p.strip_prefix(dir).ok().map(Path::to_path_buf))
        .collect())
}

/// Where one build's generated code for `system.kernel` is.
pub(crate) struct Generated {
    /// The client's tree: `vidl_rt`, the library's types, its client and its imports, with the
    /// `modules.rs` that `runtime/kernel-client` includes. What [`CLIENT_ENV`] names.
    pub(crate) client: PathBuf,
    /// The stubs' tree: one file of naked functions for each interface, and the list of what
    /// they export. What [`CORE_STUBS_ENV`] names.
    pub(crate) core: PathBuf,
}

impl Generated {
    /// The generator's list of `system.core`'s exports.
    pub(crate) fn exports(&self) -> PathBuf {
        self.core.join(CORE_EXPORTS)
    }

    /// The file of `system.kernel`'s stubs.
    pub(crate) fn stubs(&self) -> PathBuf {
        self.core.join(CORE_STUBS_FILE)
    }
}

/// Refuses a stubs' tree, given as its files, that is not one list of exports and one file of
/// stubs beside the crate root: `system.core` is built from one `syscall` interface of one
/// library. The generator writes stubs for every interface it is given, but three things here
/// take one: `runtime/core` includes one file of stubs by name, the kernel's `Pins` are one
/// interface's, and the kernel compiles in one list of exports. With a second interface the
/// build would fail later, at a place that does not say why (the review of 2026-11-13,
/// finding F13; `docs/spec/VIDL.md` §18).
fn one_interface(files: &[PathBuf]) -> Result {
    let is = |file: &Path, extension: &str| file.extension().is_some_and(|e| e == extension);
    let lists = files.iter().filter(|file| is(file, "exports")).count();
    let stubs = files
        .iter()
        .filter(|file| is(file, "rs") && file.parent().is_some_and(|p| p != Path::new("")))
        .count();
    if lists == 1 && stubs == 1 {
        return Ok(());
    }
    Err(format!(
        "the definitions give `system.core` {stubs} files of stubs and {lists} lists of exports; it is built from one `syscall` interface of one library. `runtime/core` includes one file of stubs, the kernel's `Pins` are one interface's, and the kernel takes one list of exports: a second interface needs each of those changed, not the definition alone (docs/spec/VIDL.md §18)"
    ))
}

/// Writes into `to` every generated file under `prefix` that is not already there with the same
/// bytes, and removes every file under `to` that the generator did not write there, but for
/// those named in `keep`.
fn mirror(files: &[codegen::Generated], prefix: &str, to: &Path, keep: &[&str]) -> Result {
    let wanted: Vec<(PathBuf, &str)> = files
        .iter()
        .filter_map(|file| {
            let relative = file.path.strip_prefix(prefix)?;
            Some((PathBuf::from(relative), file.text.as_str()))
        })
        .collect();
    if wanted.is_empty() {
        return Err(format!(
            "vidl generated nothing under {prefix}: nothing to build"
        ));
    }
    for (relative, text) in &wanted {
        write_if_changed(&to.join(relative), text.as_bytes())?;
    }
    let wanted: Vec<PathBuf> = wanted.into_iter().map(|(relative, _)| relative).collect();
    for relative in files_under(to)? {
        if !keep.iter().any(|kept| relative == Path::new(kept)) && !wanted.contains(&relative) {
            let gone = to.join(&relative);
            fs::remove_file(&gone).map_err(|e| format!("{}: {e}", gone.display()))?;
        }
    }
    Ok(())
}

/// Generates `system.kernel`'s code in memory, writes each file that changed into place, and
/// writes the `modules.rs` that `runtime/kernel-client` includes. Returns where the client's
/// tree and the stubs' tree are.
pub(crate) fn generate(target: Option<&Path>) -> Result<Generated> {
    let compilation = crate::interfaces::compile(&[KERNEL_DEFINITION])?;
    let files = codegen::generate_output(&compilation, &Output::Everything)
        .map_err(|e| format!("vidl generate: {e}"))?;
    let generated = Generated {
        client: ring3_dir(target).join("vidl"),
        core: ring3_dir(target).join(CORE_STUBS),
    };
    mirror(&files, "rust/", &generated.client, &["modules.rs"])?;
    mirror(&files, "core/", &generated.core, &[])?;
    one_interface(&files_under(&generated.core)?)?;
    for needed in [generated.exports(), generated.stubs()] {
        if !needed.is_file() {
            return Err(format!(
                "vidl did not write {}: `system.core` cannot be built",
                needed.display()
            ));
        }
    }
    let quoted = |file: PathBuf| -> Result<String> {
        let text = file
            .to_str()
            .ok_or_else(|| format!("{} is not UTF-8", file.display()))?
            // Windows takes this one for its own too, and here it needs no escape.
            .replace(std::path::MAIN_SEPARATOR, "/");
        if text.contains('"') || text.contains('\\') {
            return Err(format!(
                "{text}: a path the generated `#[path]` cannot quote"
            ));
        }
        Ok(text)
    };
    // Clippy finds one thing in the generated client, which only the generator can change: an
    // `Ok(x?)` (`needless_question_mark`). It is allowed on that module alone.
    //
    // The client's tree and nothing of the stubs': a program holds no `syscall`, and reaches
    // the kernel through the imports the launch path binds to `system.core` (ADR-0011 L3).
    let modules = format!(
        "// Written by `cargo xtask` (developer-tools/xtask/src/ring3.rs). Do not edit.\n\
         #[rustfmt::skip]\n#[path = \"{}\"]\npub mod vidl_rt;\n\
         #[rustfmt::skip]\n#[allow(clippy::needless_question_mark)]\n\
         #[path = \"{}\"]\npub mod system_kernel;\n",
        quoted(generated.client.join("vidl_rt.rs"))?,
        quoted(generated.client.join("system_kernel/mod.rs"))?,
    );
    write_if_changed(&generated.client.join("modules.rs"), modules.as_bytes())?;
    Ok(generated)
}

/// `cargo <subcommand>` for the ring-3 crates: the userspace triple, its configuration file, the
/// remap that keeps the toolchain's path out of what it builds (`toolchain`, TASKS item 32),
/// and the generated code's two directories.
fn userspace(subcommand: &str, generated: &Generated, target: Option<&Path>) -> Result<Command> {
    let mut command = cargo();
    command
        .arg(subcommand)
        .args(["--target", USERSPACE_TARGET, "--config", USERSPACE_CONFIG])
        .args(crate::toolchain::userspace_config()?)
        .env(CLIENT_ENV, &generated.client)
        .env(CORE_STUBS_ENV, &generated.core);
    if let Some(target) = target {
        command.arg("--target-dir").arg(target);
    }
    Ok(command)
}

/// Each program the kernel carries: its package, its name in the kernel, and where the linker
/// writes it. `system.core` is not one of them.
pub(crate) fn program_images(target: Option<&Path>) -> Vec<(&'static str, &'static str, PathBuf)> {
    carried_programs()
        .map(|program| (program.package, program.name, linked(target, program)))
        .collect()
}

/// The same of the program on the boot medium that goes with that build ([`Medium::of`]). No kernel carries it, but like
/// the others it may hold no `syscall` of its own, and it is described beside them for the gate that looks for one.
pub(crate) fn medium_image(target: Option<&Path>) -> (&'static str, &'static str, PathBuf) {
    let program = loader::on_the_medium(target);
    (program.package, program.name, linked(target, program))
}

/// Where the descriptions of one build go: what the kernel's builds name in [`CARRIED_ENV`].
pub(crate) fn carried_dir(target: Option<&Path>) -> PathBuf {
    ring3_dir(target).join("carried")
}

/// Where the linker writes `system.core`.
pub(crate) fn core_linked(target: Option<&Path>) -> PathBuf {
    base_dir(target)
        .join(USERSPACE_TARGET)
        .join("release")
        .join(CORE_LINKED)
}

/// Links `runtime/core` as the shared object `system.core` and describes it for the kernel
/// (ADR-0011 Amendment 2, L2 to L7): `vnbf-pack corelib` refuses an image that is anything but
/// the generated stubs, each with one `syscall`, with no writable data and nothing to relocate.
///
/// Its name is given to the linker for this one image: `cargo rustc` passes what follows `--`
/// to the compiler of this package alone. It has no entry, and `.cargo/userspace.toml` names
/// none.
fn intuence_core(generated: &Generated, target: Option<&Path>) -> Result {
    let mut build = userspace("rustc", generated, target)?;
    build
        .args(["--release", "--package", CORE_PACKAGE, "--", "-C"])
        .arg(format!("link-arg=--soname={CORE_SONAME}"));
    let linked = core_linked(target);
    // An ELF the kernel takes its code from: it must have been linked with the linker's fixed
    // line, as each program must (TASKS item 44).
    let output = crate::image_inputs::Linked {
        path: linked.clone(),
        package: CORE_PACKAGE,
    };
    crate::image_inputs::build_with_the_fixed_line(core::slice::from_ref(&output), || {
        run_step(&mut build)
    })?;
    if !linked.is_file() {
        return Err(format!(
            "cargo reported success but {} does not exist",
            linked.display()
        ));
    }
    describe_core(&linked, &generated.exports(), &carried_dir(target))?;
    // Where each program's link looks for it: see [`CORE_LINK`].
    write_if_changed(&crate::repo_root().join(CORE_LINK), &read_file(&linked)?)
}

/// Builds `system.core` and every carried program for ring 3 and describes each for the kernel.
/// Returns the directory the kernel's builds name in [`CARRIED_ENV`].
pub(crate) fn programs(target: Option<&Path>) -> Result<PathBuf> {
    let generated = generate(target)?;
    intuence_core(&generated, target)?;
    let every: Vec<&Program> = every_program(target).collect();
    link_programs(&every, &generated, target)?;
    let out = carried_dir(target);
    // The medium's program too: the gate on `syscall` reads its description, and no kernel does.
    for program in PROGRAMS.iter().chain([loader::on_the_medium(target)]) {
        let elf = linked(target, program);
        describe_program(&elf, program.name, &generated.exports(), &out)?;
    }
    loader::build(target, &generated.exports(), &out)?;
    Ok(out)
}

/// The two files of the program that `medium` has, linked and packed in `target`, whatever medium that folder goes with:
/// what the linker wrote, and its image before it is signed. The gate on reproducible builds asks for them behind
/// [`programs`]. Its two folders aren't the package's, so their Loader Service knows the program of our own boots, and the
/// one that a person types into would be in neither (TASKS item 444).
pub(crate) fn medium_files_in(target: &Path, medium: Medium) -> Result<Vec<CarriedFile>> {
    let target = Some(target);
    let generated = generate(target)?;
    intuence_core(&generated, target)?;
    link_programs(&[loader::program_of(medium)], &generated, target)?;
    loader::files_of(medium, target, &generated.exports())
}

/// Links `programs`, each against `system.core`, which `target` has already.
fn link_programs(programs: &[&Program], generated: &Generated, target: Option<&Path>) -> Result {
    // The library is one more input of each link, given to the compiler of that binary alone (`cargo rustc` passes
    // what follows `--` to it), with the program's own entry where it has one.
    let mut builds = Vec::new();
    for program in programs {
        let mut build = userspace("rustc", generated, target)?;
        build
            .args(["--release", "--package", program.package])
            .args(["--bin", program.bin, "--", "-C"])
            .arg(format!("link-arg={CORE_LINK}"));
        if let Some(entry) = program.entry {
            build.arg("-C").arg(format!("link-arg=--entry={entry}"));
        }
        builds.push(build);
    }
    // Each is an ELF the kernel takes a segment of with its header in it, so each must have
    // been linked with the linker's fixed line: one from before it is linked again.
    let linked_files: Vec<crate::image_inputs::Linked> = programs
        .iter()
        .map(|p| crate::image_inputs::Linked {
            path: linked(target, p),
            package: p.package,
        })
        .collect();
    crate::image_inputs::build_with_the_fixed_line(&linked_files, || {
        builds.iter_mut().try_for_each(run_step)
    })?;
    for program in programs {
        let elf = linked(target, program);
        if !elf.is_file() {
            return Err(format!(
                "cargo reported success but {} does not exist",
                elf.display()
            ));
        }
    }
    Ok(())
}

/// The image of the program that `medium` has, with no signature yet: the one that the Loader Service of its build
/// knows, as that build wrote it.
pub(crate) fn file_image(medium: Medium) -> Result<Vec<u8>> {
    let target = medium.target();
    programs(target.as_deref())?;
    read_file(&loader::image_path(target.as_deref()))
}

/// What the linked program of `medium` gives now when it is packed once more, whatever file the build wrote.
/// [`file_image`] linked it.
pub(crate) fn file_image_again(medium: Medium) -> Result<Vec<u8>> {
    let target = medium.target();
    loader::again(target.as_deref(), &exports(target.as_deref()))
}

/// Holds a finished kernel image to what the build in `target` made: it has one block for what the Loader
/// Service knows, which names that build's program and is not empty, and the program's digest stands nowhere
/// else (VNBF §8.3; TASKS item 247). `what` names the image.
pub(crate) fn check_kernel(target: Option<&Path>, what: &str, kernel: &[u8]) -> Result {
    loader::check_kernel(target, &exports(target), what, kernel)
}

/// What the program of `medium` has mapped once the Loader Service has made it ready, in the kernel's words, by
/// the service's own plan. [`file_image`] made the program.
pub(crate) fn file_mapped(medium: Medium) -> Result<String> {
    let target = medium.target();
    loader::mapped(target.as_deref(), &exports(target.as_deref()))
}

/// The image of another good program, with no signature yet, which this build's Loader Service doesn't know.
/// [`programs`] linked it.
pub(crate) fn another_image() -> Result<Vec<u8>> {
    loader::another(None, &exports(None))
}

/// A program that declares a processor feature, with no signature yet, and `kernel`, this build's linked
/// kernel, with a Loader Service that knows that program. Its planner has to refuse it ([`programs`] linked
/// both).
pub(crate) fn with_a_feature(kernel: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    loader::with_a_feature(None, &exports(None), kernel)
}

/// Where one build's list of `system.core`'s exports is ([`Generated::exports`]).
fn exports(target: Option<&Path>) -> PathBuf {
    ring3_dir(target).join(CORE_STUBS).join(CORE_EXPORTS)
}

/// The generator's list of `system.core`'s exports, read from `path`. `vnbf-pack`'s command line
/// has the same function: keep the two in step (finding F10).
fn read_listing(path: &Path) -> Result<corelib::Listing> {
    let list = String::from_utf8(read_file(path)?)
        .map_err(|_| format!("vnbf-pack: {} is not UTF-8", path.display()))?;
    corelib::Listing::parse(&list).map_err(|e| format!("vnbf-pack: {}: {e}", path.display()))
}

/// Writes `files`, a description of `name` that begins with `first_line`, into `out`, and
/// removes what an earlier description left that this one does not have: what
/// `vnbf_pack::carried::update` says, from the files it owns read here (S4-1's review, finding
/// F9: only this tool's own files of `name` may go). Returns how many files were written.
///
/// `vnbf-pack`'s command line has the same function (`developer-tools/vnbf-pack/src/main.rs`,
/// `write_description`), and so the same host part: keep the two in step (the review of
/// 2026-11-14, finding F10).
fn write_description(
    out: &Path,
    name: &str,
    first_line: &str,
    files: &[carried::File],
) -> Result<usize> {
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    // Only the files the description owns are read (`carried::owned`); one that cannot be read
    // is an error before anything is written (the review of 2026-11-14, finding F7).
    let mut present = BTreeMap::new();
    for entry in fs::read_dir(out).map_err(|e| format!("{}: {e}", out.display()))? {
        let entry = entry.map_err(|e| format!("{}: {e}", out.display()))?;
        // A name that is not UTF-8 is not one the description writes.
        let Ok(file) = entry.file_name().into_string() else {
            continue;
        };
        if carried::owned(name, files, &file) {
            present.insert(file, read_file(&entry.path())?);
        }
    }
    let update = carried::update(name, first_line, files, &present)
        .map_err(|e| format!("vnbf-pack: {}: {e}", out.display()))?;
    for (file, bytes) in &update.write {
        crate::write_atomically(&out.join(file), bytes)?;
    }
    for file in &update.remove {
        let gone = out.join(file);
        fs::remove_file(&gone).map_err(|e| format!("{}: {e}", gone.display()))?;
    }
    Ok(update.write.len())
}

/// Describes `system.core`, linked at `linked`, against the generator's list of its exports, into
/// `out`, in process: what `vnbf-pack corelib --variable INTUENCE_CARRIED_PROGRAMS` did.
fn describe_core(linked: &Path, exports: &Path, out: &Path) -> Result {
    let listing = read_listing(exports)?;
    let core = corelib::describe(&read_file(linked)?, &listing)
        .map_err(|e| format!("vnbf-pack: {}: {e}", linked.display()))?;
    let files = core
        .rust(CARRIED_ENV)
        .map_err(|e| format!("vnbf-pack: {e}"))?;
    let written = write_description(out, corelib::NAME, &corelib::generated_line(), &files)?;
    println!(
        "vnbf-pack: described {} in {}: {} bytes of code in {} pages, {} exports, one `syscall` each, {} files ({written} written)",
        corelib::LIBRARY,
        out.display(),
        core.code.len(),
        core.span / 4096,
        core.exports.len(),
        files.len()
    );
    Ok(())
}

/// Describes the program `name`, linked at `elf` against `system.core`, into `out`, in process:
/// what `vnbf-pack carried --name <name> --variable INTUENCE_CARRIED_PROGRAMS --core-exports
/// <exports>` did.
fn describe_program(elf: &Path, name: &str, exports: &Path, out: &Path) -> Result {
    let bytes = read_file(elf)?;
    let listing = read_listing(exports)?;
    let carried = carried::describe_program(&bytes, Some(&listing))
        .map_err(|e| format!("vnbf-pack: {}: {e}", elf.display()))?;
    write_carried(&carried, name, out)
}

/// Writes `carried`, the description of the program `name`, into `out`.
fn write_carried(carried: &carried::Carried, name: &str, out: &Path) -> Result {
    let files = carried
        .rust(name, CARRIED_ENV)
        .map_err(|e| format!("vnbf-pack: {e}"))?;
    let written = write_description(out, name, &carried::generated_line(name), &files)?;
    println!(
        "vnbf-pack: described {name} in {}: {} segments, {} relocations, {} imports, {} files ({written} written)",
        out.display(),
        carried.segments.len(),
        carried.relocations.len(),
        carried.imports.len(),
        files.len()
    );
    Ok(())
}

/// Gives `command`, a build or clippy of the kernel for its own target, the carried programs:
/// builds and describes them first. Every kernel carries the same ones, whatever flags `command` has.
pub(crate) fn with_programs<'a>(
    command: &'a mut Command,
    target: Option<&Path>,
) -> Result<&'a mut Command> {
    let carried = programs(target)?;
    Ok(command.env(CARRIED_ENV, carried))
}

/// Where the linker writes `program`.
fn linked(target: Option<&Path>, program: &Program) -> PathBuf {
    base_dir(target)
        .join(USERSPACE_TARGET)
        .join("release")
        .join(program.bin)
}

/// What a file of a carried program is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CarriedKind {
    /// The linker's output, which `vnbf-pack carried` reads.
    Linked,
    /// A segment's bytes as `vnbf-pack carried` wrote them: the kernel includes the file, so
    /// its image holds these bytes as they are.
    Segment,
    /// The description `vnbf-pack carried` wrote, which the kernel compiles as source.
    Description,
    /// The image of the program on the boot medium, with no signature yet. The kernel carries none.
    Image,
}

/// A file of a program, as one build wrote it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct CarriedFile {
    /// The program's name in the kernel, or the one that this build gives it.
    pub(crate) program: &'static str,
    pub(crate) kind: CarriedKind,
    /// The file's own name.
    pub(crate) file: String,
    pub(crate) path: PathBuf,
}

/// Every file of `system.core` and of every carried program built into `target`: the linker's
/// output, then what `vnbf-pack` wrote for it, by name. [`programs`] must have run for
/// `target`. An image with no segment file is an error: there would be nothing of it to read.
/// `system.core`'s one segment file is its code, which the kernel's image holds as each
/// program's segments are held.
pub(crate) fn carried_files(target: Option<&Path>) -> Result<Vec<CarriedFile>> {
    let carried = carried_dir(target);
    let mut files = Vec::new();
    let images = core::iter::once((CORE_NAME, CORE_LINKED, core_linked(target))).chain(
        carried_programs().map(|program| (program.name, program.package, linked(target, program))),
    );
    for (name, linked_name, path) in images {
        files.extend(files_of(&carried, name, linked_name, path)?);
    }
    Ok(files)
}

/// The same for the program on the boot medium, which no kernel carries: what the linker wrote, its
/// description, and its image.
pub(crate) fn files_beside_the_kernel(target: Option<&Path>) -> Result<Vec<CarriedFile>> {
    let program = &loader::FILE_PROGRAM;
    let mut files = files_of(
        &carried_dir(target),
        program.name,
        program.package,
        linked(target, program),
    )?;
    files.push(loader::image_file(target));
    Ok(files)
}

/// The files of the program `name`: what the linker wrote, at `path`, and its description in `carried`.
fn files_of(
    carried: &Path,
    name: &'static str,
    linked_name: &str,
    path: PathBuf,
) -> Result<Vec<CarriedFile>> {
    let mut files = vec![CarriedFile {
        program: name,
        kind: CarriedKind::Linked,
        file: linked_name.to_string(),
        path,
    }];
    let described = described_files(carried, name)?;
    if !described
        .iter()
        .any(|(_, kind)| *kind == CarriedKind::Segment)
    {
        return Err(format!(
            "{} holds no segment of `{name}`: nothing of it to read",
            carried.display(),
        ));
    }
    for (file, kind) in described {
        files.push(CarriedFile {
            program: name,
            kind,
            path: carried.join(&file),
            file,
        });
    }
    Ok(files)
}

/// The files in `carried` that `vnbf-pack carried` wrote for the program `name`, which are
/// the ones named `<name>.<something>`, in the order of their names. A `.bin` is a segment.
fn described_files(carried: &Path, name: &str) -> Result<Vec<(String, CarriedKind)>> {
    let prefix = format!("{name}.");
    let mut found = Vec::new();
    let entries = fs::read_dir(carried).map_err(|e| format!("{}: {e}", carried.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", carried.display()))?;
        let file = entry.file_name().to_string_lossy().into_owned();
        if file.starts_with(&prefix) {
            let kind = if file.ends_with(".bin") {
                CarriedKind::Segment
            } else {
                CarriedKind::Description
            };
            found.push((file, kind));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found)
}

/// Clippy over every ring-3 crate on the userspace triple, warnings denied.
pub(crate) fn clippy() -> Result {
    let generated = generate(None)?;
    for package in CRATES {
        let mut clippy = userspace("clippy", &generated, None)?;
        clippy.args(["--package", package, "--", "-D", "warnings"]);
        run_step(&mut clippy)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_programs_files_are_the_ones_named_for_it_and_a_bin_is_a_segment() {
        let dir = target_dir()
            .join("xtask")
            .join("ring3-tests")
            .join("described");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a scratch directory");
        for name in [
            "first_program.rs",
            "first_program.10.bin",
            "first_program.0.bin",
            "first_program_two.0.bin",
            "other.0.bin",
            "first_program",
        ] {
            fs::write(dir.join(name), b"x").expect("a scratch file");
        }
        assert_eq!(
            described_files(&dir, "first_program"),
            Ok(vec![
                ("first_program.0.bin".to_string(), CarriedKind::Segment),
                ("first_program.10.bin".to_string(), CarriedKind::Segment),
                ("first_program.rs".to_string(), CarriedKind::Description),
            ])
        );
        assert_eq!(described_files(&dir, "absent"), Ok(Vec::new()));
        // A directory that is not there is an error, not an empty list.
        assert!(described_files(&dir.join("missing"), "first_program").is_err());
        fs::remove_dir_all(&dir).expect("the scratch directory goes");
    }

    #[test]
    fn intuence_core_is_built_from_one_interface_of_one_library() {
        let files = |names: &[&str]| -> Vec<PathBuf> { names.iter().map(PathBuf::from).collect() };
        // What the generator writes for `system.kernel` today.
        assert_eq!(
            one_interface(&files(&[
                "lib.rs",
                "system_kernel.exports",
                "system_kernel/kernel.rs"
            ])),
            Ok(())
        );
        // A second interface of the library, and a second library.
        for more in [
            &[
                "lib.rs",
                "system_kernel.exports",
                "system_kernel/kernel.rs",
                "system_kernel/debug.rs",
            ][..],
            &[
                "lib.rs",
                "system_kernel.exports",
                "system_kernel/kernel.rs",
                "intuence_other.exports",
                "intuence_other/calls.rs",
            ],
            // And nothing at all.
            &["lib.rs"],
        ] {
            let refused = one_interface(&files(more)).expect_err("more or less than one");
            assert!(
                refused.contains("one `syscall` interface of one library"),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_target_directory_holds_its_own_stubs_programs_and_linker_output() {
        let target = Path::new("/somewhere/else");
        assert_eq!(
            ring3_dir(Some(target)),
            Path::new("/somewhere/else/xtask/ring3")
        );
        assert_eq!(ring3_dir(None), target_dir().join("xtask").join("ring3"));
        for program in every_program(Some(target)) {
            assert_eq!(
                linked(Some(target), program),
                target
                    .join(USERSPACE_TARGET)
                    .join("release")
                    .join(program.package)
            );
        }
    }

    /// The kernel carries the Loader Service and never the program that the service starts, which reaches it
    /// as a file alone. The two by name, in each list that a gate reads: for our own media, and for the package's, whose
    /// program is another one (TASKS item 444).
    #[test]
    fn the_kernel_carries_the_loader_service_and_not_the_mediums_program() {
        let service = "intuence-loader-service";
        assert_eq!(MEDIUM_PACKAGES, ["file-program", "typing-program"]);
        let package = crate::alpha::target();
        for (target, medium, other) in [
            (None, "file-program", "typing-program"),
            (Some(package.as_path()), "typing-program", "file-program"),
        ] {
            assert_eq!(medium_image(target).0, medium);
            let packages: Vec<&str> = carried_packages().collect();
            let images: Vec<&str> = program_images(target).iter().map(|&(p, ..)| p).collect();
            for carried in [&packages, &images] {
                assert!(carried.contains(&service), "{carried:?}");
                assert!(!carried.contains(&medium), "{carried:?}");
                assert!(!carried.contains(&other), "{carried:?}");
            }
            // A build links the service and its own medium's program, each once, and never the other medium's.
            for (package, times) in [(service, 1), (medium, 1), (other, 0)] {
                let linked = every_program(target).filter(|program| program.package == package);
                assert_eq!(linked.count(), times, "{package}");
            }
        }
    }
}
