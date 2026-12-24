//! What can be printed of a picture, which may hold words that somebody typed (ADR-0024's table of
//! threats): that it is one, and none of its pixels.
#![forbid(unsafe_code)]

use intuence_rendering::{Rect, Surface, color};
use std::fs;
use std::path::Path;

/// On one line, and in the form with a line for each field.
#[test]
fn a_picture_prints_its_name_alone() {
    let mut pixels = [0; 6];
    let mut surface = Surface::new(&mut pixels, 3, 2, 3).unwrap();
    surface.fill_rect(Rect::new(0, 0, 2, 1), color::WHITE);
    assert_eq!(surface.get(1, 0), Some(color::WHITE));
    assert_eq!(format!("{surface:?}"), "Surface");
    assert_eq!(format!("{surface:#?}"), "Surface");
}

/// Every public type of the crate, by its source files. Whoever adds one has to say here whether it
/// tells anything of a picture. If it does, it prints its name alone, and a test above shows it. A
/// type that a macro makes is not seen.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let (print_their_name_alone, tell_no_pixel) = public_types();
    assert_eq!(print_their_name_alone, "Surface");
    // A place and a size; whoever keeps a letter's box in one hides it itself.
    assert_eq!(tell_no_pixel, "Rect");
}

/// The names of the public types in the crate's source files, in order: first those whose printing
/// is written by hand, and then all others.
fn public_types() -> (String, String) {
    let mut lines = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ending| ending == "rs") {
                let file = fs::read_to_string(path).unwrap();
                lines.extend(file.lines().map(str::to_owned));
            }
        }
    }
    let by_hand = names_after(&lines, "impl core::fmt::Debug for ");
    let mut types = ["struct", "enum", "union"]
        .map(|kind| names_after(&lines, &format!("pub {kind} ")))
        .concat();
    types.sort_unstable();
    let those = |are_by_hand: bool| {
        let mut names = types.clone();
        names.retain(|name| by_hand.contains(name) == are_by_hand);
        names.join(" ")
    };
    (those(true), those(false))
}

/// The name after `words`, in each line that begins with those.
fn names_after<'l>(lines: &'l [String], words: &str) -> Vec<&'l str> {
    let end = |part: char| !part.is_alphanumeric() && part != '_';
    lines
        .iter()
        .filter_map(|line| line.trim_start().strip_prefix(words)?.split(end).next())
        .collect()
}
