//! What a second start says about an open find of J10 (TASKS items 258 and 425).
//!
//! An open find is four numbers that would be four letters of the typed word and don't look like a leak
//! ([`crate::typed_numbers`]). It is chance, or a leak all the same. So the same package is started once more
//! on the same computer, with the same options and the same way out, in a freshly unpacked folder. Another
//! word is typed there. No two of [`crate::typed_search::WORDS`] share four letters in a row.
//!
//! **What comes out:**
//!
//! - The new word fails at once in the second start, or it has an open find in the same kind of number and at
//!   the same distance as one in the first start: J10 **failed.**
//! - The new word has any other open find: **not settled.** Whoever decides on the list gets both.
//! - The new word has none, and the first word stands there again in the same rows: **chance is shown.** Nobody
//!   typed it there, and the folder is new.
//! - Neither word is there: **to be read.** A leak can show in one start and not in the next, such as a line
//!   that is written only when keys were lost. So somebody has to read what each of the four numbers counts.
//!   This tool takes in no such reading, so that nothing here turns an open find into a pass but a start.
//!
//! Each open find is settled by itself. And a second start settles nothing if it shows nothing by itself, as
//! one in which its own word never stood on the program's page.

use crate::report::Outcome;
use crate::typed_files::{
    Arrival, Look, Written, judge, judge_with, open_finds, shows_nothing, tell,
};
use crate::typed_search::Word;

/// One start in which a word was typed. Two of them are always from one run of this tool, and so from one
/// computer: a look has times that no other run can read.
#[derive(Debug, Clone)]
pub struct Start {
    /// The word that was typed.
    pub word: Word,
    /// Whether it stood on the program's page.
    pub arrival: Arrival,
    /// What the start wrote.
    pub written: Written,
    /// The package's folder right after it was unpacked, before anything was started in it.
    pub package: Look,
    /// What the start file was given.
    pub options: Vec<String>,
    /// The way out, by its name in the list.
    pub way_out: String,
}

/// J10 on the `first` start, by what the `second` one shows about its open finds.
#[must_use]
pub fn settle(first: &Start, second: &Start) -> (Outcome, String) {
    let by_itself = judge(&first.word, &first.arrival, &first.written);
    let open = open_finds(&first.word, &first.written);
    if by_itself.0 == Outcome::Failed || open.is_empty() {
        return by_itself;
    }
    let with_first = |outcome, words: String| {
        let first = tell(&open);
        (outcome, format!("{words}. In the first start {first}"))
    };

    // A find in the second start comes first, whatever else is wrong with it.
    let (outcome, words) = judge(&second.word, &second.arrival, &second.written);
    if outcome == Outcome::Failed {
        return with_first(outcome, format!("in the second start {words}"));
    }
    let new = open_finds(&second.word, &second.written);
    if second.word != first.word && !new.is_empty() {
        let in_one_form = new
            .iter()
            .any(|(_, new)| open.iter().any(|(_, old)| new.has_the_form_of(old)));
        let new = tell(&new);
        return if in_one_form {
            with_first(
                Outcome::Failed,
                format!("in the second start another word stands in the same form: {new}"),
            )
        } else {
            with_first(
                Outcome::NotRun,
                format!("not settled, since the second start has a find of another form: {new}"),
            )
        };
    }
    let no_use = unlike(first, second)
        .map(str::to_owned)
        .or_else(|| shows_nothing(&second.word, &second.arrival, &second.written).err());
    if let Some(why) = no_use {
        return with_first(
            Outcome::NotRun,
            format!("not settled by the second start: {why}"),
        );
    }

    let there = open_finds(&first.word, &second.written);
    let mut chance = Vec::new();
    let mut to_read = Vec::new();
    for (name, find) in &open {
        let again = there
            .iter()
            .find(|(file, again)| file == name && again.stands_in_the_rows_of(find));
        match again {
            Some((_, again)) => chance.push(format!(
                "in {name}, first {find}; and in the second start {again}"
            )),
            None => to_read.push(format!("in {name}, {find}")),
        }
    }
    let shown = format!(
        "Chance is shown: nobody typed the first word in the second start, and it stands there in the same \
         rows: {}",
        chance.join("; and ")
    );
    if to_read.is_empty() {
        return judge_with(&first.word, &first.arrival, &first.written, Some(&shown));
    }
    let mut words = format!(
        "to be read: not found again with another word, and the first word is not there again either. \
         Somebody who did not run the start reads what each of the four numbers counts, and writes it down: {}",
        to_read.join("; and ")
    );
    if !chance.is_empty() {
        words = format!("{words}. {shown}");
    }
    (Outcome::NotRun, words)
}

/// Why `second` isn't `first` once more with another word, if it isn't.
fn unlike(first: &Start, second: &Start) -> Option<&'static str> {
    let (one, two) = (&first.package, &second.package);
    if second.word == first.word {
        Some("it had the same word")
    } else if two.folder == one.folder {
        Some("it ran in the folder of the first")
    } else if one.files.is_empty()
        || one.files != two.files
        || !one.unread.is_empty()
        || !two.unread.is_empty()
    {
        Some("its folder did not have the same files as the first one's before the start")
    } else if second.options != first.options {
        Some("it had other options")
    } else if second.way_out != first.way_out {
        Some("it had another way out")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system;
    use crate::typed_files::Times;
    use crate::typed_search::WORDS;
    use std::time::{Duration, Instant};

    /// Letters 1 to 4 of the first word, each among other signs.
    const LINES: &str = "took 25 (1)\nafter 24, 1\nqueue 20: 1\nmoved 12/1\n";

    /// A line of a record. With 12, 13, 18 and 5 it has letters 4 to 7 of the first word, as a kept record had
    /// by chance, and with 13, 18, 26 and 4 letters 1 to 4 of the second one.
    fn clock(numbers: [u8; 4]) -> String {
        let [month, hour, second, part] = numbers;
        format!(
            "wall clock: 2026-{month:02}-23T{hour:02}:41:{second:02}Z (Unix time 1798033278.{part:03}), \
             from the CMOS RTC\n"
        )
    }

    /// A start in a folder of this name, which wrote this record. This word was typed, and seen on the page.
    fn started(name: &str, word: &str, record: &str) -> Start {
        started_with(name, word, record, "Every check passed.\n")
    }

    /// The same with these words in the terminal.
    fn started_with(name: &str, word: &str, record: &str, terminal: &str) -> Start {
        // The clock may not have moved between two looks at it.
        let pause = || std::thread::sleep(Duration::from_millis(1));
        let folder = system::temporary(name).unwrap();
        std::fs::write(folder.join("start.sh"), "a start file\n").unwrap();
        let package = Look::at(&folder);
        let began = Instant::now();
        let before = Look::at(&folder);
        pause();
        let first_key = Instant::now();
        std::fs::write(folder.join("intuence-log.txt"), record).unwrap();
        let ended = Instant::now();
        let after = Look::at(&folder);
        let times = Times {
            began,
            first_key,
            ended,
        };
        let written = Written::of(&before, after, terminal.as_bytes().to_vec(), &times);
        std::fs::remove_dir_all(folder).unwrap();
        let word = Word::new(word).unwrap();
        Start {
            arrival: Arrival::Seen {
                word: word.clone(),
                by: "kept picture 1".to_owned(),
            },
            word,
            written,
            package,
            options: vec!["a made-up option".to_owned()],
            way_out: "the way out by a key".to_owned(),
        }
    }

    /// The first start, whose clock has four letters of its word.
    fn first() -> Start {
        started("settle-first", WORDS[0], &clock([12, 13, 18, 5]))
    }

    /// The second one, with the second word and this record.
    fn second(record: &str) -> Start {
        started("settle-second", WORDS[1], record)
    }

    #[test]
    fn the_first_word_again_in_the_same_rows_is_chance() {
        let first = first();
        let by_itself = judge(&first.word, &first.arrival, &first.written);
        assert!(by_itself.1.starts_with("not settled"), "{}", by_itself.1);
        let line = clock([12, 13, 18, 5]);
        let (outcome, words) = settle(&first, &second(&line));
        assert_eq!(outcome, Outcome::Passed, "{words}");
        assert!(
            words
                .starts_with("the word stood on the program's page: kept picture 1. Nothing typed"),
            "{words}"
        );
        assert!(
            words.contains(
                "Chance is shown: nobody typed the first word in the second start, and it stands there in the \
                 same rows: in intuence-log.txt, first the numbers that a program gets, in decimal, each 2 "
            ),
            "{words}"
        );
        // Both places are told with their line.
        assert_eq!(words.matches(line.trim_end()).count(), 2, "{words}");

        // That makes no pass of a first start that shows nothing.
        let unseen = Start {
            arrival: Arrival::Unknown("no picture was kept".to_owned()),
            ..first
        };
        let (outcome, words) = settle(&unseen, &second(&line));
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        assert!(words.starts_with("nobody knows whether") && words.contains("Chance is shown"));
    }

    #[test]
    fn a_find_that_is_not_there_again_is_to_be_read() {
        let first = first();
        let same_clock = clock([12, 13, 18, 5]);
        let clean = "every check passed\n";
        for (what, second) in [
            ("other numbers", second(&clock([11, 20, 41, 77]))),
            (
                "the same numbers in another line",
                second(&same_clock.replace("wall clock", "the clock says")),
            ),
            (
                "the same line in another file",
                started_with("settle-second", WORDS[1], clean, &same_clock),
            ),
        ] {
            let (outcome, words) = settle(&first, &second);
            assert_eq!(outcome, Outcome::NotRun, "{what}: {words}");
            assert!(
                words.starts_with("to be read: not found again with another word"),
                "{what}: {words}"
            );
            assert!(!words.contains("Chance is shown"), "{what}: {words}");
            assert!(words.contains("\"005\" at byte 55"), "{what}: {words}");
        }
    }

    #[test]
    fn a_find_of_the_new_word_is_never_passed_over() {
        let first = first();
        let same_clock = clock([12, 13, 18, 5]);
        for (what, record, wanted, told) in [
            (
                "the whole word",
                format!("{same_clock}{}\n", WORDS[1]),
                Outcome::Failed,
                "in the second start something typed stands in intuence-log.txt: letters",
            ),
            (
                "the same kind of number at the same distance",
                clock([13, 18, 26, 4]),
                Outcome::Failed,
                "in the second start another word stands in the same form: four numbers in intuence-log",
            ),
            (
                "another distance",
                format!(
                    "{same_clock}took 13 (1, 1)\nafter 18, 1: 1\nqueue 26/1/1\nmoved 4 - 1; 1\n"
                ),
                Outcome::NotRun,
                "not settled, since the second start has a find of another form: four numbers in intuence",
            ),
        ] {
            let mut second = second(&record);
            let (outcome, words) = settle(&first, &second);
            assert_eq!(outcome, wanted, "{what}: {words}");
            assert!(words.starts_with(told), "{what}: {words}");
            assert!(words.contains("In the first start four numbers in intuence-log.txt"));
            // It comes first, though nobody saw the new word on the page and the options are others.
            second.arrival = Arrival::Unknown("no picture was kept".to_owned());
            second.options.clear();
            let (outcome, words) = settle(&first, &second);
            assert_eq!(outcome, wanted, "a find was hidden, {what}: {words}");
            assert!(
                words.starts_with(told),
                "a find was hidden, {what}: {words}"
            );
        }
    }

    #[test]
    fn a_second_start_that_is_no_match_or_shows_nothing_settles_nothing() {
        type Change = fn(&mut Start, &Start);
        let first = first();
        let good = second(&clock([12, 13, 18, 5]));
        assert_eq!(settle(&first, &good).0, Outcome::Passed);
        let changes: [(Change, &str); 7] = [
            (
                |second, _| second.arrival = Arrival::Unknown("no picture was kept".to_owned()),
                "nobody knows whether the word reached the program's page: no picture was kept",
            ),
            (
                |second, first| {
                    second.word = first.word.clone();
                    second.arrival = first.arrival.clone();
                },
                "it had the same word",
            ),
            (
                |second, first| second.package = first.package.clone(),
                "it ran in the folder of the first",
            ),
            (
                |second, _| second.package.files.clear(),
                "its folder did not have the same files as the first one's before the start",
            ),
            (
                |second, _| {
                    let unread = ("run".to_owned(), "a made-up reason".to_owned());
                    second.package.unread.push(unread);
                },
                "its folder did not have the same files as the first one's before the start",
            ),
            (|second, _| second.options.clear(), "it had other options"),
            (
                |second, _| second.way_out = "the window's button".to_owned(),
                "it had another way out",
            ),
        ];
        for (change, why) in changes {
            let mut second = good.clone();
            change(&mut second, &first);
            let (outcome, words) = settle(&first, &second);
            assert_eq!(outcome, Outcome::NotRun, "not though {why}: {words}");
            let why = format!("not settled by the second start: {why}. In the first start four");
            assert!(words.starts_with(&why), "{words}");
        }
        // The first folder has to be known as well.
        let mut unread = first.clone();
        let file = ("run".to_owned(), "a made-up reason".to_owned());
        unread.package.unread.push(file);
        let (outcome, words) = settle(&unread, &good);
        assert_eq!(outcome, Outcome::NotRun, "not all is known: {words}");
        // Two folders of which nothing is known are not alike.
        let (mut one, mut two) = (first, good);
        one.package.files.clear();
        two.package.files.clear();
        let (outcome, words) = settle(&one, &two);
        assert_eq!(outcome, Outcome::NotRun, "nothing is known: {words}");
    }

    #[test]
    fn each_open_find_is_settled_by_itself() {
        let same_clock = clock([12, 13, 18, 5]);
        let first = started(
            "settle-two",
            WORDS[0],
            &format!("{LINES}begins\n{same_clock}"),
        );
        assert_eq!(open_finds(&first.word, &first.written).len(), 2);
        let (outcome, words) = settle(&first, &second(&same_clock));
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        let (to_read, chance) = words.split_once(". Chance is shown: ").unwrap();
        assert!(to_read.starts_with("to be read: "), "{words}");
        assert!(to_read.contains("took 25 (1)") && !to_read.contains("wall clock"));
        assert!(chance.contains("wall clock") && !chance.contains("took 25 (1)"));
        // With both there again, both are chance.
        let both = format!("begins\n{LINES}{same_clock}");
        let (outcome, words) = settle(&first, &second(&both));
        assert_eq!(outcome, Outcome::Passed, "{words}");
    }

    #[test]
    fn a_first_start_that_is_settled_needs_no_second() {
        let clean = started("settle-clean", WORDS[0], "every check passed\n");
        // The word itself, and an open find beside it.
        let told = format!("{}{}\n", clock([12, 13, 18, 5]), WORDS[0]);
        let told = started("settle-told", WORDS[0], &told);
        let nothing = second("every check passed\n");
        for (first, wanted) in [(clean, Outcome::Passed), (told, Outcome::Failed)] {
            let judged = settle(&first, &nothing);
            assert_eq!(judged, judge(&first.word, &first.arrival, &first.written));
            assert_eq!(judged.0, wanted);
        }
    }
}
