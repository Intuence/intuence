//! What can be printed of a drawing that is filled, which may be a letter that somebody typed
//! (ADR-0024's table of threats): the names of the types, and nothing of its shape. This stands
//! outside the crate, because in the crate's own tests these types print everything.
#![forbid(unsafe_code)]

use core::fmt::Debug;
use intuence_outline::{Crossing, Filler, PIXEL, Point, Scale, Stop, room};
use std::fs;
use std::path::Path;

/// `value` prints as `name`, on one line and in the form with a line for each field.
fn prints_as(value: &impl Debug, name: &str) {
    assert_eq!(format!("{value:?}"), name);
    assert_eq!(format!("{value:#?}"), name);
}

/// Each value here holds something that is not 0, and the filler has crossings in its room.
#[test]
fn what_tells_a_letter_prints_its_name_alone() {
    let zero = Point {
        x: PIXEL,
        y: 3 * PIXEL,
    };
    prints_as(&zero, "Point");
    let scale = Scale::new(PIXEL.unsigned_abs(), 64, zero).unwrap();
    prints_as(&scale, "Scale");

    let mut places = [Crossing::EMPTY; room(4) + 100];
    let mut steps = 100_000;
    let mut filler = Filler::new(4, 4, &mut places, &mut steps).unwrap();
    let corners = [(0, 0), (0, 128), (128, 128), (128, 0)].map(|(x, y)| scale.point(x, y));
    for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        filler.line(*from, *to).unwrap();
    }
    prints_as(&filler, "Filler");
    let mut mask = [0; 16];
    assert!(filler.finish(&mut mask).unwrap());
    assert_eq!(mask.iter().filter(|&&shade| shade == 255).count(), 4);
    for place in &places {
        prints_as(place, "Crossing");
    }
    // Whether one is empty can be asked, though it is not printed. The square is two pixels high, so
    // its two upright edges cross 32 lines each.
    let (used, unused) = places.split_at(room(4) + 2 * 32);
    assert!(used[room(4)..].iter().all(|one| *one != Crossing::EMPTY));
    assert!(unused.iter().all(|one| *one == Crossing::EMPTY));
}

/// Why a drawing stopped says that some letter has this fault, and not which letter. So it is still
/// printed.
#[test]
fn why_a_drawing_stopped_is_printed() {
    let mut steps = 1_000;
    let stopped = Filler::new(4, 4, &mut [], &mut steps);
    assert_eq!(format!("{stopped:?}"), "Err(NoRoom)");
    assert_eq!(format!("{:?}", Stop::TooMuchWork), "TooMuchWork");
}

/// It comes out of calls that work on a letter, and it is still printed. A number in it, such as a
/// place in the drawing, would tell of the letter. So it has room for none.
#[test]
fn what_comes_back_from_a_letter_carries_nothing() {
    assert_eq!(size_of::<Stop>(), 1);
}

/// Every public type of the crate, by its source files. Whoever adds one has to say here whether it
/// tells a letter. If it does, it prints its name alone, and the first test above gets it as well.
/// A type that a macro makes is not seen.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let (print_their_name_alone, tell_no_letter) = public_types();
    assert_eq!(print_their_name_alone, "Crossing Filler Point Scale");
    assert_eq!(tell_no_letter, "Stop");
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
