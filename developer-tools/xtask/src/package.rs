//! `cargo xtask package`: the package a tester downloads (TASKS item 253), built from the commit
//! that is checked out.
//!
//! The library `alpha_package` says what is in it. This file builds the loader and the alpha's
//! kernel, signs the kernel, reads the files and writes the ZIP below `target/package`. It uploads
//! nothing and gives the file to nobody: publishing is the owner's word alone.
//! `cargo xtask package-test` starts the package as a tester would (`package_test`).
//!
//! **The same bytes on Linux and macOS.** The loader and the kernel are (`reproducible`). The kernel's
//! signature normally is not, because ML-DSA signs with fresh randomness. Here it signs with fixed
//! bytes, for the test keys only (`HostKey::from_test_seed_with_fixed_bytes`). That weakens nothing:
//! the key is the test key, whose private half anyone can derive (`TEST_KEY_TRUSTED`), and the signing
//! step refuses the fixed bytes for any key but the two test keys. Windows' own build differs, for the
//! two reasons in TASKS item 294.

use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};

use alpha_package::contents::{self, Label, Parts, RUN_FOLDER};
use alpha_package::download::{self, Published};
use alpha_package::launcher::{Program, Stops, Texts};
use alpha_package::manifest::{self, Identity};
use alpha_package::notices::{NOTICES, Notice};
use alpha_package::zip::Entry;
use framekernel::alpha_page::{self, Became, Memory};
use framekernel::bootproof::{EXPECTED_EMPTY, EXPECTED_EMPTY_IN_THE_ALPHA, ExpectedEmpty};
use framekernel::report;
use intuence_version::Stage;

use crate::reproducible::{SpecialBuild, TYPING_TWIN, not_for_testers_in};
use crate::ring3::Medium;
use crate::settings::Settings;
use crate::{
    BOOT_VERDICT, EXCEPTION_NAMED, LATE_TIMER, LOADER_PREFIX, Loader, Result, STOP_BASELINE,
    STOP_EXCEPTION, STOP_LOADER_BASELINE, STOP_LOADER_PANIC, STOP_PANIC, STOP_REFUSED,
    STOP_REJECTED, STOP_UNUSABLE, TEST_KEY_TRUSTED, TIMER_WRONG, alpha, bench, disk, documents,
    first_program, lay_out_boot_partition, read_file, repo_root, sign_kernel, system, target_dir,
    test_keys, toolchain, write_atomically,
};

/// The name of the system in the package's file name and manifest.
const PRODUCT: &str = intuence_version::PUBLIC_NAME;

/// The files QEMU's network serves, by the names they have in the package's network folder and in the repository's
/// `framekernel/assets`: the one file the kernel asks for, and not the folder, so nothing uncommitted comes along. The
/// package and its names' test take them from here (TASKS item 389).
const NETWORK_FILES: [&str; 1] = ["initramfs.tar"];

/// This project's licences, by the names they have in the repository and in the package. The package and its names'
/// test take them from here (TASKS item 389).
const LICENCES: [&str; 2] = ["LICENSE-MIT", "LICENSE-APACHE"];

/// The kernel's file in the package, by its name from the package's folder.
const KERNEL_FILE: &str = "boot/EFI/INTUENCE/KERNEL.VNBF";

/// The files that the search for special builds has to see a text in, each with one that it holds in every package: the
/// kernel the alpha's, and the loader the line that it begins with (TASKS item 479).
const SEEN_IN: [(&str, &[u8]); 2] = [
    (KERNEL_FILE, alpha::MARKER),
    ("boot/EFI/BOOT/BOOTX64.EFI", alpha::LOADER_BANNER.as_bytes()),
];

/// The program's file in the package, by its name from the package's folder.
const PROGRAM_FILE: &str = "boot/EFI/INTUENCE/FIRST.PROGRAM";

/// What the program of the package for our own typing tests holds, and no file of another package may (TASKS item 444).
const TWIN_IN: (&str, &[u8]) = (PROGRAM_FILE, TYPING_TWIN.text);

/// The two packages that can be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    /// The one that testers get. A development build's is this one too.
    Testers,
    /// The one around the typing program's twin, for our own typing tests. Nobody else gets it (TASKS item 444).
    TypingTests,
}

impl Which {
    /// The boot medium in it.
    const fn medium(self) -> Medium {
        match self {
            Self::Testers => Medium::Package,
            Self::TypingTests => Medium::Twin,
        }
    }
}

/// `cargo xtask package`: [`build`].
pub(crate) fn run() -> Result {
    build().map(|_| ())
}

/// `cargo xtask package --typing-twin`: the package for our own typing tests.
pub(crate) fn run_typing_tests() -> Result {
    build_which(Which::TypingTests).map(|_| ())
}

/// What the package of a build that is `stage` says of its publication: that it is not for publication, but for an
/// alpha's, which says nothing. The one for our own typing tests says that, whatever the build is. This is decided here
/// alone (TASKS item 403).
fn label(which: Which, stage: Stage) -> Label {
    match (which, stage) {
        (Which::TypingTests, _) => Label::TypingTests,
        (Which::Testers, Stage::Alpha(_)) => Label::Unmarked,
        (Which::Testers, Stage::NotAnAlpha | Stage::Release) => Label::NotForPublication,
    }
}

/// What the first line of the package's list says, for a build that is `stage`, of the version `version`.
fn release_of(which: Which, stage: Stage, version: &str) -> String {
    format!(
        "{PRODUCT} {version}, build {}, {}",
        intuence_version::BUILD,
        label(which, stage).listed()
    )
}

/// The package's two names (TASKS item 393).
#[derive(Debug)]
struct Names {
    /// The ZIP file's, without the ending: it has the version.
    zip: String,
    /// The folder's in it: it has the word for what the build is, and never the version, which can be longer. Every
    /// file's name in the ZIP stands under it, and the ZIP takes none over its limit (`zip::check_name`).
    folder: String,
}

impl Names {
    /// The names of the package of `commit`, whose version is `version` and whose build is `stage`.
    fn of(which: Which, stage: Stage, version: &str, commit: &str) -> Result<Self> {
        let word = stage.folder().ok_or_else(|| {
            format!(
                "package: version {version} has no pre-release text, so it is a release, and the folder in a release's \
                 package has no name yet: the owner decides it first (TASKS item 393)"
            )
        })?;
        let label = label(which, stage);
        Ok(Self {
            zip: contents::name(PRODUCT, version, commit, label),
            folder: contents::folder(PRODUCT, &word.to_string(), commit, label),
        })
    }
}

/// A package that was built.
pub(crate) struct Package {
    /// The ZIP file. Its name is in this path alone, and is not the folder's.
    pub(crate) path: PathBuf,
    /// Its SHA-256.
    zip: String,
    /// The folder in it, which the lines for the package's page open, and never the ZIP file's name.
    pub(crate) name: String,
    /// Its files, named from that folder.
    pub(crate) files: Vec<Entry>,
}

impl Package {
    /// The package as it would be published at `address`.
    pub(crate) fn published(&self, address: String) -> Result<Published> {
        let list = self.files.iter().find(|file| file.name == manifest::NAME);
        Ok(Published {
            address,
            name: self.name.clone(),
            zip: self.zip.clone(),
            manifest: manifest::sha256(&list.ok_or("package: it has no list")?.bytes),
        })
    }

    /// Whether `folder` holds this package's files, as they were put in and nothing else, but for what is in
    /// the folder [`RUN_FOLDER`] and for `records`.
    pub(crate) fn is_in(&self, folder: &Path, records: &[&str]) -> Result {
        let mut found = files_below(folder)?;
        found.retain(|file| {
            !file.name.starts_with(&format!("{RUN_FOLDER}/"))
                && !records.contains(&file.name.as_str())
        });
        let mut names: Vec<&str> = self.files.iter().map(|file| file.name.as_str()).collect();
        names.sort_unstable();
        let shown: Vec<&str> = found.iter().map(|file| file.name.as_str()).collect();
        if shown != names {
            return Err(format!(
                "package-test: the folder has {shown:?}, and the package {names:?}"
            ));
        }
        for file in &self.files {
            let path = folder.join(&file.name);
            if read_file(&path)? != file.bytes {
                return Err(format!("package-test: {} has changed", file.name));
            }
            if system::executable(&path)?.is_some_and(|may| may != file.executable) {
                return Err(format!(
                    "package-test: {} {} be executable",
                    file.name,
                    if file.executable { "must" } else { "must not" }
                ));
            }
        }
        Ok(())
    }
}

/// What the package's start files say of this build.
pub(crate) fn texts() -> Texts {
    texts_of(
        Which::Testers,
        intuence_version::STAGE,
        intuence_version::VERSION,
    )
}

/// What the package's start files say of a build that is `stage`, of the version `version`: which alpha it is, or that
/// it is none, with the version behind it. Only an alpha's calls itself a development snapshot in a start's first row,
/// as only an alpha's page does (TASKS item 403).
fn texts_of(which: Which, stage: Stage, version: &str) -> Texts {
    Texts {
        name: PRODUCT.into(),
        version: match stage.title() {
            Some(words) => format!("{words} ({version})"),
            None => version.into(),
        },
        snapshot: match stage {
            Stage::Alpha(_) => ", a development snapshot".into(),
            Stage::NotAnAlpha | Stage::Release => String::new(),
        },
        label: label(which, stage),
        // The ones the first page has, so that the two cannot differ.
        limits: framekernel::alpha_page::limits()
            .map(String::from)
            .collect(),
        result: framekernel::alpha_page::RECORDED.into(),
        passed: format!(
            "all {} checks passed.",
            framekernel::bootproof::Proof::ALL.len()
        ),
        expected: framekernel::alpha_page::EXPECTED.into(),
        parts: framekernel::alpha_page::RECORDED_PARTS.into(),
        verdict: BOOT_VERDICT.into(),
        // The package's kernel goes on after its checks, so its last line about them is not our other kernels'.
        last_line: report::CHECKS_ENDED_LINE.into(),
        late: LATE_TIMER.into(),
        picture: PICTURE.into(),
        taken_back: alpha_page::Picture::TakenBack.to_string(),
        timer_wrong: TIMER_WRONG.into(),
        too_little: framekernel::bootproof::TOO_LITTLE_MEMORY.into(),
        too_little_at_most: framekernel::bootproof::TOO_LITTLE_AT_MOST.into(),
        too_little_free: framekernel::bootproof::TOO_LITTLE_FREE.into(),
        unmeasured: framekernel::alpha_page::RECORDED_UNMEASURED.into(),
        unmeasured_text: framekernel::alpha_page::UNMEASURED_TEXT
            .lines()
            .map(String::from)
            .collect(),
        empty: framekernel::alpha_page::RECORDED_EMPTY.into(),
        unchecked: framekernel::alpha_page::RECORDED_UNCHECKED.into(),
        // As the record has it after that: the check's name, and its reason behind it.
        keys_came: format!(
            "{} ({})",
            framekernel::bootproof::Proof::Keyboard.name(),
            framekernel::alpha_page::why_unchecked(framekernel::bootproof::Proof::Keyboard)
                .unwrap_or_default()
        ),
        again: framekernel::alpha_page::AGAIN.into(),
        report: framekernel::alpha_page::REPORT.into(),
        again_text: framekernel::alpha_page::AGAIN_TEXT
            .lines()
            .map(String::from)
            .collect(),
        program: Program {
            begins: alpha_page::TYPING_PROGRAM,
            started: Became::STARTED,
            did_not_start: Became::DID_NOT_START,
            by_a_fault: Became::BY_A_FAULT,
            not_accounted_for: Memory::NOT_ACCOUNTED_FOR,
            not_in_time: Memory::NOT_IN_TIME,
        },
        lost: &LOST,
        stops: STOPS,
    }
}

/// How the kernel's line begins that says what became of the package's test picture. What follows is the kernel's own word
/// for it, [`alpha_page::Picture`]'s (TASKS item 425).
const PICTURE: &str = "intuence-kernel: alpha: the picture: ";

/// The one text with the alpha's mark ([`alpha::MARKER`]) that the start file `name` has, with what stands around it there,
/// and how often it has it (TASKS item 425). Both start files look for the kernel's line on a picture that somebody ended.
/// `start.sh` asks for its beginning, and then for the word behind that. `start.cmd` looks for the whole line, and then
/// asks whether the one that it found is that and no longer. No other file has such a text.
fn marked_in(name: &str) -> Option<(String, usize)> {
    match name {
        "start.sh" => Some((format!("each_before '{PICTURE}'"), 1)),
        "start.cmd" => {
            let line = format!("{PICTURE}{}", alpha_page::Picture::TakenBack);
            Some((format!("\"{line}\""), 2))
        }
        _ => None,
    }
}

/// The console's two notices that lines of the record were lost, without their LF: the start files look for a line that
/// begins so (TASKS item 444).
const LOST: [&str; 2] = [
    report::LINES_LOST.trim_ascii_end(),
    report::LOADER_UART_STOPPED.trim_ascii_end(),
];

/// The kernel's line after which it stops, as it cannot keep itself from user pages, up to the colon before what
/// failed (TASKS item 374). It is here and not beside the other stop lines, since no boot scenario compares with it.
pub(crate) const STOP_ISOLATION: &str =
    "intuence-kernel: supervisor protection from user pages is not in force";
/// How the kernel's line ends, before that one, that names [`ISOLATION_FEATURES`], each `true` or `false`.
pub(crate) const ISOLATION_INCOMPLETE: &str = ": supervisor isolation from user pages incomplete";
/// The processor's features that the line names, in its order.
pub(crate) const ISOLATION_FEATURES: [&str; 2] = ["SMEP", "SMAP"];
/// The kernel's line where its loader did not apply its relocations, up to the colon before what is wrong (TASKS item
/// 378). The kernel writes it whole and halts, before it can draw. Every boot fails on it, as on every stop line
/// (`every_boot_fails_on_each_stop_line`).
pub(crate) const STOP_INVALID_IMAGE: &str = "intuence-kernel: invalid image";
/// The kernel's line, whole, where it did not start on its boot flow: a halt on an error in its own code with no place
/// to name (TASKS item 378). It is here and not beside the other stop lines, as [`STOP_ISOLATION`] is.
pub(crate) const STOP_BOOT_FLOW: &str =
    "intuence-kernel: the kernel did not start on the boot flow";
/// What the loader handed the kernel that it could not use: the main file's five lines, and [`STOP_INVALID_IMAGE`]
/// (TASKS item 378).
const UNUSABLE: [&str; 6] = [
    STOP_UNUSABLE[0],
    STOP_UNUSABLE[1],
    STOP_UNUSABLE[2],
    STOP_UNUSABLE[3],
    STOP_UNUSABLE[4],
    STOP_INVALID_IMAGE,
];

/// The lines after which the alpha's kernel or its loader never goes on, as every boot fails on them (TASKS item 338).
pub(crate) const STOPS: Stops = Stops {
    refused: STOP_REFUSED,
    baseline: STOP_BASELINE,
    loader_baseline: STOP_LOADER_BASELINE,
    isolation: STOP_ISOLATION,
    isolation_incomplete: ISOLATION_INCOMPLETE,
    isolation_features: &ISOLATION_FEATURES,
    panic: STOP_PANIC,
    exception: STOP_EXCEPTION,
    exception_named: EXCEPTION_NAMED,
    halted: &[STOP_BOOT_FLOW],
    unusable: &UNUSABLE,
    rejected: STOP_REJECTED,
    loader_panic: STOP_LOADER_PANIC,
    kernel_prefix: framekernel::report::PREFIX,
    loader_prefix: LOADER_PREFIX,
};

/// Builds the package of the commit that is checked out, and prints its SHA-256 last.
pub(crate) fn build() -> Result<Package> {
    build_which(Which::Testers)
}

/// [`build`], for either package. The two have everything alike but the program, the kernel that knows it, and the words
/// that say which one it is.
fn build_which(which: Which) -> Result<Package> {
    let (stage, version) = (intuence_version::STAGE, intuence_version::VERSION);
    let root = repo_root();
    let commit = commit(&root)?;
    // Before anything is built, since a release has no names yet.
    let names = Names::of(which, stage, version, &commit)?;
    lacks_nothing_for_a_time(stage, EXPECTED_EMPTY_IN_THE_ALPHA)?;
    let toolchain = toolchain::toolchain()?;
    for notice in NOTICES {
        check_notice(notice, &toolchain.sysroot)?;
    }
    let parts = Parts {
        identity: Identity {
            release: release_of(which, stage, version),
            commit: commit.clone(),
            compiler: format!("rustc {}, commit {}", toolchain.krn.rustc, toolchain.commit),
        },
        texts: texts_of(which, stage, version),
        boot: boot_partition(which.medium())?,
        test_disk: disk::image_with(disk::Variant::Marked),
        // The one file the kernel asks for, and not the folder: nothing uncommitted comes along.
        network: NETWORK_FILES
            .iter()
            .map(|name| file(name, &root.join("framekernel").join("assets").join(name)))
            .collect::<Result<_>>()?,
        licences: LICENCES
            .iter()
            .map(|name| file(name, &root.join(name)))
            .collect::<Result<_>>()?,
        // By which the package's program is asked what notices it owes (TASKS item 444). It isn't a file of the package.
        lock: String::from_utf8(read_file(&root.join("Cargo.lock"))?)
            .map_err(|e| format!("Cargo.lock: {e}"))?,
    };
    let (package, zip) = packed(&parts, names)?;
    check_no_special_build(which, &package.files, &zip)?;
    write_atomically(&package.path, &zip)?;
    // For the page that publishes it, which is the owner's word alone: it has no address yet.
    let published = package.published(download::NO_ADDRESS.into())?;
    match which {
        Which::Testers => {
            let lines = package.path.with_extension("lines.txt");
            write_atomically(&lines, published.text().as_bytes())?;
            println!(
                "xtask: package: the lines for its page: {}",
                lines.display()
            );
        }
        Which::TypingTests => println!(
            "xtask: package: for our own typing tests alone, so it has no lines for a page: nobody else gets it"
        ),
    }
    println!(
        "xtask: package: {}'s SHA-256 {}",
        manifest::NAME,
        published.manifest
    );
    println!(
        "xtask: package: {} ({} bytes)",
        package.path.display(),
        zip.len()
    );
    println!("xtask: package: SHA-256 {}", package.zip);
    Ok(package)
}

/// Fails for a build that is `stage`, where that is an alpha or a release, unless `list` names exactly what every build
/// expects to have nothing to test (ADR-0013 Amendment 6, N4's dated notes; TASKS items 430 and 444). `list` is the
/// alpha's kernel's own. One name more says of the package that it lacks something, and no tester is given such a
/// package. A development build's is made, so that `package-test` can start it.
fn lacks_nothing_for_a_time(stage: Stage, list: &[ExpectedEmpty]) -> Result {
    match stage {
        Stage::NotAnAlpha => return Ok(()),
        Stage::Alpha(_) | Stage::Release => {}
    }
    if list == EXPECTED_EMPTY {
        return Ok(());
    }
    let more: Vec<&str> = list
        .iter()
        .filter(|row| !EXPECTED_EMPTY.contains(row))
        .map(|row| row.proof.name())
        .collect();
    Err(format!(
        "no package for testers is built while the alpha's kernel expects other checks to have nothing to test than every build does (TASKS item 430): {}",
        if more.is_empty() {
            "its list lacks one of every build's".into()
        } else {
            more.join(", ")
        }
    ))
}

/// The package of `parts` under `names`, and its ZIP file's bytes, which nothing has written yet.
fn packed(parts: &Parts, names: Names) -> Result<(Package, Vec<u8>)> {
    let zip = contents::write(parts, &names.folder).map_err(|e| e.to_string())?;
    let package = Package {
        path: target_dir()
            .join("package")
            .join(format!("{}.zip", names.zip)),
        zip: manifest::sha256(&zip),
        name: names.folder,
        files: contents::files(parts),
    };
    Ok((package, zip))
}

/// The commit that is checked out. A package names the source it came from, so a tree whose
/// tracked files differ from that commit makes none, and neither does a copy that is no checkout.
fn commit(root: &Path) -> Result<String> {
    let said = |args: &[&str]| {
        documents::git(root, args)
            .and_then(|out| String::from_utf8(out).ok())
            .map(|text| text.trim().to_string())
            .ok_or_else(|| format!("package: `git {}` failed", args.join(" ")))
    };
    let changed = said(&["status", "--porcelain", "--untracked-files=no"])?;
    if !changed.is_empty() {
        return Err(format!(
            "package: these files differ from the commit that the package would name:\n{changed}"
        ));
    }
    said(&["rev-parse", "HEAD"])
}

/// That the notice in the package is the one the installed toolchain has.
fn check_notice(notice: &Notice, sysroot: &Path) -> Result {
    let theirs = sysroot.join(notice.source);
    if read_file(&theirs)? == notice.text.as_bytes() {
        return Ok(());
    }
    Err(format!(
        "package: the notice for {} is not the toolchain's {}: read what changed, then copy it",
        notice.subject,
        theirs.display()
    ))
}

/// The boot partition's files: the loader that starts signed kernels alone, the kernel that shows its
/// pages to a person (`alpha`), and the program that this kernel starts behind its checks, the one of `medium`
/// (`first_program`; TASKS item 444). Each package has a folder and a kernel's file of its own, so that neither is ever
/// made from what the other one left.
fn boot_partition(medium: Medium) -> Result<Vec<Entry>> {
    // The check that the loader trusts the test key, as every boot test makes it.
    test_keys()?;
    let key = vnbf_pack::HostKey::from_test_seed_with_fixed_bytes(TEST_KEY_TRUSTED);
    let (file, folder) = match medium {
        Medium::Twin => ("KERNEL.typing-twin.VNBF", "boot-typing-twin"),
        Medium::Ours | Medium::Package => ("KERNEL.package.VNBF", "boot"),
    };
    let kernel = sign_kernel(&alpha::build_unsigned_for(medium)?, &key, file)?;
    let esp = target_dir().join("package").join(folder);
    // The machine's shape does not matter here: only the boot tests' planted tables do.
    lay_out_boot_partition(&esp, &kernel, Loader::Verifying, &Settings::default())?;
    first_program::put(medium, &esp.join("EFI").join("INTUENCE"))?;
    files_below(&esp)
}

/// Fails unless a package of `files`, whose ZIP file is `zip`, is free of the code of every build that no tester may get
/// (TASKS item 479): the ones for tests, the loader for a real computer, the loader in developer mode, which starts unsigned
/// kernels, and the typing program's twin (TASKS item 444). The kernel is an exception, since it has to be the alpha's. So is
/// one text in each start file, which looks for a line of the kernel's with the alpha's mark in it ([`to_search`]; TASKS
/// item 425).
///
/// The kernel and the loader each hold a text of their own ([`SEEN_IN`]). So a search that finds nothing in one of them
/// means that nothing is there, and not that no text can be seen in such a file. The ZIP file has to hold each of them as
/// often as the files together do.
///
/// For the package of our own typing tests it is the other way round with the twin: its program has to be the twin
/// ([`TWIN_IN`]), or every test of a key would run on the program that shows none. In its other files the twin is refused
/// as in every package's.
///
/// The reproducible gate asks the same of the images of a normal build. It never sees a package.
fn check_no_special_build(which: Which, files: &[Entry], zip: &[u8]) -> Result {
    let twin: &[(&str, &[u8])] = match which {
        Which::Testers => &[],
        Which::TypingTests => &[TWIN_IN],
    };
    let kernel = [(KERNEL_FILE, alpha::MARKER)];
    // The texts that are right in a file, or somewhere in the package.
    let own = |name: Option<&str>| -> Vec<&[u8]> {
        kernel
            .iter()
            .chain(twin)
            .filter(|(file, _)| name.is_none_or(|name| name == *file))
            .map(|&(_, text)| text)
            .collect()
    };
    let refuse = |what: &str, build: &SpecialBuild| {
        Err(format!(
            "package: {what} {build} would reach a tester (TASKS item {}, F2)",
            build.item
        ))
    };
    let sees = |what: &str, bytes: &[u8], text: &[u8]| {
        if bench::holds(bytes, text) {
            return Ok(());
        }
        Err(format!(
            "package: {what} doesn't hold the text \"{}\": another file is in its place, or no text can be seen in it (TASKS item 479)",
            String::from_utf8_lossy(text)
        ))
    };
    for file in files {
        if let Some(build) = not_for_testers_in(&to_search(file)?, &own(Some(&file.name))) {
            return refuse(&file.name, build);
        }
    }
    // It holds each file as it is, not compressed (`alpha_package::zip`). So the bytes that a tester gets are asked
    // themselves, whatever was done between the list of the files and them.
    if let Some(build) = not_for_testers_in(zip, &own(None)) {
        return refuse("its ZIP file", build);
    }
    for &(name, text) in SEEN_IN.iter().chain(twin) {
        let named: Vec<&Entry> = files.iter().filter(|file| file.name == name).collect();
        let [file] = named[..] else {
            return Err(format!(
                "package: {} of its files are {name}, not one",
                named.len()
            ));
        };
        sees(name, &file.bytes, text)?;
        // It holds every file as it is, so the two numbers are equal. To see the text at all isn't enough: the start files
        // have the alpha's mark too, and would answer for a kernel without it (TASKS item 425).
        let of_the_files: usize = files.iter().map(|file| times_in(&file.bytes, text)).sum();
        let of_the_zip = times_in(zip, text);
        if of_the_zip != of_the_files {
            return Err(format!(
                "package: its ZIP file doesn't hold the text \"{}\" as often as its files do: {of_the_zip} time(s), not {of_the_files} (TASKS items 425 and 479)",
                String::from_utf8_lossy(text)
            ));
        }
    }
    Ok(())
}

/// What [`check_no_special_build`] searches of `file`: all of it, but for the one text with the alpha's mark that a start file
/// has to have ([`marked_in`]; TASKS item 425). That text is taken out, and it has to be there exactly as often as the file
/// needs it. Once too often is refused, and so is once too few: then the file has stopped asking. Anything else with the
/// mark is found in the two start files as in every other file.
fn to_search(file: &Entry) -> Result<Cow<'_, [u8]>> {
    let Some((its, times)) = marked_in(&file.name) else {
        return Ok(Cow::Borrowed(&file.bytes));
    };
    let name = &file.name;
    let text = str::from_utf8(&file.bytes).map_err(|e| format!("package: {name}: {e}"))?;
    let there = text.matches(&its).count();
    if there != times {
        return Err(format!(
            "package: {name} has {its} {there} time(s), not {times} (TASKS item 425)"
        ));
    }
    // A line's end stays in its place. No mark has one in it, so what stood around the text can't become a mark.
    let rest = text.replace(&its, "\n");
    Ok(Cow::Owned(rest.into_bytes()))
}

/// How often `text` is in `bytes`.
fn times_in(bytes: &[u8], text: &[u8]) -> usize {
    bytes
        .windows(text.len())
        .filter(|part| *part == text)
        .count()
}

fn file(name: &str, path: &Path) -> Result<Entry> {
    Ok(Entry {
        name: name.into(),
        bytes: read_file(path)?,
        executable: false,
    })
}

/// Every file below `folder`, by its name from there, in the names' order. Anything that is
/// neither a file nor a folder is refused: a link would put another file's bytes in the package.
pub(crate) fn files_below(folder: &Path) -> Result<Vec<Entry>> {
    let mut files = Vec::new();
    let mut folders = vec![(String::new(), PathBuf::from(folder))];
    while let Some((before, folder)) = folders.pop() {
        let unreadable = |e: std::io::Error| format!("{}: {e}", folder.display());
        for item in fs::read_dir(&folder).map_err(unreadable)? {
            let item = item.map_err(unreadable)?;
            let path = item.path();
            let kind = item.file_type().map_err(unreadable)?;
            let name = item
                .file_name()
                .into_string()
                .map_err(|_| format!("package: a name that is not text: {}", path.display()))?;
            if kind.is_dir() {
                folders.push((format!("{before}{name}/"), path));
            } else if kind.is_file() {
                files.push(file(&format!("{before}{name}"), &path)?);
            } else {
                return Err(format!(
                    "package: not a file or a folder: {}",
                    path.display()
                ));
            }
        }
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reproducible::{NOT_FOR_TESTERS, SPECIAL_BUILDS};

    /// The kernel's image may hold these crates beside first-party ones (`image`), so these are
    /// the ones whose notices the package must have.
    #[test]
    fn the_notices_are_for_the_crates_the_image_may_hold() {
        assert_eq!(
            alpha_package::notices::COVERED,
            crate::image::PREBUILT_CRATES
        );
    }

    /// A folder of its own for one test, removed with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("a folder to test in");
            Folder(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_files_below_a_folder_are_in_the_order_of_their_names() {
        let folder = Folder::new("xtask-package-order");
        for name in ["b", "a/z", "a/b/c", "a-b"] {
            let path = folder.0.join(name);
            fs::create_dir_all(path.parent().expect("a parent")).expect("a folder");
            fs::write(path, name).expect("a file");
        }
        let files = files_below(&folder.0).expect("readable");
        let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["a-b", "a/b/c", "a/z", "b"]);
        assert!(
            files
                .iter()
                .all(|f| f.bytes == f.name.as_bytes() && !f.executable)
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_below_the_folder_is_refused() {
        let folder = Folder::new("xtask-package-link");
        std::os::unix::fs::symlink("/etc/hosts", folder.0.join("hosts")).expect("a link");
        let error = files_below(&folder.0).expect_err("a link names a file outside");
        assert!(
            error.starts_with("package: not a file or a folder: "),
            "{error}"
        );
    }

    /// Every file that the package has, by its name there, with a few made-up bytes: the ones of [`SEEN_IN`] hold their
    /// texts, but for `without`, and the start files the ones of [`marked_in`]. `also` stands behind what the file `name`
    /// has.
    fn files_but(without: &str, name: &str, also: &[u8]) -> Vec<Entry> {
        let mut files = contents::files(&parts());
        for file in &mut files {
            file.bytes = format!("\0what {} holds\0", file.name).into_bytes();
            for (seen, text) in SEEN_IN {
                if file.name == seen && file.name != without {
                    file.bytes.extend(text);
                }
            }
            if let Some((its, times)) = marked_in(&file.name) {
                file.bytes.extend(its.repeat(times).into_bytes());
            }
            if file.name == name {
                file.bytes.extend(also);
            }
        }
        files
    }

    /// [`files_but`] with every text where it belongs.
    fn files_with(name: &str, also: &[u8]) -> Vec<Entry> {
        files_but("", name, also)
    }

    /// The ZIP file that holds exactly `files`.
    fn zip_of(files: &[Entry]) -> Vec<u8> {
        alpha_package::zip::write(files).expect("a ZIP file")
    }

    /// Every build that no tester may get.
    fn refused() -> impl Iterator<Item = &'static SpecialBuild> {
        SPECIAL_BUILDS.iter().chain(NOT_FOR_TESTERS)
    }

    /// What is said of a package of `files`, whose ZIP file holds exactly these.
    fn checked(files: &[Entry]) -> Result {
        check_no_special_build(Which::Testers, files, &zip_of(files))
    }

    /// The text of each build that no tester may get is refused in every file of the package, by the file's name. The
    /// loader, the kernel and the program are among them. The alpha's own is right in the kernel and nowhere else.
    #[test]
    fn no_file_of_the_package_has_a_special_build_s_code() {
        let names: Vec<String> = files_with("", b"")
            .into_iter()
            .map(|file| file.name)
            .collect();
        let program = format!("boot/EFI/INTUENCE/{}", first_program::FILE);
        for one in ["boot/EFI/BOOT/BOOTX64.EFI", KERNEL_FILE, &program] {
            assert!(names.iter().any(|name| name == one), "{one}: {names:?}");
        }
        for name in &names {
            assert_eq!(checked(&files_with(name, b" and more")), Ok(()), "{name}");
            for build in refused() {
                let said = checked(&files_with(name, build.text));
                if name == KERNEL_FILE && build.text == alpha::MARKER {
                    assert_eq!(said, Ok(()));
                } else {
                    let words = format!(
                        "package: {name} {build} would reach a tester (TASKS item {}, F2)",
                        build.item
                    );
                    assert_eq!(said, Err(words));
                }
            }
        }
    }

    /// TASKS item 425: the real start files, as the build fills them in, go through the check, in the package for testers and
    /// in the one for our own typing tests. Each start file has one text with the alpha's mark, as often as it needs it. One
    /// more is refused, one fewer too, and so is any other line of the alpha's in them. Neither text is right in another file.
    #[test]
    fn the_real_start_files_have_the_alpha_s_mark_in_their_own_text_alone() {
        let build = refused()
            .find(|build| build.text == alpha::MARKER)
            .expect("the alpha's build");
        let refusal = |name: &str| -> Result {
            Err(format!(
                "package: {name} {build} would reach a tester (TASKS item {}, F2)",
                build.item
            ))
        };
        for (which, program) in [
            (Which::Testers, &b""[..]),
            (Which::TypingTests, TYPING_TWIN.text),
        ] {
            let texts = texts_of(which, intuence_version::STAGE, intuence_version::VERSION);
            let real = alpha_package::launcher::write(&texts);
            let with = |name: &str, change: &dyn Fn(String) -> String| -> Result {
                let mut files = files_with(PROGRAM_FILE, program);
                for file in &mut files {
                    if let Some(written) = real.iter().find(|real| real.name == file.name) {
                        file.bytes.clone_from(&written.bytes);
                    }
                    if file.name == name {
                        let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
                        file.bytes = change(text).into_bytes();
                    }
                }
                check_no_special_build(which, &files, &zip_of(&files))
            };
            assert_eq!(with("", &|text: String| text), Ok(()), "{which:?}");
            for name in ["start.sh", "start.cmd"] {
                let (its, times) = marked_in(name).expect("its text");
                let counted = |there: usize| -> Result {
                    Err(format!(
                        "package: {name} has {its} {there} time(s), not {times} (TASKS item 425)"
                    ))
                };
                // Another line of the alpha's, and the right one without what stands around it in either file.
                for other in ["worked".to_owned(), texts.taken_back.clone()] {
                    let said = with(name, &|text: String| format!("{text}{PICTURE}{other}\n"));
                    assert_eq!(said, refusal(name), "{which:?}, {name}: {other}");
                }
                let said = with(name, &|text: String| format!("{text}{its}\n"));
                assert_eq!(said, counted(times + 1), "{which:?}, {name}");
                let said = with(name, &|text: String| text.replacen(&its, "", 1));
                assert_eq!(said, counted(times - 1), "{which:?}, {name}");
                for place in ["boot/EFI/BOOT/BOOTX64.EFI", PROGRAM_FILE, "START-HERE.txt"] {
                    let said = with(place, &|text: String| format!("{text}{its}\n"));
                    assert_eq!(said, refusal(place), "{which:?}: {name}'s text");
                }
            }
        }
    }

    /// The control of the search: the kernel and the loader each have to hold their own text, and each has to be there once.
    /// The ZIP file is right each time, so what is said is said of the files.
    #[test]
    fn a_text_is_seen_in_the_kernel_and_in_the_loader() {
        let right = files_with("", b"");
        let zip = zip_of(&right);
        assert_eq!(check_no_special_build(Which::Testers, &right, &zip), Ok(()));
        for (name, text) in SEEN_IN {
            let said = check_no_special_build(Which::Testers, &files_but(name, "", b""), &zip)
                .unwrap_err();
            let words = format!(
                "package: {name} doesn't hold the text \"{}\"",
                String::from_utf8_lossy(text)
            );
            assert!(said.starts_with(&words), "{said}");
            let (it, others): (Vec<Entry>, Vec<Entry>) =
                right.iter().cloned().partition(|file| file.name == name);
            for (files, count) in [(others, 0), ([right.clone(), it].concat(), 2)] {
                let words = format!("package: {count} of its files are {name}, not one");
                assert_eq!(
                    check_no_special_build(Which::Testers, &files, &zip),
                    Err(words)
                );
            }
        }
    }

    /// The bytes that a tester gets are asked themselves: a ZIP file that was made of other files than the ones on the list
    /// is refused, and so is one in which the kernel's text or the loader's can't be seen.
    #[test]
    fn the_zip_file_itself_is_asked() {
        let right = files_with("", b"");
        for build in refused().filter(|build| build.text != alpha::MARKER) {
            let other = zip_of(&files_with(contents::TEST_DISK, build.text));
            let words = format!(
                "package: its ZIP file {build} would reach a tester (TASKS item {}, F2)",
                build.item
            );
            assert_eq!(
                check_no_special_build(Which::Testers, &right, &other),
                Err(words)
            );
        }
        for (name, text) in SEEN_IN {
            let other = zip_of(&files_but(name, "", b""));
            let said = check_no_special_build(Which::Testers, &right, &other).unwrap_err();
            let words = format!(
                "package: its ZIP file doesn't hold the text \"{}\"",
                String::from_utf8_lossy(text)
            );
            assert!(said.starts_with(&words), "{said}");
        }
    }

    /// TASKS item 425: both start files have the alpha's mark in their own text, and they don't answer for the kernel. In this
    /// ZIP file the kernel lacks it, and the start files have theirs.
    #[test]
    fn the_start_files_mark_does_not_stand_for_the_kernel_s_in_the_zip_file() {
        let other = files_but(KERNEL_FILE, "", b"");
        let marks = [KERNEL_FILE, "start.sh", "start.cmd"].map(|name| {
            let its = other.iter().filter(|file| file.name == name);
            its.map(|file| times_in(&file.bytes, alpha::MARKER))
                .sum::<usize>()
        });
        assert_eq!(marks, [0, 1, 2]);
        let words = format!(
            "package: its ZIP file doesn't hold the text \"{}\" as often as its files do: 3 time(s), not 4 (TASKS items 425 and 479)",
            String::from_utf8_lossy(alpha::MARKER)
        );
        assert_eq!(
            check_no_special_build(Which::Testers, &files_with("", b""), &zip_of(&other)),
            Err(words)
        );
    }

    #[test]
    fn a_notice_that_is_not_the_toolchain_s_is_refused() {
        let sysroot = &toolchain::toolchain()
            .expect("the pinned toolchain")
            .sysroot;
        for notice in NOTICES {
            assert_eq!(check_notice(notice, sysroot), Ok(()));
            let other = Notice {
                text: "another text",
                ..*notice
            };
            assert!(check_notice(&other, sysroot).is_err());
        }
    }

    /// The text of the repository's file `path`.
    fn source(path: &str) -> String {
        fs::read_to_string(crate::repo_root().join(path)).expect(path)
    }

    /// `pieces` as one line is written: `{PREFIX}` is the kernel's prefix, and every other placeholder is left out.
    fn written(pieces: &[&str]) -> String {
        let mut line = String::new();
        for piece in pieces {
            let mut rest = piece.replace("{PREFIX}", framekernel::report::PREFIX);
            while let Some(open) = rest.find('{') {
                let close = rest[open..].find('}').expect("a closed placeholder") + open;
                rest.replace_range(open..=close, "");
            }
            line.push_str(&rest);
        }
        line
    }

    /// TASKS item 338: each line that the start files look for is in the line that the kernel or its loader writes.
    /// Each piece of that line is in the file that writes it, as it is written there, so a change of words in the
    /// kernel or the loader fails here, and not at a tester's start. The frame allocator's two lines are held by
    /// [`every_refusal_of_the_frame_allocator_is_a_stop_line`].
    #[test]
    fn the_stop_lines_are_the_ones_written() {
        let written_in: [(&str, &str, &[&str]); 16] = [
            (
                STOP_REFUSED,
                "framekernel/src/bootproof.rs",
                &["{PREFIX}boot refused: "],
            ),
            (
                STOP_BASELINE,
                "framekernel/src/kernel.rs",
                &["\": CPU baseline failed\""],
            ),
            // TASKS item 22: the loader's refusal of the processor, which names what it lacks after "missing:", as the
            // kernel's does, and which `main.rs` writes after "intuence-boot: " (`LOADER_PREFIX`).
            (
                STOP_LOADER_BASELINE,
                "boot/uefi/src/baseline.rs",
                &["missing:\"", "\"; the kernel is not started\""],
            ),
            // TASKS item 374: the stop where the kernel cannot keep itself from user pages, and the line before it
            // that names what the processor lacks.
            (
                STOP_ISOLATION,
                "framekernel/src/kernel.rs",
                &[
                    "\"intuence-kernel: supervisor protection from user pages is not in force: user isolation failed\"",
                ],
            ),
            (
                ISOLATION_INCOMPLETE,
                "framekernel/frame/src/early.rs",
                &[
                    "\"intuence-kernel: SMEP {smep}, SMAP {smap}: supervisor isolation from user pages incomplete\"",
                ],
            ),
            (
                STOP_PANIC,
                "framekernel/src/report.rs",
                &["\"intuence-kernel: panic: \""],
            ),
            (
                STOP_EXCEPTION,
                "framekernel/src/console.rs",
                &["\"intuence-kernel: rsp {} rflags"],
            ),
            (
                EXCEPTION_NAMED,
                "framekernel/src/console.rs",
                &["\"intuence-kernel: exception {} ({}) at rip"],
            ),
            (
                STOP_UNUSABLE[0],
                "framekernel/frame/src/early.rs",
                &["\"intuence-kernel: the memory map needs more page tables than can be counted\""],
            ),
            (
                STOP_UNUSABLE[1],
                "framekernel/frame/src/early.rs",
                &["\"intuence-kernel: no usable region can hold the {pages}-page"],
            ),
            (
                STOP_UNUSABLE[4],
                "framekernel/src/report.rs",
                &["\"intuence-kernel: invalid boot info: \""],
            ),
            // TASKS item 378: the kernel's two halts that named no stop line before.
            (
                STOP_INVALID_IMAGE,
                "framekernel/src/report.rs",
                &["\"intuence-kernel: invalid image: relocations not applied\\n\""],
            ),
            (
                STOP_BOOT_FLOW,
                "framekernel/src/kernel.rs",
                &["\"intuence-kernel: the kernel did not start on the boot flow\""],
            ),
            (
                STOP_REJECTED,
                "boot/uefi/src/main.rs",
                &[
                    "\"intuence-boot: {args}\"",
                    "format_args!(\"kernel rejected: {e}\")",
                ],
            ),
            (
                STOP_LOADER_PANIC,
                "boot/uefi/src/main.rs",
                &["intuence-boot: panic: {info}\""],
            ),
            (
                LOADER_PREFIX,
                "boot/uefi/src/main.rs",
                &["\"intuence-boot: {args}\""],
            ),
        ];
        for (stop, path, pieces) in written_in {
            let text = source(path);
            for piece in pieces {
                assert!(text.contains(piece), "{path} does not have {piece}");
            }
            let trimmed: Vec<&str> = pieces
                .iter()
                .map(|piece| {
                    piece
                        .trim_start_matches("format_args!(")
                        .trim_end_matches(')')
                        .trim_matches('"')
                })
                .collect();
            let line = written(&trimmed);
            assert!(
                line.contains(stop),
                "{path} writes {line:?}, which does not have {stop:?}"
            );
        }
        // TASKS item 374: the kernel writes each feature that the start files look for in that line as they read it,
        // its name and then `true` or `false`.
        let early = source("framekernel/frame/src/early.rs");
        for feature in ISOLATION_FEATURES {
            let named = format!("{feature} {{{}}}", feature.to_lowercase());
            assert!(early.contains(&named), "early.rs does not write {named}");
        }
        // The kernel's own constants, where it has them.
        assert!(framekernel::report::PANIC.starts_with(STOP_PANIC));
        assert!(framekernel::report::INVALID_BOOT_INFO.starts_with(STOP_UNUSABLE[4]));
        // TASKS item 378: the kernel writes its relocations' halt by `write_str`, before it can format anything.
        assert!(framekernel::report::RELOCATIONS_NOT_APPLIED.starts_with(STOP_INVALID_IMAGE));
        assert!(
            source("framekernel/src/kernel.rs")
                .contains("uart.write_str(report::RELOCATIONS_NOT_APPLIED)")
        );
        assert!(source("framekernel/src/report.rs").contains("\"{PANIC}{info}\""));
        assert!(source("framekernel/src/report.rs").contains("\"{INVALID_BOOT_INFO}{err:?}\""));
    }

    /// TASKS item 424: the words by which both start files know too little memory, as the package fills them, are those of
    /// whoever writes them: the kernel's three, and the loader's for memory that it did not get. The kernel writes both forms
    /// of its line with them, and the loader ends the start with its two lines.
    #[test]
    fn the_words_on_memory_are_the_kernel_s_and_the_loader_s() {
        use alpha_package::launcher::{NO_MEMORY, NOT_ALLOCATED, NOT_READ};
        use framekernel::bootproof::{
            TOO_LITTLE_AT_MOST, TOO_LITTLE_FREE, TOO_LITTLE_MEMORY, write_memory_at_a_stop,
        };
        use framekernel::quota::{NeverEnough, Shortfall};
        let files = alpha_package::launcher::write(&texts());
        for name in ["start.sh", "start.cmd"] {
            let file = files.iter().find(|file| file.name == name).expect(name);
            let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
            for words in [
                TOO_LITTLE_MEMORY,
                TOO_LITTLE_AT_MOST,
                TOO_LITTLE_FREE,
                NOT_ALLOCATED,
                NOT_READ,
                NO_MEMORY,
            ] {
                assert!(text.contains(words), "{name} does not have {words:?}");
            }
        }
        // The kernel's line in each form, as the kernel itself writes it when it stops.
        let line = |short, never| {
            let mut line = String::new();
            write_memory_at_a_stop(&mut line, short, never).expect("a string takes it");
            line
        };
        let need = Shortfall::need_mib();
        assert_eq!(
            line(Shortfall::of(47 << 20), None),
            format!("{TOO_LITTLE_MEMORY}47{TOO_LITTLE_FREE}{need} MiB\n")
        );
        assert_eq!(
            line(None, NeverEnough::of(50 << 20)),
            format!("{TOO_LITTLE_MEMORY}50{TOO_LITTLE_AT_MOST}{need} MiB\n")
        );
        for (path, piece) in [
            (
                "boot/uefi/src/main.rs",
                format!("format_args!(\"{NOT_ALLOCATED}{{span_pages}} pages for the kernel\")"),
            ),
            (
                "boot/uefi/src/main.rs",
                format!("fail(out, s, format_args!(\"{NOT_READ}{{KERNEL_PATH}}: {{s:?}}\"))"),
            ),
            (
                "boot/uefi/src/uefi.rs",
                format!("Self::OUT_OF_RESOURCES => \"{NO_MEMORY}\""),
            ),
        ] {
            let written = source(path).contains(&piece);
            assert!(written, "{path} does not have {piece}");
        }
    }

    /// TASKS item 429: the words by which both start files know that keys came in every try of the keyboard's check, those
    /// that a result ends with there, and the rows under it are the kernel's, as the package fills them. The reason stands
    /// behind the check's name as the kernel writes it into the record.
    #[test]
    fn the_words_on_keys_that_came_are_the_kernel_s() {
        use framekernel::alpha_page::{AGAIN, AGAIN_TEXT, RECORDED_UNCHECKED, REPORT};
        let texts = texts();
        assert_eq!(texts.keys_came, "keyboard (keys kept coming)");
        let files = alpha_package::launcher::write(&texts);
        for name in ["start.sh", "start.cmd"] {
            let file = files.iter().find(|file| file.name == name).expect(name);
            let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
            let text = text.replace("\r\n", "\n");
            for words in [RECORDED_UNCHECKED, texts.keys_came.as_str(), AGAIN, REPORT] {
                assert!(text.contains(words), "{name} does not have {words:?}");
            }
            let rows = if name == "start.sh" {
                rows_of_sh(&text)
            } else {
                rows_of_cmd(&text)
            };
            for line in AGAIN_TEXT.lines() {
                let row = format!("    {line}");
                assert!(rows.contains(&row), "{name} has no row {row:?}");
            }
        }
        let page = source("framekernel/src/alpha_page.rs");
        for piece in ["\"{RECORDED_UNCHECKED}{}\"", "\" ({why})\""] {
            assert!(page.contains(piece), "alpha_page.rs does not have {piece}");
        }
    }

    /// TASKS item 425: the line by which both start files know that somebody ended the test picture from the keyboard. Its
    /// last word is the kernel's. Its beginning is the one that every boot of the package's kernel has to show, with the word
    /// for a picture that worked. So a kernel that no longer writes it so turns those boots red.
    #[test]
    fn the_line_on_a_picture_that_somebody_ended_is_the_kernel_s() {
        let texts = texts();
        assert_eq!(texts.taken_back, "taken back");
        let worked = format!("{PICTURE}{}", alpha::WORKED.picture);
        let boot = alpha::scenario(&Settings::default().of_the_package());
        let asked = boot.markers.iter().filter(|line| **line == worked).count();
        assert_eq!(asked, 1, "{worked:?}");
        let line = format!("{PICTURE}{}", texts.taken_back);
        for (name, times) in [("start.sh", 0), ("start.cmd", 2)] {
            let files = alpha_package::launcher::write(&texts);
            let file = files.iter().find(|file| file.name == name).expect(name);
            let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
            assert!(text.contains(PICTURE), "{name}");
            // `start.sh` asks for the beginning, and then for the word behind it, each between quotation marks of its own.
            assert_eq!(text.matches(&line).count(), times, "{name}");
        }
    }

    /// The words of each refusal in `loader`, the source of the loader's `main.rs`: what each call of its one function `fail`
    /// writes, up to the end of its literal, with the places of what it fills in.
    fn refusals(loader: &str) -> Vec<&str> {
        loader
            .match_indices("fail(")
            .filter(|(at, _)| !loader[..*at].ends_with("fn "))
            .map(|(at, call)| {
                let (before, words) = loader[at + call.len()..]
                    .split_once("format_args!(")
                    .expect("a refusal's words");
                // Another statement in between would mean that they are not this call's.
                assert!(!before.contains(';'), "a refusal without words: {before}");
                let words = words.trim_start().strip_prefix('"').expect("a literal");
                words.split_once('"').expect("the literal's end").0
            })
            .collect()
    }

    /// TASKS item 428: every refusal of the loader has rows in both start files, by its own words, and each word that they
    /// look for is one of the loader's. A refusal more or less fails here, so somebody decides which rows it gets; and so
    /// does a changed beginning, which would send its refusal to the rows for all others without anybody noticing.
    #[test]
    fn every_refusal_of_the_loader_has_rows() {
        use alpha_package::launcher::{
            BAD_KERNEL_FILE, NO_KERNEL_FILE, NO_NX, NOT_ALLOCATED, NOT_READ,
        };
        let loader = source("boot/uefi/src/main.rs");
        // Nothing but `fail` makes a refusal there.
        assert_eq!(loader.matches("Refusal::write(").count(), 1);
        let rejected = STOP_REJECTED.trim_start_matches(LOADER_PREFIX);
        // The words of the processor below the baseline are `baseline.rs`'s, whose end is a stop line. Of the lines that
        // begin as `NOT_READ`, the one with the firmware's word for memory has its rows, and any other those of all others.
        let marks = [
            ("{below}", 1),
            (NO_NX, 1),
            (NOT_ALLOCATED, 6),
            (NOT_READ, 1),
            (rejected, 1),
            (NO_KERNEL_FILE, 1),
            (BAD_KERNEL_FILE, 1),
        ];
        let all = refusals(&loader);
        for (mark, many) in marks {
            let found = all.iter().filter(|words| words.starts_with(mark)).count();
            assert_eq!(found, many, "{mark}");
        }
        let others: Vec<&str> = all
            .iter()
            .copied()
            .filter(|words| !marks.iter().any(|(mark, _)| words.starts_with(mark)))
            .collect();
        assert_eq!((all.len(), others.len()), (35, 23), "{others:#?}");
        // The control: one refusal more is found, with its words.
        let planted = loader.replacen(
            "        fail(\n",
            "        fail(out, Status::LOAD_ERROR, format_args!(\"one more: {e}\"));\n        fail(\n",
            1,
        );
        assert_ne!(planted, loader);
        let all = refusals(&planted);
        assert_eq!(all.len(), 36);
        assert!(all.contains(&"one more: {e}"));
    }

    /// TASKS item 428: what the start files know the loader's closing lines by. Each mark is in one of the lines that the
    /// loader has for its ending, and in none that only a build for a real computer writes; and the loader's first word is
    /// in none of them, so its last own line is the reason.
    #[test]
    fn the_loader_s_closing_lines_are_known_by_what_only_they_say() {
        use alpha_package::launcher::LOADER_CLOSED;
        let ending = source("boot/uefi/src/ending.rs");
        let (code, _) = ending.split_once("\n#[cfg(test)]").expect("its tests");
        let lines: Vec<&str> = code
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("\"This start has stopped"))
            .collect();
        assert_eq!(lines.len(), 5, "{lines:#?}");
        for (mark, whole) in LOADER_CLOSED.into_iter().zip([
            "\"This start has stopped, for the reason above. Nothing more will happen here.\",",
            "\"This start has stopped, for the reason above. The firmware's own lines follow.\";",
        ]) {
            let found: Vec<&str> = lines
                .iter()
                .copied()
                .filter(|line| line.contains(mark))
                .collect();
            assert_eq!(found, [whole], "{mark}");
        }
        assert!(!lines.iter().any(|line| line.contains(LOADER_PREFIX)));
        assert!(alpha::LOADER_CLOSING[0].ends_with(LOADER_CLOSED[0]));
    }

    /// TASKS item 338, the Founder session's condition: the frame allocator's two refusals are the stop lines, and its
    /// constructor returns no other. A new error of the allocator does not build here until it is placed below, and
    /// one that the constructor returns fails here until it has a stop line.
    #[test]
    fn every_refusal_of_the_frame_allocator_is_a_stop_line() {
        use crate::{FRAMES_BITMAP_TOO_SMALL, FRAMES_TOO_MANY_RESERVED};
        use framekernel::frames::FrameError;
        let stop = |error: FrameError| match error {
            FrameError::TooManyReserved => Some(FRAMES_TOO_MANY_RESERVED),
            FrameError::BitmapTooSmall { .. } => Some(FRAMES_BITMAP_TOO_SMALL),
            FrameError::Misaligned(_)
            | FrameError::OutOfRange(_)
            | FrameError::DoubleFree(_)
            | FrameError::EmptyRun
            | FrameError::NotAllocatable(_) => None,
        };
        let early = source("framekernel/frame/src/early.rs");
        let prefix = "\"intuence-kernel: frame allocator: {e:?}\"";
        assert_eq!(early.matches(prefix).count(), 1, "early.rs: {prefix}");
        for error in [
            FrameError::TooManyReserved,
            FrameError::BitmapTooSmall {
                needed: 2,
                provided: 1,
            },
        ] {
            let line = format!("intuence-kernel: frame allocator: {error:?}");
            let stop = stop(error).expect("a stop line");
            assert!(line.starts_with(stop), "{line}");
            assert!(STOP_UNUSABLE.contains(&stop));
        }
        // The constructor's own errors, by their names in its body.
        let frames = source("framekernel/frame/src/frames.rs");
        let body = frames
            .split("    pub fn new(")
            .nth(1)
            .and_then(|rest| rest.split("\n    pub fn ").next())
            .expect("FrameAllocator::new");
        let mut named: Vec<&str> = body
            .split("FrameError::")
            .skip(1)
            .map(|rest| {
                rest.split(|c: char| !c.is_ascii_alphanumeric())
                    .next()
                    .unwrap_or("")
            })
            .collect();
        named.sort_unstable();
        named.dedup();
        assert_eq!(named, ["BitmapTooSmall", "TooManyReserved"]);
        // Its normal line begins as the refusals do, and is neither.
        let normal = "intuence-kernel: frame allocator: 61204 free frames (239 MiB), bitmap of 1 pages at 0x1000";
        assert!(!STOPS.all().iter().any(|line| normal.contains(line)));
    }

    /// The rows that ask a tester to take their own details out before a report is posted, in the HCI Architect's
    /// words (`t391-report-privacy-words.md`, bab8fb1f..., placed in the second pull request by its plan's section 4;
    /// the last two rows are of TASKS item 390, `t390-start-here-paths-sentence.md`, 9f514087...; the two on a picture are
    /// the Chief Security Architect session's, of TASKS item 444).
    const REPORT_ROWS: [&str; 6] = [
        "  A report there is public. Before you add a file or a picture, or anything you",
        "  copied from the start file's window, please look in it for your user name and",
        "  anything else about you, and take them out. A picture of the window shows what",
        "  you typed. Your user name can be part of a folder's name.",
        "  In qemu-said.txt, look for paths such as C:\\Users\\yourname\\Downloads\\file,",
        "  and write X in place of the folders.",
    ];

    /// The one line those rows took the place of.
    const OLD_REPORT_ROW: &str =
        "  A report there is public. Please look through the file before you add it.";

    /// Whether START-HERE.txt's text `text` has [`REPORT_ROWS`] whole and in order right after the line of the
    /// project's issues on GitHub, and [`OLD_REPORT_ROW`] nowhere.
    fn asks_for_personal_details_out(text: &str) -> Result<()> {
        let lines: Vec<&str> = text.lines().collect();
        let address = lines
            .iter()
            .position(|line| {
                let line = line.trim();
                line.starts_with("https://github.com/") && line.ends_with("/issues")
            })
            .ok_or("START-HERE.txt has no line of the project's issues on GitHub")?;
        let after = lines
            .get(address + 1..address + 1 + REPORT_ROWS.len())
            .unwrap_or_default();
        if after != REPORT_ROWS.as_slice() {
            return Err(format!("the rows after the issues' address are {after:?}"));
        }
        if lines.contains(&OLD_REPORT_ROW) {
            return Err("START-HERE.txt still has the old line".into());
        }
        Ok(())
    }

    /// The second pull request's plan, section 4: START-HERE.txt, as the package fills it, asks a tester right under the
    /// address of the project's issues to take their user name and anything else about them out of what they post.
    /// Its control: the old line in place of the five rows fails the same check.
    #[test]
    fn start_here_asks_for_personal_details_out_before_a_report() {
        let files = alpha_package::launcher::write(&texts());
        let start_here = files
            .iter()
            .find(|file| file.name == "START-HERE.txt")
            .expect("START-HERE.txt");
        let text = String::from_utf8(start_here.bytes.clone()).expect("UTF-8");
        assert_eq!(asks_for_personal_details_out(&text), Ok(()));
        let plain = text.replace("\r\n", "\n");
        let old = plain.replacen(&REPORT_ROWS.join("\n"), OLD_REPORT_ROW, 1);
        assert_ne!(old, plain, "the control changed nothing");
        assert!(
            asks_for_personal_details_out(&old).is_err(),
            "the control missed the old line"
        );
    }

    /// The bytes of `text` that are neither printable ASCII nor a line's end, LF or CR LF, each with the number of its
    /// line.
    fn beyond_printable_ascii(text: &[u8]) -> Vec<(usize, u8)> {
        let mut found = Vec::new();
        for (at, line) in text.split(|&byte| byte == b'\n').enumerate() {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            for &byte in line {
                if !matches!(byte, b' '..=b'~') {
                    found.push((at + 1, byte));
                }
            }
        }
        found
    }

    /// SF-47, role 16's fourth rule: a start file asks the record itself whether a mark is in it, and says a line only
    /// after its filter, which makes a "?" of each byte that is no printable ASCII. So a mark with such a byte would be
    /// found by the question and lost in the line. Both start files, filled with the package's real texts, have none.
    /// Its control: the same with a section sign in one mark, which both files take.
    #[test]
    fn every_mark_that_a_start_file_looks_for_is_printable_ascii() {
        let of = |texts: &Texts| -> Vec<(String, Vec<(usize, u8)>)> {
            alpha_package::launcher::write(texts)
                .into_iter()
                .filter(|file| file.name.starts_with("start."))
                .map(|file| (file.name, beyond_printable_ascii(&file.bytes)))
                .collect()
        };
        let clean = [("start.cmd", vec![]), ("start.sh", vec![])]
            .map(|(name, found)| (name.to_owned(), found));
        assert_eq!(of(&texts()), clean);
        let mut planted = texts();
        planted.stops.panic = "intuence-kernel: \u{a7} panic:";
        for (name, found) in of(&planted) {
            assert!(!found.is_empty(), "the control missed {name}");
            assert!(
                found.iter().all(|(_, byte)| [0xc2, 0xa7].contains(byte)),
                "{name}: {found:?}"
            );
        }
    }

    /// The files in a tester's folder that hold what the machine or QEMU wrote, byte for byte.
    const AS_WRITTEN: [&str; 3] = [
        "intuence-log.txt",
        "intuence-log-before.txt",
        "qemu-said.txt",
    ];

    /// The commands that people give for a file to be shown in a terminal, on macOS, on Linux and on Windows.
    const PRINTS: [&str; 10] = [
        "bat",
        "cat",
        "gc",
        "get-content",
        "head",
        "less",
        "more",
        "strings",
        "tail",
        "type",
    ];

    /// Each command of `text` that prints one of [`AS_WRITTEN`]: a word of [`PRINTS`] whose next word, options and
    /// numbers left out, names one, in quotation marks or not, in a folder or not, on the same line or the next.
    fn printing_commands(text: &str) -> Vec<String> {
        let bare = |word: &str| {
            word.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        };
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut found = Vec::new();
        for (at, word) in words.iter().enumerate() {
            if !PRINTS.contains(&bare(word).as_str()) {
                continue;
            }
            let file = words[at + 1..]
                .iter()
                .find(|word| !word.starts_with('-') && !word.bytes().all(|b| b.is_ascii_digit()));
            if let Some(file) = file
                && AS_WRITTEN.iter().any(|name| bare(file).ends_with(name))
            {
                found.push(format!("{word} {file}"));
            }
        }
        found
    }

    /// SF-47, HT4: a person who prints the record, or QEMU's words, has their terminal act on what the machine wrote,
    /// past the start file's filter. So no text of the package gives a command for that: not START-HERE.txt, no row that
    /// a start file says, and no licence or notice. The start files' own commands are not rows, and `launcher`'s tests
    /// hold them.
    #[test]
    fn no_text_of_the_package_has_a_person_print_what_the_machine_wrote() {
        let mut read: Vec<(String, String)> = alpha_package::launcher::write(&texts())
            .into_iter()
            .map(|file| {
                let text = String::from_utf8(file.bytes).expect("UTF-8");
                let text = text.replace("\r\n", "\n");
                let said = match file.name.as_str() {
                    "start.sh" => rows_of_sh(&text).join("\n"),
                    "start.cmd" => rows_of_cmd(&text).join("\n"),
                    _ => text,
                };
                (file.name, said)
            })
            .collect();
        read.extend(LICENCES.map(|name| (name.to_owned(), source(name))));
        read.push((
            alpha_package::notices::NAME.to_owned(),
            alpha_package::notices::write(),
        ));
        let names: Vec<&str> = read.iter().map(|(name, _)| name.as_str()).collect();
        for name in ["start.sh", "start.cmd", "START-HERE.txt"] {
            assert!(names.contains(&name), "{name} was not read: {names:?}");
        }
        for (name, text) in &read {
            assert!(!text.is_empty(), "{name} has no text");
            assert_eq!(printing_commands(text), Vec::<String>::new(), "{name}");
        }
        // The controls: a command for each kind of computer, in each of the texts.
        for plant in [
            "cat intuence-log.txt",
            "type intuence-log.txt",
            "tail -n 20 \"run/qemu-said.txt\"",
            "Get-Content run\\qemu-said.txt.",
            "type\n  intuence-log-before.txt",
        ] {
            for (name, text) in &read {
                let planted = format!("{text}\n  To see it: {plant}\n");
                assert_eq!(
                    printing_commands(&planted).len(),
                    1,
                    "the control missed {plant:?} in {name}"
                );
            }
        }
        // A sentence that only names the file is no command.
        assert!(printing_commands("The full record is in intuence-log.txt.").is_empty());
    }

    /// TASKS item 338, the Founder session's piece on QA's seventh report: START-HERE.txt as testers read it, filled
    /// by the package's own texts with the real name, version and limits, has no line wider than 80 characters. The
    /// check counts characters, not bytes, and refuses a line of 81. The name and the version have the title's line
    /// to themselves, and the rule is as long as the heading's longest line.
    #[test]
    fn start_here_as_the_package_fills_it_is_at_most_80_wide() {
        fn too_wide(text: &str) -> Vec<&str> {
            text.lines()
                .filter(|line| line.chars().count() > 80)
                .collect()
        }
        let files = alpha_package::launcher::write(&texts());
        let start_here = files
            .iter()
            .find(|file| file.name == "START-HERE.txt")
            .expect("START-HERE.txt");
        let text = String::from_utf8(start_here.bytes.clone()).expect("UTF-8");
        assert_eq!(too_wide(&text), Vec::<&str>::new());
        for limit in framekernel::alpha_page::limits() {
            let first = limit
                .split_whitespace()
                .take(3)
                .collect::<Vec<_>>()
                .join(" ");
            assert!(text.contains(&first), "the limit {limit:?} is not in it");
        }
        let mut lines = text.lines();
        let title = lines.next().expect("a title");
        assert_eq!(title, format!("{PRODUCT}, {}", texts().version));
        let snapshot = lines.next().expect("a second line");
        let ours = label(Which::Testers, intuence_version::STAGE);
        assert_eq!(snapshot, ours.heading());
        let width = title.chars().count().max(snapshot.chars().count());
        assert_eq!(lines.next(), Some("=".repeat(width).as_str()));
        // The control: 80 characters pass and 81 do not, and a character of two bytes counts once.
        assert!(too_wide(&"a".repeat(80)).is_empty());
        let wide = format!("x\n{}\ny", "a".repeat(81));
        assert_eq!(too_wide(&wide), ["a".repeat(81)]);
        assert!(too_wide(&"\u{e9}".repeat(80)).is_empty());
    }

    /// The most characters that a row of a start file's own has, so that a window of 80 columns breaks none of them
    /// (TASKS item 391).
    const ROW_WIDTH: usize = 79;

    /// The values that stand in the start files' rows, and how many characters each has at most: a version of QEMU's, a
    /// number of bytes or of a process, a figure of memory, the keys that give the mouse back, and a line of the
    /// record's, which both files cut and `start.sh` has with its two spaces.
    const LONGEST: [(&str, usize); 16] = [
        ("$version", 7),
        ("%version%", 7),
        ("$length", 10),
        ("%length%", 10),
        ("$left", 10),
        ("$other", 10),
        ("$machine", 10),
        ("$given", 4),
        ("%given%", 4),
        ("${figures% *}", 4),
        ("${figures#* }", 4),
        ("!had!", 4),
        ("!need!", 4),
        ("$keys", "Control, Option and G".len()),
        ("$last", 2 + alpha_package::launcher::FAULT_WIDTH),
        ("!last!", alpha_package::launcher::FAULT_WIDTH),
    ];

    /// The rows with a value that has no limit, "N" for the system's name: a path, the person's own option, a group's
    /// name, the lines of the program that checks the files, what a processor lacks, the checks that failed, one that had
    /// nothing to test and one that could not check what it is for, each with its reason, and the record's result. Each
    /// such value is a row of its own or ends one.
    const OPEN_ROWS: [&str; 26] = [
        "It does not know the option \"$option\".",
        "$(printf '%s\\n' \"$checked\" | grep -v ': OK$')",
        "  %~2",
        "  $qemu",
        "  \"%qemu%\"",
        "  \"%ProgramFiles%\\qemu\"",
        "$(lists)",
        "  \"%home%share\"",
        "That is for the members of its group $group:",
        "Your computer's processor lacks what N needs:$missing.",
        "N needs:$1.",
        "N needs:!lacks!.",
        "$1.",
        "!checks!.",
        "  $shown",
        "  !said!",
        "  FAILED: $failed",
        "  FAILED: !failed!",
        "  Nothing to test: $empty",
        "  Nothing to test: !said!",
        "  Did not work, or was not tested: $parts",
        "  Did not work, or was not tested: !parts!",
        "  NOT MEASURED: $unmeasured",
        "  NOT MEASURED: !unmeasured!",
        "  Not checked: $unchecked",
        "  Not checked: !said!",
    ];

    /// What a person or another test looks for in both files' rows, each whole on one row.
    const HELD: [&str; 9] = [
        "says it had too little memory:",
        "It was started with ",
        "Did it end by itself",
        "says the processor it was given lacks what",
        "it stopped on an error",
        "it could not use",
        "what its loader",
        "START-HERE.txt says how.",
        "Stopped.",
    ];

    /// The word of a shell's in `script` at `at`, without its quotation marks; whether any of it had some; and where it
    /// ends. A value and a command's output stay as they are written.
    fn shell_word(script: &[char], mut at: usize) -> (String, bool, usize) {
        let (mut word, mut quoted) = (String::new(), false);
        while let Some(&c) = script.get(at) {
            match c {
                ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' => break,
                '\\' if script.get(at + 1) == Some(&'\n') => break,
                '\\' => {
                    word.extend(script.get(at + 1));
                    at += 2;
                }
                '\'' => {
                    quoted = true;
                    let inside = script[at + 1..].iter().take_while(|&&c| c != '\'');
                    let before = word.chars().count();
                    word.extend(inside);
                    at += word.chars().count() - before + 2;
                }
                '"' => {
                    quoted = true;
                    at += 1;
                    let mut depth = 0;
                    while let Some(&c) = script.get(at) {
                        match c {
                            '"' if depth == 0 => break,
                            '\\' if depth == 0
                                && matches!(script.get(at + 1), Some('"' | '\\' | '$' | '`')) =>
                            {
                                at += 1;
                                word.extend(script.get(at));
                            }
                            _ => {
                                if c == '(' && (depth > 0 || word.ends_with('$')) {
                                    depth += 1;
                                }
                                if c == ')' && depth > 0 {
                                    depth -= 1;
                                }
                                word.push(c);
                            }
                        }
                        at += 1;
                    }
                    at += 1;
                }
                _ => {
                    word.push(c);
                    at += 1;
                }
            }
        }
        (word, quoted, at)
    }

    /// `start.sh`'s rows: the limits, which `cat` prints; the words after `say`, `stop`, `advice` and `unfinished`; and
    /// those that `set --` keeps for one of them. `"$@"` and `"$1"` hand such words on, and are none themselves.
    fn rows_of_sh(text: &str) -> Vec<String> {
        let (before, rest) = text.split_once("cat <<'TEXT'\n").unwrap_or((text, ""));
        let (limits, after) = rest.split_once("\nTEXT\n").unwrap_or(("", rest));
        let mut rows: Vec<String> = limits.lines().map(str::to_owned).collect();
        for script in [before, after] {
            let script: Vec<char> = script.chars().collect();
            let (mut at, mut saying, mut last) = (0, false, String::new());
            while let Some(&c) = script.get(at) {
                match c {
                    ' ' | '\t' => at += 1,
                    '\\' if script.get(at + 1) == Some(&'\n') => at += 2,
                    '#' => at += script[at..].iter().take_while(|&&c| c != '\n').count(),
                    '\n' | ';' | '&' | '|' | '(' | ')' => {
                        at += 1;
                        saying = false;
                        last.clear();
                    }
                    _ => {
                        let (word, quoted, end) = shell_word(&script, at);
                        at = end;
                        saying |= last == "--" && word.starts_with("Please ");
                        if !saying {
                            saying = !quoted
                                && ["say", "stop", "advice", "unfinished"].contains(&word.as_str());
                        } else if word != "$@" && word != "$1" {
                            rows.push(word.clone());
                        }
                        last = word;
                    }
                }
            }
        }
        rows
    }

    /// `start.cmd`'s rows: what each `echo` says, without those into a file of `run`.
    fn rows_of_cmd(text: &str) -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| {
                !line.starts_with("rem ") && !line.starts_with('@') && !line.contains(">run\\")
            })
            .filter_map(|line| line.rsplit_once("echo"))
            .filter_map(|(_, said)| said.strip_prefix([' ', '(']))
            .map(|said| said.replace('^', ""))
            .collect()
    }

    /// Fails unless each row of the start file `name`, whose text is `text`, has at most [`ROW_WIDTH`] characters with
    /// the longest value that it can have; unless each value without a limit stands in one of [`OPEN_ROWS`]; and unless
    /// each of [`HELD`] is whole on a row. A file in which hardly a row is found fails too.
    fn rows_fit(name: &str, text: &str) -> Result<()> {
        let text = text.replace("\r\n", "\n");
        let sh = name == "start.sh";
        let rows = if sh {
            rows_of_sh(&text)
        } else {
            rows_of_cmd(&text)
        };
        let found = rows.iter().filter(|row| !row.is_empty()).count();
        if found < 100 {
            return Err(format!("{name}: only {found} rows were found"));
        }
        let ended = format!("It ended before {PRODUCT} had finished");
        for row in &rows {
            if OPEN_ROWS.contains(&row.replace(PRODUCT, "N").as_str()) {
                continue;
            }
            let mut said = row
                .replace("${ended%.}", &ended)
                .replace("$ended", &format!("{ended}."));
            for (value, longest) in LONGEST {
                said = said.replace(value, &"x".repeat(longest));
            }
            let open = if sh {
                said.contains('$')
            } else {
                said.replace("%%", "").contains(['%', '!'])
            };
            if open {
                return Err(format!("{name}: {row:?} has a value without a limit"));
            }
            let width = said.replace("%%", "%").chars().count();
            if width > ROW_WIDTH {
                return Err(format!("{name}: {row:?} can have {width} characters"));
            }
        }
        for held in HELD {
            if !rows.iter().any(|row| row.contains(held)) {
                return Err(format!("{name}: no row has {held:?} whole"));
            }
        }
        Ok(())
    }

    /// TASKS item 391: no row of a start file's own is broken by a window of 80 columns.
    #[test]
    fn every_row_of_the_start_files_fits_a_window_of_80_columns() {
        let files = alpha_package::launcher::write(&texts());
        for name in ["start.sh", "start.cmd"] {
            let file = files.iter().find(|file| file.name == name).expect(name);
            let text = String::from_utf8(file.bytes.clone()).expect("UTF-8");
            assert_eq!(rows_fit(name, &text), Ok(()));
            let text = text.replace("\r\n", "\n");
            let sh = name == "start.sh";
            let with = |row: &str| {
                if sh {
                    format!("{text}\nsay \"{row}\"\n")
                } else {
                    format!("{text}\necho {row}\n")
                }
            };
            // The controls: a row at the bound passes; one over it, a value without a limit inside a row, a phrase on two
            // rows, and a file whose rows are gone do not.
            assert_eq!(rows_fit(name, &with(&"a".repeat(ROW_WIDTH))), Ok(()));
            let wide = rows_fit(name, &with(&"a".repeat(ROW_WIDTH + 1)));
            assert!(wide.is_err_and(|e| e.ends_with("can have 80 characters")));
            let value = if sh { "$qemu" } else { "%qemu%" };
            let open = rows_fit(name, &with(&format!("The QEMU at {value} is too old.")));
            assert!(open.is_err_and(|e| e.ends_with("has a value without a limit")));
            let two = if sh {
                "what its\" \"loader handed it."
            } else {
                "what its\necho loader handed it."
            };
            let broken = text.replacen("what its loader handed it.", two, 1);
            assert_ne!(broken, text, "{name}: the control changed nothing");
            let broken = rows_fit(name, &broken);
            assert!(broken.is_err_and(|e| e.contains("no row has \"what its loader\" whole")));
            let mut gone = text.clone();
            for says in ["say ", "stop ", "advice ", "echo"] {
                gone = gone.replace(says, "rem ");
            }
            assert!(rows_fit(name, &gone).is_err_and(|e| e.ends_with("rows were found")));
        }
    }

    /// TASKS item 403: the first row of START-HERE.txt and of both start files, for Alpha 1 and for the build after it,
    /// word for word as the Founder session accepted them.
    #[test]
    fn the_first_rows_say_which_alpha_it_is_or_that_it_is_none() {
        for (version, start_here, start) in [
            (
                "0.1.0-alpha.1",
                "Intuence Operating System, Alpha 1 (0.1.0-alpha.1)",
                "Intuence Operating System, Alpha 1 (0.1.0-alpha.1), a development snapshot",
            ),
            (
                "0.1.0-alpha.1.dev",
                "Intuence Operating System, not an alpha (0.1.0-alpha.1.dev)",
                "Intuence Operating System, not an alpha (0.1.0-alpha.1.dev)",
            ),
        ] {
            let (_, pre) = version.split_once('-').expect("a pre-release text");
            let texts = texts_of(Which::Testers, Stage::of(pre), version);
            let files = alpha_package::launcher::write(&texts);
            let text = |name: &str| {
                let file = files.iter().find(|file| file.name == name).expect(name);
                String::from_utf8(file.bytes.clone()).expect("UTF-8")
            };
            assert_eq!(text("START-HERE.txt").lines().next(), Some(start_here));
            for (name, row) in [
                ("start.sh", format!("\nsay \"{start}\" \"\"\n")),
                ("start.cmd", format!("\r\necho {start}\r\n")),
            ] {
                assert_eq!(text(name).matches(&row).count(), 1, "{name}: {row:?}");
            }
        }
    }

    /// TASKS item 338: every boot fails on each stop line, so no start that passes has one, and each is a word that
    /// both start files take inside quotation marks. The loader's closing lines are the one exception (TASKS item 428):
    /// it writes them only under a refusal, in place of starting the system, so a boot that must start the system fails
    /// without them, on the markers that never come.
    #[test]
    fn every_boot_fails_on_each_stop_line() {
        use alpha_package::launcher::{BAD_KERNEL_FILE, LOADER_CLOSED, NO_KERNEL_FILE, NO_NX};
        let failures = crate::boot_failures();
        for line in STOPS.all() {
            let fails = failures.contains(&line);
            assert_ne!(fails, LOADER_CLOSED.contains(&line), "{line}");
            assert!(
                !line.contains(['\'', '"', '%', '!', '^']) && line.is_ascii(),
                "{line}"
            );
        }
        for line in [
            STOPS.exception_named,
            STOPS.kernel_prefix,
            STOPS.loader_prefix,
            NO_NX,
            NO_KERNEL_FILE,
            BAD_KERNEL_FILE,
        ] {
            assert!(
                !line.contains(['\'', '"', '%', '!', '^']) && line.is_ascii(),
                "{line}"
            );
        }
    }

    /// TASKS item 392, R7: what `start.cmd` says or compares inside a block under delayed expansion has no `!`, which
    /// that expansion would read as the end of a name: the system's name, the record's file, the result's two good
    /// endings, the late timer's line, the rows under the checks not measured, and the words and rows of a start in which
    /// keys kept coming (TASKS item 429). The stop lines are held to it above.
    /// Its control: a planted row with one is found.
    #[test]
    fn what_start_cmd_says_under_delayed_expansion_has_no_exclamation_mark() {
        let texts = texts();
        let stray = |said: &[&str]| {
            said.iter()
                .find(|text| text.contains('!'))
                .map(|text| (*text).to_owned())
        };
        let mut said = vec![
            texts.name.as_str(),
            alpha_package::contents::LOG,
            texts.expected.as_str(),
            texts.passed.as_str(),
            texts.late.as_str(),
            texts.keys_came.as_str(),
            texts.again.as_str(),
            texts.report.as_str(),
        ];
        said.extend(texts.unmeasured_text.iter().map(String::as_str));
        said.extend(texts.again_text.iter().map(String::as_str));
        assert_eq!(stray(&said), None);
        said.push("It was not measured!");
        assert_eq!(stray(&said).as_deref(), Some("It was not measured!"));
    }

    /// A commit as git gives it, of which both names keep 12 hex digits, as they keep of every commit.
    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// The folder that every name in the package must fit under, whatever the version is today (TASKS item 393, the
    /// Founder session's word, owner item 440): that of an alpha whose number has three digits. It ends with the label
    /// too, which no alpha's folder does since TASKS item 403. So it is longer than any real one, and the label could
    /// come back to an alpha up to that number without a shorter name for any file.
    fn floor() -> String {
        let word = Stage::Alpha(999).folder().expect("a word").to_string();
        contents::folder(PRODUCT, &word, COMMIT, Label::NotForPublication)
    }

    /// The package's two names as [`build`] makes them for a build that is `stage`, of the version `version`. For a
    /// release it fails in [`Names::of`]'s words.
    fn names_of(stage: Stage, version: &str) -> Names {
        Names::of(Which::Testers, stage, version, COMMIT)
            .unwrap_or_else(|refused| panic!("{refused}"))
    }

    /// The package's folder as [`build`] names it for a build that is `stage`: the real product name, the stage's word,
    /// [`COMMIT`], and the label's ending (TASKS items 389, 393 and 403).
    fn folder(stage: Stage) -> String {
        names_of(stage, intuence_version::VERSION).folder
    }

    /// How many bytes more `full` could take before the ZIP's own check (`zip::check_name`) refuses it: the room left
    /// below its limit, found by the check itself and not by a copy of its number. `None` if it refuses `full` already.
    /// The bytes added are `a`s at the end, which the check could refuse for the length alone: they make no device's
    /// name, and leave no part ending with a dot.
    fn room_in(full: &str) -> Option<usize> {
        let fits = |name: &str| alpha_package::zip::check_name(name).is_ok();
        fits(full).then(|| {
            (1..=4096)
                .take_while(|more| fits(&format!("{full}{}", "a".repeat(*more))))
                .count()
        })
    }

    /// Each of `names` under `folder`, as the package's ZIP names it, through the ZIP's own check: the smallest room
    /// left and the name that has it, or the ZIP's refusal of the first name it refuses (TASKS item 389).
    fn smallest_room(
        folder: &str,
        names: &[String],
    ) -> std::result::Result<(usize, String), String> {
        let mut smallest: Option<(usize, String)> = None;
        for name in names {
            let full = format!("{folder}/{name}");
            alpha_package::zip::check_name(&full).map_err(|refused| refused.to_string())?;
            let room = room_in(&full).ok_or_else(|| format!("{full}: no room found"))?;
            if smallest.as_ref().is_none_or(|(least, _)| room < *least) {
                smallest = Some((room, name.clone()));
            }
        }
        smallest.ok_or_else(|| "no name to check".to_string())
    }

    /// What [`build`] would put together, from the package's own texts and every other file named as it names it, each
    /// empty: the boot partition's from `BOOT_FILES`, by which `lay_out_boot_partition` writes them, and the program that
    /// [`boot_partition`] puts beside the kernel (TASKS item 275), the network's from [`NETWORK_FILES`] and the licences
    /// from [`LICENCES`] (TASKS item 389).
    fn parts() -> Parts {
        let empty = |name: String| Entry {
            name,
            bytes: Vec::new(),
            executable: false,
        };
        Parts {
            identity: Identity {
                release: String::new(),
                commit: String::new(),
                compiler: String::new(),
            },
            texts: texts(),
            boot: crate::BOOT_FILES
                .iter()
                .map(|path| empty(path.join("/")))
                .chain([empty(format!("EFI/INTUENCE/{}", first_program::FILE))])
                .collect(),
            test_disk: Vec::new(),
            network: NETWORK_FILES
                .iter()
                .map(|name| empty((*name).into()))
                .collect(),
            licences: LICENCES.iter().map(|name| empty((*name).into())).collect(),
            // A program that links nothing, as the empty file above is one: it owes no notice. What a real one owes is
            // for `alpha-package`'s tests.
            lock: "[[package]]\nname = \"typing-program\"\nversion = \"0.0.0\"\n".into(),
        }
    }

    /// Every name in the package, as [`contents::files`] gives it for [`parts`].
    fn names() -> Vec<String> {
        contents::files(&parts())
            .into_iter()
            .map(|file| file.name)
            .collect()
    }

    /// Every name in the ZIP file `zip`, read from its central directory (APPNOTE §4.3.12 and §4.3.16).
    fn names_in(zip: &[u8]) -> Vec<String> {
        let number = |at: usize, bytes: usize| {
            zip[at..at + bytes]
                .iter()
                .rev()
                .fold(0, |number, byte| number << 8 | usize::from(*byte))
        };
        let end = zip.len() - 22;
        let mut at = number(end + 16, 4);
        let mut names = Vec::new();
        while at < end {
            let name = &zip[at + 46..at + 46 + number(at + 28, 2)];
            names.push(String::from_utf8(name.into()).expect("UTF-8"));
            at += 46 + name.len();
        }
        names
    }

    /// The folder that `line`, which starts a package, opens in the lines' own folder.
    fn opened(line: &str) -> &str {
        let (_, after) = line
            .split_once(download::FOLDER)
            .expect("the lines' own folder");
        after[1..].split([' ', '\\']).next().expect("a folder")
    }

    /// TASKS item 393: the ZIP file and the folder in it have two names, and the line that starts the package opens the
    /// folder's on every system. The names in the ZIP file say which that is. Its control: with the ZIP file's name in
    /// the folder's place, the line opens a folder that is not there.
    #[test]
    fn the_line_that_starts_the_package_opens_the_folder_in_the_zip() {
        let names = names_of(Stage::Alpha(1), "0.1.0-alpha.1");
        let zip_name = names.zip.clone();
        let (package, zip) = packed(&parts(), names).unwrap_or_else(|refused| panic!("{refused}"));
        assert_eq!(
            package.path.file_name().and_then(|name| name.to_str()),
            Some("intuence-operating-system-0.1.0-alpha.1-0123456789ab.zip")
        );
        let in_zip = names_in(&zip);
        assert_eq!(in_zip.len(), package.files.len());
        let folder = "intuence-operating-system-alpha-1-0123456789ab";
        for name in &in_zip {
            assert_eq!(name.split('/').next(), Some(folder), "{name}");
        }
        let mut published = package
            .published(download::NO_ADDRESS.into())
            .unwrap_or_else(|refused| panic!("{refused}"));
        for system in download::System::ALL {
            assert_eq!(opened(&published.start(system)), folder, "{system:?}");
        }
        published.name = zip_name;
        for system in download::System::ALL {
            assert_ne!(opened(&published.start(system)), folder, "{system:?}");
        }
    }

    /// TASKS item 403: the four places that say what a package is for: the ZIP file's name, the folder's, START-HERE.txt's
    /// second line and MANIFEST.txt's first. An alpha's says "not for publication" in none of them, and a build that is
    /// no alpha says it in all four. The build right after Alpha 1 is no alpha.
    #[test]
    fn only_an_alpha_s_package_leaves_out_that_it_is_not_for_publication() {
        for (version, word, labelled) in [
            ("0.1.0-alpha.1", "alpha-1", false),
            ("0.1.0-dev", "dev", true),
            ("0.1.0-alpha.1.dev", "dev", true),
        ] {
            let (ending, second, listed) = if labelled {
                (
                    "-not-for-publication",
                    "A development snapshot, not for publication",
                    "a development snapshot that is not for publication",
                )
            } else {
                ("", "A development snapshot", "a development snapshot")
            };
            let (_, pre) = version.split_once('-').expect("a pre-release text");
            let stage = Stage::of(pre);
            let mut parts = parts();
            parts.identity.release = release_of(Which::Testers, stage, version);
            parts.texts = texts_of(Which::Testers, stage, version);
            let (package, zip) = packed(&parts, names_of(stage, version))
                .unwrap_or_else(|refused| panic!("{refused}"));
            let text = |name: &str| {
                let file = package.files.iter().find(|file| file.name == name);
                String::from_utf8(file.expect(name).bytes.clone()).expect("UTF-8")
            };
            let line = |name: &str, at: usize| {
                let text = text(name);
                text.lines().nth(at).expect("a line").to_string()
            };
            let zip_name = package.path.file_name().and_then(|name| name.to_str());
            let build = intuence_version::BUILD;
            assert_eq!(
                [
                    zip_name.expect("a name").to_string(),
                    package.name.clone(),
                    line("START-HERE.txt", 1),
                    line(manifest::NAME, 0),
                ],
                [
                    format!("intuence-operating-system-{version}-0123456789ab{ending}.zip"),
                    format!("intuence-operating-system-{word}-0123456789ab{ending}"),
                    second.to_string(),
                    format!("# {PRODUCT} {version}, build {build}, {listed}"),
                ],
                "{version}"
            );
            for name in names_in(&zip) {
                assert_eq!(name.split('/').next(), Some(package.name.as_str()));
            }
            // Of the texts that a tester reads, those two alone say it, once each.
            for (name, says) in [
                ("START-HERE.txt", labelled),
                (manifest::NAME, labelled),
                ("start.sh", false),
                ("start.cmd", false),
            ] {
                let times = text(name).matches("for publication").count();
                assert_eq!(times, usize::from(says), "{version}: {name}");
            }
        }
    }

    /// TASKS item 393: a version without a pre-release text is a release, and no package is made of one, since nobody
    /// has decided what its folder is called. The refusal says both. A version with one is not refused.
    #[test]
    fn a_release_has_no_package_yet() {
        for which in [Which::Testers, Which::TypingTests] {
            let refused = Names::of(which, Stage::of(""), "0.1.0", COMMIT).expect_err("a release");
            for words in ["0.1.0 has no pre-release text", "has no name yet"] {
                assert!(refused.contains(words), "{refused}");
            }
            for (pre, version) in [("dev", "0.1.0-dev"), ("alpha.1", "0.1.0-alpha.1")] {
                assert!(
                    Names::of(which, Stage::of(pre), version, COMMIT).is_ok(),
                    "{version}"
                );
            }
        }
    }

    /// The package for our own typing tests says so in its two names, on the first page and in its list, whatever the
    /// build is, and an alpha's too. The one for testers of the same build has none of these words (TASKS item 444).
    #[test]
    fn the_package_for_typing_tests_says_so_in_every_place() {
        let label = Label::TypingTests;
        for (pre, version) in [("dev", "0.1.0-dev"), ("alpha.2", "0.1.0-alpha.2")] {
            let stage = Stage::of(pre);
            let said = |which: Which| {
                let names = Names::of(which, stage, version, COMMIT).expect("two names");
                let release = release_of(which, stage, version);
                let files = alpha_package::launcher::write(&texts_of(which, stage, version));
                let first = files.iter().find(|file| file.name == "START-HERE.txt");
                let first = String::from_utf8(first.expect("a first page").bytes.clone());
                let first = first.expect("UTF-8");
                [
                    names.zip.ends_with("-typing-tests"),
                    names.folder.ends_with("-typing-tests"),
                    release.ends_with(label.listed()),
                    first.lines().nth(1) == Some(label.heading()),
                ]
            };
            assert_eq!(said(Which::TypingTests), [true; 4], "{version}");
            assert_eq!(said(Which::Testers), [false; 4], "{version}");
        }
    }

    /// The program in the package for our own typing tests has to be the twin, and no other file there may hold it. The
    /// package for testers may hold it nowhere: [`no_file_of_the_package_has_a_special_build_s_code`].
    #[test]
    fn the_package_for_typing_tests_has_the_twin_as_its_program() {
        assert_eq!(
            PROGRAM_FILE,
            format!("{}/{}", contents::BOOT_FOLDER, contents::PROGRAM)
        );
        let with = |name: &str, also: &[u8]| {
            let mut files = files_with(PROGRAM_FILE, TYPING_TWIN.text);
            for file in files.iter_mut().filter(|file| file.name == name) {
                file.bytes.extend(also);
            }
            files
        };
        let checked =
            |files: &[Entry], zip: &[u8]| check_no_special_build(Which::TypingTests, files, zip);
        let right = with("", b"");
        let zip = zip_of(&right);
        assert_eq!(checked(&right, &zip), Ok(()));
        // The program that shows no key is in its place: in the list's file, and in the ZIP file alone.
        let ordinary = files_with("", b"");
        let lacks = |what: &str| {
            format!(
                "package: {what} doesn't hold the text \"{}\"",
                String::from_utf8_lossy(TYPING_TWIN.text)
            )
        };
        for (files, zip, what) in [
            (&ordinary, &zip, PROGRAM_FILE),
            (&right, &zip_of(&ordinary), "its ZIP file"),
        ] {
            let said = checked(files, zip).unwrap_err();
            assert!(said.starts_with(&lacks(what)), "{said}");
        }
        // Every other build's text is refused here as well, and the twin's in every file but the program.
        for file in &right {
            for build in refused() {
                let own = [(KERNEL_FILE, alpha::MARKER), TWIN_IN];
                let files = with(&file.name, build.text);
                let said = checked(&files, &zip_of(&files));
                if own.contains(&(file.name.as_str(), build.text)) {
                    assert_eq!(said, Ok(()));
                } else {
                    let words = format!("package: {} {build} would reach a tester", file.name);
                    assert!(said.unwrap_err().starts_with(&words), "{words}");
                }
            }
        }
    }

    /// TASKS item 430: no package is built for testers, an alpha's or a release's, whose kernel's list names more than
    /// IBPB, or less. The refusal names each check that is there and not on every build's. A development build's package
    /// is built with any list.
    #[test]
    fn no_package_for_testers_lacks_something_for_a_time() {
        use framekernel::bootproof::{Proof, Why};

        assert_eq!(
            EXPECTED_EMPTY
                .iter()
                .map(|row| row.proof)
                .collect::<Vec<_>>(),
            [Proof::Ibpb]
        );
        let missing = |proof| ExpectedEmpty {
            proof,
            why: Why::Missing,
            words: "not in this package",
        };
        let two = [missing(Proof::I8042), missing(Proof::Keyboard)];
        let more = [EXPECTED_EMPTY, &two].concat();
        for stage in [Stage::Alpha(2), Stage::Release] {
            assert_eq!(lacks_nothing_for_a_time(stage, EXPECTED_EMPTY), Ok(()));
            let refused = lacks_nothing_for_a_time(stage, &more).unwrap_err();
            assert!(
                refused.ends_with("(TASKS item 430): i8042, keyboard"),
                "{refused}"
            );
            // One name for another, and none at all.
            for list in [&more[1..2], &[]] {
                assert!(lacks_nothing_for_a_time(stage, list).is_err());
            }
        }
        for list in [EXPECTED_EMPTY, &more, &[]] {
            assert_eq!(lacks_nothing_for_a_time(Stage::NotAnAlpha, list), Ok(()));
        }
    }

    /// TASKS item 389: every name in the package fits the ZIP's limit under the folder the package is given, both built
    /// by the package's own functions ([`folder`], [`names`]), with the real product name. Since TASKS item 393 it must
    /// fit under the [`floor`] too, in place of 389's margin of 0 (the Founder session's word, owner items 440 and
    /// 441). Since TASKS item 403 it must also fit, at every version, under the longest folder that a build has: `dev`'s,
    /// which ends with the label. It prints the smallest room left under each, and the name that has it: the kernel's on
    /// 2026-12-22, with 8 bytes for `dev`, 24 for `alpha-1` and 2 for the floor. Since TASKS item 275 it is the
    /// program's, which is 2 bytes longer, so no file beside it may have a longer name. Its controls are
    /// [`today_s_store_names_are_refused`] and
    /// [`the_floor_refuses_what_the_zip_would_still_write`].
    #[test]
    fn every_name_in_the_package_fits_the_zip_under_its_folder() {
        let names = names();
        for folder in [contents::BOOT_FOLDER, contents::EMPTY_STORES] {
            assert!(
                names
                    .iter()
                    .any(|name| name.starts_with(&format!("{folder}/"))),
                "no name in {folder}: {names:?}"
            );
        }
        // No alpha's folder is as long as `dev`'s, whatever its number, and the floor is longer than both.
        let dev = folder(Stage::NotAnAlpha);
        let alpha = folder(Stage::Alpha(u32::MAX));
        assert!(alpha.len() < dev.len() && dev.len() < floor().len());
        let mut folders = vec![folder(intuence_version::STAGE), dev, floor()];
        // In a build that is no alpha the first two are the same folder.
        folders.dedup();
        for folder in folders {
            let (room, at) =
                smallest_room(&folder, &names).unwrap_or_else(|refused| panic!("{refused}"));
            println!("the smallest room left under {folder}: {room} bytes, at {at}");
        }
    }

    /// TASKS item 389: the stores' names that its first turns had, 32 bytes, do not fit under the [`floor`]: 101
    /// bytes against the ZIP's 100. `turn389d` found 101 too, but under another folder, the one that had the version
    /// 0.1.0-dev in its name until TASKS item 393: that the two numbers are the same is chance, and under today's `dev`
    /// those names would fit. A control of [`every_name_in_the_package_fits_the_zip_under_its_folder`].
    #[test]
    fn today_s_store_names_are_refused() {
        let folder = floor();
        for size in ["128k", "528k"] {
            let first = format!("firmware-variables/empty-{size}.fd");
            let refused =
                smallest_room(&folder, &[first]).expect_err("the first names must not fit");
            assert!(refused.contains("longer than 100 bytes"), "{refused}");
        }
        // And the room is counted to the byte, by the ZIP's check alone: a name as long as one byte and its room has
        // none left, and one byte more is refused.
        let (room, _) = smallest_room(&folder, &["a".to_string()]).expect("one byte fits");
        let filling = "a".repeat(1 + room);
        assert_eq!(
            smallest_room(&folder, std::slice::from_ref(&filling)),
            Ok((0, filling))
        );
        assert!(smallest_room(&folder, &["a".repeat(2 + room)]).is_err());
    }

    /// TASKS item 393: the two controls of the [`floor`]. The folder's name as it was before, with the version in it,
    /// does not take the package's names at the version after Alpha 1: 106 bytes on 2026-12-22. And a path that is one
    /// byte longer than the floor has room for is refused there, while Alpha 1's own package would still be written with
    /// it, with 21 bytes to spare: the ZIP's check alone says nothing of it.
    #[test]
    fn the_floor_refuses_what_the_zip_would_still_write() {
        let names = names();
        let version = "0.1.0-alpha.1.dev";
        let before = contents::name(PRODUCT, version, COMMIT, Label::NotForPublication);
        let refused = smallest_room(&before, &names).expect_err("the version is too long");
        assert!(refused.contains("longer than 100 bytes"), "{refused}");
        let (room, longest) = smallest_room(&floor(), &names).expect("today's names fit");
        let longer = [format!("{longest}{}", "a".repeat(room + 1))];
        let refused = smallest_room(&floor(), &longer).expect_err("one byte too long");
        assert!(refused.contains("longer than 100 bytes"), "{refused}");
        let of_alpha_1 = smallest_room(&folder(Stage::Alpha(1)), &longer);
        assert_eq!(of_alpha_1.map(|(room, _)| room), Ok(21));
    }
}
