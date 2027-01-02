//! `alpha-qa` depends on no other crate, of ours or of anybody else (TASKS items 302 and 425). QA never judges the package
//! with the package's own code. The build tool borrows a search from it, so the other way round would also be a circle.
//!
//! `Cargo.lock` names every dependency of each crate of the workspace, those for its tests, its build script and another
//! system among them. So it is asked, and not the crate's own manifest.

use std::collections::BTreeMap;

const LOCK: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"));
const MANIFEST: &str = include_str!("../Cargo.toml");

/// Each crate of the lock file with the names that it depends on. A dependency can have its version behind its name.
fn dependencies(lock: &str) -> BTreeMap<&str, Vec<&str>> {
    let mut crates = BTreeMap::new();
    for package in lock.split("[[package]]").skip(1) {
        let quoted = |line: &'static str| {
            package
                .lines()
                .find_map(move |there| there.strip_prefix(line))
                .and_then(|rest| rest.split('"').nth(1))
        };
        let Some(name) = quoted("name = ") else {
            continue;
        };
        let list = package.split("dependencies = [").nth(1);
        let list = list.and_then(|rest| rest.split(']').next()).unwrap_or("");
        let names = list.split('"').skip(1).step_by(2);
        let names = names.filter_map(|entry| entry.split(' ').next());
        crates.insert(name, names.collect());
    }
    crates
}

#[test]
fn alpha_qa_depends_on_nothing() {
    let crates = dependencies(LOCK);
    assert_eq!(crates.get("alpha-qa"), Some(&Vec::new()));
    // The control: the same look finds the dependencies of other crates, one of ours and one from outside among them.
    let all: Vec<&str> = crates.values().flatten().copied().collect();
    assert!(crates["xtask"].len() > 1, "{:?}", crates["xtask"]);
    assert!(all.contains(&"alpha-package"), "no crate has alpha-package");
    assert!(crates.len() > 20, "{} crates", crates.len());
    // And its manifest has no table for them, so none is waiting for the next lock file.
    let tables: Vec<&str> = MANIFEST
        .lines()
        .filter(|line| line.starts_with('[') && line.contains("dependencies"))
        .collect();
    assert_eq!(tables, Vec::<&str>::new());
}

#[test]
fn a_dependency_is_found_however_the_lock_file_writes_it() {
    let lock = "version = 4\n\n[[package]]\nname = \"one\"\nversion = \"0.0.0\"\n\n[[package]]\nname = \"two\"\n\
                version = \"0.0.0\"\ndependencies = [\n \"one\",\n \"three 1.2.3\",\n]\n\n[[package]]\nname = \"three\"\n\
                version = \"1.2.3\"\nsource = \"registry\"\ndependencies = [\n \"one\",\n]\n";
    let crates = dependencies(lock);
    assert_eq!(crates["one"], Vec::<&str>::new());
    assert_eq!(crates["two"], ["one", "three"]);
    assert_eq!(crates["three"], ["one"]);
    assert_eq!(crates.len(), 3);
}
