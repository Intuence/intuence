//! The files beside the workflows that say what a job's commands do (TASKS item 437), held by
//! their SHA-256.
//!
//! - **[`KNOWN`]: what `cargo xtask` is.** Cargo's alias, the toolchain that runs it, and the script
//!   that installs it before a gate runs. With another one of these `check` could pass and run no
//!   gate. So the last job's judge asks it of the commit too, and a change takes two pull requests:
//!   the first adds the next file's SHA-256 to the list, and the second changes the file and takes
//!   the old one away.
//! - **[`SCRIPTS`]: every file under `.github/ci/`.** The gate alone asks it, so one pull request
//!   changes a script and its line.
//! - **[`NAMES`]: four names that cargo, rustup or git obeys in whichever folder they stand.** No
//!   file has one of them but those of [`KNOWN`].
//!
//! Not held: the two `Cargo.toml` that say what the package `xtask` is, the root's and its own, and
//! xtask's code. The judge names a change of the first two ([`super::ran`]).

use std::path::Path;

use super::tree::{self, File};
use crate::Result;
use crate::reproducible::{hex, sha256};

/// Each file that says what `cargo xtask` is, with the SHA-256 it may have. A file without any has
/// to be there and to be an ordinary one. What `.cargo/userspace.toml` may hold is said in
/// `build_settings.rs`: flag lists for targets and nothing else, and no flag that names overflow
/// checks or debug assertions. The ring-3 builds alone are given it.
const KNOWN: &[(&str, &[&str])] = &[
    (
        ".cargo/config.toml",
        &["cee0792d030919384cf01f220ebb089d3d97750d02c4b65b5da7013cff08d840"],
    ),
    (".cargo/userspace.toml", &[]),
    (
        ".github/ci/install-rust.sh",
        &["3af77027ae31f205387e580782e1f7d057f7ba1259bafe58a4519b4ca3203fb9"],
    ),
    (
        "rust-toolchain.toml",
        &["0cf6038a90dbd0c28dc31e2b43d4d91086d07f05fdf49fb97f30f0664ed7c8d4"],
    ),
];

/// Four names of files and folders that cargo, rustup or git obeys wherever they stand. Rustup
/// reads the older `rust-toolchain` before the newer one, and with a `.gitattributes` a file in
/// the folder may be another text than the commit holds.
const NAMES: &[&str] = &[
    ".cargo",
    ".gitattributes",
    "rust-toolchain",
    "rust-toolchain.toml",
];

const SCRIPTS_FOLDER: &str = ".github/ci/";

/// Every file under [`SCRIPTS_FOLDER`], as `shasum -a 256` writes its line there. Whoever changes a
/// script changes its line in the same pull request: the refusal prints it.
const SCRIPTS: &[&str] = &[
    "550f1d5540082df48ad67641d07bbfd500af31ca4c1bf67da044ee5f9dc446bf  apt-ubuntu.sh",
    "3ca9ba40c25bc5bbf2ac74e6a2c9f4016ba3baaa16191ed992fa7d8009c8ba0f  boot-step-durations.sh",
    "8f6c13e01ebcafae46b81f80d683efe25ef8041a53ef1d65908133ac4d8abd85  checkout-unchanged.sh",
    "e822bea169d625e67bb126e42fc93fff41c238c804c921ccce91d33be66463b2  enable-kvm.sh",
    "7b20bacb75eabf7972b7f6b5bf35037b6706b9ef32c6b0733e57efefbcbc8f76  install-cargo-deny.sh",
    "dd83daef7ee525ade3fe305ff6db36299974b425895d612dd6496efbcca95788  install-cargo-fuzz.sh",
    "f4e075332ccb9942a8516499b6f1d5539605a7ed5575db706ba2e6e541366c0c  install-cargo-vet.sh",
    "120f54d5a3a6d8f3a05512f7a392e19a52b9b725b83def43be3eb68392ccee7c  install-kani.sh",
    "3a36c427aa5d1031724186d8b580c85dabd6e80c4272a6a7c6640120df890e86  install-qemu-windows.sh",
    "084d77f7218f218ab079310f4b677a1e8c468120ce69d42802e08f5574a76b0f  install-qemu.sh",
    "3af77027ae31f205387e580782e1f7d057f7ba1259bafe58a4519b4ca3203fb9  install-rust.sh",
    "b9289c52e363532414f44dc0e891f7fa3251a4c723fabad6c26f0ea6ae9aedae  install-verus.sh",
    "fe8f6db7d11ef845c377b723fa7448c626911caa473121c49c0b5c694b2645dd  last-passed.sh",
    "6b0a65afb38475a490d51cac10b5ed6b29e3c8a37e48e8c7e12dea63ace9c852  merge-rule.sh",
    "8603d017e03cb07536f301c03cc58d4798da40f99af22134d67b1b65665be4a9  package-test.sh",
    "7f259d8d700b8c82042ec8757a10840bff41e0dc76eef3a1d1bb73bc5b46da32  processor-coverage.sh",
    "504e4265a57c40a8603831093d2e5a4b40eff657b73036140f6cd63454b21295  processor-report.sh",
    "14e6f381876a1c3278994acb1159aacc645a81c39d2f7c25e7bde865d4890d4d  qemu-inputs.sh",
    "7717306dd95188b71fccef220713cef11e444e57b748df37097342901e1f85d4  qemu-no-network.sh",
    "b2aaf69e16e3be0417e163be0c81518bd15146da268fea7900a65a8970b5f0b2  verus.sh",
];

/// How many files [`SCRIPTS`] holds.
pub(super) fn scripts() -> usize {
    SCRIPTS.len()
}

/// Whether `path` is one of [`KNOWN`].
pub(super) fn is_known(path: &str) -> bool {
    KNOWN.iter().any(|(known, _)| *known == path)
}

/// Whether a file or folder of [`NAMES`] stands in `path`, capitals or not: a Mac and Windows make
/// no difference between them.
pub(super) fn is_named(path: &str) -> bool {
    path.split('/')
        .any(|part| NAMES.iter().any(|name| part.eq_ignore_ascii_case(name)))
}

/// The files of [`KNOWN`] that stand in the folder `root`.
pub(super) fn from_folder(root: &Path) -> Result<Vec<File>> {
    KNOWN
        .iter()
        .filter(|(path, _)| root.join(path).symlink_metadata().is_ok())
        .map(|(path, _)| tree::one(root, path))
        .collect()
}

/// Which of `paths`, those of the whole tree, are of [`NAMES`] and not of [`KNOWN`].
pub(super) fn name_problems<'a>(paths: impl Iterator<Item = &'a str>) -> Vec<String> {
    paths
        .filter(|path| is_named(path) && !is_known(path))
        .map(|path| {
            format!(
                "{path:?} is a file that cargo, rustup or git would obey, and that the merge rule \
                 doesn't know"
            )
        })
        .collect()
}

/// What in `files`, those of [`KNOWN`] that there are, is not as the list says.
pub(super) fn known_problems(files: &[File]) -> Vec<String> {
    let mut problems = Vec::new();
    for (path, hashes) in KNOWN {
        let Some(file) = files.iter().find(|file| file.path == *path) else {
            problems.push(format!("{path} is not there"));
            continue;
        };
        match &file.holds {
            Err(what) => problems.push(format!("{path} isn't an ordinary file: it is {what}")),
            Ok(bytes) => {
                let hash = hex(&sha256(bytes), "");
                if !hashes.is_empty() && !hashes.contains(&hash.as_str()) {
                    problems.push(format!(
                        "{path} isn't the file that the merge rule knows: its SHA-256 is {hash} \
                         (KNOWN in developer-tools/xtask/src/merge_rule/fixed.rs)"
                    ));
                }
            }
        }
    }
    problems
}

/// What in `files`, those under `.github/`, is not as [`SCRIPTS`] says.
pub(super) fn script_problems(files: &[File]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut there = Vec::new();
    for File { path, holds } in files {
        let Some(name) = path.strip_prefix(SCRIPTS_FOLDER) else {
            continue;
        };
        there.push(name);
        // What is no ordinary file is refused with the rest of the folder.
        let Ok(bytes) = holds else { continue };
        let line = format!("{}  {name}", hex(&sha256(bytes), ""));
        if !SCRIPTS.contains(&line.as_str()) {
            problems.push(format!(
                "{path} isn't the script that SCRIPTS knows (developer-tools/xtask/src/merge_rule/fixed.rs); \
                 its line there would be \"{line}\""
            ));
        }
    }
    for line in SCRIPTS {
        let name = name_of(line);
        if !there.contains(&name) {
            problems.push(format!(
                "{SCRIPTS_FOLDER}{name} is not there, and SCRIPTS has it (developer-tools/xtask/src/merge_rule/fixed.rs)"
            ));
        }
    }
    problems
}

/// The name in `line`, one of [`SCRIPTS`].
fn name_of(line: &'static str) -> &'static str {
    line.split_once("  ").map_or(line, |(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::super::forms::told;
    use super::*;
    use crate::{documents, repo_root};

    const OTHER: &str = "isn't the file that the merge rule knows: its SHA-256 is ";
    const SCRIPT: &str = "isn't the script that SCRIPTS knows";

    #[test]
    fn today_s_files_are_as_the_lists_say() {
        let root = repo_root();
        assert_eq!(
            known_problems(&from_folder(&root).unwrap()),
            Vec::<String>::new()
        );
        let github = tree::from_folder(&root).unwrap();
        assert_eq!(script_problems(&github), Vec::<String>::new());
        if let Some(paths) = documents::tracked_paths(&root).unwrap() {
            assert_eq!(
                name_problems(paths.iter().map(String::as_str)),
                Vec::<String>::new()
            );
            // The look sees the hidden names at all.
            assert!(paths.iter().filter(|path| is_named(path)).count() >= 3);
        }
    }

    #[test]
    fn each_line_of_the_lists_is_a_whole_hash_and_each_name_stands_once() {
        let whole = |hash: &str| {
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        for (path, hashes) in KNOWN {
            assert!(hashes.iter().all(|hash| whole(hash)), "{path}");
        }
        let mut names: Vec<&str> = SCRIPTS.iter().map(|line| name_of(line)).collect();
        assert!(
            SCRIPTS
                .iter()
                .all(|line| line.split_once("  ").is_some_and(|(hash, _)| whole(hash)))
        );
        names.dedup();
        assert!(
            names.is_sorted() && names.len() == SCRIPTS.len(),
            "{names:?}"
        );
    }

    #[test]
    fn a_byte_more_a_link_and_a_file_that_is_gone_are_refused() {
        let files = from_folder(&repo_root()).unwrap();
        assert_eq!(files.len(), KNOWN.len());
        for (at, (path, hashes)) in KNOWN.iter().enumerate() {
            let mut changed = files.clone();
            changed[at].holds.as_mut().unwrap().push(b'\n');
            let found = known_problems(&changed);
            if hashes.is_empty() {
                assert_eq!(found, Vec::<String>::new());
            } else {
                assert!(
                    found.len() == 1 && found[0].starts_with(path) && found[0].contains(OTHER),
                    "{found:#?}"
                );
            }
            changed[at].holds = Err("a link");
            told(&known_problems(&changed), &["isn't an ordinary file"], path);
            changed.remove(at);
            told(&known_problems(&changed), &[" is not there"], path);
        }
    }

    #[test]
    fn a_name_that_cargo_rustup_or_git_obeys_is_refused_in_any_folder() {
        for path in [
            ".cargo/config",
            ".cargo/bin/x",
            ".cargo",
            ".Cargo/config.toml",
            "framekernel/.cargo/config.toml",
            "rust-toolchain",
            "Rust-Toolchain.toml",
            "developer-tools/rust-toolchain.toml",
            ".gitattributes",
            "docs/adr/.gitattributes",
        ] {
            let found = name_problems([path].into_iter());
            assert!(
                found.len() == 1 && found[0].contains("that cargo, rustup or git would obey"),
                "{path}: {found:?}"
            );
        }
        let ordinary = [
            ".cargo/config.toml",
            ".cargo/userspace.toml",
            "rust-toolchain.toml",
            ".gitignore",
            "Cargo.toml",
            "docs/rust-toolchain.md",
            "cargo/config.toml",
        ];
        assert_eq!(name_problems(ordinary.into_iter()), Vec::<String>::new());
    }

    #[test]
    fn a_script_changed_added_or_taken_away_is_refused_with_its_line() {
        let mut files = tree::from_folder(&repo_root()).unwrap();
        let at = files
            .iter()
            .position(|file| file.path == ".github/ci/verus.sh")
            .unwrap();
        let bytes = files[at].holds.as_mut().unwrap();
        bytes.push(b'\n');
        let line = format!("{}  verus.sh", hex(&sha256(bytes), ""));
        let found = script_problems(&files);
        assert!(
            found.len() == 1 && found[0].contains(SCRIPT) && found[0].contains(&line),
            "{found:#?}"
        );
        let moved = File {
            path: ".github/ci/new/verus.sh".to_string(),
            ..files.remove(at)
        };
        files.push(moved);
        let found = script_problems(&files);
        assert_eq!(found.len(), 2, "{found:#?}");
        told(&found, &["new/verus.sh isn't the script"], "added");
        told(&found, &["ci/verus.sh is not there"], "taken away");
    }
}
