//! The package's files, put together from what a build made.
//!
//! Everything is in one folder, so that a system which unpacks a ZIP file where it lies leaves
//! one thing beside it. The names are fixed here, because the launcher, the first page and the
//! tests all say them.

use std::fmt;

use crate::launcher::{self, Texts};
use crate::manifest::{self, Identity};
use crate::notices;
use crate::zip::{self, Entry};

/// The folder that holds the boot partition's files.
pub const BOOT_FOLDER: &str = "boot";
/// The program that a person types into, named from the boot partition's root (ADR-0002 Amendment 8, F1).
pub const PROGRAM: &str = "EFI/INTUENCE/FIRST.PROGRAM";
/// What [`BOOT_FOLDER`] holds, named from the boot partition's root: the loader, the kernel and the one program, each
/// once and spelled like this, and nothing else (ADR-0021 Amendment 2, P1).
const BOOT_FILES: [&str; 3] = ["EFI/BOOT/BOOTX64.EFI", "EFI/INTUENCE/KERNEL.VNBF", PROGRAM];
/// The first bytes of every native image, whatever its name (`docs/spec/VNBF.md` §4.2, `magic`).
const NATIVE_IMAGE: [u8; 8] = *b"\x89VNBF\r\n\x1a";
/// The disk the storage proofs read and write.
pub const TEST_DISK: &str = "test-disk.img";
/// The folder QEMU's own network serves files from.
pub const NETWORK_FOLDER: &str = "net";
/// The folder, made at the first start, for what the machine writes to.
pub const RUN_FOLDER: &str = "run";
/// The firmware's variables, in [`RUN_FOLDER`].
pub const FIRMWARE_VARIABLES: &str = "firmware-variables.fd";
/// Where the start file says, in [`RUN_FOLDER`], which file it copied to [`FIRMWARE_VARIABLES`]: QEMU's own template,
/// or the package's one store (TASKS item 389).
pub const FIRMWARE_VARIABLES_FROM: &str = "firmware-variables-from.txt";
/// The folder of the package's one store for the firmware's variables, for a QEMU that has no template of its own for
/// x86-64, as QEMU 11.2 has none (TASKS item 389). It is copied, never written to.
pub const EMPTY_STORES: &str = "firmware-variables";

/// The name of the package's store of `size` bytes, in [`EMPTY_STORES`]: its size in KiB (the HCI Architect's names of
/// 2026-12-19, short enough for the ZIP's limit under the package's folder; TASKS item 389).
#[must_use]
pub fn empty_store(size: u64) -> String {
    format!("{}k.fd", size / 1024)
}

/// QEMU 11.1.3's own empty template for its x86-64 firmware's variables, `edk2-i386-vars.fd`: a formatted variable
/// store that EDK2's build made, with no variable in it, carried as EDK2's data under BSD-2-Clause-Patent
/// (`edk2/NOTICE.md`, `edk2/LICENSE`; TASKS item 389, choice 2b). The firmware does not start from an erased store, so
/// the package carries this one.
const STORE: &[u8] = include_bytes!("../edk2/edk2-i386-vars.fd");

/// [`STORE`]'s SHA-256: that of QEMU 11.1.3's own file, which CI's build of that QEMU compared byte for byte until the
/// pin moved (`edk2/NOTICE.md`; TASKS item 379). `package-test` checks it again in the package.
pub const STORE_SHA256: &str = "5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e";

/// The package's one store: its bytes, as the package carries them and `xtask`'s boots are given them. The controls of
/// TASKS item 389's turn change this one line, and nothing else.
fn store() -> Vec<u8> {
    STORE.to_vec()
}

/// The store that a firmware code file of `code` bytes needs, by [`launcher::FIRMWARE_LAYOUT`], or `None` for any other
/// length, which the package carries no store for: the store `xtask`'s boots are given where QEMU has no template
/// (TASKS item 389).
#[must_use]
pub fn empty_store_bytes(code: u64) -> Option<Vec<u8>> {
    launcher::store_size(code).map(|_| store())
}

/// The package's one store, named from its folder.
fn empty_stores() -> Vec<Entry> {
    vec![Entry {
        name: format!(
            "{EMPTY_STORES}/{}",
            empty_store(launcher::FIRMWARE_LAYOUT.1)
        ),
        bytes: store(),
        executable: false,
    }]
}
/// The record of the last start: what the machine said on its serial port.
pub const LOG: &str = "intuence-log.txt";
/// The record of the start before that.
pub const LOG_BEFORE: &str = "intuence-log-before.txt";

/// What a package says of its publication. The ends of its two names, START-HERE.txt's second line and the first line of
/// its list are all given here for one answer, so they cannot disagree (TASKS item 403).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// That it is not for publication.
    NotForPublication,
    /// Nothing.
    Unmarked,
    /// That it is for our own typing tests: the package around the typing program's twin, which nobody else gets (TASKS
    /// item 444).
    TypingTests,
}

impl Label {
    /// How the package's two names end.
    const fn ending(self) -> &'static str {
        match self {
            Self::NotForPublication => "-not-for-publication",
            Self::Unmarked => "",
            Self::TypingTests => "-typing-tests",
        }
    }

    /// START-HERE.txt's second line.
    #[must_use]
    pub const fn heading(self) -> &'static str {
        match self {
            Self::NotForPublication => "A development snapshot, not for publication",
            Self::Unmarked => "A development snapshot",
            Self::TypingTests => {
                "A test build for our own typing tests. It is not for anybody else."
            }
        }
    }

    /// How the first line of the package's list ends, after the name, the version and the build.
    #[must_use]
    pub const fn listed(self) -> &'static str {
        match self {
            Self::NotForPublication => "a development snapshot that is not for publication",
            Self::Unmarked => "a development snapshot",
            Self::TypingTests => "a test build for our own typing tests, not for anybody else",
        }
    }
}

/// What a build made, for [`write`].
#[derive(Clone, Debug)]
pub struct Parts {
    /// The release, and what it was built from.
    pub identity: Identity,
    /// What the files for the person say.
    pub texts: Texts,
    /// The boot partition's files, named from its root.
    pub boot: Vec<Entry>,
    /// The test disk's image.
    pub test_disk: Vec<u8>,
    /// The files QEMU's own network serves.
    pub network: Vec<Entry>,
    /// This project's licences, by the names they have in the repository.
    pub licences: Vec<Entry>,
    /// The text of the `Cargo.lock` that the package was built with, by which its program is asked what notices it owes
    /// ([`notices::check`]; TASKS item 444). It isn't a file of the package.
    pub lock: String,
}

/// The name of the package's ZIP file, without the ending. It says which version and commit it is,
/// and what `label` says of its publication (the ruling of 2026-12-03, §10; TASKS item 403).
#[must_use]
pub fn name(product: &str, version: &str, commit: &str, label: Label) -> String {
    named(product, version, commit, label)
}

/// The name of the folder in it. It says the same, but `word` for the version: which alpha it is, or that it is none
/// (TASKS item 393). Every file's name in the ZIP stands under it, so the version, which can be longer, is not in it.
/// The commit is, so that two builds unpacked in one place are two folders.
#[must_use]
pub fn folder(product: &str, word: &str, commit: &str, label: Label) -> String {
    named(product, word, commit, label)
}

/// `which` between the product's name and the first 12 digits of `commit`, and `label`'s ending, as [`name`] and
/// [`folder`] have it.
fn named(product: &str, which: &str, commit: &str, label: Label) -> String {
    let product = product.to_ascii_lowercase().replace(' ', "-");
    let commit = commit.get(..12).unwrap_or(commit);
    format!("{product}-{which}-{commit}{}", label.ending())
}

/// `entries`, each in `folder`.
fn below(folder: &str, entries: &[Entry]) -> Vec<Entry> {
    entries
        .iter()
        .map(|entry| Entry {
            name: format!("{folder}/{}", entry.name),
            ..entry.clone()
        })
        .collect()
}

/// The package's files, named from its folder, the manifest first.
#[must_use]
pub fn files(parts: &Parts) -> Vec<Entry> {
    let mut entries = launcher::write(&parts.texts);
    entries.extend(below(BOOT_FOLDER, &parts.boot));
    entries.push(Entry {
        name: TEST_DISK.into(),
        bytes: parts.test_disk.clone(),
        executable: false,
    });
    entries.extend(below(NETWORK_FOLDER, &parts.network));
    entries.extend(empty_stores());
    entries.extend_from_slice(&parts.licences);
    entries.push(Entry {
        name: notices::NAME.into(),
        bytes: notices::write().into_bytes(),
        executable: false,
    });
    let manifest = manifest::write(&parts.identity, &entries);
    // First in the file, as APPNOTE §4.1.11 advises for a manifest.
    entries.insert(
        0,
        Entry {
            name: manifest::NAME.into(),
            bytes: manifest.into_bytes(),
            executable: false,
        },
    );
    entries
}

/// Why there is no package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The ZIP file could not be made.
    Zip(zip::Error),
    /// Its boot folder doesn't hold the loader, the kernel and the one program, each once, or another native image is in
    /// the package.
    Boot(String),
    /// Its notices lack one that its program owes, or nobody can say which ones it owes.
    Notice(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zip(error) => write!(f, "{error}"),
            Self::Boot(what) => write!(f, "{what} (ADR-0021 Amendment 2, P1; TASKS item 444)"),
            Self::Notice(what) => write!(f, "{what} (ADR-0024 T2 and T4; TASKS item 444)"),
        }
    }
}

impl std::error::Error for Error {}

/// The package's ZIP file, whose folder is `folder`.
///
/// Its files are held to the one program first, and its notices to that program, in the bytes that go into the ZIP file.
/// So no package can leave this library that has a second program, or that owes a notice and lacks it.
///
/// # Errors
///
/// [`Error`]: a boot folder that holds too much or too little, a native image in another place, a notice that is missing,
/// or a file's name that some system would not unpack where another does.
pub fn write(parts: &Parts, folder: &str) -> Result<Vec<u8>, Error> {
    let files = files(parts);
    holds_one_program(&files)?;
    owes_nothing(&files, &parts.lock)?;
    zip::write(&below(folder, &files)).map_err(Error::Zip)
}

/// Fails if `files`, a package's, don't have each of [`BOOT_FILES`] once, have another file in the boot folder, or have a
/// native image anywhere else.
///
/// The loader reads the kernel and [`PROGRAM`] by their names, so no other program would ever start. But it would be in a
/// tester's hands, and nobody would have asked it what notices it owes.
fn holds_one_program(files: &[Entry]) -> Result<(), Error> {
    let of_boot = |name: &str| {
        let below = name.strip_prefix(BOOT_FOLDER)?.strip_prefix('/')?;
        Some(BOOT_FILES.contains(&below))
    };
    for file in files {
        match of_boot(&file.name) {
            Some(true) => {}
            Some(false) => {
                return Err(Error::Boot(format!(
                    "the package has {}, which is none of its three boot files",
                    file.name
                )));
            }
            None if file.bytes.starts_with(&NATIVE_IMAGE) => {
                return Err(Error::Boot(format!(
                    "the package has a native image outside its boot folder: {}",
                    file.name
                )));
            }
            None => {}
        }
    }
    for name in BOOT_FILES.map(|name| format!("{BOOT_FOLDER}/{name}")) {
        let count = files.iter().filter(|file| file.name == name).count();
        if count != 1 {
            return Err(Error::Boot(format!(
                "the package has {name} {count} times, and not once"
            )));
        }
    }
    Ok(())
}

/// Fails if `files`, a package's, have a program and the notices among them lack one that it owes.
fn owes_nothing(files: &[Entry], lock: &str) -> Result<(), Error> {
    let of = |name: &str| files.iter().find(|file| file.name == name);
    let Some(program) = of(&format!("{BOOT_FOLDER}/{PROGRAM}")) else {
        return Ok(());
    };
    let text = of(notices::NAME).map_or(&[][..], |file| file.bytes.as_slice());
    notices::check(&String::from_utf8_lossy(text), &program.bytes, lock).map_err(Error::Notice)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, bytes: &[u8]) -> Entry {
        Entry {
            name: name.into(),
            bytes: bytes.into(),
            executable: false,
        }
    }

    fn parts() -> Parts {
        Parts {
            identity: Identity {
                release: "The system 1.2.3, build 0".into(),
                commit: "0123456789abcdef".into(),
                compiler: "rustc 9".into(),
            },
            texts: Texts {
                name: "The System".into(),
                version: "Alpha 1 (1.2.3-alpha.1)".into(),
                snapshot: ", a development snapshot".into(),
                label: Label::Unmarked,
                limits: vec!["Never use it.".into()],
                result: "The result: ".into(),
                passed: "All passed.".into(),
                expected: "as expected.".into(),
                parts: "The parts: ".into(),
                verdict: "result: ".into(),
                last_line: "the end".into(),
                late: "came late".into(),
                picture: "picture: ".into(),
                taken_back: "taken back".into(),
                timer_wrong: ": the timer is wrong".into(),
                too_little: "too little memory: ".into(),
                too_little_at_most: " MiB at most, and the checks need ".into(),
                too_little_free: " MiB free as the checks began, and they need ".into(),
                unmeasured: "not measured: ".into(),
                unmeasured_text: vec!["It was not measured.".into()],
                empty: "nothing to test: ".into(),
                unchecked: "not checked: ".into(),
                keys_came: "the keys (they came)".into(),
                again: "Start again.".into(),
                report: "Report it.".into(),
                again_text: vec!["If it's you, start again.".into()],
                program: crate::launcher::EXAMPLE_PROGRAM,
                lost: crate::launcher::EXAMPLE_LOST,
                stops: crate::launcher::EXAMPLE_STOPS,
            },
            boot: vec![
                file("EFI/BOOT/BOOTX64.EFI", b"loader"),
                file("EFI/INTUENCE/KERNEL.VNBF", b"kernel"),
                // The font is in it, so that the notices can be held to it.
                file(PROGRAM, &[b"code".as_slice(), &read(FONT)].concat()),
            ],
            test_disk: b"disk".into(),
            network: vec![file("initramfs.tar", b"tar")],
            licences: vec![file("LICENSE-MIT", b"mit")],
            lock: String::from_utf8(read("Cargo.lock")).unwrap(),
        }
    }

    const FONT: &str = "assets/fonts/noto-sans/NotoSans-Regular.ttf";

    /// A file of the repository, by its name there.
    fn read(name: &str) -> Vec<u8> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::read(root.join(name)).expect(name)
    }

    /// Alpha 2's package holds one program and no other. Each way to break that has its own words, and leaves no ZIP file:
    /// one of the three boot files missing or there twice, another file beside them, under whatever name, and a native
    /// image in another place of the package.
    #[test]
    fn a_package_has_the_loader_the_kernel_one_program_and_no_other() {
        // `with` says what the made-up package has or lacks.
        let refused = |with: &str, change: &dyn Fn(&mut Parts)| {
            let mut parts = parts();
            change(&mut parts);
            match write(&parts, "p") {
                Err(Error::Boot(what)) => what,
                Err(other) => panic!("{with}: refused for something else: {other}"),
                Ok(_) => panic!("{with}: a package is made"),
            }
        };
        for (at, name) in BOOT_FILES.iter().enumerate() {
            let count = |times| format!("the package has boot/{name} {times} times, and not once");
            let missing = refused(&format!("no {name}"), &|parts| drop(parts.boot.remove(at)));
            assert_eq!(missing, count(0));
            let twice = refused(&format!("{name} twice"), &|parts| {
                parts.boot.push(parts.boot[at].clone());
            });
            assert_eq!(twice, count(2));
        }
        for name in [
            "EFI/INTUENCE/SECOND.PROGRAM",
            "EFI/INTUENCE/first.program",
            "EFI/BOOT/FIRST.PROGRAM",
            "FIRST.PROGRAM",
            "readme.txt",
        ] {
            let another = refused(name, &|parts| parts.boot.push(file(name, b"another")));
            let words = "which is none of its three boot files";
            assert_eq!(another, format!("the package has boot/{name}, {words}"));
        }
        let image = [&NATIVE_IMAGE[..], b"a program"].concat();
        let served = refused("an image that is served", &|parts| {
            parts.network.push(file("notes.txt", &image));
        });
        let beside = refused("an image beside the licences", &|parts| {
            parts.licences.push(file("SECOND.PROGRAM", &image));
        });
        let words = "the package has a native image outside its boot folder:";
        assert_eq!(served, format!("{words} net/notes.txt"));
        assert_eq!(beside, format!("{words} SECOND.PROGRAM"));
        // In its own place the program is a native image, and taken.
        let mut real = parts();
        real.boot[2].bytes = [&image[..], &read(FONT)].concat();
        assert!(write(&real, "p").is_ok());
    }

    /// [`PROGRAM`] is where the loader looks for it. A program under another name would never start, and nobody would
    /// ask it what notices it owes.
    #[test]
    fn the_program_s_name_is_the_one_that_the_loader_reads() {
        let loader =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boot/uefi/src/program.rs");
        let loader = std::fs::read_to_string(loader).expect("the loader's file");
        let path = format!("\\{}", PROGRAM.replace('/', "\\"));
        let line = format!("pub const PATH: &str = {path:?};");
        assert_eq!(loader.lines().filter(|&said| said == line).count(), 1);
    }

    /// No ZIP file is made whose program owes a notice that isn't in it (TASKS item 444). With a real lock file and the
    /// font in the program it is made, and the notices in it have both entries. Without the font the program links the
    /// reader of fonts and nobody can say whose notice it owes, and with the notices cut short one is named.
    #[test]
    fn a_package_that_owes_a_notice_is_not_made() {
        let good = parts();
        assert!(write(&good, "p").is_ok());

        let mut without = good.clone();
        assert_eq!(without.boot[2].name, PROGRAM);
        without.boot[2].bytes = b"code".into();
        let Err(Error::Notice(what)) = write(&without, "p") else {
            panic!("a program without a font is taken");
        };
        assert!(what.contains("Noto Sans isn't found"), "{what}");
        let no_lock = Parts {
            lock: String::new(),
            ..good.clone()
        };
        let Err(Error::Notice(what)) = write(&no_lock, "p") else {
            panic!("a program that nobody can ask about is taken");
        };
        assert_eq!(what, "Cargo.lock doesn't have typing-program");

        let mut files = files(&good);
        assert_eq!(owes_nothing(&files, &good.lock), Ok(()));
        let notices = files.iter_mut().find(|file| file.name == notices::NAME);
        let notices = &mut notices.expect("the notices").bytes;
        notices.truncate(notices.len() / 2);
        let refused = owes_nothing(&files, &good.lock);
        assert!(
            matches!(&refused, Err(Error::Notice(what)) if what.starts_with("THIRD-PARTY.txt lacks the notice for ")),
            "{refused:?}"
        );
    }

    #[test]
    fn the_name_says_the_commit_and_that_it_is_not_published() {
        let labelled = |label| name("The System", "1.2.3-dev", "0123456789abcdef", label);
        assert_eq!(
            labelled(Label::NotForPublication),
            "the-system-1.2.3-dev-0123456789ab-not-for-publication"
        );
        let unmarked = labelled(Label::Unmarked);
        assert_eq!(unmarked, "the-system-1.2.3-dev-0123456789ab");
        let tests = labelled(Label::TypingTests);
        assert_eq!(tests, "the-system-1.2.3-dev-0123456789ab-typing-tests");
    }

    #[test]
    fn the_folder_s_name_says_the_same_with_a_word_for_the_version() {
        let labelled = |label| folder("The System", "alpha-1", "0123456789abcdef", label);
        assert_eq!(
            labelled(Label::NotForPublication),
            "the-system-alpha-1-0123456789ab-not-for-publication"
        );
        let unmarked = labelled(Label::Unmarked);
        assert_eq!(unmarked, "the-system-alpha-1-0123456789ab");
        let tests = labelled(Label::TypingTests);
        assert_eq!(tests, "the-system-alpha-1-0123456789ab-typing-tests");
    }

    /// The three kinds of package are told apart by each of the three places that say what one is. The words of the first
    /// two are what they were before there was a third (TASKS item 444).
    #[test]
    fn each_label_has_words_of_its_own_in_every_place() {
        let labels = [
            Label::NotForPublication,
            Label::Unmarked,
            Label::TypingTests,
        ];
        assert_eq!(
            labels.map(|label| (label.ending(), label.heading(), label.listed())),
            [
                (
                    "-not-for-publication",
                    "A development snapshot, not for publication",
                    "a development snapshot that is not for publication",
                ),
                ("", "A development snapshot", "a development snapshot"),
                (
                    "-typing-tests",
                    "A test build for our own typing tests. It is not for anybody else.",
                    "a test build for our own typing tests, not for anybody else",
                ),
            ]
        );
    }

    /// The names in the central directory, in order, read by their place in each record.
    fn names(zip: &[u8]) -> Vec<String> {
        let end = zip.len() - 22;
        let long = |at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
        let mut at = long(end + 16);
        let mut names = Vec::new();
        while at < end {
            let length = usize::from(u16::from_le_bytes(
                zip[at + 28..at + 30].try_into().unwrap(),
            ));
            names.push(String::from_utf8(zip[at + 46..at + 46 + length].into()).unwrap());
            at += 46 + length;
        }
        names
    }

    #[test]
    fn every_file_is_in_the_one_folder_and_the_manifest_is_first() {
        let zip = write(&parts(), "p").unwrap();
        assert_eq!(
            names(&zip),
            [
                "p/MANIFEST.txt",
                "p/START-HERE.txt",
                "p/start.cmd",
                "p/start.sh",
                "p/boot/EFI/BOOT/BOOTX64.EFI",
                "p/boot/EFI/INTUENCE/KERNEL.VNBF",
                "p/boot/EFI/INTUENCE/FIRST.PROGRAM",
                "p/test-disk.img",
                "p/net/initramfs.tar",
                "p/firmware-variables/528k.fd",
                "p/LICENSE-MIT",
                "p/THIRD-PARTY.txt",
            ]
        );
        // The manifest names every other file, by its name below the folder.
        let text = String::from_utf8_lossy(&zip);
        for name in &names(&zip)[1..] {
            let line = format!("  {}\n", name.strip_prefix("p/").unwrap());
            assert!(text.contains(&line), "{line:?}");
        }
    }

    /// TASKS item 389, choice 2b: the store is QEMU 11.1.3's `edk2-i386-vars.fd`, byte for byte, which the pin of its
    /// SHA-256 holds. THIRD-PARTY.txt says the package's file "is" that file (`notices::write`) because of this pin: if
    /// the pin ever changes to bytes of our own making, that sentence becomes "made from QEMU 11.1.3's
    /// edk2-i386-vars.fd". 126 of its 540,672 bytes are not 0xFF, in 6 runs, and `_FVH` is at offset 40.
    #[test]
    fn the_store_is_qemu_11_1_3_s_own_template() {
        assert_eq!(STORE.len(), 540_672);
        assert_eq!(STORE.len() as u64, launcher::FIRMWARE_LAYOUT.1);
        assert_eq!(manifest::sha256(STORE), STORE_SHA256);
        let runs = STORE
            .iter()
            .zip(STORE.iter().skip(1))
            .filter(|&(&before, &now)| before == 0xFF && now != 0xFF)
            .count()
            + usize::from(STORE[0] != 0xFF);
        assert_eq!(STORE.iter().filter(|&&b| b != 0xFF).count(), 126);
        assert_eq!(runs, 6);
        assert_eq!(&STORE[40..44], b"_FVH");
    }

    /// TASKS item 389: the package carries one store, named by the HCI Architect, QEMU 11.1.3's template, listed in
    /// the manifest like every other file; the one xtask's boots are given is the same bytes, and no other code length
    /// has one, the README's 1 and 2 MB layouts included.
    #[test]
    fn the_package_s_one_store_is_the_template() {
        let files = files(&parts());
        let stores: Vec<&Entry> = files
            .iter()
            .filter(|file| file.name.starts_with("firmware-variables/"))
            .collect();
        let named: Vec<(&str, usize)> = stores
            .iter()
            .map(|file| (file.name.as_str(), file.bytes.len()))
            .collect();
        assert_eq!(named, [("firmware-variables/528k.fd", 540_672)]);
        assert_eq!(manifest::sha256(&stores[0].bytes), STORE_SHA256);
        assert!(!stores[0].executable);
        let manifest = String::from_utf8(files[0].bytes.clone()).unwrap();
        assert!(manifest.contains("  firmware-variables/528k.fd\n"));
        assert_eq!(
            empty_store_bytes(launcher::FIRMWARE_LAYOUT.0).as_ref(),
            Some(&stores[0].bytes)
        );
        for other in [
            917_504,
            1_966_080,
            3_653_632 - 4096,
            3_653_632 + 4096,
            3_653_633,
            0,
        ] {
            assert_eq!(empty_store_bytes(other), None, "{other}");
        }
    }

    #[test]
    fn a_changed_byte_in_any_part_changes_the_package() {
        let zip = write(&parts(), "p").unwrap();
        let mut changed = [(); 8].map(|()| parts());
        changed[0].boot[0].bytes[0] ^= 1;
        changed[1].boot[1].bytes[0] ^= 1;
        changed[2].boot[2].bytes[0] ^= 1;
        changed[3].test_disk[0] ^= 1;
        changed[4].network[0].bytes[0] ^= 1;
        changed[5].licences[0].bytes[0] ^= 1;
        changed[6].identity.commit.push('0');
        changed[7].texts.version.push('0');
        for parts in &changed {
            assert_ne!(write(parts, "p").unwrap(), zip);
        }
        assert_eq!(write(&parts(), "p").unwrap(), zip);
    }
}
