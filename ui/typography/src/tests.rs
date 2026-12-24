//! What holds for the whole crate, and not for one of its rules.

use std::fmt::Debug;
use std::fs;
use std::path::Path;

use crate::chars::characters;
use crate::raw::{letters, line_places};

/// ADR-0024, its threats: no type that holds typed words can be printed for debugging. What counts
/// is what a type can tell: letters, their numbers, or places that give a word away.
///
/// The other private types, `Units` and `Places` among them, have no text for debugging at all,
/// since nothing needs one. So a type that holds one of them can't have a derived one.
#[test]
fn nothing_typed_can_be_printed() {
    let text = "caf\u{E9} 27\u{301}/-!".as_bytes();
    let placed = characters(text).map(|placed| format!("{placed:?}"));
    let line_places = line_places(text).expect("a short text");
    for (name, printed) in [
        ("Characters", printed(characters(text))),
        ("Placed", placed.collect()),
        ("Letters", printed(letters(text).expect("a short text"))),
        ("LinePlaces", printed(line_places)),
    ] {
        for words in printed {
            // The name alone: no letter, no number, and no class of a character.
            assert_eq!(words, format!("{name} {{ .. }}"));
        }
    }
}

/// Every public type of the crate, by its source files. Whoever adds one has to decide what it can
/// tell of a text. If it is anything, the test above gets it as well.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let print_their_name_alone = ["Letters", "LinePlaces"];
    // That a line may or must end, and that a text is too long.
    let tell_nothing = ["LineEnd", "TooLong"];
    let mut judged = [print_their_name_alone, tell_nothing].concat();
    judged.sort_unstable();
    assert_eq!(public_types(), judged);
}

/// How `items` prints itself at first, and again after each item that it gives: on its way it keeps
/// other parts of the text.
fn printed(mut items: impl Iterator + Debug) -> Vec<String> {
    let mut all = vec![format!("{items:?}")];
    while items.next().is_some() {
        all.push(format!("{items:?}"));
    }
    all
}

/// The names of the types that the crate's source files call public, in order.
fn public_types() -> Vec<String> {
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
