use super::*;
use crate::MAX_BYTES;
use crate::chars::reads;
use crate::sequences::{every_text, joined, kinds, long_texts};
use crate::tables::lines::{BK, CLASS_BITS, CR, LF, NL, SP, ZW, ZWJ};
use crate::tables::{count, line_value};
use crate::unicode_tests;
// The rules alone: these names stand in front of the calls that show signs.
use crate::words::without_signs::{letters, line_places};

const UNICODE: &str = include_str!(
    "../../../../developer-tools/text-tables/data/ucd-18.0.0/auxiliary/LineBreakTest.txt"
);

/// A family of three: one emoji, joined from three.
const FAMILY: &str = "\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467}";

fn found(text: &str) -> Vec<(usize, LineEnd)> {
    line_places(text.as_bytes())
        .expect("a short text")
        .collect()
}

/// What the annex's rules give, before the places inside letters are left out.
fn by_the_rules(text: &str) -> Vec<(usize, LineEnd)> {
    rules::Places::new(Words::without_signs(text.as_bytes())).collect()
}

/// `text` with a `|` at each place where a line may end, and a `¶` where it must.
fn marked(text: &str, places: &[(usize, LineEnd)]) -> String {
    let mut out = String::new();
    let mut from = 0;
    for (place, end) in places {
        out.push_str(&text[from..*place]);
        out.push(if *end == LineEnd::May { '|' } else { '¶' });
        from = *place;
    }
    out
}

#[test]
fn unicodes_own_test_file_whole() {
    let cases = unicode_tests::read("LineBreakTest.txt", UNICODE).expect("the file");
    let mut wrong = Vec::new();
    for case in &cases {
        let places: Vec<usize> = by_the_rules(&case.text).iter().map(|(at, _)| *at).collect();
        if places != case.breaks {
            wrong.push(format!(
                "line {}: {places:?}, not {:?}",
                case.line, case.breaks
            ));
        }
    }
    let shown = &wrong[..wrong.len().min(40)];
    assert!(
        wrong.is_empty(),
        "{} of {}: {shown:#?}",
        wrong.len(),
        cases.len()
    );
    println!("LineBreakTest.txt: {} lines", cases.len());
}

/// At least one text for each rule, worked out by hand from the annex. `|` is a place where the
/// line may end; at each text's end it must. Unicode's file tries pairs above all, and many rules
/// ask about three or four units.
const EXAMPLES: &[(&str, &str)] = &[
    ("LB1", "\u{4E00}\u{3041}"),
    ("LB7", "a |b"),
    ("LB7", "a \u{200B}|b"),
    ("LB8", "a\u{200B} |)"),
    ("LB8a", "\u{4E00}\u{200D}\u{4E00}"),
    ("LB9", "(\u{301} a"),
    ("LB10", "\u{301}a"),
    ("LB10", "a |\u{301}b"),
    ("LB11", "\u{4E00}\u{2060}\u{4E00}"),
    ("LB12", "\u{4E00}\u{A0}\u{4E00}"),
    ("LB12a", "a |\u{A0}b"),
    ("LB12a", "a-|\u{A0}b"),
    ("LB12a", "a\u{2010}|\u{A0}b"),
    ("LB12a", "a\u{2013}\u{A0}b"),
    ("LB13", "a ! ) } /"),
    ("LB14", "( a"),
    ("LB15a", "\u{AB} b"),
    ("LB15a", "a\u{AB} |b"),
    ("LB15b", "b \u{BB} |c"),
    ("LB15b", "b |\u{BB}c"),
    ("LB15c", "a |.5"),
    ("LB15d", "a .b"),
    ("LB16", "a) \u{3005}"),
    ("LB17", "\u{2014} \u{2014}"),
    ("LB18", "a |-"),
    ("LB19", "\u{4E00}\"\u{4E00}"),
    ("LB19a", "a\u{201C}\u{4E00}"),
    ("LB19a", "\u{4E00}\u{201C}a"),
    ("LB19a", "\u{4E00}\u{201D}a"),
    ("LB19a", "a\u{201D}\u{4E00}"),
    ("LB19a", "\u{4E00}|\u{201C}\u{4E00}\u{201D}|\u{4E00}"),
    ("LB20", "\u{B4}|\u{FFFC}|-a"),
    ("LB20a", "a |-b"),
    ("LB21", "a-|b"),
    ("LB21", "a\u{2010}|b"),
    ("LB21", "\u{4E00}\u{3000}|\u{4E00}\u{3005}|\u{4E00}"),
    ("LB21", "\u{B4}\u{4E00}"),
    ("LB21a", "\u{5D0}-b"),
    ("LB21a", "\u{5D0}-|\u{5D0}"),
    ("LB21b", "a/\u{5D0}"),
    ("LB21b", "a/|b"),
    ("LB22", "\u{4E00}\u{2026}|\u{4E00}"),
    ("LB23", "a1b"),
    ("LB23a", "$\u{4E00}%"),
    ("LB24", "$a%"),
    ("LB25", "$1%"),
    ("LB25", "1)%"),
    ("LB25", "a)|%"),
    ("LB25", "1/2"),
    ("LB25", "a/|2"),
    ("LB25", "$(1"),
    ("LB25", "$(.1"),
    ("LB25", "$|(a"),
    ("LB25", "a |-1"),
    ("LB26", "\u{1100}\u{1161}\u{11A8}|\u{AC01}\u{11A8}"),
    ("LB27", "$\u{AC00}%"),
    ("LB28", "ab"),
    ("LB28", "a\u{1F8FF}b"),
    ("LB28a", "\u{11003}\u{11005}"),
    ("LB28a", "\u{11005}\u{11046}\u{11005}"),
    ("LB28a", "\u{1BC0}\u{1BC1}\u{1BF2}"),
    ("LB28a", "\u{1BC0}|\u{1BC1}"),
    ("LB29", "\u{4E00}.a"),
    ("LB30", "a(b)c"),
    ("LB30", "a|\u{FF08}b"),
    ("LB30a", "\u{1F1EE}\u{1F1F3}|\u{1F1EE}\u{1F1F3}|\u{1F1EE}"),
    ("LB30b", "\u{1F469}\u{1F3FB}"),
    ("LB30b", "\u{4E00}|\u{1F3FB}"),
    ("LB30b", "\u{1FFFD}\u{1F3FB}"),
    ("LB30b", "\u{1F8FF}\u{1F3FB}"),
    ("LB31", "\u{4E00}|\u{4E00}"),
    ("LB31", "\u{AC00}|\u{AC00}"),
];

#[test]
fn each_rule_by_an_example() {
    let mut wrong = Vec::new();
    for (rule, example) in EXAMPLES {
        let text = example.replace('|', "");
        let given = marked(&text, &by_the_rules(&text));
        if given != format!("{example}¶") {
            wrong.push(format!("{rule}: {example:?}, and the rules gave {given:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Characters for the rules that ask about four units or more: numbers, quotation marks, and
/// syllables with flags and marks.
const GROUPS: [&str; 3] = [
    "1./)($%-",
    "a\u{4E00}\u{AB}\u{BB}\" (\u{301}",
    "\u{11003}\u{11005}\u{11046}\u{1BC0}\u{1BF2}\u{1F1EE}\u{200D}\u{301}",
];

/// Fails unless the engine and the slow form of the rules give the same places for `text`.
fn both_forms_agree(text: &[char]) {
    let (whole, places) = joined(text);
    let slowly: Vec<(usize, LineEnd)> = slow::places(text)
        .into_iter()
        .map(|(at, end)| (places[at], end))
        .collect();
    let given = by_the_rules(&whole);
    assert_eq!(given, slowly, "the engine, then the slow form: {text:?}");
}

#[test]
fn the_engine_and_the_slow_form_agree() {
    let kinds = kinds(line_value);
    println!("line breaks: {} kinds of characters", kinds.len());
    for length in 1..=3 {
        every_text(&kinds, length, both_forms_agree);
    }
    for group in GROUPS {
        let group: Vec<char> = group.chars().collect();
        every_text(&group, 5, both_forms_agree);
    }
    long_texts(&kinds, 50_000, both_forms_agree);
}

#[test]
fn a_long_run_of_marks_changes_no_answer() {
    // Rule LB9: marks belong to the character before them, except after these, and marks after a
    // joiner would undo it. So every example has the same places with 1,000 marks on each other
    // character, and each character is still looked up once.
    let marks = "\u{301}".repeat(1_000);
    let carries = |character: char| {
        let class = line_value(character) & CLASS_BITS;
        character != '|' && !matches!(class, BK | CR | LF | NL | SP | ZW | ZWJ)
    };
    for (rule, example) in EXAMPLES {
        let mut expected = String::new();
        for character in example.chars() {
            expected.push(character);
            if carries(character) {
                expected.push_str(&marks);
            }
        }
        let text = expected.replace('|', "");
        let mut given = Vec::new();
        let cost = count::during(|| given = by_the_rules(&text));
        // The text is too long to be shown.
        let same = marked(&text, &given) == format!("{expected}¶");
        assert!(same, "{rule}: {example:?} with marks: {given:?}");
        assert_eq!(cost, text.chars().count(), "{rule}: {example:?}");
    }
}

#[test]
fn an_empty_text_ends_where_it_begins() {
    assert_eq!(found(""), [(0, LineEnd::Must)]);
}

#[test]
fn where_a_line_must_end() {
    // Unicode's file does not tell "may" from "must". A text that ends with the end of a line has
    // no empty line after it.
    for example in [
        "¶",
        "one |two\n¶three¶",
        "a\r\n¶b\r¶c\u{85}¶d\u{2028}¶e\u{B}¶f\u{C}¶",
        "a \n¶\n¶(\n¶a¶",
    ] {
        let text = example.replace(['|', '¶'], "");
        assert_eq!(marked(&text, &found(&text)), example);
    }
}

#[test]
fn thai_breaks_at_spaces_only() {
    let word = "\u{E01}\u{E34}\u{E19}\u{E02}\u{E49}\u{E32}\u{E27}";
    let text = format!("{word} {word}");
    assert_eq!(marked(&text, &found(&text)), format!("{word} |{word}¶"));
}

#[test]
fn a_joined_emoji_is_never_cut() {
    let text = format!("{FAMILY}{FAMILY}");
    assert_eq!(marked(&text, &found(&text)), format!("{FAMILY}|{FAMILY}¶"));
}

#[test]
fn a_loose_accent_stays_with_its_space() {
    // The two are one letter, and the annex has a place between them.
    let text = "a \u{301}b";
    assert!(by_the_rules(text).contains(&(2, LineEnd::May)));
    assert_eq!(marked(text, &found(text)), format!("{text}¶"));
}

#[test]
fn nothing_is_left_out_but_places_inside_letters() {
    let cases = unicode_tests::read("LineBreakTest.txt", UNICODE).expect("the file");
    let mut left_out = 0;
    for case in &cases {
        let edges: Vec<usize> = letters(case.text.as_bytes())
            .expect("a short text")
            .map(|letter| letter.end)
            .collect();
        let given = found(&case.text);
        for (place, _) in &given {
            assert!(edges.contains(place), "line {}: {place}", case.line);
        }
        for (place, end) in by_the_rules(&case.text) {
            if !given.contains(&(place, end)) {
                assert!(!edges.contains(&place), "line {}: {place}", case.line);
                assert_eq!(end, LineEnd::May, "line {}: {place}", case.line);
                left_out += 1;
            }
        }
    }
    println!("LineBreakTest.txt: {left_out} places inside a letter, left out");
}

#[test]
fn the_limit_is_kept() {
    assert!(line_places(&vec![b'a'; MAX_BYTES]).is_ok());
    assert!(line_places(&vec![b'a'; MAX_BYTES + 1]).is_err());
}

#[test]
fn twice_the_text_costs_twice_the_reading() {
    // Once for the rules, and once for the letters.
    reads::each_character(2, |text| {
        line_places(text).is_ok_and(|places| places.count() > 0)
    });
}

#[test]
fn a_hostile_text_costs_two_look_ups_for_each_character() {
    // One in each table, whatever stands beside it.
    for piece in [
        "\u{301}",
        "\u{1F1EE}",
        "\"",
        "\u{AB}",
        " ",
        "\u{200B}",
        "(",
        "1,",
        "a",
    ] {
        let text = piece.repeat(MAX_BYTES / piece.len());
        let characters = text.chars().count();
        let cost = count::during(|| assert!(!found(&text).is_empty()));
        assert_eq!(cost, 2 * characters, "{piece:?}");
    }
}
