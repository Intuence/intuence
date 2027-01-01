//! Row K12's file: whether a package that was built for the test is the tested one in all but the loader's two values
//! (owner item 663, TASKS item 425).
//!
//! Three packages are held against each other, file by file and byte for byte. **The built one** may differ from the
//! tested one in the loader and in the list of hashes, and has to. **The unchanged one** comes from a copy that was made
//! the same way with nothing planted. It may differ in the list alone, so its loader is the tested one's: the way of
//! building brings nothing of its own.
//!
//! **What this can't show:** that the two loaders differ in two values alone. A compiler may place other code anew for
//! them. The planted lines show it for the source.

use std::collections::BTreeMap;
use std::path::Path;

use crate::{Result, error};

/// The loader, from the package's folder.
const LOADER: &str = "boot/EFI/BOOT/BOOTX64.EFI";
/// The list of the other files' hashes, which names the commit too.
const LIST: &str = "MANIFEST.txt";
/// What begins the list's line on the commit.
const SOURCE: &str = "# Source: commit ";

/// A package's files with their bytes, each by its path from the package's folder, with `/` between its parts.
pub type Files = BTreeMap<String, Vec<u8>>;

/// Every file below `folder`. Anything that is neither a file nor a folder, such as a link, is refused.
pub fn files(folder: &Path) -> Result<Files> {
    let mut found = Files::new();
    add(folder, "", &mut found)?;
    Ok(found)
}

fn add(folder: &Path, before: &str, found: &mut Files) -> Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            return error("a file's name in the package is not UTF-8");
        };
        let kind = entry.file_type()?;
        if kind.is_dir() {
            add(&entry.path(), &format!("{before}{name}/"), found)?;
        } else if kind.is_file() {
            found.insert(format!("{before}{name}"), std::fs::read(entry.path())?);
        } else {
            return error(format!("{before}{name} is neither a file nor a folder"));
        }
    }
    Ok(())
}

/// The paths of the files that only one of the two has, or that aren't the same in both.
fn differing<'a>(one: &'a Files, other: &'a Files) -> Vec<&'a str> {
    let mut paths: Vec<&str> = one
        .iter()
        .filter(|(path, bytes)| other.get(*path) != Some(*bytes))
        .map(|(path, _)| path.as_str())
        .chain(
            other
                .keys()
                .filter(|path| !one.contains_key(*path))
                .map(String::as_str),
        )
        .collect();
    paths.sort_unstable();
    paths
}

/// Holds the list of `other` against the tested one's. The line on the commit may differ. The loader's line has to where
/// `loader` says so, and may not elsewhere.
fn list(
    tested: &Files,
    other: &Files,
    whose: &str,
    loader: bool,
) -> std::result::Result<(), String> {
    let text = |files: &Files, of: &str| {
        files
            .get(LIST)
            .and_then(|bytes| String::from_utf8(bytes.clone()).ok())
            .ok_or_else(|| format!("{of} package has no {LIST} that reads"))
    };
    let (tested, other) = (text(tested, "the tested")?, text(other, whose)?);
    let (tested, other): (Vec<&str>, Vec<&str>) =
        (tested.lines().collect(), other.lines().collect());
    if tested.len() != other.len() {
        return Err(format!(
            "{whose} package's {LIST} has {} lines, and the tested one's {}",
            other.len(),
            tested.len()
        ));
    }
    let row = format!("  {LOADER}");
    let mut told = false;
    for (at, (ours, theirs)) in tested.iter().zip(&other).enumerate() {
        if ours == theirs || (ours.starts_with(SOURCE) && theirs.starts_with(SOURCE)) {
            continue;
        }
        if !(loader && ours.ends_with(&row) && theirs.ends_with(&row)) {
            return Err(format!(
                "line {} of {whose} package's {LIST} isn't the tested one's",
                at + 1
            ));
        }
        told = true;
    }
    if loader && !told {
        return Err(format!("the loaders differ, and {LIST} doesn't say so"));
    }
    Ok(())
}

/// What the three packages show together: how many files the built one has in common with the tested one, or the first
/// thing that isn't as it must be.
pub fn judge(
    tested: &Files,
    built: &Files,
    unchanged: &Files,
) -> std::result::Result<String, String> {
    for path in [LOADER, LIST] {
        if !tested.contains_key(path) {
            return Err(format!("the tested package has no {path}"));
        }
    }
    let other = differing(tested, built);
    let beside: Vec<&str> = other
        .iter()
        .copied()
        .filter(|path| ![LOADER, LIST].contains(path))
        .collect();
    if !beside.is_empty() {
        return Err(format!(
            "more than the loader differs: {}",
            beside.join(", ")
        ));
    }
    if !other.contains(&LOADER) {
        return Err(
            "the built package has the tested one's loader, so nothing was planted in it"
                .to_owned(),
        );
    }
    list(tested, built, "the built", true)?;
    let other = differing(tested, unchanged);
    if other.iter().any(|path| *path != LIST) {
        return Err(format!(
            "the copy with nothing planted doesn't give the tested package: {}",
            other.join(", ")
        ));
    }
    list(tested, unchanged, "the unchanged", false)?;
    Ok(format!(
        "{} of {} files are the tested package's, byte for byte, the kernel and the program among them. The loader differs, and {LIST} in no line but the loader's and the one on the commit. The same copy with nothing planted gives the tested package's own loader",
        tested.len() - 2,
        tested.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KERNEL: &str = "boot/EFI/INTUENCE/KERNEL.VNBF";

    /// A made-up package whose commit is `commit` and whose loader is `loader`.
    fn package(commit: &str, loader: &str) -> Files {
        let list = format!(
            "# Made up\n{SOURCE}{commit}\n# Below, the hashes\n11  start.sh\n{loader}  {LOADER}\n22  {KERNEL}\n"
        );
        [
            ("start.sh", "the start file"),
            (LOADER, loader),
            (KERNEL, "the kernel"),
            (LIST, list.as_str()),
        ]
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
        .collect()
    }

    /// The tested package, the built one and the unchanged one, all as they must be.
    fn three() -> [Files; 3] {
        [
            package("aa", "L1"),
            package("bb", "L2"),
            package("cc", "L1"),
        ]
    }

    fn judged(three: &[Files; 3]) -> std::result::Result<String, String> {
        judge(&three[0], &three[1], &three[2])
    }

    #[track_caller]
    fn refused(three: &[Files; 3], says: &str) {
        assert_eq!(judged(three), Err(says.to_owned()));
    }

    /// `three` with the list of package `which` changed.
    fn with_list(which: usize, from: &str, to: &str) -> [Files; 3] {
        let mut three = three();
        let list = String::from_utf8(three[which][LIST].clone()).unwrap();
        let changed = list.replace(from, to);
        assert_ne!(changed, list);
        three[which].insert(LIST.to_owned(), changed.into_bytes());
        three
    }

    #[test]
    fn a_package_with_another_loader_alone_is_the_tested_one_but_for_that() {
        let words = judged(&three()).unwrap();
        assert!(
            words.starts_with("2 of 4 files are the tested package's"),
            "{words}"
        );
        // The unchanged copy may also come from the tested package's own commit.
        let mut same = three();
        same[2] = same[0].clone();
        assert!(judged(&same).is_ok());
    }

    #[test]
    fn a_third_file_that_differs_is_named() {
        for (which, before) in [
            (1, "more than the loader differs: "),
            (
                2,
                "the copy with nothing planted doesn't give the tested package: MANIFEST.txt, ",
            ),
        ] {
            let says = format!("{before}{KERNEL}");
            let mut changed = three();
            changed[which].insert(KERNEL.to_owned(), b"another kernel".to_vec());
            refused(&changed, &says);
            // One that is gone, and one that is there besides.
            let mut gone = three();
            gone[which].remove(KERNEL);
            refused(&gone, &says);
            let mut more = three();
            more[which].insert("more.txt".to_owned(), Vec::new());
            refused(&more, &format!("{before}more.txt"));
        }
    }

    #[test]
    fn a_loader_that_is_not_changed_or_changed_by_the_way_of_building_is_refused() {
        let mut nothing = three();
        nothing[1] = package("bb", "L1");
        refused(
            &nothing,
            "the built package has the tested one's loader, so nothing was planted in it",
        );
        let mut another = three();
        another[2] = package("cc", "L3");
        refused(
            &another,
            "the copy with nothing planted doesn't give the tested package: MANIFEST.txt, boot/EFI/BOOT/BOOTX64.EFI",
        );
    }

    #[test]
    fn the_list_may_differ_in_its_own_lines_alone() {
        for (three, says) in [
            (
                with_list(1, "11  start.sh", "12  start.sh"),
                "line 4 of the built package's MANIFEST.txt isn't the tested one's",
            ),
            (
                with_list(2, "# Made up", "# Made up again"),
                "line 1 of the unchanged package's MANIFEST.txt isn't the tested one's",
            ),
            (
                with_list(1, "22  ", "22  a new line\n22  "),
                "the built package's MANIFEST.txt has 7 lines, and the tested one's 6",
            ),
            // The line on the loader may not differ in the unchanged copy, whose loader is the same.
            (
                with_list(2, "L1  ", "L2  "),
                "line 5 of the unchanged package's MANIFEST.txt isn't the tested one's",
            ),
        ] {
            refused(&three, says);
        }
        // A list with the tested loader's hash though the loader is another: the whole list, and with its own commit.
        let mut whole = three();
        let list = whole[0][LIST].clone();
        whole[1].insert(LIST.to_owned(), list);
        for silent in [whole, with_list(1, "L2  ", "L1  ")] {
            refused(
                &silent,
                "the loaders differ, and MANIFEST.txt doesn't say so",
            );
        }
    }

    #[test]
    fn a_tested_package_without_a_loader_or_a_list_shows_nothing() {
        for path in [LOADER, LIST] {
            let mut three = three();
            for package in &mut three {
                package.remove(path);
            }
            refused(&three, &format!("the tested package has no {path}"));
        }
    }

    #[test]
    fn every_file_below_the_folder_is_read_and_a_link_is_refused() {
        let folder = crate::system::temporary("same-files").unwrap();
        std::fs::create_dir_all(folder.join("boot/EFI")).unwrap();
        std::fs::write(folder.join("a.txt"), "a").unwrap();
        std::fs::write(folder.join("boot/EFI/b.bin"), [0, 255]).unwrap();
        let found = files(&folder).unwrap();
        let paths: Vec<&str> = found.keys().map(String::as_str).collect();
        assert_eq!(paths, ["a.txt", "boot/EFI/b.bin"]);
        assert_eq!(found["boot/EFI/b.bin"], [0, 255]);
        // The link leads to a file that is there, so a reader that follows it gets an answer.
        std::os::unix::fs::symlink("../a.txt", folder.join("boot/link")).unwrap();
        assert_eq!(
            files(&folder).unwrap_err().0,
            "boot/link is neither a file nor a folder"
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
