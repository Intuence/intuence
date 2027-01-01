//! `cargo xtask check`'s gate on reproducible builds (CLAUDE.md §75, §60 and final rule 28).
//!
//! Every image in [`IMAGES`] is built twice from nothing, in two target directories whose
//! names and lengths differ, and every build in the second starts [`APART`] after the last
//! build in the first ended. The two files of each image must be the same bytes.
//!
//! That shows an image does not depend on when it was built, on what Cargo had built before
//! it, or on where its target directory is. Each file is then searched for the paths of the
//! machine that built it: the toolchain's directory, Cargo's home and the checkout
//! ([`toolchain::host_paths`]). None may be there.
//!
//! The programs the kernel carries are images of their own here. Each is built in both
//! directories, and its linker output and every file `vnbf-pack carried` writes for it are
//! compared and searched like any other. Each directory's kernel carries that directory's
//! programs, and the gate fails unless the kernel's image holds the bytes of every segment it
//! read: what was checked is then what the kernel carries.
//!
//! The program that the Loader Service starts from the boot medium is built with them (TASKS item 247). The
//! kernel carries the service, and the service holds the content digest of that program's image, so all
//! three can only be the same bytes in the two builds together. Each build's kernel image is held to its own
//! program ([`ring3::check_kernel`]), and a kernel that has a segment of the program itself is refused: the
//! program reaches the kernel as a file alone. This kernel has to have the words of each run of the service that only
//! our own boots make, too: that is the control of the look at the package's kernel, which may have none
//! ([`first_program::check_runs`]; TASKS item 275).
//!
//! A copy of every file the gate read, from each of the two builds, is left under
//! `target/xtask/reproducible/files/` ([`KEPT`]). CI's `check` job keeps that directory with
//! the run, so a file whose digest differs from another machine's can be compared with it
//! byte by byte.
//!
//! The linker writes a line about itself into every ELF, and its builds for two kinds of host
//! word it differently. `.cargo/config.toml` fixes that line, and this gate reads `.comment`
//! of the kernel's ELF and of each carried program's linker output and fails if the line
//! there is not the fixed one ([`image_inputs::check_linker_text`]). No file of the ten may
//! hold the linker's own line.
//!
//! The loader starts neither the kernel's ELF nor a carried program's: it starts the image
//! `vnbf-pack krn` converts the kernel's ELF to. So each build's ELF is converted, by the
//! command `cargo xtask build` and the boots use, and the converted image is compared, searched
//! and kept like every other file. A signed image is not among them: signing is a separate
//! step with a key, and its ML-DSA signature is hedged with fresh randomness by design, so no
//! two signings of one image are the same bytes (`developer-tools/vnbf-pack/src/sign.rs`).
//!
//! [`compare`], `cargo xtask reproducible-compare <directory>`, compares another such
//! directory with this checkout's, file by file: CI's kept artifact, unpacked, or another
//! checkout's `files/`. That directory is another machine's output and is read as untrusted
//! data.
//!
//! None of this shows that another machine gives the same bytes: both builds have one
//! toolchain on one host. `docs/research/2026-11-11-toolchain-path-in-images.md` says what
//! was tried with a second copy of the toolchain and what CI printed, and
//! `docs/research/2026-11-10-loader-reproducible-build.md` what made the loader differ.
//!
//! The loader was not reproducible until its link arguments made it so (`.cargo/config.toml`):
//! the linker wrote the time of the link into the PE header, and an identifier that changed
//! with every link beside it. A time stamp that differs is named in the report, because that
//! is what comes back if those arguments stop reaching the linker.

use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::ring3::{self, CarriedFile, CarriedKind};
use crate::{
    KERNEL_IMAGE, Loader, Result, build_kernel_in, build_loader_in, corestubs, first_program,
    image_inputs, pack_kernel_to, read_file, target_dir, toolchain,
};

/// What the gate builds twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Image {
    /// The loader with one of the boots' features, or with none: what a release builds.
    Loader(Option<Loader>),
    /// Every program the kernel carries: each one's linker output, and each file
    /// `vnbf-pack carried` writes for it. Then the same of the program on the boot medium, and its image. Then the
    /// linker output and the image of the program on the package's medium, which a person types into. The kernel that
    /// this gate builds doesn't know that one.
    Programs,
    /// The Framekernel ELF, and the KRN image `vnbf-pack` turns it into, which is what boots.
    Kernel,
}

/// The loader each way it is built, the programs the kernel carries, and the kernel. The
/// programs come before the kernel: a fault in a program is then reported at the program.
const IMAGES: &[Image] = &[
    Image::Loader(None),
    Image::Loader(Some(Loader::Verifying)),
    Image::Loader(Some(Loader::Developer)),
    Image::Programs,
    Image::Kernel,
];

/// What the kernel's image has to do with the bytes of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InKernel {
    /// It holds them as they are: a carried program's segment.
    Held,
    /// It must not: a segment of the program on the boot medium.
    Refused {
        /// Whether the program may execute it.
        code: bool,
    },
    /// Nothing that this gate looks for.
    NotAsked,
}

/// One file a build wrote, read as soon as it was built.
#[derive(Debug)]
struct Built {
    /// What the file is, for messages.
    name: String,
    /// A file name for the copies kept when the two builds differ.
    file_name: String,
    bytes: Vec<u8>,
    /// What the kernel's image has to do with these bytes.
    in_kernel: InKernel,
    /// Whether a linker wrote this file as an ELF: the kernel, and a carried program before
    /// `vnbf-pack` takes it apart. Its `.comment` is then read.
    elf: bool,
}

/// The two target directories, under `target/xtask/reproducible/`. The names differ in length
/// too: a path that reached an image would then move everything after it as well.
const DIRECTORIES: [&str; 2] = ["a", "another-target-directory"];

/// Where a copy of every file the gate read is left, under `target/xtask/reproducible/`: one
/// directory for each build, named in [`BUILDS`]. The loader's three builds write one path in
/// a target directory, so only a copy keeps all three. `.github/workflows/ci.yml` names this
/// directory.
const KEPT: &str = "files";
/// The two builds, in the order of [`DIRECTORIES`].
const BUILDS: [&str; 2] = ["first", "second"];

/// How long after the first directory's last build the second directory's first one starts.
/// A PE time stamp counts seconds, so two links within one second would agree by chance.
const APART: Duration = Duration::from_secs(2);

/// Differing bytes with fewer equal bytes than this between them are reported as one place.
const RUN_GAP: usize = 4;
/// How many bytes a segment has to have so that finding it in a kernel says whose it is ([`none_in`]). A
/// kilobyte that isn't zeros alone doesn't stand in a kernel by chance, and a program's code can be shorter
/// than a page.
const TELLING: usize = 1024;
/// How many places a report lists, and how many bytes of each.
const REPORTED_RUNS: usize = 8;
const REPORTED_BYTES: usize = 16;

impl Image {
    /// Builds the image into `target` and reads every file it is made of. The loader's builds
    /// all write one path in a directory, so nothing is left to be read later.
    fn build(self, target: &Path) -> Result<Vec<Built>> {
        let one = |name: String, file_name: String, path: PathBuf| -> Result<Vec<Built>> {
            Ok(vec![Built {
                name,
                file_name,
                bytes: read_file(&path)?,
                in_kernel: InKernel::NotAsked,
                elf: false,
            }])
        };
        match self {
            Self::Loader(loader) => {
                let path = build_loader_in(loader.map(Loader::feature), Some(target))?;
                match loader {
                    None => one(
                        "the loader as a release builds it (no feature)".into(),
                        "loader".into(),
                        path,
                    ),
                    Some(loader) => one(
                        format!("the loader with `{}`", loader.feature()),
                        format!("loader-{}", loader.feature()),
                        path,
                    ),
                }
            }
            Self::Programs => {
                ring3::programs(Some(target))?;
                let carried = ring3::carried_files(Some(target))?;
                let beside = ring3::files_beside_the_kernel(Some(target))?;
                let code = code_in(&beside)?;
                let refused = |file: &CarriedFile| InKernel::Refused {
                    code: code.contains(&file.file),
                };
                let packages = ring3::medium_files_in(target, ring3::Medium::Package)?;
                let carried = carried.iter().map(|file| (file, InKernel::Held));
                let files: Vec<(&CarriedFile, InKernel)> = carried
                    .chain(beside.iter().map(|file| (file, refused(file))))
                    .chain(packages.iter().map(|file| (file, InKernel::NotAsked)))
                    .collect();
                has_both_mediums(&files)?;
                files
                    .into_iter()
                    .map(|(file, asked)| Ok(program_file(file, asked, read_file(&file.path)?)))
                    .collect()
            }
            Self::Kernel => {
                let elf = build_kernel_in(Some(target))?;
                // Into this build's own directory, so that the two builds' images are two
                // files, each converted from its own ELF.
                let image = pack_kernel_to(&elf, &target.join("xtask").join(KERNEL_IMAGE))?;
                let image = read_file(&image)?;
                // This is the one kernel that the gate builds. The special ones are not looked at here.
                let what = "the ordinary kernel's image";
                ring3::check_kernel(Some(target), what, &image)?;
                // The control of the look at the package's kernel, which may have none of these runs' words.
                first_program::check_runs(what, &image, true)?;
                println!(
                    "xtask: reproducible-build gate: {what} has one block of a Loader Service, which says what the build knows of the program on the boot medium, and that program's digest nowhere else"
                );
                Ok(kernel_files(read_file(&elf)?, image))
            }
        }
    }
}

/// Fails unless what the linker wrote and the image are among `files`, for the program of each medium: the one of our own
/// boots, and the one that a person types into (TASKS item 444). Without this look the gate could compare one of the two
/// and say that all is the same.
fn has_both_mediums(files: &[(&CarriedFile, InKernel)]) -> Result {
    for program in ring3::MEDIUM_PROGRAMS {
        for (kind, what) in [
            (CarriedKind::Linked, "what the linker wrote"),
            (CarriedKind::Image, "the image"),
        ] {
            let is_it = |file: &CarriedFile| file.program == program && file.kind == kind;
            if !files.iter().any(|(file, _)| is_it(file)) {
                return Err(format!(
                    "the reproducible-build gate doesn't have {what} of `{program}`, the program on a boot medium"
                ));
            }
        }
    }
    Ok(())
}

/// The names of those of `files` that hold their program's code, by the descriptions among them.
fn code_in(files: &[CarriedFile]) -> Result<Vec<String>> {
    let mut code = Vec::new();
    for file in files {
        if file.kind == CarriedKind::Description {
            let description = read_file(&file.path)?;
            let named = corestubs::code_files(&String::from_utf8_lossy(&description));
            code.extend(named.into_iter().map(|(_, name)| name));
        }
    }
    Ok(code)
}

/// `file`, whose contents are `bytes`, of a program that the kernel carries, or that it must not carry.
/// `asked` is what the kernel has to do with the program's segments.
fn program_file(file: &CarriedFile, asked: InKernel, bytes: Vec<u8>) -> Built {
    let (whose, prefix) = if asked == InKernel::Held {
        ("the carried program", "carried")
    } else {
        ("the program", "program")
    };
    let what = match file.kind {
        CarriedKind::Linked => "as the linker wrote it".to_string(),
        CarriedKind::Image => "as its image before it is signed".to_string(),
        CarriedKind::Segment | CarriedKind::Description => format!("in `{}`", file.file),
    };
    Built {
        name: format!("{whose} `{}` {what}", file.program),
        file_name: format!("{prefix}-{}-{}", file.program, file.file),
        bytes,
        in_kernel: match file.kind {
            CarriedKind::Segment => asked,
            _ => InKernel::NotAsked,
        },
        elf: file.kind == CarriedKind::Linked,
    }
}

/// The two files of the kernel: what the linker wrote, and what boots.
fn kernel_files(elf: Vec<u8>, image: Vec<u8>) -> Vec<Built> {
    vec![
        Built {
            name: "the kernel ELF".into(),
            file_name: "kernel".into(),
            bytes: elf,
            in_kernel: InKernel::NotAsked,
            elf: true,
        },
        Built {
            name: "the kernel image that boots (its ELF as `vnbf-pack krn` converts it)".into(),
            file_name: "kernel-image".into(),
            bytes: image,
            in_kernel: InKernel::NotAsked,
            elf: false,
        },
    ]
}

/// How much of an image's text a report shows where a host path was found.
const REPORTED_TEXT: usize = 200;

/// Builds every image twice and fails at the first file whose two builds differ, or that
/// holds a path of this machine, or at a kernel that does not hold what the gate read of the
/// programs it carries.
pub(crate) fn gate() -> Result {
    let (host_paths, set_aside) = toolchain::host_paths()?;
    for path in &set_aside {
        println!(
            "xtask: reproducible-build gate: not looked for in the images: {}, `{}` (not UTF-8, or too short to tell from an image's own text)",
            path.what, path.path
        );
    }
    // Read before anything is built: an entry that is missing, or not forced, is a fault of
    // the configuration and needs no build to show it.
    let linker_text = image_inputs::linker_text()?;
    let work = target_dir().join("xtask").join("reproducible");
    let [first_dir, second_dir] = DIRECTORIES.map(|name| work.join(name));
    // From nothing: in each directory Cargo compiles and links everything again.
    // The kept copies go too: none may be left from an earlier tree.
    let kept = work.join(KEPT);
    for dir in [&first_dir, &second_dir, &kept] {
        if dir.exists() {
            fs::remove_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
    }
    let mut first_builds = Vec::new();
    for &image in IMAGES {
        let built = image.build(&first_dir)?;
        keep(&kept, BUILDS[0], &built)?;
        first_builds.push(built);
    }
    thread::sleep(APART);
    for (&image, first) in IMAGES.iter().zip(&first_builds) {
        let second = image.build(&second_dir)?;
        // Before the comparison: a file that differs is then there from both builds.
        keep(&kept, BUILDS[1], &second)?;
        let names = |built: &[Built]| -> Vec<String> {
            built.iter().map(|file| file.file_name.clone()).collect()
        };
        if names(first) != names(&second) {
            return Err(format!(
                "the two builds did not write the same files (CLAUDE.md §75): the first wrote {:?} and the second {:?}",
                names(first),
                names(&second)
            ));
        }
        for (first, second) in first.iter().zip(&second) {
            check_pair(first, second, &kept, &host_paths)?;
            check_developer_text(image, first)?;
            check_linker_line(first, &linker_text)?;
            // ADR-0002 Amendment 7 (TASKS item 133's ruling Q4): no loader a normal build makes
            // asks for one of B3's old OS-defined types, read from the first build's kept copy.
            if matches!(image, Image::Loader(_)) {
                crate::bench::check_no_os_types(&kept.join(BUILDS[0]).join(&first.file_name))?;
            }
        }
        if image == Image::Kernel {
            let of = |asked: fn(InKernel) -> bool| -> Vec<&Built> {
                let files = first_builds.iter().flatten();
                files.filter(|file| asked(file.in_kernel)).collect()
            };
            let segments = of(|asked| asked == InKernel::Held);
            let refused = of(|asked| matches!(asked, InKernel::Refused { .. }));
            // The ELF: the converted image may store a segment in another form.
            for kernel in first.iter().filter(|file| file.elf) {
                if let Some(missing) = segment_not_in(&kernel.bytes, &segments) {
                    return Err(format!(
                        "{} does not hold the bytes of {} ({} bytes) (CLAUDE.md §75): the gate read a file of a carried program that is not what the kernel carries. If the kernel now holds its programs another way, `ring3::carried_files` and this check must follow it",
                        kernel.name,
                        missing.name,
                        missing.bytes.len()
                    ));
                }
                println!(
                    "xtask: reproducible-build gate: {} holds the bytes of each of the {} carried segments the gate read",
                    kernel.name,
                    segments.len()
                );
                println!(
                    "xtask: reproducible-build gate: {}",
                    none_in("the ordinary kernel's ELF", &kernel.bytes, &refused)?
                );
            }
        }
    }
    println!(
        "xtask: reproducible-build gate: a copy of each of the {} files it read, from each build, is in {}",
        first_builds.iter().map(Vec::len).sum::<usize>(),
        kept.display()
    );
    Ok(())
}

/// Fails if `built` holds the linker's own line about itself, or, for an ELF, if its
/// `.comment` does not hold the fixed line. The two builds are the same bytes by now, so one
/// is read.
fn check_linker_line(built: &Built, linker_text: &str) -> Result {
    if built.elf {
        image_inputs::check_linker_text(&built.name, &built.bytes, linker_text)?;
        println!(
            "xtask: reproducible-build gate: {}: `.comment` holds the fixed line for the linker and not the linker's own",
            built.name
        );
    }
    if let Some(at) = image_inputs::linkers_own_line_in(&built.bytes) {
        return Err(format!(
            "{} holds the linker's own line about itself at offset {at:#x} (CLAUDE.md §75): `{}`. It is other text on another kind of host (`docs/research/2026-11-11-toolchain-path-in-images.md` §13)",
            built.name,
            text_at(&built.bytes, at)
        ));
    }
    Ok(())
}

/// What a comparison of two directories of kept files found.
#[derive(Debug, Default, PartialEq, Eq)]
struct Comparison {
    /// One line for each file that is the same bytes on both sides.
    same: Vec<String>,
    /// One entry for each thing that is not: a file that differs, a name on one side only,
    /// an entry that is not a plain file, a directory that is not there.
    problems: Vec<String>,
}

/// The names of the plain files directly in `dir`, and a problem for every other entry there:
/// a symbolic link, a directory, anything else. Such an entry is never followed or opened.
fn plain_files(dir: &Path, problems: &mut Vec<String>) -> Result<BTreeSet<String>> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut names = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        // Of the entry itself: a link's target is not asked about.
        let kind = fs::symlink_metadata(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .file_type();
        let what = if kind.is_file() {
            match entry.file_name().into_string() {
                Ok(name) => {
                    names.insert(name);
                    continue;
                }
                Err(_) => "has a name that is not UTF-8",
            }
        } else if kind.is_symlink() {
            "is a symbolic link, which is not followed"
        } else if kind.is_dir() {
            "is a directory, which is not entered"
        } else {
            "is not a plain file"
        };
        problems.push(format!("{} {what}", path.display()));
    }
    Ok(names)
}

/// At most `limit` bytes of the plain file at `path`, and its whole length. The file is
/// checked again to be a plain file, not a link, just before it is opened.
fn read_at_most(path: &Path, limit: usize) -> Result<(Vec<u8>, u64)> {
    let failed = |e: std::io::Error| format!("{}: {e}", path.display());
    let metadata = fs::symlink_metadata(path).map_err(failed)?;
    if !metadata.file_type().is_file() {
        return Err(format!("{} is not a plain file", path.display()));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(failed)?
        .take(u64::try_from(limit).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    Ok((bytes, metadata.len()))
}

/// Compares `theirs`, a directory of kept files from somewhere else, with `ours`, this
/// checkout's. For each of the gate's two builds both must hold the same names, and each file
/// must be the same bytes. `theirs` is untrusted: only plain files directly in its two build
/// directories are read, and of each no more than our own file's length and one byte.
fn compare_kept(ours: &Path, theirs: &Path) -> Result<Comparison> {
    let mut found = Comparison::default();
    for build in BUILDS {
        let (our_dir, their_dir) = (ours.join(build), theirs.join(build));
        let mut not_ours = Vec::new();
        let our_names = plain_files(&our_dir, &mut not_ours).map_err(|e| {
            format!("this checkout has no kept files to compare with ({e}): run `cargo xtask reproducible-gate` first")
        })?;
        if let Some(odd) = not_ours.first() {
            return Err(format!("this checkout's own kept files: {odd}"));
        }
        if !fs::symlink_metadata(&their_dir).is_ok_and(|m| m.file_type().is_dir()) {
            found.problems.push(format!(
                "{} is not a directory: the {build} build's files are missing",
                their_dir.display()
            ));
            continue;
        }
        let their_names = plain_files(&their_dir, &mut found.problems)?;
        for name in our_names.difference(&their_names) {
            found.problems.push(format!(
                "{build}/{name} is missing from {}",
                theirs.display()
            ));
        }
        for name in their_names.difference(&our_names) {
            found.problems.push(format!(
                "{build}/{name} is in {} and is not one of this checkout's files",
                theirs.display()
            ));
        }
        for name in our_names.intersection(&their_names) {
            let our_bytes = read_file(&our_dir.join(name))?;
            let (their_bytes, their_length) =
                read_at_most(&their_dir.join(name), our_bytes.len().saturating_add(1))?;
            let same_length = u64::try_from(our_bytes.len()).is_ok_and(|ours| ours == their_length);
            if same_length && our_bytes == their_bytes {
                found.same.push(format!(
                    "{build}/{name}: {} bytes, the same (SHA-256 {})",
                    our_bytes.len(),
                    hex(&intuence_crypto::Sha256::digest(&our_bytes), "")
                ));
                continue;
            }
            // The first offset at which they differ: within what both hold, or where the
            // shorter one ends.
            let shared = our_bytes.len().min(their_bytes.len());
            let first = (0..shared)
                .find(|&at| our_bytes[at] != their_bytes[at])
                .unwrap_or(shared);
            let places = differing_runs(&our_bytes[..shared], &their_bytes[..shared]).len();
            let byte = |bytes: &[u8]| {
                bytes
                    .get(first)
                    .map_or_else(|| "its end".to_string(), |byte| format!("{byte:#04x}"))
            };
            found.problems.push(format!(
                "{build}/{name} differs: first at offset {first:#x} (here {}, there {}); {} bytes here and {their_length} there; {places} place(s) differ in the part both hold",
                byte(&our_bytes),
                byte(&their_bytes),
                our_bytes.len()
            ));
        }
    }
    if found.same.is_empty() && found.problems.is_empty() {
        found.problems.push(format!(
            "neither {} nor {} holds a file: nothing was compared",
            ours.display(),
            theirs.display()
        ));
    }
    Ok(found)
}

/// `cargo xtask reproducible-compare <directory>`: `directory` against the files this
/// checkout's gate last kept. It builds nothing and writes nothing, and does not know which
/// commit either side was built from: that is for whoever runs it to say.
pub(crate) fn compare(theirs: &Path) -> Result {
    let ours = target_dir().join("xtask").join("reproducible").join(KEPT);
    let found = compare_kept(&ours, theirs)?;
    for line in &found.same {
        println!("xtask: reproducible-compare: {line}");
    }
    let total = found.same.len() + found.problems.len();
    if found.problems.is_empty() {
        println!(
            "xtask: reproducible-compare: all {total} files, from both builds, are the same bytes in {} and in {}",
            ours.display(),
            theirs.display()
        );
        Ok(())
    } else {
        Err(format!(
            "{} of {total} things compared between {} (this checkout's) and {} are not the same (CLAUDE.md §75):\n  {}",
            found.problems.len(),
            ours.display(),
            theirs.display(),
            found.problems.join("\n  ")
        ))
    }
}

/// Leaves a copy of each of `built`, the files of one image from the build named `build`,
/// in `kept`.
fn keep(kept: &Path, build: &str, built: &[Built]) -> Result {
    let dir = kept.join(build);
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for file in built {
        let path = dir.join(&file.file_name);
        fs::write(&path, &file.bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// A build of the kernel or of the loader with code that no ordinary image may hold, by a flag or by a Cargo feature. Or a
/// program for our own tests ([`TYPING_TWIN`]).
pub(crate) struct SpecialBuild {
    /// What its lines say, and no other image may hold (F2). The build itself fails unless its image holds this, and for
    /// [`DEVELOPER_LOADER`] this gate does. So a search that finds nothing means something.
    pub(crate) text: &'static [u8],
    /// Whose code it is, in a sentence.
    whose: &'static str,
    /// The TASKS item that a refusal names.
    pub(crate) item: u32,
}

/// Every one that a flag makes (TASKS item 112, F2). This gate looks for them in the images of a normal build, and
/// `package` in the files that a tester gets (TASKS item 479). The flags stand in `toolchain`, and its list of them is held
/// to this one. The panic boot is TASKS item 242's as well.
pub(crate) const SPECIAL_BUILDS: [SpecialBuild; 10] = [
    SpecialBuild {
        text: crate::bench::MARKER,
        whose: "a bench build's code",
        item: 112,
    },
    SpecialBuild {
        text: crate::stack_depth::MARKER,
        whose: "a stack measurement's code",
        item: 127,
    },
    SpecialBuild {
        text: crate::stack_overflow::MARKER,
        whose: "the stack-overflow boot's code",
        item: 163,
    },
    SpecialBuild {
        text: crate::panic_boot::MARKER,
        whose: "the panic boot's code",
        item: 239,
    },
    SpecialBuild {
        text: crate::late_ap::MARKER,
        whose: "the late processors' code",
        item: 250,
    },
    SpecialBuild {
        text: crate::silent_cpu::MARKER,
        whose: "the silent processor's code",
        item: 421,
    },
    SpecialBuild {
        text: crate::alpha::MARKER,
        whose: "the alpha's code",
        item: 240,
    },
    SpecialBuild {
        text: crate::open_record::MARKER,
        whose: "the kernel whose record stays open for our own tests",
        item: 444,
    },
    SpecialBuild {
        text: crate::typed_keys::MARKER,
        whose: "the keyboard's typed boot's code",
        item: 289,
    },
    SpecialBuild {
        text: crate::real_computer::MARKER,
        whose: "the code of the loader for a real computer",
        item: 384,
    },
];

impl std::fmt::Display for SpecialBuild {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = String::from_utf8_lossy(self.text);
        write!(f, "holds the text \"{text}\": {}", self.whose)
    }
}

/// The first of [`SPECIAL_BUILDS`] whose text `bytes` hold, leaving out the one with the text `own`: the package's kernel
/// is a special build itself.
pub(crate) fn special_build_in(bytes: &[u8], own: Option<&[u8]>) -> Option<&'static SpecialBuild> {
    SPECIAL_BUILDS
        .iter()
        .find(|build| Some(build.text) != own && crate::bench::holds(bytes, build.text))
}

/// The loader in developer mode, which starts a kernel that nobody signed (ADR-0002 B8). A Cargo feature makes it, and not a
/// flag, and it is one of the loaders that this gate builds. So it is no row of [`SPECIAL_BUILDS`]. The gate shows that this
/// text is in that loader and in no other image ([`check_developer_text`]), and `package` refuses it (TASKS item 479).
pub(crate) const DEVELOPER_LOADER: SpecialBuild = SpecialBuild {
    text: b"unsigned kernel images are accepted",
    whose: "the code of the loader that starts unsigned kernels",
    item: 479,
};

/// The twin of the program that a person types into: for our own tests it draws which keys it got (TASKS item 444). It is a
/// program, and none that this gate builds. So it is no row of [`SPECIAL_BUILDS`] either. A test holds the text to the
/// twin's source.
pub(crate) const TYPING_TWIN: SpecialBuild = SpecialBuild {
    text: b"typing-twin: for tests alone, and in no package for testers",
    whose: "the twin of the program that a person types into, which shows what was typed",
    item: 444,
};

/// What no tester gets, beside [`SPECIAL_BUILDS`].
pub(crate) const NOT_FOR_TESTERS: [&SpecialBuild; 2] = [&DEVELOPER_LOADER, &TYPING_TWIN];

/// As [`special_build_in`], for what a tester gets: those of [`NOT_FOR_TESTERS`] are refused there as well. The ones whose
/// texts are in `own` are left out.
pub(crate) fn not_for_testers_in(bytes: &[u8], own: &[&[u8]]) -> Option<&'static SpecialBuild> {
    SPECIAL_BUILDS
        .iter()
        .chain(NOT_FOR_TESTERS)
        .find(|build| !own.contains(&build.text) && crate::bench::holds(bytes, build.text))
}

/// Fails unless `built`, a file of `image`, holds the text of [`DEVELOPER_LOADER`] exactly if it is that loader's.
fn check_developer_text(image: Image, built: &Built) -> Result {
    let its_own = image == Image::Loader(Some(Loader::Developer));
    match (
        its_own,
        crate::bench::holds(&built.bytes, DEVELOPER_LOADER.text),
    ) {
        (true, true) | (false, false) => Ok(()),
        (true, false) => Err(format!(
            "{} doesn't hold the text \"{}\": `package` could not see that such a loader had reached a tester (TASKS item 479)",
            built.name,
            String::from_utf8_lossy(DEVELOPER_LOADER.text)
        )),
        (false, true) => Err(format!(
            "{} {DEVELOPER_LOADER} reached another image (TASKS item 479)",
            built.name
        )),
    }
}

/// Fails if the two builds of one file differ, or if it holds a path of this machine; else
/// prints its size and SHA-256.
fn check_pair(
    first: &Built,
    second: &Built,
    kept: &Path,
    host_paths: &[toolchain::HostPath],
) -> Result {
    if let Some(report) = difference(&first.bytes, &second.bytes) {
        // Where [`keep`] left both, for whoever investigates: the next build in a target
        // directory may write over its file.
        let copies = [(first, BUILDS[0]), (second, BUILDS[1])].map(|(built, build)| {
            format!(
                "  the {build} build's file is kept as {}",
                kept.join(build).join(&built.file_name).display()
            )
        });
        return Err(format!(
            "{} is not reproducible (CLAUDE.md §75): two builds of the same source give different files\n{report}\n{}",
            first.name,
            copies.join("\n"),
        ));
    }
    // TASKS item 112, F2: no image a normal build makes holds a special build's code.
    if let Some(build) = special_build_in(&first.bytes, None) {
        return Err(format!(
            "{} {build} reached an image a normal build makes (TASKS item {}, F2)",
            first.name, build.item
        ));
    }
    if let Some((path, at)) = toolchain::host_path_in(&first.bytes, host_paths) {
        return Err(format!(
            "{} holds a path of the machine that built it (CLAUDE.md §75, §60): {}, `{}`, at offset {at:#x}\n  the text there: `{}`\n  `xtask` remaps the toolchain's source directory in every image build (`toolchain::image_config`, `toolchain::userspace_config`). A path that still reaches an image needs a remap of its own, or must not be compiled in",
            first.name,
            path.what,
            path.path,
            text_at(&first.bytes, at),
        ));
    }
    println!(
        "xtask: reproducible-build gate: {}: {} bytes, the same from two builds and free of this machine's paths (SHA-256 {})",
        first.name,
        first.bytes.len(),
        hex(&intuence_crypto::Sha256::digest(&first.bytes), "")
    );
    Ok(())
}

/// The first of `segments` whose bytes `kernel` does not hold. An empty segment is held by
/// any image.
fn segment_not_in<'a>(kernel: &[u8], segments: &[&'a Built]) -> Option<&'a Built> {
    segments.iter().copied().find(|segment| {
        let bytes = segment.bytes.as_slice();
        !bytes.is_empty() && !kernel.windows(bytes.len()).any(|window| window == bytes)
    })
}

/// Looks in `kernel`, which is `name`, for `segments`, those of the program on the boot medium. No kernel may
/// carry it. Says which segments it looked for, and which not.
///
/// One that is shorter than [`TELLING`] or has zeros alone is left out: such bytes can stand in any kernel by
/// chance. The code is never left out in silence. If it can't be looked for, the gate would show nothing.
///
/// # Errors
///
/// `kernel` holds one of them. Or no code was given, or some of it that had to be left out.
fn none_in(name: &str, kernel: &[u8], segments: &[&Built]) -> Result<String> {
    let code = |segment: &&Built| segment.in_kernel == InKernel::Refused { code: true };
    let (asked, left_out): (Vec<&Built>, Vec<&Built>) =
        segments.iter().copied().partition(|segment| {
            segment.bytes.len() >= TELLING && segment.bytes.iter().any(|byte| *byte != 0)
        });
    if !asked.iter().any(code) || left_out.iter().any(code) {
        return Err(format!(
            "the code of the program on the boot medium is not there, or too short to be looked for in {name}, where less than {TELLING} bytes or zeros alone say nothing: the gate would show nothing"
        ));
    }
    let held = |segment: &&&Built| segment_not_in(kernel, &[**segment]).is_none();
    if let Some(segment) = asked.iter().find(held) {
        return Err(format!(
            "{name} holds {}: the program on the boot medium reaches the kernel as a file alone, and no kernel may carry it (VNBF §8.3; TASKS item 247)",
            segment.name
        ));
    }
    let list = |segments: &[&Built]| {
        let each = |segment: &&Built| {
            let what = if code(segment) { ", its code" } else { "" };
            format!("{} ({} bytes{what})", segment.name, segment.bytes.len())
        };
        segments.iter().map(each).collect::<Vec<_>>().join(", ")
    };
    let left_out = if left_out.is_empty() {
        String::new()
    } else {
        format!(
            "; not looked for, since less than {TELLING} bytes or zeros alone can stand in any kernel by chance: {}",
            list(&left_out)
        )
    };
    Ok(format!("{name} holds none of {}{left_out}", list(&asked)))
}

/// What differs between two builds of an image, as a report, or `None` if they are the same
/// bytes. An empty file is a difference: a gate that compared nothing has shown nothing.
fn difference(first: &[u8], second: &[u8]) -> Option<String> {
    if first.is_empty() || second.is_empty() {
        return Some(format!(
            "  the first is {} bytes and the second {}: an empty file is not an image",
            first.len(),
            second.len()
        ));
    }
    let differs = |at: usize| first.get(at) != second.get(at);
    let shared = first.len().min(second.len());
    let runs = differing_runs(first, second);
    if runs.is_empty() && first.len() == second.len() {
        return None;
    }
    let mut report = Vec::new();
    if first.len() != second.len() {
        report.push(format!(
            "  the first is {} bytes and the second {}",
            first.len(),
            second.len()
        ));
    }
    report.push(format!(
        "  {} of the first {shared} bytes differ, in {} place(s); for each, its offset, its length, and its bytes in the first build | in the second",
        (0..shared).filter(|&at| differs(at)).count(),
        runs.len()
    ));
    for run in runs.iter().take(REPORTED_RUNS) {
        let shown = run.start..run.end.min(run.start + REPORTED_BYTES);
        let more = if shown.end < run.end { " ..." } else { "" };
        report.push(format!(
            "  {:#08x}, {} byte(s): {}{more} | {}{more}",
            run.start,
            run.len(),
            hex(first.get(shown.clone()).unwrap_or_default(), " "),
            hex(second.get(shown).unwrap_or_default(), " "),
        ));
    }
    if runs.len() > REPORTED_RUNS {
        report.push(format!(
            "  and {} more place(s)",
            runs.len() - REPORTED_RUNS
        ));
    }
    if let Some(stamp) = pe_time_stamp(first)
        && stamp.clone().any(differs)
    {
        report.push(format!(
            "  bytes {:#x} to {:#x} are the PE header's time stamp, which `/TIMESTAMP:0` sets to zero (`.cargo/config.toml`). If it differs, the loader's link arguments did not reach the linker",
            stamp.start,
            stamp.end - 1
        ));
    }
    Some(report.join("\n"))
}

/// The places where the two differ, within the length they share: each a range that starts
/// and ends on a differing byte. Differences with fewer than [`RUN_GAP`] equal bytes between
/// them are one place.
fn differing_runs(first: &[u8], second: &[u8]) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    for (at, _) in first
        .iter()
        .zip(second)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
    {
        match runs.last_mut() {
            Some(run) if at - run.end < RUN_GAP => run.end = at + 1,
            _ => runs.push(at..at + 1),
        }
    }
    runs
}

/// The printable text of `image` from `at`, up to [`REPORTED_TEXT`] bytes: the whole of a
/// path that starts there.
fn text_at(image: &[u8], at: usize) -> String {
    image
        .get(at..)
        .unwrap_or_default()
        .iter()
        .take(REPORTED_TEXT)
        .take_while(|byte| byte.is_ascii_graphic() || **byte == b' ')
        .map(|&byte| char::from(byte))
        .collect()
}

/// Where a PE image's header keeps its time stamp: the four bytes that start eight after the
/// `PE\0\0` signature, whose offset is the word at 0x3C (Microsoft's PE format specification,
/// "MS-DOS Stub", "Signature" and "COFF File Header"). `None` for a file that is not a PE image.
fn pe_time_stamp(image: &[u8]) -> Option<Range<usize>> {
    if image.get(..2)? != b"MZ" {
        return None;
    }
    let word: [u8; 4] = image.get(0x3C..0x40)?.try_into().ok()?;
    let signature = usize::try_from(u32::from_le_bytes(word)).ok()?;
    if image.get(signature..signature.checked_add(4)?)? != b"PE\0\0" {
        return None;
    }
    let start = signature.checked_add(8)?;
    let end = start.checked_add(4)?;
    (end <= image.len()).then_some(start..end)
}

/// The SHA-256 of `bytes`, for a module that may not name the crypto crate: the rename tool's
/// own files are kept whole while the crate's name changes (TASKS item 263).
pub(crate) fn sha256(bytes: &[u8]) -> [u8; 32] {
    intuence_crypto::Sha256::digest(bytes)
}

/// `bytes` in hexadecimal, two digits each, with `between` between them.
pub(crate) fn hex(bytes: &[u8], between: &str) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(between)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with the start of a PE image: the stub's pointer, the signature, and a COFF
    /// header whose time stamp is `stamp`, then `rest`.
    fn pe_image(stamp: u32, rest: &[u8]) -> Vec<u8> {
        let mut image = vec![0u8; 0x40];
        image[..2].copy_from_slice(b"MZ");
        image[0x3C..0x40].copy_from_slice(&0x78u32.to_le_bytes());
        image.resize(0x78, 0x90);
        image.extend_from_slice(b"PE\0\0");
        image.extend_from_slice(&[0x64, 0x86, 0x05, 0x00]);
        image.extend_from_slice(&stamp.to_le_bytes());
        image.extend_from_slice(rest);
        image
    }

    #[test]
    fn the_same_bytes_are_no_difference() {
        let image = pe_image(0, &[7; 300]);
        assert_eq!(difference(&image, &image.clone()), None);
        assert_eq!(difference(&[1], &[1]), None);
    }

    #[test]
    fn one_changed_byte_is_found_with_its_offset_and_both_values() {
        let first = vec![0xAAu8; 4096];
        for at in [0, 1, 2047, 4095] {
            let mut second = first.clone();
            second[at] = 0x55;
            let report = difference(&first, &second).expect("a planted difference");
            assert!(
                report.contains("1 of the first 4096 bytes differ, in 1 place(s)"),
                "{report}"
            );
            assert!(
                report.contains(&format!("{at:#08x}, 1 byte(s): aa")),
                "{report}"
            );
            assert!(report.contains("aa | 55"), "{report}");
            // Told the other way round, it is the same difference.
            assert!(difference(&second, &first).is_some());
        }
    }

    #[test]
    fn a_different_length_is_a_difference_even_if_every_shared_byte_agrees() {
        let first = vec![3u8; 100];
        let longer = vec![3u8; 101];
        for (a, b) in [(&first, &longer), (&longer, &first)] {
            let report = difference(a, b).expect("the lengths differ");
            assert!(
                report.contains("0 of the first 100 bytes differ"),
                "{report}"
            );
            assert!(
                report.contains(&format!(
                    "the first is {} bytes and the second {}",
                    a.len(),
                    b.len()
                )),
                "{report}"
            );
        }
    }

    #[test]
    fn an_empty_image_is_never_the_same_as_anything() {
        for (a, b) in [(&[][..], &[][..]), (&[][..], &[1][..]), (&[1][..], &[][..])] {
            let report = difference(a, b).expect("an empty image");
            assert!(report.contains("an empty file is not an image"), "{report}");
        }
    }

    #[test]
    fn differences_close_together_are_one_place_and_far_apart_are_two() {
        let first = vec![0u8; 64];
        let mut second = first.clone();
        // Two bytes of one field, and a third just inside the gap.
        second[10] = 1;
        second[11] = 1;
        second[11 + RUN_GAP] = 1;
        // One past the gap from there: a place of its own.
        second[11 + RUN_GAP + RUN_GAP + 1] = 1;
        assert_eq!(
            differing_runs(&first, &second),
            vec![10..11 + RUN_GAP + 1, 20..21]
        );
        let report = difference(&first, &second).expect("planted");
        assert!(
            report.contains("4 of the first 64 bytes differ, in 2 place(s)"),
            "{report}"
        );
    }

    #[test]
    fn a_long_report_is_cut_short_and_says_so() {
        let first = vec![0u8; 4096];
        let mut second = first.clone();
        // More places than a report lists, and one longer than it shows.
        for place in 0..REPORTED_RUNS + 3 {
            second[100 * place + 50] = 0xFF;
        }
        for byte in &mut second[2000..2000 + REPORTED_BYTES + 5] {
            *byte = 0xEE;
        }
        let report = difference(&first, &second).expect("planted");
        assert!(report.contains("and 4 more place(s)"), "{report}");
        assert_eq!(report.matches("byte(s): ").count(), REPORTED_RUNS);
        let mut second = first.clone();
        for byte in &mut second[2000..2000 + REPORTED_BYTES + 5] {
            *byte = 0xEE;
        }
        let report = difference(&first, &second).expect("planted");
        assert!(report.contains("21 byte(s): "), "{report}");
        assert_eq!(report.matches(" ...").count(), 2, "{report}");
        assert_eq!(report.matches("ee").count(), REPORTED_BYTES, "{report}");
    }

    #[test]
    fn a_pe_time_stamp_that_differs_is_named() {
        // What the loader's two builds looked like before its link arguments: a second apart.
        let first = pe_image(0x6AF3_1402, &[9; 64]);
        let second = pe_image(0x6AF3_1408, &[9; 64]);
        assert_eq!(pe_time_stamp(&first), Some(0x80..0x84));
        let report = difference(&first, &second).expect("the stamps differ");
        assert!(report.contains("0x000080, 1 byte(s): 02 | 08"), "{report}");
        assert!(
            report.contains("bytes 0x80 to 0x83 are the PE header's time stamp"),
            "{report}"
        );
        assert!(report.contains("did not reach the linker"), "{report}");
    }

    #[test]
    fn a_difference_elsewhere_in_a_pe_image_is_not_called_its_time_stamp() {
        let first = pe_image(0, &[9; 64]);
        let mut second = first.clone();
        // The byte before the stamp, the byte after it, and one far away.
        for at in [0x7F, 0x84, 0xA0] {
            second[at] ^= 0x01;
            let report = difference(&first, &second).expect("planted");
            assert!(!report.contains("time stamp"), "{at:#x}: {report}");
            second[at] ^= 0x01;
        }
    }

    #[test]
    fn only_a_pe_image_has_a_pe_time_stamp() {
        let image = pe_image(1, &[0; 16]);
        assert_eq!(pe_time_stamp(&image), Some(0x80..0x84));
        // An ELF file, an empty file, a stub with no signature where it points, a pointer
        // past the end, and a header cut off inside the stamp.
        assert_eq!(pe_time_stamp(b"\x7fELF\x02\x01\x01\x00"), None);
        assert_eq!(pe_time_stamp(&[]), None);
        let mut wrong = image.clone();
        wrong[0x78] = b'N';
        assert_eq!(pe_time_stamp(&wrong), None);
        let mut far = image.clone();
        far[0x3C..0x40].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(pe_time_stamp(&far), None);
        assert_eq!(pe_time_stamp(&image[..0x82]), None);
        assert_eq!(pe_time_stamp(&image[..0x84]), Some(0x80..0x84));
    }

    #[test]
    fn the_text_at_an_offset_stops_at_the_first_byte_that_is_not_text() {
        let mut image = vec![0u8; 64];
        image[10..30].copy_from_slice(b"/Users/x/a file.rs\0Z");
        assert_eq!(text_at(&image, 10), "/Users/x/a file.rs");
        assert_eq!(text_at(&image, 0), "");
        assert_eq!(text_at(&image, 64), "");
        assert_eq!(text_at(&image, 1000), "");
        let long = vec![b'a'; 3 * REPORTED_TEXT];
        assert_eq!(text_at(&long, 5).len(), REPORTED_TEXT);
    }

    /// An image for each special build, with its text between other bytes: each is found and named by its own words. The
    /// build that is left out isn't found, and hides none of the others.
    #[test]
    fn each_special_build_is_known_by_its_text() {
        let image = |texts: &[&[u8]]| [b"\x7FELF", texts.concat().as_slice(), b"\0"].concat();
        assert!(special_build_in(&image(&[b"an ordinary image"]), None).is_none());
        for build in &SPECIAL_BUILDS {
            let text = str::from_utf8(build.text).expect("a text");
            let found = special_build_in(&image(&[build.text]), None).expect(text);
            let words = format!("holds the text \"{text}\": {}", build.whose);
            assert_eq!(found.to_string(), words);
            assert_eq!(found.item, build.item, "{text}");
            assert!(special_build_in(&image(&[build.text]), Some(build.text)).is_none());
            for other in SPECIAL_BUILDS.iter().filter(|one| one.text != build.text) {
                let both = image(&[build.text, b" ", other.text]);
                let found = special_build_in(&both, Some(build.text)).expect(text);
                assert_eq!(found.text, other.text, "beside {text}");
            }
        }
    }

    /// What the loader's and the kernel's Cargo features are for. A feature gives an image other code, as a flag does, and no
    /// flag's test sees it. So whoever adds one finds out here that it needs a text of its own, which `package` refuses, or a
    /// reason why it needs none (TASKS item 479).
    ///
    /// `developer-mode` has [`DEVELOPER_LOADER`]. `test-trust-store` needs none: every package has it as long as the test
    /// keys sign its kernel, and the loader says so in a line.
    #[test]
    fn each_feature_of_the_loader_and_the_kernel_is_known_here() {
        for (manifest, known) in [
            (
                "boot/uefi/Cargo.toml",
                &["test-trust-store", "developer-mode"][..],
            ),
            ("framekernel/Cargo.toml", &[]),
            ("framekernel/frame/Cargo.toml", &[]),
        ] {
            let text = fs::read_to_string(crate::repo_root().join(manifest)).expect(manifest);
            assert!(text.contains("\n[package]\n") || text.starts_with("[package]\n"));
            let features: Vec<&str> = text
                .lines()
                .skip_while(|line| *line != "[features]")
                .skip(1)
                .take_while(|line| !line.starts_with('['))
                .filter(|line| !line.starts_with('#'))
                .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
                .collect();
            assert_eq!(features, known, "{manifest}");
        }
    }

    /// The typing program's twin is refused in what a tester gets, by the text that its own source has. The gate on the
    /// images doesn't look for it: no image has a program from a boot medium in it.
    #[test]
    fn the_typing_programs_twin_is_known_by_its_text() {
        let its = [b"\0", TYPING_TWIN.text, b"\0"].concat();
        let found = not_for_testers_in(&its, &[crate::alpha::MARKER]).expect("its text");
        assert_eq!(found.text, TYPING_TWIN.text);
        let own: [&[u8]; 2] = [crate::alpha::MARKER, TYPING_TWIN.text];
        assert!(not_for_testers_in(&its, &own).is_none());
        assert!(special_build_in(&its, None).is_none());
        let source = "desktop/typing-program/src/strip.rs";
        let source = fs::read_to_string(crate::repo_root().join(source)).expect(source);
        let line = format!(
            "const MARK: &[u8] = b\"{}\";",
            String::from_utf8_lossy(TYPING_TWIN.text)
        );
        assert_eq!(source.matches(&line).count(), 1, "{line}");
    }

    /// The loader in developer mode is refused in what a tester gets, beside every special build. In the gate it has to hold
    /// its text, and no other image may. The gate builds it once, or it would show nothing of that.
    #[test]
    fn the_loader_that_starts_unsigned_kernels_is_known_by_its_text() {
        let its = [b"MZ ", DEVELOPER_LOADER.text, b"\0"].concat();
        assert!(special_build_in(&its, None).is_none());
        let found = not_for_testers_in(&its, &[]).expect("its text");
        assert_eq!(found.item, 479);
        assert!(not_for_testers_in(b"MZ a loader", &[]).is_none());
        for build in &SPECIAL_BUILDS {
            let found = not_for_testers_in(build.text, &[]).expect("a special build's text");
            assert_eq!(found.text, build.text);
            assert!(not_for_testers_in(build.text, &[build.text]).is_none());
        }
        let mut its_own = 0;
        for &image in IMAGES {
            let own = image == Image::Loader(Some(Loader::Developer));
            its_own += usize::from(own);
            let with = check_developer_text(image, &built("an image", &its, false));
            let without = check_developer_text(image, &built("an image", b"MZ a loader", false));
            assert_eq!((with.is_ok(), without.is_ok()), (own, !own), "{image:?}");
        }
        assert_eq!(its_own, 1, "the gate builds that loader once");
    }

    #[test]
    fn the_gate_builds_every_loader_the_boots_use_the_programs_and_the_kernel() {
        for image in [
            Image::Loader(None),
            Image::Loader(Some(Loader::Verifying)),
            Image::Loader(Some(Loader::Developer)),
            Image::Programs,
            Image::Kernel,
        ] {
            assert!(IMAGES.contains(&image), "{image:?}");
        }
        // The programs are built and read before the kernel that carries them, and no image
        // is listed twice.
        let at = |image: Image| IMAGES.iter().position(|listed| *listed == image);
        assert!(at(Image::Programs) < at(Image::Kernel));
        for (i, image) in IMAGES.iter().enumerate() {
            assert!(!IMAGES[i + 1..].contains(image), "{image:?}");
        }
    }

    #[test]
    fn the_kernel_is_two_files_and_the_segments_are_looked_for_in_the_elf() {
        let files = kernel_files(b"elf".to_vec(), b"image".to_vec());
        let names: Vec<&str> = files.iter().map(|file| file.file_name.as_str()).collect();
        assert_eq!(names, ["kernel", "kernel-image"]);
        // The ELF's `.comment` is read; the converted image is not an ELF.
        let elfs: Vec<&str> = files
            .iter()
            .filter(|file| file.elf)
            .map(|file| file.file_name.as_str())
            .collect();
        assert_eq!(elfs, ["kernel"]);
        assert_eq!(files[0].bytes, b"elf");
        assert_eq!(files[1].bytes, b"image");
        assert!(files[1].name.starts_with("the kernel image that boots"));
        assert!(files.iter().all(|f| f.in_kernel == InKernel::NotAsked));
        // The converted image has the name the boots' own image has.
        assert_eq!(KERNEL_IMAGE, "KERNEL.VNBF");
    }

    /// Two directories of kept files under a scratch directory of their own: `ours` and
    /// `theirs`, each with both builds holding `files`.
    fn kept_pair(case: &str, files: &[(&str, &[u8])]) -> (PathBuf, PathBuf) {
        let work = target_dir()
            .join("xtask")
            .join("reproducible-compare-tests")
            .join(case);
        let _ = fs::remove_dir_all(&work);
        let (ours, theirs) = (work.join("ours"), work.join("theirs"));
        for side in [&ours, &theirs] {
            for build in BUILDS {
                let dir = side.join(build);
                fs::create_dir_all(&dir).expect("a scratch directory");
                for (name, bytes) in files {
                    fs::write(dir.join(name), bytes).expect("a scratch file");
                }
            }
        }
        (ours, theirs)
    }

    const KERNEL: &[u8] = b"the kernel's bytes, sixteen and more";

    #[test]
    fn two_directories_that_agree_compare_the_same_file_by_file() {
        let (ours, theirs) = kept_pair("agree", &[("kernel", KERNEL), ("loader", b"MZ loader")]);
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert!(found.problems.is_empty(), "{:?}", found.problems);
        assert_eq!(found.same.len(), 4);
        assert!(found.same[0].starts_with("first/kernel: 36 bytes, the same (SHA-256 "));
        assert!(found.same[3].starts_with("second/loader: 9 bytes, the same"));
    }

    #[test]
    fn a_difference_is_named_with_its_first_offset() {
        let (ours, theirs) = kept_pair("differ", &[("kernel", KERNEL), ("loader", b"MZ loader")]);
        // One byte of their second build's kernel, and their first build's loader cut short
        // and, apart, made longer than ours.
        let mut planted = KERNEL.to_vec();
        planted[5] ^= 0x01;
        planted[20] ^= 0x01;
        fs::write(theirs.join("second/kernel"), &planted).expect("planted");
        fs::write(theirs.join("first/loader"), b"MZ lo").expect("planted");
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert_eq!(found.same.len(), 2);
        assert_eq!(found.problems.len(), 2, "{:?}", found.problems);
        assert!(
            found.problems[0].starts_with(
                "first/loader differs: first at offset 0x5 (here 0x61, there its end); 9 bytes here and 5 there"
            ),
            "{}",
            found.problems[0]
        );
        assert!(
            found.problems[1].starts_with(
                "second/kernel differs: first at offset 0x5 (here 0x65, there 0x64); 36 bytes here and 36 there; 2 place(s) differ"
            ),
            "{}",
            found.problems[1]
        );
        // Ours a prefix of theirs: it differs where ours ends, and no more of theirs is read
        // than ours is long, and one byte.
        let mut longer = b"MZ loader".to_vec();
        longer.extend(std::iter::repeat_n(0x55, 1 << 20));
        fs::write(theirs.join("first/loader"), &longer).expect("planted");
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert!(
            found.problems[0].starts_with(
                "first/loader differs: first at offset 0x9 (here its end, there 0x55); 9 bytes here and 1048585 there"
            ),
            "{}",
            found.problems[0]
        );
        let (read, length) = read_at_most(&theirs.join("first/loader"), 10).expect("readable");
        assert_eq!((read.len(), length), (10, 1_048_585));
    }

    #[test]
    fn a_file_on_one_side_only_is_a_failure_and_never_a_skip() {
        let (ours, theirs) = kept_pair("names", &[("kernel", KERNEL), ("loader", b"MZ loader")]);
        fs::remove_file(theirs.join("first/kernel")).expect("removed");
        fs::write(theirs.join("second/kernel-image"), b"extra").expect("planted");
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert_eq!(found.same.len(), 3);
        assert_eq!(found.problems.len(), 2, "{:?}", found.problems);
        assert!(found.problems[0].starts_with("first/kernel is missing from "));
        assert!(
            found.problems[1].starts_with("second/kernel-image is in ")
                && found.problems[1].ends_with("is not one of this checkout's files"),
            "{}",
            found.problems[1]
        );
        // A whole build's directory gone from theirs.
        fs::remove_dir_all(theirs.join("second")).expect("removed");
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert!(
            found
                .problems
                .iter()
                .any(|p| p.ends_with("is not a directory: the second build's files are missing")),
            "{:?}",
            found.problems
        );
        // Nothing of ours to compare with is an error that says what to run.
        fs::remove_dir_all(ours.join("first")).expect("removed");
        let error = compare_kept(&ours, &theirs).expect_err("nothing of ours");
        assert!(
            error.contains("run `cargo xtask reproducible-gate` first"),
            "{error}"
        );
    }

    #[test]
    fn nothing_on_either_side_is_not_agreement() {
        let (ours, theirs) = kept_pair("empty", &[]);
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert!(found.same.is_empty());
        assert_eq!(found.problems.len(), 1);
        assert!(found.problems[0].ends_with("holds a file: nothing was compared"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_or_a_directory_in_the_other_side_is_refused_and_not_followed() {
        let (ours, theirs) = kept_pair("untrusted", &[("kernel", KERNEL)]);
        // Their kernel is a link to a file outside their directory that holds our kernel's
        // very bytes: followed, it would compare the same.
        let outside = theirs
            .parent()
            .expect("the case's directory")
            .join("outside");
        fs::write(&outside, KERNEL).expect("planted");
        fs::remove_file(theirs.join("first/kernel")).expect("removed");
        std::os::unix::fs::symlink(&outside, theirs.join("first/kernel")).expect("a link");
        // And a directory where a file's name could be, with a file of ours inside it.
        fs::create_dir(theirs.join("second/more")).expect("a directory");
        fs::write(theirs.join("second/more/kernel"), KERNEL).expect("planted");
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert_eq!(found.same.len(), 1, "{:?}", found.same);
        assert!(found.same[0].starts_with("second/kernel: "));
        assert!(
            found
                .problems
                .iter()
                .any(|p| p.ends_with("first/kernel is a symbolic link, which is not followed")),
            "{:?}",
            found.problems
        );
        assert!(
            found
                .problems
                .iter()
                .any(|p| p.starts_with("first/kernel is missing from ")),
            "{:?}",
            found.problems
        );
        assert!(
            found
                .problems
                .iter()
                .any(|p| p.ends_with("second/more is a directory, which is not entered")),
            "{:?}",
            found.problems
        );
        // A link is not read even when asked for by name.
        let error = read_at_most(&theirs.join("first/kernel"), 64).expect_err("a link");
        assert!(error.ends_with("is not a plain file"), "{error}");
        // A link in place of a build's whole directory is not entered either.
        fs::remove_dir_all(theirs.join("second")).expect("removed");
        std::os::unix::fs::symlink(ours.join("second"), theirs.join("second")).expect("a link");
        let found = compare_kept(&ours, &theirs).expect("readable");
        assert!(
            found
                .problems
                .iter()
                .any(|p| p.ends_with("is not a directory: the second build's files are missing")),
            "{:?}",
            found.problems
        );
    }

    /// A file a build wrote, for the checks that take one.
    fn built(name: &str, bytes: &[u8], in_kernel: bool) -> Built {
        Built {
            name: name.to_string(),
            file_name: name.replace(' ', "-"),
            bytes: bytes.to_vec(),
            in_kernel: if in_kernel {
                InKernel::Held
            } else {
                InKernel::NotAsked
            },
            elf: false,
        }
    }

    #[test]
    fn a_segment_is_looked_for_in_the_kernel_or_refused_there() {
        let file = |kind, file: &str| CarriedFile {
            program: "p",
            kind,
            file: file.to_string(),
            path: PathBuf::from("/nowhere"),
        };
        let segment = file(CarriedKind::Segment, "p.0.bin");
        let refused = InKernel::Refused { code: true };
        let built = program_file(&segment, InKernel::Held, vec![7]);
        assert_eq!(built.name, "the carried program `p` in `p.0.bin`");
        assert_eq!(built.file_name, "carried-p-p.0.bin");
        assert_eq!(built.bytes, [7]);
        assert_eq!((built.in_kernel, built.elf), (InKernel::Held, false));
        // The one of the program on the boot medium.
        let built = program_file(&segment, refused, vec![7]);
        assert_eq!(built.name, "the program `p` in `p.0.bin`");
        assert_eq!(built.file_name, "program-p-p.0.bin");
        assert_eq!((built.in_kernel, built.elf), (refused, false));
        for asked in [InKernel::Held, refused] {
            for (kind, elf) in [
                (CarriedKind::Linked, true),
                (CarriedKind::Description, false),
                (CarriedKind::Image, false),
            ] {
                let built = program_file(&file(kind, "p"), asked, Vec::new());
                assert_eq!(built.in_kernel, InKernel::NotAsked, "{kind:?}");
                assert_eq!(built.elf, elf, "{kind:?}");
            }
        }
    }

    #[test]
    fn a_segment_the_kernel_does_not_hold_is_found() {
        let mut kernel = vec![0x90u8; 4096];
        kernel[100..108].copy_from_slice(b"SEGMENT0");
        kernel[4088..4096].copy_from_slice(b"SEGMENT1");
        let held = [
            built("segment 0", b"SEGMENT0", true),
            built("segment 1, at the image's end", b"SEGMENT1", true),
            built("an empty segment", b"", true),
        ];
        let all: Vec<&Built> = held.iter().collect();
        assert!(segment_not_in(&kernel, &all).is_none());
        // One byte of a segment changed in the kernel: it no longer holds that segment.
        kernel[104] ^= 0x01;
        let missing = segment_not_in(&kernel, &all).expect("a planted difference");
        assert_eq!(missing.name, "segment 0");
        kernel[104] ^= 0x01;
        // A segment longer than the kernel, and one the kernel holds only the start of.
        let longer = built("longer than the image", &vec![0x90u8; 5000], true);
        assert_eq!(
            segment_not_in(&kernel, &[&longer]).map(|s| s.name.as_str()),
            Some("longer than the image")
        );
        let cut = built("cut short", b"SEGMENT1 and more", true);
        assert_eq!(
            segment_not_in(&kernel, &[&held[1], &cut]).map(|s| s.name.as_str()),
            Some("cut short")
        );
        assert!(segment_not_in(&[], &[&held[2]]).is_none());
        assert!(segment_not_in(&[], &[&held[0]]).is_some());
    }

    /// A segment of the program on the boot medium, `code` or not.
    fn refused(name: &str, bytes: &[u8], code: bool) -> Built {
        Built {
            in_kernel: InKernel::Refused { code },
            ..built(name, bytes, false)
        }
    }

    /// Bytes that no kernel of the tests has: a page, and one byte more for each step of `more`.
    fn a_page(first: u8, more: usize) -> Vec<u8> {
        let byte = |i: usize| (i % 251) as u8 ^ first;
        (0..4096 + more).map(byte).collect()
    }

    /// A kernel with a segment of the medium's program that tells is refused, wherever it lies in it. A short
    /// one and one of zeros are left out, though this kernel has them, and the words say so.
    #[test]
    fn a_kernel_with_a_segment_of_the_mediums_program_is_refused() {
        let (code, data) = (a_page(1, 8), a_page(2, 0));
        let segments = [
            refused("the data", &data, false),
            refused("the code", &code, true),
            refused("a few bytes", b"few", false),
            refused("zeros", &[0; 4096], false),
            refused("no byte", b"", false),
        ];
        let all: Vec<&Built> = segments.iter().collect();
        let mut kernel = vec![0u8; 4 * 4096];
        kernel[4000..4003].copy_from_slice(b"few");
        assert!(segment_not_in(&kernel, &all[2..]).is_none());
        let said = none_in("the kernel", &kernel, &all).expect("a kernel without it");
        assert_eq!(
            said,
            "the kernel holds none of the data (4096 bytes), the code (4104 bytes, its code); not looked for, since less than 1024 bytes or zeros alone can stand in any kernel by chance: a few bytes (3 bytes), zeros (4096 bytes), no byte (0 bytes)"
        );
        // With nothing left out, no word of that.
        let said = none_in("the kernel", &kernel, &all[..2]).expect("a kernel without it");
        assert!(said.ends_with("(4104 bytes, its code)"), "{said}");
        for (name, bytes) in [("the data", &data), ("the code", &code)] {
            for at in [0, 4095, 4 * 4096 - bytes.len()] {
                let mut kernel = kernel.clone();
                kernel[at..at + bytes.len()].copy_from_slice(bytes);
                let error = none_in("the kernel", &kernel, &all).expect_err("it carries one");
                assert!(
                    error.starts_with(&format!("the kernel holds {name}: ")),
                    "{error}"
                );
                // Another byte in it: that is not the segment.
                kernel[at + 9] ^= 1;
                assert!(none_in("the kernel", &kernel, &all).is_ok(), "{name}");
            }
        }
    }

    /// The code has to be asked for. Without it, or with some of it left out, the gate shows nothing and says so.
    #[test]
    fn the_code_of_the_mediums_program_has_to_be_looked_for() {
        let kernel = [0x90u8; 4096];
        let code = refused("the code", &a_page(1, 0), true);
        let data = refused("the data", &a_page(2, 0), false);
        // As long as it has to be, and one byte shorter. The figure stands here a second time, so that another one
        // is noticed.
        assert_eq!(TELLING, 1024);
        let enough = refused("just enough code", &a_page(1, 0)[..TELLING], true);
        let short = refused("more code", &a_page(3, 0)[..TELLING - 1], true);
        let zeros = refused("code of zeros", &[0; 8192], true);
        let ask = |segments: &[&Built]| none_in("the kernel", &kernel, segments);
        assert!(ask(&[&data, &code]).is_ok());
        assert!(ask(&[&enough]).is_ok());
        let mut carries = kernel;
        carries[4096 - TELLING..].copy_from_slice(&enough.bytes);
        let error = none_in("the kernel", &carries, &[&enough]).expect_err("it carries the code");
        assert!(
            error.starts_with("the kernel holds just enough code: "),
            "{error}"
        );
        for segments in [
            &[][..],
            &[&data],
            &[&short],
            &[&zeros],
            &[&data, &short],
            &[&code, &short],
            &[&code, &zeros],
        ] {
            let error = ask(segments).expect_err("the code was not looked for");
            assert!(error.contains("the gate would show nothing"), "{error}");
        }
    }

    /// The code's files are those that the description says, and no other kind of file is asked for them.
    #[test]
    fn the_descriptions_say_which_files_hold_code() {
        let work = target_dir().join("xtask").join("reproducible-code");
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work).unwrap();
        let segment = |access: &str, file: &str| {
            format!(
                "Segment {{\n rva: 0x1000,\n access: SegmentAccess::{access},\n bytes: include_bytes!(concat!(env!(\"X\"), \"/{file}\")),\n}},\n"
            )
        };
        let text = segment("Read", "p.0.bin") + &segment("ReadExecute", "p.1.bin");
        let file = |kind, name: &str| {
            let path = work.join(name);
            fs::write(&path, &text).unwrap();
            CarriedFile {
                program: "p",
                kind,
                file: name.to_string(),
                path,
            }
        };
        let mut files = vec![
            file(CarriedKind::Linked, "p"),
            file(CarriedKind::Segment, "p.0.bin"),
            file(CarriedKind::Segment, "p.1.bin"),
        ];
        assert_eq!(code_in(&files), Ok(vec![]));
        files.push(file(CarriedKind::Description, "p.rs"));
        assert_eq!(code_in(&files), Ok(vec!["p.1.bin".to_string()]));
        fs::remove_dir_all(&work).unwrap();
    }

    /// The gate compares two files of the program on each medium. Whichever of the four is missing is named, and no other
    /// kind of file takes its place.
    #[test]
    fn the_gate_wants_the_program_of_each_medium() {
        let file = |program, kind| CarriedFile {
            program,
            kind,
            file: "f".into(),
            path: PathBuf::new(),
        };
        let all = || {
            vec![
                file("another", CarriedKind::Linked),
                file("file_program", CarriedKind::Linked),
                file("file_program", CarriedKind::Image),
                file("typing_program", CarriedKind::Linked),
                file("typing_program", CarriedKind::Image),
            ]
        };
        let asked = |files: Vec<CarriedFile>| {
            let files: Vec<_> = files.iter().map(|f| (f, InKernel::NotAsked)).collect();
            has_both_mediums(&files)
        };
        assert_eq!(asked(all()), Ok(()));
        for (at, what) in [
            (1, "what the linker wrote of `file_program`"),
            (2, "the image of `file_program`"),
            (3, "what the linker wrote of `typing_program`"),
            (4, "the image of `typing_program`"),
        ] {
            let said = format!(
                "the reproducible-build gate doesn't have {what}, the program on a boot medium"
            );
            let mut files = all();
            files[at].kind = CarriedKind::Segment;
            assert_eq!(asked(files), Err(said.clone()));
            let mut files = all();
            files.remove(at);
            assert_eq!(asked(files), Err(said));
        }
    }

    #[test]
    fn a_file_that_differs_or_holds_a_host_path_fails_and_says_which() {
        let work = target_dir().join("xtask").join("reproducible-tests");
        let _ = fs::remove_dir_all(&work);
        fs::create_dir_all(&work).expect("a scratch directory");
        let paths = vec![toolchain::HostPath {
            what: "the toolchain's directory",
            path: "/Users/someone/.rustup/toolchains/pinned".into(),
        }];
        let clean = built("the carried program `p` in `p.0.bin`", &[7u8; 64], true);
        assert_eq!(check_pair(&clean, &clean, &work, &paths), Ok(()));
        // The second build differs in one byte. As in the gate, each build's file is kept
        // before the two are compared.
        let mut other = built("the carried program `p` in `p.0.bin`", &[7u8; 64], true);
        other.bytes[9] = 8;
        keep(&work, BUILDS[0], std::slice::from_ref(&clean)).expect("the first is kept");
        keep(&work, BUILDS[1], std::slice::from_ref(&other)).expect("the second is kept");
        let error = check_pair(&clean, &other, &work, &paths).expect_err("a planted difference");
        assert!(
            error.starts_with("the carried program `p` in `p.0.bin` is not reproducible"),
            "{error}"
        );
        assert!(error.contains("0x000009, 1 byte(s): 07 | 08"), "{error}");
        // The report names the two copies, and each holds its own build's bytes.
        for (build, bytes) in [(BUILDS[0], &clean.bytes), (BUILDS[1], &other.bytes)] {
            let copy = work.join(build).join(&clean.file_name);
            assert!(error.contains(&copy.display().to_string()), "{error}");
            assert_eq!(&fs::read(&copy).expect("the copy is there"), bytes);
        }
        // Both builds agree, and hold the toolchain's path.
        let mut bytes = vec![0u8; 256];
        let location = b"/Users/someone/.rustup/toolchains/pinned/lib/rustlib/src/rust/library/core/src/slice/index.rs";
        bytes[40..40 + location.len()].copy_from_slice(location);
        let leaking = built("the carried program `p` in `p.1.bin`", &bytes, true);
        let error = check_pair(&leaking, &leaking, &work, &paths).expect_err("a planted path");
        assert!(
            error.starts_with(
                "the carried program `p` in `p.1.bin` holds a path of the machine that built it"
            ),
            "{error}"
        );
        assert!(error.contains("at offset 0x28"), "{error}");
        assert!(error.contains("core/src/slice/index.rs`"), "{error}");
        // Both builds agree, and hold a special build's text.
        let special = built("the kernel ELF", b"\x7FELF panic boot\0", true);
        assert_eq!(
            check_pair(&special, &special, &work, &paths),
            Err("the kernel ELF holds the text \"panic boot\": the panic boot's code reached an image a normal build makes (TASKS item 239, F2)".into())
        );
        fs::remove_dir_all(&work).expect("the scratch directory goes");
    }

    #[test]
    fn every_file_of_a_build_is_kept_under_its_own_name() {
        let kept = target_dir().join("xtask").join("reproducible-tests-kept");
        let _ = fs::remove_dir_all(&kept);
        // The loader's three builds write one path; their copies are three files.
        let files = [
            Built {
                file_name: "loader".into(),
                ..built("the loader", b"one", false)
            },
            Built {
                file_name: "loader-test-trust-store".into(),
                ..built("the loader with a feature", b"two", false)
            },
        ];
        keep(&kept, BUILDS[0], &files).expect("kept");
        keep(&kept, BUILDS[1], &files[..1]).expect("kept");
        assert_eq!(fs::read(kept.join("first/loader")).expect("there"), b"one");
        assert_eq!(
            fs::read(kept.join("first/loader-test-trust-store")).expect("there"),
            b"two"
        );
        assert_eq!(fs::read(kept.join("second/loader")).expect("there"), b"one");
        assert!(!kept.join("second/loader-test-trust-store").exists());
        // The workflow names the directory by this path.
        assert_eq!(KEPT, "files");
        assert_ne!(BUILDS[0], BUILDS[1]);
        fs::remove_dir_all(&kept).expect("the scratch directory goes");
    }

    #[test]
    fn the_two_directories_differ_in_name_and_in_length() {
        assert_ne!(DIRECTORIES[0], DIRECTORIES[1]);
        assert_ne!(DIRECTORIES[0].len(), DIRECTORIES[1].len());
        // A PE time stamp counts whole seconds.
        assert!(APART >= Duration::from_secs(2));
    }
}
