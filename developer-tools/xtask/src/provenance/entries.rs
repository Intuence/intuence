//! The provenance gate's entry files (TASKS item 360; CLAUDE.md 7.12 §6; owner item 552).
//!
//! §6 since revision 7.12: "Keep these fields in a table with one row per crate, and each later
//! task's own part of them in an entry file in that crate's folder,
//! `docs/engineering/provenance/<crate>/`. A gate in `cargo xtask check` reads the table and the
//! entries together." Two tasks that change one crate add two files, which never conflict, where
//! two edits of the crate's one-line row always did. The rows stay as they stood at the
//! changeover: each is its crate's record up to then.
//!
//! **The form** ([`check`]), read exactly:
//!
//! - **the path** `docs/engineering/provenance/<crate>/<N>-<short name>.md`: `<crate>` the name of
//!   a crate with a row in the table, `<N>` a TASKS item the first line cites, and the short name
//!   lower-case letters and digits in words joined by `-`;
//! - **the first line** `# TASKS item N: <title>`, or `# TASKS items …: <title>`, then a blank
//!   line. The list before the colon is the entry's own items ([`own_items`]): "TASKS item" or
//!   "TASKS items", then numbers joined by `, `, ` and ` or `, and `, each written out, and
//!   nothing else. No range: a number written out is a claim a reader sees, and a range hides the
//!   claim at any width (the Founder session's ruling of 2026-12-14, under owner item 440). Rows
//!   keep their ranges;
//! - **the fields**, [`entry_fields`]: the files, then §6's fields but the module's name, which
//!   the folder gives. Each stands once, in order, one to a line as `- **<field>:** <value>`, and
//!   a value may go on over lines indented by two spaces. A field the task left as it was says
//!   "unchanged", and none is empty or a placeholder, as in a row;
//! - **the narrative**: after a blank line, [`NARRATIVE`] and text under it. It holds what a
//!   narrative section of `SOURCE_PROVENANCE.md` holds, the entry's evidence;
//! - **no bare "item N"** anywhere in the file, by TASKS item 353's rule.
//!
//! The folder holds nothing else but its `README.md`, which gives the form. A name that starts
//! with `.` is passed over, as the crates' search passes over hidden directories.
//!
//! **What the rest of the gate takes from them:** a closed item that changed a crate is answered
//! by the crate's row citing it, or by an entry file of the crate's folder whose first line names
//! it as its own ([`super::items::judge`]; the Founder session's ruling of 2026-12-14, under owner
//! item 440). A mention anywhere else in an entry, in its title after the colon, its fields or its
//! narrative, answers for nothing: an entry says whose part it is in its first line, and another
//! item's work named in passing is not that item's record. A dependency of the crate's manifest
//! may be named in its row's "Source dependencies" or in an entry's. The licence stays the row's.
//!
//! **What it does not see:** whether an entry is true, or whether its files are the crate's; and
//! a task that changed a crate and wrote no entry, until its Closed row comes ([`super::items`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::{FIELDS, code_spans, is_empty, items};

/// The folder of the entry files, from the repository's root.
pub(super) const ENTRIES: &str = "docs/engineering/provenance";

/// The one file the folder holds outside the crates' folders: the form, for readers.
const README: &str = "README.md";

/// An entry's first field: the files the task changed in the crate.
const FILES: &str = "Files";

/// The heading of an entry's narrative.
const NARRATIVE: &str = "## Narrative";

/// The field whose code spans name dependencies, as the row's column does.
const DEPENDENCIES: &str = "Source dependencies";

/// An entry's fields, in order: [`FILES`], then §6's fields but the module's name.
pub(super) fn entry_fields() -> Vec<&'static str> {
    std::iter::once(FILES)
        .chain(FIELDS[1..].iter().copied())
        .collect()
}

/// One entry file, as the rest of the gate takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    /// Its path from the root.
    pub(super) path: String,
    /// The crate whose folder holds it.
    pub(super) krate: String,
    /// The items its first line names as its own ([`own_items`]): those it answers for.
    pub(super) items: BTreeSet<u32>,
    /// What its "Source dependencies" names in backticks.
    pub(super) dependencies: BTreeSet<String>,
}

/// Every file under [`ENTRIES`] at any depth, with its path from the root and its text, sorted by
/// path; and what is there and cannot be read as one: a link or another kind of file, or text
/// that is not UTF-8. No folder at all is no entry.
pub(super) fn read(root: &Path) -> (Vec<(String, String)>, Vec<String>) {
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut folders = vec![ENTRIES.to_string()];
    while let Some(folder) = folders.pop() {
        let listing = match fs::read_dir(root.join(&folder)) {
            Ok(listing) => listing,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && folder == ENTRIES => continue,
            Err(e) => {
                problems.push(format!("{folder}: {e}"));
                continue;
            }
        };
        for item in listing {
            let item = match item {
                Ok(item) => item,
                Err(e) => {
                    problems.push(format!("{folder}: {e}"));
                    continue;
                }
            };
            let name = item.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = format!("{folder}/{name}");
            match item.file_type() {
                Ok(kind) if kind.is_dir() => folders.push(path),
                Ok(kind) if kind.is_file() => match fs::read(item.path()) {
                    Ok(bytes) => match String::from_utf8(bytes) {
                        Ok(text) => files.push((path, text)),
                        Err(_) => problems.push(format!("{path}: not UTF-8 text")),
                    },
                    Err(e) => problems.push(format!("{path}: {e}")),
                },
                Ok(_) => problems.push(format!(
                    "{path}: neither a file nor a folder; an entry is a plain file"
                )),
                Err(e) => problems.push(format!("{path}: {e}")),
            }
        }
    }
    files.sort();
    (files, problems)
}

/// Whether `stem` is lower-case letters and digits in words joined by `-`.
fn short_name(stem: &str) -> bool {
    !stem.is_empty()
        && stem.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// The entries among `files` ([`read`]'s), each in the folder of one of `crates` (the crates with
/// a row in the table); and what is wrong with them.
pub(super) fn check(
    files: &[(String, String)],
    crates: &BTreeSet<&str>,
) -> (Vec<Entry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut problems = Vec::new();
    for (path, text) in files {
        let within = path
            .strip_prefix(ENTRIES)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or("");
        let parts: Vec<&str> = within.split('/').collect();
        match parts.as_slice() {
            [README] => {}
            [krate, name] if crates.contains(krate) => {
                problems.extend(form(path, name, text));
                entries.push(Entry {
                    path: path.clone(),
                    krate: (*krate).to_string(),
                    items: own_items(text.lines().next().unwrap_or("")).unwrap_or_default(),
                    dependencies: dependencies(text),
                });
            }
            [krate, _] => problems.push(format!(
                "{path}: the folder `{krate}` is no crate's name in the provenance table; an entry stands in its crate's folder, named as the crate's row names it (TASKS item 360)"
            )),
            _ => problems.push(format!(
                "{path}: not in a crate's folder; an entry file is {ENTRIES}/<crate>/<N>-<short name>.md, and the folder holds nothing else but its {README} (TASKS item 360)"
            )),
        }
    }
    (entries, problems)
}

/// What its "Source dependencies" field names in backticks, over all its lines.
fn dependencies(text: &str) -> BTreeSet<String> {
    fields(text)
        .into_iter()
        .filter(|(_, name, _)| name == DEPENDENCIES)
        .flat_map(|(_, _, value)| {
            code_spans(&value)
                .into_iter()
                .map(String::from)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The field lines of an entry, from its third line to the first blank one: each field's line
/// number, its name and its value, with the lines that carry it on joined by a space. A line that
/// is neither gives its number, an empty name and the line, for [`form`] to refuse.
fn fields(text: &str) -> Vec<(usize, String, String)> {
    let mut found: Vec<(usize, String, String)> = Vec::new();
    for (index, line) in text.lines().enumerate().skip(2) {
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line
            .strip_prefix("- **")
            .and_then(|rest| rest.split_once(":**"))
            .filter(|(_, value)| value.is_empty() || value.starts_with(' '))
        {
            found.push((index + 1, name.to_string(), value.trim().to_string()));
        } else if let Some(more) = line.strip_prefix("  ")
            && let Some((_, name, value)) = found.last_mut()
            && !name.is_empty()
        {
            value.push(' ');
            value.push_str(more.trim());
        } else {
            found.push((index + 1, String::new(), line.to_string()));
        }
    }
    found
}

/// The items a first line names as its own: in `# TASKS item N: <title>` or
/// `# TASKS items …: <title>`, the list before the first `: `. It holds nothing but the words
/// "TASKS item" or "TASKS items", then numbers joined by `,`, `and` or both, each written out:
/// no range, and every number written counted once (so "358,359", which [`items::cited`] reads as
/// 358 alone, is refused). A title follows the colon. `None` if the line is not so.
pub(super) fn own_items(first: &str) -> Option<BTreeSet<u32>> {
    let (list, title) = first.strip_prefix("# ")?.split_once(": ")?;
    let rest = list
        .strip_prefix("TASKS items ")
        .or_else(|| list.strip_prefix("TASKS item "))?;
    let number = |word: &str| !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit());
    let words: Vec<&str> = rest.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let written = words.iter().filter(|word| number(word)).count();
    let plain = words.iter().all(|word| *word == "and" || number(word))
        && rest.starts_with(|c: char| c.is_ascii_digit())
        && rest.ends_with(|c: char| c.is_ascii_digit());
    let items = items::cited(list);
    (plain && written == items.len() && !title.trim().is_empty()).then_some(items)
}

/// What is wrong with the entry at `path`, named `name` in its crate's folder, of text `text`.
fn form(path: &str, name: &str, text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    // The first line, and the items it names as its own.
    let first = lines.first().copied().unwrap_or("");
    let heading = own_items(first).unwrap_or_default();
    if heading.is_empty() {
        problems.push(format!(
            "{path}:1: the first line is `# TASKS item N: <title>` or `# TASKS items …: <title>`, the list before the colon holding the items, each written out with no range, and nothing else, not {first:?}"
        ));
    }
    // The name: the item's number and a short name.
    let number = name
        .strip_suffix(".md")
        .and_then(|stem| stem.split_once('-'))
        .filter(|(digits, words)| {
            !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && short_name(words)
        })
        .and_then(|(digits, _)| digits.parse::<u32>().ok());
    match number {
        None => problems.push(format!(
            "{path}: an entry file's name is `<N>-<short name>.md`: the item's number, then lower-case letters and digits in words joined by `-`"
        )),
        Some(number) if !heading.is_empty() && !heading.contains(&number) => {
            problems.push(format!(
                "{path}: its name's number, {number}, is not an item its first line names as its own"
            ));
        }
        Some(_) => {}
    }
    if lines.get(1).is_some_and(|line| !line.trim().is_empty()) {
        problems.push(format!(
            "{path}:2: a blank line stands between the first line and the fields"
        ));
    }
    // The fields: each once, in order, none empty.
    let wanted = entry_fields();
    let found = fields(text);
    let mut misplaced = false;
    for (line, field, value) in &found {
        if field.is_empty() {
            problems.push(format!(
                "{path}:{line}: neither a field, `- **<field>:** <value>`, nor a line indented by two spaces that carries one on: {value:?}"
            ));
            misplaced = true;
        } else if !wanted.contains(&field.as_str()) {
            problems.push(format!(
                "{path}:{line}: `{field}` is not one of an entry's fields: {}",
                wanted.join(", ")
            ));
            misplaced = true;
        } else if is_empty(value) {
            problems.push(format!(
                "{path}:{line}: the field \"{field}\" is empty; a field the task left as it was says \"unchanged\""
            ));
        }
    }
    for field in &wanted {
        let at: Vec<usize> = found
            .iter()
            .filter(|(_, name, _)| name == field)
            .map(|(line, _, _)| *line)
            .collect();
        match at.as_slice() {
            [] => {
                problems.push(format!("{path}: the field \"{field}\" is missing"));
                misplaced = true;
            }
            [_] => {}
            lines => {
                problems.push(format!(
                    "{path}: the field \"{field}\" is given {} times, at lines {lines:?}",
                    lines.len()
                ));
                misplaced = true;
            }
        }
    }
    let order: Vec<&str> = found.iter().map(|(_, name, _)| name.as_str()).collect();
    if !misplaced && order != wanted {
        problems.push(format!(
            "{path}: the fields are out of order; they go {}",
            wanted.join(", ")
        ));
    }
    // The narrative, after the fields and a blank line: the fields end at the first blank line
    // after the second.
    let after = lines
        .iter()
        .skip(2)
        .position(|line| line.trim().is_empty())
        .map_or(lines.len(), |at| at + 2);
    let narrative = lines.get(after + 1).copied() == Some(NARRATIVE)
        && lines
            .iter()
            .skip(after + 2)
            .any(|line| !line.trim().is_empty());
    if !narrative {
        problems.push(format!(
            "{path}: after the fields, a blank line, then `{NARRATIVE}` and the narrative, which is the entry's evidence"
        ));
    }
    for reference in items::bare_references(text) {
        problems.push(format!(
            "{path}: the bare reference \"{reference}\": write \"TASKS item\", \"decision item\" or \"owner item\" before the number, or a listed specification's name and clause (TASKS item 353)"
        ));
    }
    problems
}

/// The items the crates' entries answer for, by crate: the items each entry's first line names
/// as its own. What [`super::items::judge`] takes from the entries.
pub(super) fn own(entries: &[Entry]) -> BTreeMap<String, BTreeSet<u32>> {
    let mut own: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    for entry in entries {
        own.entry(entry.krate.clone())
            .or_default()
            .extend(entry.items.iter().copied());
    }
    own
}

#[cfg(test)]
mod tests;
