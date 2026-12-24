//! The tables in the tree are what the tool writes from the files in the tree (ADR-0024, test X2).
//! Everything goes through the library's own entry point, as the command does.

use std::fs;
use std::path::{Path, PathBuf};

fn below_the_tool(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn source(source: &text_tables::Source) -> Result<Vec<u8>, String> {
    read(&below_the_tool("data/ucd-18.0.0").join(source.path))
}

#[test]
fn the_tables_in_the_tree_are_what_the_tool_writes() {
    let written = text_tables::write(source).expect("the tables");
    let folder = below_the_tool("../../ui/typography/src/tables");
    for file in &written {
        let there = read(&folder.join(file.path)).expect("the table in the tree");
        assert!(
            there == file.text.as_bytes(),
            "{}: not what the tool writes; run `text-tables write`",
            file.path
        );
    }
    let mut names: Vec<String> = fs::read_dir(&folder)
        .expect("the folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .collect();
    names.sort();
    let mut expected: Vec<&str> = written.iter().map(|file| file.path).collect();
    expected.sort_unstable();
    assert_eq!(
        names, expected,
        "another file stands among the written ones"
    );
}

/// Unicode's two test files are the ones that were fetched. If one could be shortened unseen, the
/// tests that read it would still pass, and say less.
#[test]
fn the_test_files_are_the_ones_that_were_fetched() {
    for file in text_tables::TEST_FILES {
        let bytes = source(file).expect("a file in the tree");
        file.check(&bytes).expect("the file that was fetched");
    }
}

#[test]
fn one_changed_byte_of_any_source_is_refused() {
    for changed in text_tables::SOURCES {
        let error = text_tables::write(|asked| {
            let mut bytes = source(asked)?;
            if asked.path == changed.path {
                let last = bytes.last_mut().expect("a file that is not empty");
                *last ^= 1;
            }
            Ok(bytes)
        })
        .expect_err("a refusal");
        assert!(error.starts_with(changed.path), "{error}");
        assert!(error.contains("SHA-256"), "{error}");
    }
}
