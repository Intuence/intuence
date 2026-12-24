use super::*;
use crate::MAX_BYTES;
use crate::chars::reads;
use crate::sequences::{every_text, joined, kinds, long_texts};
use crate::tables::count;
use crate::unicode_tests;
// The rules alone: these names stand in front of the calls that show signs.
use crate::words::without_signs::{backspace, letter_start, letters, next_edge, previous_edge};

const UNICODE: &str = include_str!(
    "../../../../developer-tools/text-tables/data/ucd-18.0.0/auxiliary/GraphemeBreakTest.txt"
);

/// Texts whose letters are worked out by hand: plain, accented, Hindi, Telugu, Korean, joined
/// emoji, flags, line ends, and bytes that are not UTF-8.
const TEXTS: [&[u8]; 9] = [
    b"",
    b"plain",
    "e\u{301}te\u{301}".as_bytes(),
    "\u{915}\u{94D}\u{937}\u{93F} \u{C15}\u{C4D}\u{C37}".as_bytes(),
    "\u{1100}\u{1161}\u{11A8}\u{AC00}\u{11A8}".as_bytes(),
    "\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467}x".as_bytes(),
    "\u{1F1EE}\u{1F1F3}\u{1F1EE}\u{1F1F3}\u{1F1EE}".as_bytes(),
    b"a\r\nb\n\nc\r",
    b"\x80a\xCC\x81\xE0\xA4z",
];

fn found(text: &[u8]) -> Vec<Range<usize>> {
    letters(text).expect("a short text").collect()
}

/// How many letters `text` has.
fn count_of(text: &str) -> usize {
    found(text.as_bytes()).len()
}

#[test]
fn unicodes_own_test_file_whole() {
    let cases = unicode_tests::read("GraphemeBreakTest.txt", UNICODE).expect("the file");
    let mut wrong = Vec::new();
    for case in &cases {
        let mut breaks = vec![0];
        breaks.extend(found(case.text.as_bytes()).iter().map(|letter| letter.end));
        if breaks != case.breaks {
            wrong.push(format!(
                "line {}: {breaks:?}, not {:?}",
                case.line, case.breaks
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}: {wrong:#?}",
        wrong.len(),
        cases.len()
    );
    println!("GraphemeBreakTest.txt: {} lines", cases.len());
}

/// At least one text for each rule, worked out by hand from the annex, with a `|` between letters.
const EXAMPLES: &[(&str, &str)] = &[
    ("GB3", "\r\n"),
    ("GB4", "\n|\u{301}"),
    ("GB5", "\u{600}|\n"),
    ("GB6", "\u{1100}\u{AC00}"),
    ("GB7", "\u{AC00}\u{11A8}"),
    ("GB8", "\u{AC01}\u{11A8}|\u{1161}"),
    ("GB9", "a\u{301}"),
    ("GB9", "a\u{200D}|b"),
    ("GB9a", "\u{915}\u{93E}"),
    ("GB9b", "\u{600}1"),
    ("GB9c", "\u{915}\u{94D}\u{200D}\u{937}"),
    ("GB9c", "a\u{94D}\u{937}"),
    ("GB9c", "\u{915}\u{94D}\u{200C}|\u{937}"),
    ("GB11", "\u{1F469}\u{1F3FB}\u{200D}\u{1F467}"),
    ("GB11", "a\u{200D}|\u{1F467}"),
    ("GB12", "\u{1F1EE}\u{1F1F3}|\u{1F1EE}"),
    ("GB13", "a|\u{1F1EE}\u{1F1F3}|\u{1F1EE}\u{1F1F3}"),
    ("GB999", "a|b"),
];

#[test]
fn each_rule_by_an_example() {
    let mut wrong = Vec::new();
    for (rule, example) in EXAMPLES {
        let text = example.replace('|', "");
        let given: Vec<&str> = found(text.as_bytes())
            .into_iter()
            .map(|letter| &text[letter])
            .collect();
        let given = given.join("|");
        if given != *example {
            wrong.push(format!("{rule}: {example:?}, and the rules gave {given:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Fails unless the engine and the slow form of the rules give the same letters for `text`.
fn both_forms_agree(text: &[char]) {
    let (whole, places) = joined(text);
    let slowly: Vec<usize> = slow::ends(text).iter().map(|at| places[*at]).collect();
    let given: Vec<usize> = found(whole.as_bytes()).iter().map(|l| l.end).collect();
    assert_eq!(given, slowly, "the engine, then the slow form: {text:?}");
}

#[test]
fn the_engine_and_the_slow_form_agree() {
    let kinds = kinds(letter_value);
    println!("letters: {} kinds of characters", kinds.len());
    for length in 1..=4 {
        every_text(&kinds, length, both_forms_agree);
    }
    long_texts(&kinds, 50_000, both_forms_agree);
}

#[test]
fn a_long_run_of_marks_changes_no_answer() {
    let run = "\u{301}".repeat(1_000);
    for (before, after, wanted) in [
        ("a", "b", 2),
        ("\u{1F469}", "\u{200D}\u{1F467}", 1),
        ("a", "\u{200D}\u{1F467}", 2),
        ("\u{915}\u{94D}", "\u{937}", 1),
        ("\u{915}", "\u{937}", 2),
        ("\u{1F1EE}", "\u{1F1F3}", 2),
    ] {
        let text = format!("{before}{run}{after}");
        let mut given = 0;
        let cost = count::during(|| given = count_of(&text));
        assert_eq!(given, wanted, "{before:?}, 1,000 marks, {after:?}");
        assert_eq!(cost, text.chars().count(), "{before:?} and {after:?}");
    }
    // The flag alone differs from its form with no mark: rule GB12 wants its halves side by side.
    assert_eq!(count_of("\u{1F1EE}\u{1F1F3}"), 1);
}

#[test]
fn joined_consonants_of_hindi_and_telugu() {
    assert_eq!(
        count_of("\u{915}\u{94D}\u{937}\u{93F}"),
        1,
        "kssi, in Hindi"
    );
    assert_eq!(count_of("\u{C15}\u{C4D}\u{C37}"), 1, "kssa, in Telugu");
    // The zero width non-joiner keeps the two consonants apart.
    assert_eq!(count_of("\u{915}\u{94D}\u{200C}\u{937}\u{93F}"), 2);
    assert_eq!(count_of("\u{C15}\u{C4D}\u{200C}\u{C37}"), 2);
}

#[test]
fn every_byte_is_in_one_letter() {
    for text in TEXTS {
        for length in 0..=text.len() {
            let mut end = 0;
            for letter in found(&text[..length]) {
                assert_eq!(letter.start, end, "{text:?} cut at {length}");
                assert!(letter.end > letter.start);
                end = letter.end;
            }
            assert_eq!(end, length, "{text:?} cut at {length}");
        }
    }
}

#[test]
fn every_number_is_a_place_and_gets_the_same_edges() {
    // Every place of each text, the next one, and the largest numbers there are.
    for text in TEXTS {
        let whole = found(text);
        for place in (0..=text.len() + 1).chain([MAX_BYTES + 1, usize::MAX - 1, usize::MAX]) {
            let holds = whole.iter().find(|letter| letter.contains(&place));
            let start = holds.map_or(text.len(), |letter| letter.start);
            assert_eq!(letter_start(text, place), Ok(start), "{text:?} at {place}");
            let next = holds.map(|letter| letter.end);
            assert_eq!(next_edge(text, place), Ok(next), "{text:?} at {place}");
            let before = whole.iter().rev().find(|letter| letter.start < place);
            let previous = before.map(|letter| letter.start);
            assert_eq!(
                previous_edge(text, place),
                Ok(previous),
                "{text:?} at {place}"
            );
            // Backspace first goes to the start of the letter that holds the place.
            let removed = whole.iter().find(|letter| letter.end == start).cloned();
            assert_eq!(backspace(text, place), Ok(removed), "{text:?} at {place}");
        }
    }
}

#[test]
fn backspace_takes_one_whole_letter() {
    let text = "te\u{301}".as_bytes();
    assert_eq!(
        backspace(text, text.len()),
        Ok(Some(1..4)),
        "e and its accent"
    );
    assert_eq!(
        backspace(text, 2),
        Ok(Some(0..1)),
        "inside a letter: from its start"
    );
    assert_eq!(backspace(text, 1), Ok(Some(0..1)));
    assert_eq!(backspace(text, 0), Ok(None));
    assert_eq!(
        backspace(b"a\r\n", 3),
        Ok(Some(1..3)),
        "a line end of two characters"
    );
    assert_eq!(backspace(b"", 0), Ok(None));
}

#[test]
fn an_empty_text_a_place_past_the_end_and_one_inside_a_character() {
    let empty: &[u8] = &[];
    let text = "te\u{301}".as_bytes(); // The accent is the bytes 2 and 3.
    assert!(found(empty).is_empty());
    for (text, place, start, next, previous, removed) in [
        (empty, 0, 0, None, None, None),
        (empty, 1, 0, None, None, None),
        (empty, usize::MAX, 0, None, None, None),
        (text, 4, 4, None, Some(1), Some(1..4)),
        (text, 5, 4, None, Some(1), Some(1..4)),
        (text, usize::MAX, 4, None, Some(1), Some(1..4)),
        (text, 3, 1, Some(4), Some(1), Some(0..1)),
        ("\u{301}".as_bytes(), 1, 0, Some(2), Some(0), None),
    ] {
        assert_eq!(letter_start(text, place), Ok(start), "{text:?}, {place}");
        assert_eq!(next_edge(text, place), Ok(next), "{text:?}, {place}");
        assert_eq!(
            previous_edge(text, place),
            Ok(previous),
            "{text:?}, {place}"
        );
        assert_eq!(backspace(text, place), Ok(removed), "{text:?}, {place}");
    }
}

#[test]
fn the_limit_is_kept_by_every_call() {
    let longest = vec![b'a'; MAX_BYTES];
    assert_eq!(found(&longest).len(), MAX_BYTES);
    assert_eq!(previous_edge(&longest, MAX_BYTES), Ok(Some(MAX_BYTES - 1)));
    let longer = vec![b'a'; MAX_BYTES + 1];
    assert!(letters(&longer).is_err());
    assert_eq!(letter_start(&longer, 0), Err(TooLong));
    assert_eq!(next_edge(&longer, 0), Err(TooLong));
    assert_eq!(previous_edge(&longer, 1), Err(TooLong));
    assert_eq!(backspace(&longer, 1), Err(TooLong));
}

#[test]
fn twice_the_text_costs_twice_the_reading() {
    let last = usize::MAX;
    reads::each_character(1, |text| {
        letters(text).is_ok_and(|letters| letters.count() > 0)
    });
    reads::each_character(1, |text| letter_start(text, last).is_ok());
    reads::each_character(1, |text| next_edge(text, last).is_ok());
    reads::each_character(1, |text| previous_edge(text, last).is_ok());
    reads::each_character(2, |text| backspace(text, last).is_ok());
}

#[test]
fn no_call_looks_a_character_up_more_than_twice() {
    for piece in [
        "\u{301}",
        "\u{1F1EE}",
        "\u{94D}",
        "\u{200D}",
        "\u{1F469}\u{200D}",
        "a",
    ] {
        let text = piece.repeat(MAX_BYTES / piece.len());
        let characters = text.chars().count();
        let text = text.as_bytes();
        let last = usize::MAX;
        let cost = |call: &dyn Fn() -> bool| count::during(|| assert!(call()));
        let whole = cost(&|| !found(text).is_empty());
        assert_eq!(whole, characters, "{piece:?}");
        // The calls that take a place read from the text's start, and Backspace does so twice.
        let start = cost(&|| letter_start(text, last).is_ok());
        assert_eq!(start, characters, "{piece:?}");
        let next = cost(&|| next_edge(text, last).is_ok());
        assert_eq!(next, characters, "{piece:?}");
        let previous = cost(&|| previous_edge(text, last).is_ok());
        assert_eq!(previous, characters, "{piece:?}");
        let removed = cost(&|| backspace(text, last).is_ok());
        assert_eq!(removed, 2 * characters, "{piece:?}");
    }
}
