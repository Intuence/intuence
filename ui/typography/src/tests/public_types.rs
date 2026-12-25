//! The public types of a crate, by its source files. The tests of `ui/controls` have this file too.

use std::fs;
use std::path::Path;

/// The names of the types that the crate's source files call public, in order. The crate is the one
/// that this file is built into.
pub(crate) fn public_types() -> Vec<String> {
    let mut names = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).expect("a folder of the crate") {
            let path = entry.expect("a file or a folder").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ending| ending == "rs") {
                let file = fs::read_to_string(path).expect("a source file");
                names.extend(file.lines().filter_map(public_type).map(str::to_owned));
            }
        }
    }
    names.sort_unstable();
    names
}

/// The name of the public type that begins on `line`, if one does.
fn public_type(line: &str) -> Option<&str> {
    let item = line.trim_start().strip_prefix("pub ")?;
    let kinds = ["struct ", "enum ", "union "];
    let name = kinds.iter().find_map(|kind| item.strip_prefix(kind))?;
    name.split(|part: char| !part.is_alphanumeric() && part != '_')
        .next()
}
