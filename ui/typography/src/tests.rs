//! What holds for the whole crate, and not for one of its rules.

mod public_types;

use std::fmt::Debug;

use intuence_font::Font;
use made_fonts::Made;

use crate::chars::characters;
use crate::{DrawingRoom, Drawn, Layout, LinePlace, Pen, PixelSize, Room, Side, Words};
use crate::{letters, line_places};
use public_types::public_types;

/// ADR-0024, its threats: no type that holds typed words can be printed for debugging. What counts
/// is what a type can tell: letters, their numbers, or places that give a word away.
///
/// The other private types, `Units` and `Places` among them, have no text for debugging at all,
/// since nothing needs one. So a type that holds one of them can't have a derived one.
#[test]
fn nothing_typed_can_be_printed() {
    let text = Words::new("caf\u{E9} 27\u{301}/-!".as_bytes());
    let placed = characters(text).map(|placed| format!("{placed:?}"));
    let line_places = line_places(text).expect("a short text");
    for (name, printed) in [
        ("Words", vec![format!("{text:?}")]),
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

/// The same for what the layout keeps and gives. How wide a letter is, or how many places are
/// filled, can tell a word as well.
#[test]
fn nothing_of_a_layout_can_be_printed() {
    let file = Made::good().write();
    let font = Font::open(&file).expect("a good font");
    // A drawing, a sign and a box.
    let text = Words::new("Ve\u{200B}z".as_bytes());
    let mut room = Room::<16>::EMPTY;
    let mut printed = Vec::new();
    let mut print = |name: &str, thing: &dyn Debug| {
        printed.push(name.to_owned());
        prints_its_name_alone(name, thing);
    };
    let mut layout = Layout::new(font, &mut room);
    let mut lines = Vec::new();
    let mut pieces = Vec::new();
    layout
        .lay_out(text, 0, 1_000, 1_100, &mut |line| lines.push(line))
        .expect("room");
    for line in &lines {
        layout
            .pieces(text, line, &mut |piece| pieces.push(piece))
            .expect("room");
        print("Line", line);
    }
    for piece in &pieces {
        print("Piece", piece);
        print("Shape", &piece.shape);
    }
    let place = layout.find(text, 1_000, &lines, 2, Side::After);
    print("CursorPlace", &place.expect("room"));
    print("Layout", &layout);
    print("Room", &room);
    assert_eq!((lines.len(), pieces.len()), (2, 4));
    printed.dedup();
    assert_eq!(printed.len(), 1 + 2 * pieces.len() + 3, "{printed:?}");
}

/// The same for what drawing keeps and hands out. A letter's shades are the letter itself.
#[test]
fn nothing_of_a_drawn_line_can_be_printed() {
    let file = Made::good().write();
    let font = Font::open(&file).expect("a good font");
    // Two drawings, a sign and a box.
    let text = Words::new("Ve\u{200B}z".as_bytes());
    let mut places = Room::<16>::EMPTY;
    let mut layout = Layout::new(font, &mut places);
    let mut lines = Vec::new();
    layout
        .lay_out(text, 0, 1_000, 10_000, &mut |line| lines.push(line))
        .expect("room");
    let size = PixelSize::new(10, 1).expect("a size");
    let place = LinePlace {
        left: 0,
        top: 0,
        rows: 12,
    };
    let mut room = Box::new(DrawingRoom::EMPTY);
    let mut pen = Pen::new(&mut room);
    let mut kinds = Vec::new();
    pen.draw(&mut layout, text, &lines[0], size, place, &mut |drawn| {
        prints_its_name_alone("Drawn", &drawn);
        let (kind, pixels) = match drawn {
            Drawn::Shades(pixels, _) => ("shades", pixels),
            Drawn::Sign(pixels) => ("sign", pixels),
            Drawn::Frame(pixels) => ("frame", pixels),
        };
        prints_its_name_alone("PixelBox", &pixels);
        kinds.push(kind);
    })
    .expect("room");
    assert_eq!(kinds, ["shades", "shades", "sign", "frame"]);
    prints_its_name_alone("Pen", &pen);
    prints_its_name_alone("DrawingRoom", &*room);
}

/// In the long form as well as in the short one.
fn prints_its_name_alone(name: &str, thing: &dyn Debug) {
    assert_eq!(format!("{thing:?}"), format!("{name} {{ .. }}"));
    assert_eq!(format!("{thing:#?}"), format!("{name} {{ .. }}"));
}

/// Every public type of the crate, by its source files. Whoever adds one has to decide what it can
/// tell of a text. If it is anything, one of the three tests above gets it as well.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let print_their_name_alone = vec![
        "CursorPlace",
        "DrawingRoom",
        "Drawn",
        "Layout",
        "Letters",
        "Line",
        "LinePlaces",
        "Pen",
        "Piece",
        "PixelBox",
        "Room",
        "Shape",
        "Words",
    ];
    // That a line may or must end, where a whole line lies in the picture, why a text wasn't laid
    // out, how large all letters are, and which side of a place is meant.
    let tell_nothing = vec![
        "LineEnd",
        "LinePlace",
        "NotLaidOut",
        "PixelSize",
        "Side",
        "TooLong",
    ];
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
