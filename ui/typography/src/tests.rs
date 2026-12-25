//! What holds for the whole crate, and not for one of its rules.

mod public_types;

use std::fmt::Debug;

use intuence_font::Font;
use made_fonts::Made;

use crate::chars::characters;
use crate::{Layout, Room, Side, Words, letters, line_places};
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
        assert_eq!(format!("{thing:?}"), format!("{name} {{ .. }}"));
        // Nor does the long form say more.
        assert_eq!(format!("{thing:#?}"), format!("{name} {{ .. }}"));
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

/// Every public type of the crate, by its source files. Whoever adds one has to decide what it can
/// tell of a text. If it is anything, one of the two tests above gets it as well.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let print_their_name_alone = vec![
        "CursorPlace",
        "Layout",
        "Letters",
        "Line",
        "LinePlaces",
        "Piece",
        "Room",
        "Shape",
        "Words",
    ];
    // That a line may or must end, why a text wasn't laid out, and which side of a place is meant.
    let tell_nothing = vec!["LineEnd", "NotLaidOut", "Side", "TooLong"];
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
