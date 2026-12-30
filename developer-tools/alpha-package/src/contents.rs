//! The package's files, put together from what a build made.
//!
//! Everything is in one folder, so that a system which unpacks a ZIP file where it lies leaves
//! one thing beside it. The names are fixed here, because the launcher, the first page and the
//! tests all say them.

use crate::launcher::{self, Texts};
use crate::manifest::{self, Identity};
use crate::notices;
use crate::zip::{self, Entry};

/// The folder that holds the boot partition's files.
pub const BOOT_FOLDER: &str = "boot";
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
}

impl Label {
    /// How the package's two names end.
    const fn ending(self) -> &'static str {
        match self {
            Self::NotForPublication => "-not-for-publication",
            Self::Unmarked => "",
        }
    }

    /// START-HERE.txt's second line.
    #[must_use]
    pub const fn heading(self) -> &'static str {
        match self {
            Self::NotForPublication => "A development snapshot, not for publication",
            Self::Unmarked => "A development snapshot",
        }
    }

    /// How the first line of the package's list ends, after the name, the version and the build.
    #[must_use]
    pub const fn listed(self) -> &'static str {
        match self {
            Self::NotForPublication => "a development snapshot that is not for publication",
            Self::Unmarked => "a development snapshot",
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

/// The package's ZIP file, whose folder is `folder`.
///
/// # Errors
///
/// [`zip::Error`], for a file's name that some system would not unpack where another does.
pub fn write(parts: &Parts, folder: &str) -> Result<Vec<u8>, zip::Error> {
    zip::write(&below(folder, &files(parts)))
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
                stops: crate::launcher::EXAMPLE_STOPS,
            },
            boot: vec![file("EFI/BOOT/BOOTX64.EFI", b"loader")],
            test_disk: b"disk".into(),
            network: vec![file("initramfs.tar", b"tar")],
            licences: vec![file("LICENSE-MIT", b"mit")],
        }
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
        let mut changed = [(); 6].map(|()| parts());
        changed[0].boot[0].bytes[0] ^= 1;
        changed[1].test_disk[0] ^= 1;
        changed[2].network[0].bytes[0] ^= 1;
        changed[3].licences[0].bytes[0] ^= 1;
        changed[4].identity.commit.push('0');
        changed[5].texts.version.push('0');
        for parts in &changed {
            assert_ne!(write(parts, "p").unwrap(), zip);
        }
        assert_eq!(write(&parts(), "p").unwrap(), zip);
    }
}
