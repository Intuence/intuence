//! What can be printed of a line of typed words (ADR-0024's table of threats): the names of the
//! types, and nothing that tells a letter. This stands outside the crate, because in the crate's
//! own tests these types print everything.
#![forbid(unsafe_code)]

use core::fmt::Debug;
use intuence_font::{Flaw, Font, Placed, Spot, TooMuchWork};
use made_fonts::Made;
use std::fs;
use std::path::Path;

/// `value` prints as `name`, on one line and in the form with a line for each field.
fn prints_as(value: &impl Debug, name: &str) {
    assert_eq!(format!("{value:?}"), name);
    assert_eq!(format!("{value:#?}"), name);
}

/// Each value here holds something that is not 0, and comes from a letter, as a program gets it.
#[test]
fn what_tells_a_letter_prints_its_name_alone() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    let mut steps = 100_000;

    let glyph = font.glyph('e').unwrap();
    prints_as(&glyph, "Glyph");
    let mut line = [Placed::new(glyph, false)];
    font.place(&mut line, &mut steps).unwrap();
    assert_eq!((line[0].width, line[0].advance), (440, 440));
    prints_as(&line[0], "Placed");

    let mut room = [Spot::EMPTY; 8];
    let outline = font.outline(glyph, &mut room, &mut steps).unwrap();
    prints_as(&outline, "Outline");
    let extent = outline.extent().unwrap();
    assert_eq!((extent.most.x, extent.most.y), (400 * 64, 400 * 64));
    prints_as(&extent, "Extent");
    prints_as(&extent.most, "Point");
    let mut pieces = Vec::new();
    outline.pieces(|piece| pieces.push(piece));
    assert_eq!(pieces.len(), 3, "two lines and a curve");
    for piece in &pieces {
        prints_as(piece, "Piece");
    }
    for spot in &room[..4] {
        prints_as(spot, "Spot");
    }
    // Whether one is empty can be asked, though it is not printed.
    assert!(room[..4].iter().all(|spot| *spot != Spot::EMPTY));
    assert!(room[4..].iter().all(|spot| *spot == Spot::EMPTY));
}

/// What a font is says nothing of a text. A flaw says at most that some letter has it, and not
/// which one. So both are still printed.
#[test]
fn what_tells_no_letter_is_printed_in_full() {
    let file = Made::good().write();
    let font = Font::open(&file).unwrap();
    assert_eq!(
        format!("{:?}", font.measures()),
        "Measures { units: 1000, above: 900, below: 250, gap: 40 }"
    );
    let refused = Font::open(&file[..4]).unwrap_err();
    assert_eq!(format!("{refused:?}"), "Directory");
    let unfilled = font.outline(Placed::EMPTY.glyph, &mut [], &mut 1);
    assert_eq!(format!("{unfilled:?}"), "Err(Unfilled)");
}

/// These two come out of calls that work on a letter, and they are still printed. A number in one
/// of them, such as the drawing's, would tell the letter. So they have room for none.
#[test]
fn what_comes_back_from_a_letter_carries_nothing() {
    assert_eq!(size_of::<Flaw>(), 1);
    assert_eq!(size_of::<TooMuchWork>(), 0);
}

/// Every public type of the crate, by its source files. Whoever adds one has to say here whether it
/// tells a letter. If it does, it prints its name alone, and the first test above gets it as well.
/// A type that a macro makes is not seen.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let (print_their_name_alone, tell_no_letter) = public_types();
    assert_eq!(
        print_their_name_alone,
        "Extent Glyph Outline Piece Placed Point Spot"
    );
    assert_eq!(
        tell_no_letter,
        "Flaw Font Measures Placing Refusal Tag TooMuchWork"
    );
}

/// The names of the public types in the crate's source files, in order: first those with the line
/// that has them print their name alone, and then all others.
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
    let alone = names_after(&lines, "prints_its_name_alone!(");
    let mut types = ["struct", "enum", "union"]
        .map(|kind| names_after(&lines, &format!("pub {kind} ")))
        .concat();
    types.sort_unstable();
    let those = |are_alone: bool| {
        let mut names = types.clone();
        names.retain(|name| alone.contains(name) == are_alone);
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
