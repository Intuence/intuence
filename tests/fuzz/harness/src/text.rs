//! Intuence UI's text engine (`intuence-typography`; ADR-0024 T3 (d), T4, T5 and T9; TASKS item
//! 441): its six calls on any bytes, at any place.
//!
//! An input is a place near the text (2 bytes), a place that may be any number (8 bytes), and the
//! text: every byte after them, UTF-8 or not. The calls get the text twice, as words in one line
//! and as those of a field with many lines. Each run is judged by what the calls promise:
//!
//! - **E1:** nothing panics, and no text this short is refused.
//! - **E2:** the letters hold every byte of the text exactly once, in order. None is empty, and
//!   none begins or ends inside a character's bytes.
//! - **E3:** every place where a line can end is the edge of a letter. The places go up, and the
//!   last is the text's end. None stands before a text's first letter.
//! - **E4:** a line must end at the text's end and, in many lines, after each line feed. It must
//!   end nowhere else.
//! - **E5:** at each place, the four calls that take one answer as the list of letters does.
//! - **E6:** a character that nobody sees counts as a sign. With U+FFFD in its place, the letters
//!   and the line places are the same ones.
//! - **E7:** no call reads a character more than [`MOST`] times, or looks one up more often. The
//!   engine counts both for this crate alone (its feature `count-work`), so no clock is asked. A
//!   loop that runs ahead over a long row of accents shows here.
//!
//! Which letters and which line places are the right ones is not judged: Unicode's own test files,
//! a second form of the rules and a second reading of the data do that in the engine's tests.
//!
//! The judge's messages hold counts and places, and nothing of the text.
//!
//! Written from ADR-0024 and the engine's own documentation.

use crate::devices::Cursor;
use intuence_typography::{
    LineEnd, MAX_BYTES, TooLong, Words, backspace, characters_read, letter_start, letters,
    line_places, look_ups, next_edge, previous_edge,
};
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How often a call may read each character of its text, and look it up.
const MOST: usize = 2;
/// A text up to this many bytes is asked at each of its places.
const SHORT: usize = 64;
/// What is judged of an input. A sign has three bytes and stands for one at least, so the text as
/// it is shown is short enough for the calls too.
const LONGEST: usize = MAX_BYTES / 3;

/// Runs the six calls on one input and judges them.
pub fn exercise(data: &[u8]) {
    let mut input = Cursor::new(data);
    let (near, any) = (input.u16(), input.u64());
    let text = input.rest();
    let text = &text[..text.len().min(LONGEST)];
    let mut places = vec![
        0,
        text.len(),
        usize::from(near) % (text.len() + 2),
        usize::try_from(any).unwrap_or(usize::MAX),
        usize::MAX,
    ];
    if text.len() <= SHORT {
        places.extend(1..text.len());
    }
    for kind in [Kind::OneLine, Kind::ManyLines] {
        judge(kind, text, &places);
    }
}

/// The two kinds of words that the engine knows. Both come from outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    OneLine,
    ManyLines,
}

impl Kind {
    pub(crate) fn words(self, text: &[u8]) -> Words<'_> {
        match self {
            Self::OneLine => Words::new(text),
            Self::ManyLines => Words::in_many_lines(text),
        }
    }
}

/// Judges every call on `text` as words of one `kind`, the four that take a place at each of
/// `places`.
pub fn judge(kind: Kind, text: &[u8], places: &[usize]) {
    let words = kind.words(text);
    let characters = character_ends(text);
    let count = characters.len();
    let found = letters_of(words, count);
    let lines = line_places_of(words, count);

    let mut end = 0;
    for letter in &found {
        assert!(
            letter.start == end && letter.end > end,
            "letters: {letter:?} follows the place {end} ({kind:?})"
        );
        end = letter.end;
        assert!(
            characters.binary_search(&end).is_ok(),
            "letters: the place {end} is inside a character ({kind:?})"
        );
    }
    assert_eq!(
        end,
        text.len(),
        "letters: bytes at the end are in no letter ({kind:?})"
    );

    let mut before = None;
    for &(place, _) in &lines {
        assert!(
            before.is_none_or(|before| before < place),
            "line_places: {place} follows {before:?} ({kind:?})"
        );
        assert!(
            place > 0 || text.is_empty(),
            "line_places: a line ends before the text's first letter ({kind:?})"
        );
        assert!(
            place == text.len() || found.binary_search_by_key(&place, |l| l.start).is_ok(),
            "line_places: {place} is inside a letter ({kind:?})"
        );
        before = Some(place);
    }
    assert_eq!(
        before,
        Some(text.len()),
        "line_places: the last place is not the text's end ({kind:?})"
    );
    let must: Vec<usize> = lines
        .iter()
        .filter(|(_, end)| *end == LineEnd::Must)
        .map(|(place, _)| *place)
        .collect();
    assert_eq!(
        must,
        must_end(kind, text),
        "line_places: where a line must end ({kind:?})"
    );

    // The letter that holds the byte at a place, and the edge before a place.
    let holds = |place: usize| found.get(found.partition_point(|letter| letter.end <= place));
    let edge_before = |place: usize| {
        let byte = place.min(text.len()).checked_sub(1)?;
        holds(byte).map(|letter| letter.start)
    };
    for &place in places {
        let start = holds(place).map_or(text.len(), |letter| letter.start);
        assert_eq!(
            asked("letter_start", count, || letter_start(words, place)),
            start,
            "letter_start at {place} ({kind:?})"
        );
        assert_eq!(
            asked("next_edge", count, || next_edge(words, place)),
            holds(place).map(|letter| letter.end),
            "next_edge at {place} ({kind:?})"
        );
        assert_eq!(
            asked("previous_edge", count, || previous_edge(words, place)),
            edge_before(place),
            "previous_edge at {place} ({kind:?})"
        );
        assert_eq!(
            asked("backspace", count, || backspace(words, place)),
            edge_before(start).map(|first| first..start),
            "backspace at {place} ({kind:?})"
        );
    }

    // The sign has three bytes, and what it stands for may have another number. So places are
    // compared by the count of characters before them.
    let shown = as_shown(kind, text);
    let shown_characters = character_ends(shown.as_bytes());
    let shown_words = kind.words(shown.as_bytes());
    let in_text = |place: usize| characters.partition_point(|end| *end <= place);
    let in_shown = |place: usize| shown_characters.partition_point(|end| *end <= place);
    let edges = |found: &[Range<usize>], before: &dyn Fn(usize) -> usize| -> Vec<usize> {
        found.iter().map(|letter| before(letter.end)).collect()
    };
    assert_eq!(
        edges(&found, &in_text),
        edges(&letters_of(shown_words, count), &in_shown),
        "letters: the text and the text as it is shown differ ({kind:?})"
    );
    let ends = |lines: &[(usize, LineEnd)], before: &dyn Fn(usize) -> usize| -> Vec<_> {
        lines.iter().map(|(at, end)| (before(*at), *end)).collect()
    };
    assert_eq!(
        ends(&lines, &in_text),
        ends(&line_places_of(shown_words, count), &in_shown),
        "line_places: the text and the text as it is shown differ ({kind:?})"
    );
}

fn letters_of(words: Words<'_>, characters: usize) -> Vec<Range<usize>> {
    asked("letters", characters, || Ok(letters(words)?.collect()))
}

fn line_places_of(words: Words<'_>, characters: usize) -> Vec<(usize, LineEnd)> {
    asked("line_places", characters, || {
        Ok(line_places(words)?.collect())
    })
}

/// The places where a line must end: the text's end, and in many lines the end of each line feed.
fn must_end(kind: Kind, text: &[u8]) -> Vec<usize> {
    let mut places = Vec::new();
    if kind == Kind::ManyLines {
        let bytes = (1..).zip(text);
        places.extend(
            bytes
                .filter(|(_, byte)| **byte == b'\n')
                .map(|(end, _)| end),
        );
    }
    if places.last() != Some(&text.len()) {
        places.push(text.len());
    }
    places
}

/// `text` with U+FFFD in place of each character that [`nobody_sees`], and of each bad piece.
fn as_shown(kind: Kind, text: &[u8]) -> String {
    let shown = |character: char| {
        let ends_a_line = kind == Kind::ManyLines && character == '\n';
        if nobody_sees(character) && !ends_a_line {
            char::REPLACEMENT_CHARACTER
        } else {
            character
        }
    };
    String::from_utf8_lossy(text).chars().map(shown).collect()
}

/// Whether `character` is one of those that ADR-0024 T3 (d) gives a sign to. The standard library
/// knows the control characters and the spaces by its own data, and the others are named here by
/// hand. They are not all: the whole list is judged in the engine's tests.
pub(crate) fn nobody_sees(character: char) -> bool {
    character.is_control()
        || (character.is_whitespace() && character != ' ')
        || matches!(
            character,
            '\u{AD}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{E0000}'..='\u{E0FFF}'
        )
}

/// Waits until no other thread of this process uses the engine, and keeps it so for as long as the
/// answer lives. The engine counts for the whole process, and a test program has several threads.
pub(crate) fn alone() -> MutexGuard<'static, ()> {
    static COUNTING: Mutex<()> = Mutex::new(());
    COUNTING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What `call` answers. It must not refuse the text, and may read each of the text's `characters`,
/// and look it up, [`MOST`] times at most.
fn asked<T>(name: &str, characters: usize, call: impl FnOnce() -> Result<T, TooLong>) -> T {
    let counting = alone();
    let (read, looked_up) = (characters_read(), look_ups());
    let answer = call();
    let costs = [
        ("reads", characters_read().wrapping_sub(read)),
        ("look-ups", look_ups().wrapping_sub(looked_up)),
    ];
    drop(counting);
    for (what, cost) in costs {
        assert!(
            cost <= MOST * characters,
            "{name}: {cost} {what} for {characters} characters"
        );
    }
    match answer {
        Ok(answer) => answer,
        Err(TooLong) => panic!("{name}: a text of {characters} characters is refused"),
    }
}

/// Where each character of `text` ends, in bytes. A bad piece is one character, as
/// `String::from_utf8_lossy` has it. The engine reads a text by another of the standard library's
/// ways (`utf8_chunks`).
pub(crate) fn character_ends(text: &[u8]) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut at = 0;
    while let Some(rest) = text.get(at..).filter(|rest| !rest.is_empty()) {
        let (good, bad) = match std::str::from_utf8(rest) {
            Ok(_) => (rest.len(), 0),
            Err(error) => {
                let good = error.valid_up_to();
                (good, error.error_len().unwrap_or(rest.len() - good))
            }
        };
        // In good UTF-8 a character ends where the next byte does not go on with it.
        ends.extend(
            (1..=good)
                .filter(|end| *end == good || rest[*end] & 0xC0 != 0x80)
                .map(|end| at + end),
        );
        at += good + bad;
        if bad > 0 {
            ends.push(at);
        }
    }
    ends
}

/// The committed seeds of `text_engine`, in order.
pub fn seeds() -> Vec<Vec<u8>> {
    let seed = |near: u16, any: u64, text: &[u8]| {
        let mut seed = near.to_le_bytes().to_vec();
        seed.extend(any.to_le_bytes());
        seed.extend(text);
        seed
    };
    vec![
        seed(0, 0, b""),
        seed(
            3,
            5,
            b"A short line.\nAnother,\r\nand 1,234.50 (or so) - \"that's all\".",
        ),
        // Telugu and Hindi, with signs that join letters.
        seed(7, 20, "తెలుగు క్ష్మి\nहिन्दी क्षत्रिय".as_bytes()),
        // Arabic and Hebrew, and a hidden sign that turns the direction round.
        seed(4, 9, "سلام שלום \u{202E}abc\u{202C} \u{200F}1".as_bytes()),
        // A family of three, a hand with a skin colour, two flags and half of one.
        seed(
            10,
            4,
            "\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467} \u{1F44B}\u{1F3FD} \
             \u{1F1EE}\u{1F1F3}\u{1F1EB}\u{1F1F7}\u{1F1EE}"
                .as_bytes(),
        ),
        // Bytes that are not UTF-8: alone, cut short, and with an accent after them.
        seed(
            2,
            6,
            b"ab\xFFc\xE2\x82 \xC0\xAF\xCC\x81 \xED\xA0\x80 \xF0\x9F",
        ),
        // Places where a line may not end: quotation marks, joiners, spaces that hold.
        seed(
            5,
            12,
            "\u{AB}\u{A0}a\u{A0}\u{BB} \u{201C}b\u{201D}\u{2060}c\u{200B}d\u{AD}e \
             \u{2014} 50\u{A0}%"
                .as_bytes(),
        ),
        // Characters that nobody sees, each between two that change the rules' answer: a line feed
        // behind a carriage return, both separators, a tag, and a variation selector.
        seed(
            8,
            30,
            "a\r\nb\u{2028}c\u{2029}d\u{B}e\u{E0041}\u{301}f\u{FE0F}\u{200D}\u{1F469}\n\n\
             \u{85}g"
                .as_bytes(),
        ),
        // A sign for numbers that joins what follows it, before a hidden character and at the end.
        seed(
            1,
            3,
            "\u{600}\u{200B}1 \u{600}\n\u{600}2\u{3000}\u{600}".as_bytes(),
        ),
        // Long rows of one kind: what a loop that runs ahead would read again and again.
        seed(
            900,
            u64::MAX,
            format!("a{}", "\u{301}".repeat(1000)).as_bytes(),
        ),
        seed(901, 1 << 40, "\u{1F1EE}".repeat(500).as_bytes()),
        seed(300, 700, " \u{301}".repeat(400).as_bytes()),
        seed(500, 1500, "\u{915}\u{94D}\u{200D}".repeat(200).as_bytes()),
        seed(777, 2000, "\u{202E}\n".repeat(400).as_bytes()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixed_bytes;

    #[test]
    fn the_committed_seeds_are_current() {
        crate::devices::check_seeds("text_engine", &seeds());
    }

    #[test]
    fn every_seed_runs_clean() {
        for seed in seeds() {
            exercise(&seed);
        }
        exercise(&[]);
        exercise(&[0xFF; 1200]);
        // Each byte becomes a sign of three. Then a text that is too long for the calls.
        exercise(&[0xFF; LONGEST + 10]);
        exercise(&[b'a'; MAX_BYTES + 100]);
    }

    #[test]
    fn a_bad_piece_is_one_character() {
        assert!(character_ends(b"").is_empty());
        assert_eq!(character_ends("a\u{E9}\u{20AC}".as_bytes()), [1, 3, 6]);
        // One bad byte, a character cut short by the next one, and one cut short by the end.
        assert_eq!(character_ends(b"a\xFF\xE2\x82b\xF0\x9F"), [1, 2, 4, 5, 7]);
        for seed in 0..200 {
            let text = fixed_bytes(seed, 60);
            let characters = String::from_utf8_lossy(&text).chars().count();
            assert_eq!(character_ends(&text).len(), characters, "seed {seed}");
        }
    }

    /// What this file says of its own: which places it takes for the end of a line, and what it
    /// takes for a sign.
    #[test]
    fn the_judge_knows_the_two_kinds() {
        let text = b"a\r\n\nb\xC2\xA0\xFF";
        assert_eq!(must_end(Kind::OneLine, text), [8]);
        assert_eq!(must_end(Kind::ManyLines, text), [3, 4, 8]);
        assert_eq!(must_end(Kind::ManyLines, b"a\n"), [2]);
        assert_eq!(must_end(Kind::ManyLines, b""), [0]);
        assert_eq!(
            as_shown(Kind::OneLine, text),
            "a\u{FFFD}\u{FFFD}\u{FFFD}b\u{FFFD}\u{FFFD}"
        );
        assert_eq!(
            as_shown(Kind::ManyLines, text),
            "a\u{FFFD}\n\nb\u{FFFD}\u{FFFD}"
        );
        assert_eq!(as_shown(Kind::OneLine, b"a b"), "a b");
    }

    /// Texts of a few characters that the rules treat apart, in any order, and plain bytes.
    #[test]
    fn mixed_texts_run_clean() {
        let some: Vec<char> =
            "a1 ,\n\r\"(\u{AB}\u{AD}\u{301}\u{200B}\u{200D}\u{2060}\u{915}\u{94D}\
                               \u{1100}\u{1161}\u{11A8}\u{3042}\u{1F469}\u{1F3FD}\u{1F1EE}\u{600}\
                               \u{A0}\u{2028}\u{202E}\u{3164}\u{FE0F}\u{E0041}"
                .chars()
                .collect();
        for seed in 0..500 {
            let bytes = fixed_bytes(seed, 50);
            exercise(&bytes);
            let mut mixed = bytes[..10].to_vec();
            let text: String = bytes[10..]
                .iter()
                .map(|byte| some[usize::from(*byte) % some.len()])
                .collect();
            mixed.extend(text.as_bytes());
            exercise(&mixed);
        }
    }
}
