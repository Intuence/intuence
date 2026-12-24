//! The signs for hidden characters (ADR-0024 T3 (d)), through the calls that a control gets.

use super::without_signs;
use crate::chars::characters;
use crate::sequences::{every_text, joined, long_texts};
use crate::tables::{count, is_hidden};
use crate::*;

const SIGN: char = char::REPLACEMENT_CHARACTER;

/// One kind of words: its name, how a text becomes words of it, and the characters that keep their
/// power there.
type KindOfWords = (&'static str, fn(&[u8]) -> Words<'_>, &'static str);

const KINDS: [KindOfWords; 2] = [
    ("in one line", in_one_line, ""),
    ("in many lines", in_many_lines, "\n"),
];

fn in_one_line(text: &[u8]) -> Words<'_> {
    Words::new(text)
}

fn in_many_lines(text: &[u8]) -> Words<'_> {
    Words::in_many_lines(text)
}

/// What the rules get for `words`, and so what is there to be drawn.
fn shown(words: Words<'_>) -> String {
    characters(words).map(|placed| placed.character).collect()
}

fn letter_ends(words: Words<'_>) -> Vec<usize> {
    let letters = letters(words).expect("a short text");
    letters.map(|letter| letter.end).collect()
}

fn places(words: Words<'_>) -> Vec<(usize, LineEnd)> {
    line_places(words).expect("a short text").collect()
}

/// Every character by itself: a sign where the list has it, and otherwise the character. That the
/// list is right is shown in `second_reading.rs`.
#[test]
fn every_hidden_character_has_a_sign_and_no_other_does() {
    for (kind, words, keep) in KINDS {
        let mut signs = 0;
        for character in char::MIN..=char::MAX {
            let mut bytes = [0; 4];
            let text = character.encode_utf8(&mut bytes).as_bytes();
            let mut read = characters(words(text)).map(|placed| placed.character);
            let sign = is_hidden(character) && !keep.contains(character);
            let wanted = if sign { SIGN } else { character };
            assert_eq!(read.next(), Some(wanted), "{character:?} {kind}");
            assert_eq!(read.next(), None, "{character:?} {kind}");
            signs += usize::from(sign);
        }
        println!("{kind}: {signs} characters have a sign");
    }
}

/// One character of each group that the decision names, and by hand.
#[test]
fn each_group_of_the_list_has_its_sign() {
    for (group, character) in [
        ("a control character", '\u{7}'),
        ("a control character of the second block", '\u{85}'),
        ("the end of a line", '\u{2028}'),
        ("the end of a paragraph", '\u{2029}'),
        ("a space that keeps words together", '\u{A0}'),
        ("a wide space", '\u{2003}'),
        ("one that turns the direction", '\u{202E}'),
        ("a joiner", '\u{200D}'),
        ("a soft hyphen", '\u{AD}'),
        ("a mark around a note between the lines", '\u{FFF9}'),
        ("one that places hieroglyphs", '\u{13430}'),
        ("a variation selector", '\u{FE0F}'),
        ("a filler of Korean", '\u{3164}'),
        ("a tag", '\u{E0041}'),
        ("a free place among the tags", '\u{E0002}'),
        ("a free place that is kept for hidden ones", '\u{FFF0}'),
    ] {
        let text = format!("a{character}b");
        for (kind, words, _) in KINDS {
            let given = shown(words(text.as_bytes()));
            assert_eq!(given, format!("a{SIGN}b"), "{group}, {kind}");
        }
    }
    // The ordinary space, the visible format characters, a letter, an accent, an emoji, and two
    // that nobody has given a meaning to.
    let text =
        "a \u{600}1\u{6DD}\u{70F}\u{890}\u{8E2}\u{110BD}\u{915}\u{301}\u{1F469}\u{E000}\u{378}";
    for (kind, words, _) in KINDS {
        assert_eq!(shown(words(text.as_bytes())), text, "{kind}");
    }
}

/// The seven characters after which Unicode's rules must end a line.
#[test]
fn only_a_line_feed_ends_a_line_and_only_in_a_field_of_many_lines() {
    let line_ends = [
        '\n', '\u{B}', '\u{C}', '\r', '\u{85}', '\u{2028}', '\u{2029}',
    ];
    for character in line_ends {
        let text = format!("a{character}b");
        let text = text.as_bytes();
        let before_b = text.len() - 1;
        let by_the_rules: Vec<_> = without_signs::line_places(text)
            .expect("a short text")
            .collect();
        let two = [(before_b, LineEnd::Must), (text.len(), LineEnd::Must)];
        assert_eq!(by_the_rules, two, "{character:?} by Unicode's rules");

        let one = [(text.len(), LineEnd::Must)];
        let signed = format!("a{SIGN}b");
        assert_eq!(shown(Words::new(text)), signed, "{character:?}");
        assert_eq!(places(Words::new(text)), one, "{character:?}");
        let many = Words::in_many_lines(text);
        if character == '\n' {
            assert_eq!(shown(many), "a\nb");
            assert_eq!(places(many), two);
        } else {
            assert_eq!(shown(many), signed, "{character:?} in many lines");
            assert_eq!(places(many), one, "{character:?} in many lines");
        }
    }
}

#[test]
fn a_carriage_return_is_a_sign_of_its_own() {
    let text = b"a\r\nb";
    let many = Words::in_many_lines(text);
    assert_eq!(shown(many), format!("a{SIGN}\nb"));
    assert_eq!(places(many), [(3, LineEnd::Must), (4, LineEnd::Must)]);
    assert_eq!(shown(Words::new(text)), format!("a{SIGN}{SIGN}b"));
    for (kind, words, _) in KINDS {
        let words = words(text);
        // Unicode's rule GB3 keeps the two together. Here Backspace takes one at a time.
        assert_eq!(letter_ends(words), [1, 2, 3, 4], "{kind}");
        assert_eq!(backspace(words, 3), Ok(Some(2..3)), "{kind}");
        assert_eq!(backspace(words, 2), Ok(Some(1..2)), "{kind}");
    }
}

/// Three hidden characters after which Unicode's rules let a line end.
#[test]
fn a_hidden_character_is_no_place_to_break() {
    for character in ['\u{200B}', '\u{AD}', '\u{2003}'] {
        let text = format!("ab{character}cd");
        let text = text.as_bytes();
        let by_the_rules = without_signs::line_places(text).expect("a short text");
        assert_eq!(by_the_rules.count(), 2, "{character:?} by Unicode's rules");
        for (kind, words, _) in KINDS {
            let end = [(text.len(), LineEnd::Must)];
            assert_eq!(places(words(text)), end, "{character:?} {kind}");
        }
    }
}

/// A sign alone is one letter. A mark after it, and a character that reaches over it, make a longer
/// one: Backspace takes that whole, and the sign is still there.
#[test]
fn a_sign_inside_a_longer_letter_is_still_there() {
    let cases: [(&str, String, &[usize]); 4] = [
        ("e\u{200B}x", format!("e{SIGN}x"), &[1, 4, 5]),
        ("\u{200B}\u{301}x", format!("{SIGN}\u{301}x"), &[5, 6]),
        ("\u{600}\u{200B}x", format!("\u{600}{SIGN}x"), &[5, 6]),
        (
            "\u{600}\u{200B}\u{301}x",
            format!("\u{600}{SIGN}\u{301}x"),
            &[7, 8],
        ),
    ];
    for (text, signed, ends) in cases {
        for (kind, words, _) in KINDS {
            let words = words(text.as_bytes());
            assert_eq!(shown(words), signed, "{text:?} {kind}");
            assert_eq!(letter_ends(words), ends, "{text:?} {kind}");
            // With the cursor before the "x".
            let end = text.len() - 1;
            let start = ends.iter().rev().nth(2).copied().unwrap_or(0);
            let removed = backspace(words, end);
            assert_eq!(removed, Ok(Some(start..end)), "{text:?} {kind}");
        }
    }
}

/// Eleven hidden characters, and seven that the rules treat each in its own way.
const HIDDEN: &str = "\n\r\t\u{2028}\u{200B}\u{200D}\u{AD}\u{2003}\u{FE0F}\u{E0041}\u{3164}";
const OTHERS: &str = "a \u{301}\u{94D}\u{915}\u{1F469}\u{600}";

/// Fails unless each of the six calls gives, for `text`, what Unicode's rules give for the text as
/// it is shown. A sign has three bytes, and what it stands for may have another number. So the
/// answers are compared by the count of characters before a place.
fn the_answers_are_those_for_what_is_shown(text: &[char]) {
    let (whole, own_places) = joined(text);
    let whole = whole.as_bytes();
    for (kind, words, keep) in KINDS {
        let signed: Vec<char> = text
            .iter()
            .map(|character| {
                let sign = HIDDEN.contains(*character) && !keep.contains(*character);
                if sign { SIGN } else { *character }
            })
            .collect();
        let (signed, shown_places) = joined(&signed);
        let signed = signed.as_bytes();
        let words = words(whole);
        // The place in the text itself that has as many characters before it.
        let own = |place: usize| {
            let at = shown_places.iter().position(|shown| *shown == place);
            own_places[at.expect("the edge of a character")]
        };
        let own_range = |range: core::ops::Range<usize>| own(range.start)..own(range.end);

        let given: Vec<_> = letters(words).expect("a short text").collect();
        let wanted = without_signs::letters(signed).expect("a short text");
        let wanted: Vec<_> = wanted.map(own_range).collect();
        assert_eq!(given, wanted, "letters of {text:?} {kind}");

        let wanted = without_signs::line_places(signed).expect("a short text");
        let wanted: Vec<_> = wanted.map(|(place, end)| (own(place), end)).collect();
        assert_eq!(places(words), wanted, "line places of {text:?} {kind}");

        for (at, there) in own_places.iter().zip(&shown_places) {
            let start = without_signs::letter_start(signed, *there).map(own);
            assert_eq!(letter_start(words, *at), start, "{text:?} at {at} {kind}");
            let next = without_signs::next_edge(signed, *there).map(|edge| edge.map(own));
            assert_eq!(next_edge(words, *at), next, "{text:?} at {at} {kind}");
            let previous = without_signs::previous_edge(signed, *there).map(|edge| edge.map(own));
            let given = previous_edge(words, *at);
            assert_eq!(given, previous, "{text:?} at {at} {kind}");
            let removed = without_signs::backspace(signed, *there).map(|gone| gone.map(own_range));
            assert_eq!(backspace(words, *at), removed, "{text:?} at {at} {kind}");
        }
    }
}

#[test]
fn all_six_calls_answer_for_the_text_as_it_is_shown() {
    let characters: Vec<char> = HIDDEN.chars().chain(OTHERS.chars()).collect();
    assert_eq!(characters.len(), 18);
    for length in 1..=3 {
        every_text(&characters, length, the_answers_are_those_for_what_is_shown);
    }
    long_texts(&characters, 5_000, the_answers_are_those_for_what_is_shown);
}

/// A thousand hidden characters in a row are a thousand signs, and none of them costs more than a
/// letter that everybody sees.
#[test]
fn a_hidden_character_costs_what_any_other_does() {
    let mut costs = Vec::new();
    for character in ['a', '\0', '\n', '\u{200B}', '\u{E0FFF}', '\u{10FFFF}'] {
        let text = character.to_string().repeat(1_000);
        let words = Words::new(text.as_bytes());
        let mut count_of = 0;
        let mut look_ups = 0;
        let ranges = count::ranges_during(|| {
            look_ups = count::during(|| count_of = letter_ends(words).len());
        });
        assert_eq!(count_of, 1_000, "{character:?}");
        costs.push((look_ups, ranges));
    }
    assert!(costs.iter().all(|cost| *cost == costs[0]), "{costs:?}");
    assert_eq!(costs[0].0, 1_000);
}
