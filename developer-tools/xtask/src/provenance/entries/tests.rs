use std::fs;
use std::path::PathBuf;

use super::*;
use crate::target_dir;

/// The crates with a row, as the gate gives them.
fn crates() -> BTreeSet<&'static str> {
    ["xtask", "intuence-frame"].into_iter().collect()
}

const PATH: &str = "docs/engineering/provenance/xtask/358-public-index-run.md";

/// An entry in the form, for TASKS item 358.
fn good() -> String {
    let mut text =
        "# TASKS item 358: a short CI run for the public index's files alone\n\n".to_string();
    for field in entry_fields() {
        let value = match field {
            FILES => "`developer-tools/xtask/src/merge_rule.rs` and its tests".to_string(),
            DEPENDENCIES => "unchanged".to_string(),
            "Open-source references consulted (§3)" => "none".to_string(),
            _ => format!("about {field}, as decision item 122 and owner item 552 ask"),
        };
        text.push_str(&format!("- **{field}:** {value}\n"));
    }
    text.push_str(&format!(
        "\n{NARRATIVE}\n\nWhat was done, and its evidence.\n"
    ));
    text
}

/// What `check` finds in one file at `path` with `text`.
fn found(path: &str, text: &str) -> Vec<String> {
    check(&[(path.to_string(), text.to_string())], &crates()).1
}

/// The one problem, which holds `what`.
fn only(problems: &[String], what: &str) {
    assert!(
        problems.len() == 1 && problems[0].contains(what),
        "not {what:?} alone: {problems:#?}"
    );
}

/// `good()` with `from`, found once, made `to`.
fn edited(from: &str, to: &str) -> String {
    let text = good();
    assert_eq!(text.matches(from).count(), 1, "{from:?}");
    text.replacen(from, to, 1)
}

#[test]
fn an_entry_in_the_form_passes() {
    let (entries, problems) = check(&[(PATH.to_string(), good())], &crates());
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].krate, "xtask");
    assert_eq!(entries[0].path, PATH);
    assert_eq!(entries[0].items, BTreeSet::from([358]));
    assert!(entries[0].dependencies.is_empty());
    // The fields are §6's but the module's name, after the files.
    assert_eq!(entry_fields()[0], FILES);
    assert_eq!(entry_fields()[1..], FIELDS[1..]);
    // Several items in the first line, the file named by any of them.
    let several = edited(
        "# TASKS item 358: a short",
        "# TASKS items 356, 358 and 359: a short",
    );
    assert!(found("docs/engineering/provenance/xtask/359-x.md", &several).is_empty());
}

#[test]
fn the_readme_and_hidden_names_are_passed_over_and_nothing_else() {
    assert!(found("docs/engineering/provenance/README.md", "anything").is_empty());
    // A README in a crate's folder is an entry like any file there.
    only(
        &found("docs/engineering/provenance/xtask/README.md", &good()),
        "an entry file's name is `<N>-<short name>.md`",
    );
    for path in [
        "docs/engineering/provenance/358-public-index-run.md",
        "docs/engineering/provenance/notes.txt",
        "docs/engineering/provenance/xtask/old/358-public-index-run.md",
    ] {
        only(&found(path, &good()), "not in a crate's folder");
    }
}

/// C3: a folder that names no crate with a row.
#[test]
fn a_folder_that_is_no_crate_s_is_refused() {
    for folder in ["no-such-crate", "Xtask", "developer-tools"] {
        only(
            &found(
                &format!("docs/engineering/provenance/{folder}/358-public-index-run.md"),
                &good(),
            ),
            &format!("the folder `{folder}` is no crate's name in the provenance table"),
        );
    }
    assert!(
        found(
            "docs/engineering/provenance/intuence-frame/358-public-index-run.md",
            &good()
        )
        .is_empty()
    );
}

#[test]
fn the_name_is_the_item_and_a_short_name() {
    for name in [
        "358.md",
        "358-.md",
        "x-public.md",
        "-public.md",
        "358-Public.md",
        "358-public--index.md",
        "358-public-.md",
        "358-public index.md",
        "358-public.txt",
        "358-public.md.bak",
    ] {
        only(
            &found(
                &format!("docs/engineering/provenance/xtask/{name}"),
                &good(),
            ),
            "an entry file's name is `<N>-<short name>.md`",
        );
    }
    only(
        &found("docs/engineering/provenance/xtask/357-public.md", &good()),
        "its name's number, 357, is not an item its first line names as its own",
    );
    assert!(found("docs/engineering/provenance/xtask/358-x2-y.md", &good()).is_empty());
}

#[test]
fn the_first_line_cites_a_tasks_item() {
    let first = "# TASKS item 358: a short CI run for the public index's files alone";
    for other in [
        "# item 358: a short CI run",
        "# TASKS 358: a short CI run",
        "TASKS item 358: a short CI run",
        "## TASKS item 358: a short CI run",
        "# TASKS item three: a short CI run",
        "# The short run, TASKS item 358",
    ] {
        let problems = found(PATH, &edited(first, other));
        assert!(
            problems
                .iter()
                .any(|p| p.contains("the first line is `# TASKS item N")),
            "{other}: {problems:#?}"
        );
    }
    only(
        &found(
            PATH,
            &edited("alone\n\n- **Files", "alone\nmore\n- **Files"),
        ),
        "a blank line stands between the first line and the fields",
    );
}

/// C4: a field missing, given twice, out of order, empty, or not a field.
#[test]
fn each_field_stands_once_in_order_and_filled() {
    let line = |field: &str| {
        good()
            .lines()
            .find(|line| line.starts_with(&format!("- **{field}:**")))
            .unwrap()
            .to_string()
            + "\n"
    };
    let review = line("Code review");
    let licence = line("Licensing status");
    only(
        &found(PATH, &edited(&review, "")),
        "the field \"Code review\" is missing",
    );
    only(
        &found(PATH, &edited(&review, &format!("{review}{review}"))),
        "the field \"Code review\" is given 2 times",
    );
    only(
        &found(
            PATH,
            &edited(&format!("{review}{licence}"), &format!("{licence}{review}")),
        ),
        "the fields are out of order",
    );
    for empty in ["", "-", "TBD", "**?**"] {
        let problems = found(
            PATH,
            &edited(&review, &format!("- **Code review:** {empty}\n")),
        );
        only(&problems, "the field \"Code review\" is empty");
    }
    only(
        &found(
            PATH,
            &edited(&review, &format!("{review}- **Reviewer:** a person\n")),
        ),
        "`Reviewer` is not one of an entry's fields",
    );
    only(
        &found(
            PATH,
            &edited(&review, &format!("{review}Reviewed by nobody.\n")),
        ),
        "neither a field",
    );
    // The module's name is the folder's, not a field.
    only(
        &found(
            PATH,
            &edited(&review, &format!("{review}- **Module name:** `xtask`\n")),
        ),
        "`Module name` is not one of an entry's fields",
    );
    // "Unchanged" is a value; a field goes on over lines indented by two spaces.
    assert!(found(PATH, &edited(&review, "- **Code review:** unchanged\n")).is_empty());
    let carried = edited(
        "- **Source dependencies:** unchanged\n",
        "- **Source dependencies:** now\n  `intuence-version`, and\n  - `loom`, for the models\n",
    );
    let (entries, problems) = check(&[(PATH.to_string(), carried)], &crates());
    assert_eq!(problems, Vec::<String>::new());
    assert_eq!(
        entries[0].dependencies,
        ["intuence-version", "loom"]
            .into_iter()
            .map(String::from)
            .collect()
    );
}

#[test]
fn the_narrative_follows_the_fields() {
    let narrative = format!("\n{NARRATIVE}\n\nWhat was done, and its evidence.\n");
    for other in [
        String::new(),
        format!("\n{NARRATIVE}\n\n"),
        "\n## Evidence\n\nWhat was done.\n".to_string(),
        format!("{NARRATIVE}\n\nWhat was done.\n"),
    ] {
        let problems = found(PATH, &edited(&narrative, &other));
        assert!(
            problems
                .iter()
                .any(|p| p.contains(&format!("then `{NARRATIVE}` and the narrative"))),
            "{other:?}: {problems:#?}"
        );
    }
}

#[test]
fn a_bare_reference_is_refused_anywhere_in_an_entry() {
    for (from, to) in [
        ("What was done", "What item 22 did"),
        (
            "about Code review, as decision item 122",
            "about Code review, as item 122",
        ),
        ("a short CI run", "a short CI run (items 350 and 351)"),
    ] {
        only(&found(PATH, &edited(from, to)), "the bare reference");
    }
}

/// The Founder session's ruling of 2026-12-14 (under owner item 440): an entry's own items are
/// the list before its first line's colon, and nothing after it or below it.
#[test]
fn an_entry_s_own_items_are_its_first_line_s_list() {
    for (first, own) in [
        ("# TASKS item 358: a short run", &[358][..]),
        ("# TASKS items 356, 358 and 359: a title", &[356, 358, 359]),
        ("# TASKS items 6, 349, and 353: a title", &[6, 349, 353]),
        // The title is not the list, whatever it names.
        ("# TASKS item 362: it builds on TASKS item 361", &[362]),
        ("# TASKS item 362: a title: with TASKS items 1 to 9", &[362]),
    ] {
        assert_eq!(
            own_items(first),
            Some(own.iter().copied().collect()),
            "{first}"
        );
    }
    for first in [
        "# TASKS item 358 and its follow-up: a title",
        // No range, at any width (the Founder session's ruling of 2026-12-14).
        "# TASKS items 300 to 400: a title",
        "# TASKS items 356 and 358 to 359: a title",
        "# TASKS items 358 to 358: a title",
        // Every number written is read once, and the list starts and ends with one.
        "# TASKS items 358,359: a title",
        "# TASKS items 358 and 358: a title",
        "# TASKS item 358 and: a title",
        "# TASKS items , 358: a title",
        "# TASKS item 358 a short run",
        "# TASKS item 358:",
        "# TASKS item 358: ",
        "# TASKS item 358 (part 1): a title",
        "# TASKS items and: a title",
        "# The short run: TASKS item 358",
        "TASKS item 358: a title",
    ] {
        assert_eq!(own_items(first), None, "{first}");
    }
    // Each such first line is refused in an entry, a range by its own words.
    let first = "# TASKS item 358: a short CI run for the public index's files alone";
    for other in [
        "# TASKS item 358 and its follow-up: a short CI run",
        "# TASKS items 300 to 400: a short CI run",
    ] {
        only(
            &found(PATH, &edited(first, other)),
            "each written out with no range, and nothing else",
        );
    }
}

#[test]
fn the_own_items_are_joined_by_crate() {
    let entries = [
        ("xtask", &[1][..]),
        ("intuence-frame", &[2]),
        ("xtask", &[3, 4]),
    ]
    .map(|(krate, items)| Entry {
        path: String::new(),
        krate: krate.to_string(),
        items: items.iter().copied().collect(),
        dependencies: BTreeSet::new(),
    });
    let own = own(&entries);
    assert_eq!(own["xtask"], BTreeSet::from([1, 3, 4]));
    assert_eq!(own["intuence-frame"], BTreeSet::from([2]));
}

/// A folder of the test's own, under the target directory, holding `ENTRIES`.
fn scratch(name: &str) -> PathBuf {
    let root = target_dir()
        .join("xtask")
        .join("provenance-entries-tests")
        .join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn the_folder_is_read_whole_and_sorted() {
    let root = scratch("read");
    assert_eq!(read(&root), (Vec::new(), Vec::new()), "no folder, no entry");
    let folder = root.join(ENTRIES);
    fs::create_dir_all(folder.join("xtask/deeper")).unwrap();
    fs::write(folder.join("README.md"), "the form").unwrap();
    fs::write(folder.join("xtask/358-b.md"), "b").unwrap();
    fs::write(folder.join("xtask/357-a.md"), "a").unwrap();
    fs::write(folder.join("xtask/deeper/1-c.md"), "c").unwrap();
    fs::write(folder.join("xtask/.DS_Store"), [0xff, 0xfe]).unwrap();
    let (files, problems) = read(&root);
    assert_eq!(problems, Vec::<String>::new());
    let paths: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "docs/engineering/provenance/README.md",
            "docs/engineering/provenance/xtask/357-a.md",
            "docs/engineering/provenance/xtask/358-b.md",
            "docs/engineering/provenance/xtask/deeper/1-c.md",
        ]
    );
    // Text that is not UTF-8, and a link, are refused by name.
    fs::write(folder.join("xtask/359-d.md"), [0xff, 0xfe]).unwrap();
    std::os::unix::fs::symlink(folder.join("xtask/357-a.md"), folder.join("xtask/360-e.md"))
        .unwrap();
    let (files, mut problems) = read(&root);
    problems.sort();
    assert_eq!(files.len(), 4);
    assert_eq!(problems.len(), 2, "{problems:#?}");
    assert!(problems[0].starts_with("docs/engineering/provenance/xtask/359-d.md: not UTF-8"));
    assert!(problems[1].starts_with("docs/engineering/provenance/xtask/360-e.md: neither a file"));
    let _ = fs::remove_dir_all(&root);
}
