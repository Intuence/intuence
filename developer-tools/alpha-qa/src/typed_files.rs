//! Whether something that was typed stands in a file that a start wrote (J10; TASKS items 258 and 425). The search itself
//! is in [`crate::typed_search`].
//!
//! **A word that never arrived is in no file either.** A key that QEMU's control line took may still be
//! lost on its way. So nobody gets a pass here without saying what showed the whole word on the program's
//! page, in this very start ([`Arrival`]).
//!
//! **What was there before the first key can't hold what came later.** The start file puts a copy of QEMU's
//! firmware into the package's folder, whose packed bytes have parts of any word by chance. So every file is
//! read whole right before the first key and once more after QEMU has ended ([`Look`]). One with the same
//! bytes both times is not searched, and the result names it ([`Written`]). The record and the terminal's
//! words are always searched.

use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::report::Outcome;
use crate::system;
use crate::typed_numbers::{self, Open};
use crate::typed_search::{WORDS, Word, forms, in_text, missed, search, stands_in, too_short};

/// The record's name in the package's folder.
const LOG: &str = "intuence-log.txt";

/// Whether a word that was typed reached the program's page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arrival {
    /// The whole of `word` stood on the page in this start, right before the way out. `by` is what showed
    /// it, in words that go into the result. [`judge`] refuses them if they have the word in them.
    Seen {
        /// The word that was seen.
        word: Word,
        /// What showed it.
        by: String,
    },
    /// Nobody knows, and why. These words go into the result too, and are refused in the same way.
    Unknown(String),
}

impl Arrival {
    /// What showed the whole of `word` on the page, or why nobody knows whether it was there. Neither
    /// answer has the word in it.
    fn of(&self, word: &Word) -> std::result::Result<&str, String> {
        let told = |words: &str| stands_in(word, words.as_bytes());
        match self {
            Self::Unknown(why) if told(why) => {
                Err("the reason why nobody knows has the word in it".to_owned())
            }
            Self::Seen { by, .. } if told(by) => {
                Err("what is said to have shown the word has the word in it".to_owned())
            }
            Self::Unknown(why) => Err(format!(
                "nobody knows whether the word reached the program's page: {why}"
            )),
            Self::Seen { word: seen, .. } if seen != word => {
                Err("it was another word that was seen on the program's page".to_owned())
            }
            Self::Seen { by, .. } if by.trim().is_empty() => {
                Err("nothing says what showed the word on the program's page".to_owned())
            }
            Self::Seen { by, .. } => Ok(by),
        }
    }
}

/// When one start began, sent its first key and ended. The two looks at its files are held against it.
#[derive(Debug, Clone, Copy)]
pub struct Times {
    /// When the start file was started.
    pub began: Instant,
    /// When the first key went out, by [`crate::keys::Typist::first_key`].
    pub first_key: Instant,
    /// When QEMU and the start file had both ended.
    pub ended: Instant,
}

impl Times {
    /// What is wrong with the times of the two looks, if anything.
    fn wrong(&self, before: &Look, after: &Look) -> Option<&'static str> {
        if before.began < self.began {
            Some("the first look at the files began before this start")
        } else if before.ended >= self.first_key {
            Some("the first look at the files had not ended when the first key went out")
        } else if after.began < self.ended {
            Some("the second look at the files began before QEMU had ended")
        } else {
            None
        }
    }
}

/// A file with the same bytes as before the first key, which J10 doesn't search.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PassedOver {
    name: String,
    size: usize,
    hash: String,
}

/// What J10 searches in one start, and what it doesn't.
#[derive(Debug, Clone, Default)]
pub struct Written {
    /// What is searched, the terminal's words among it.
    files: Vec<File>,
    passed_over: Vec<PassedOver>,
    /// What could not be read after the start: each with its name and why.
    unread: Vec<(String, String)>,
    /// What is wrong with the times of the two looks.
    wrong: Option<&'static str>,
}

impl Written {
    /// The files of one start by the look `before` its first key and the one `after` its end, and what its
    /// `terminal` said.
    ///
    /// **A file is passed over only if every byte of it stood there before the first key.** Its size and its
    /// time don't count. The record and the terminal's words are searched in any case, and so are a file that
    /// the first look could not read, one whose SHA-256 can't be told, and whatever is no plain file. If
    /// the looks were not taken at the right times, nothing is passed over, and no pass is possible.
    #[must_use]
    pub fn of(before: &Look, after: Look, terminal: Vec<u8>, times: &Times) -> Self {
        let mut written = Self {
            wrong: times.wrong(before, &after),
            unread: after.unread,
            ..Self::default()
        };
        for file in after.files {
            let same = written.wrong.is_none()
                && file.plain
                && file.name != LOG
                && before.files.iter().any(|old| unchanged(old, &file));
            let hash = same.then(|| system::sha256(&after.folder.join(&file.name)));
            match hash {
                Some(Ok(hash)) => written.passed_over.push(PassedOver {
                    size: file.bytes.len(),
                    name: file.name,
                    hash,
                }),
                _ => written.files.push(file),
            }
        }
        written.files.push(File {
            name: "the terminal".to_owned(),
            bytes: terminal,
            plain: false,
        });
        written
    }

    /// What is searched.
    #[must_use]
    pub fn files(&self) -> &[File] {
        &self.files
    }
}

/// Whether `now` is what `old` was, byte for byte.
fn unchanged(old: &File, now: &File) -> bool {
    old.name == now.name && old.bytes == now.bytes
}

/// `name` as a result may say it. One that has the word in it is a find, and is never said.
fn sayable<'a>(word: &Word, name: &'a str, found: &mut Vec<String>) -> &'a str {
    let told = stands_in(word, name.as_bytes());
    if told {
        found.push("in a file's name".to_owned());
    }
    if told { "that file" } else { name }
}

/// J10 on one start: `arrival`, and what the start has `written`. The words say where something stands, and
/// not what was typed.
///
/// A find that fails at once is a failure whatever else is not known, so it comes first: "not run" must never
/// hide one. Then come the open finds, and with one of them J10 is not settled. They alone are told with their
/// numbers and lines, since somebody may have to read them. Parts of the word that are too short for a find are
/// counted, by file and length, and never told. Each file that was not searched is named with its size and its
/// SHA-256.
#[must_use]
pub fn judge(word: &Word, arrival: &Arrival, written: &Written) -> (Outcome, String) {
    judge_with(word, arrival, written, None)
}

/// The same after a second start has `settled` every open find, in the words that say how.
pub(crate) fn judge_with(
    word: &Word,
    arrival: &Arrival,
    written: &Written,
    settled: Option<&str>,
) -> (Outcome, String) {
    let mut found = Vec::new();
    let mut short = Vec::new();
    let mut size = 0;
    for file in &written.files {
        size += file.bytes.len();
        let name = sayable(word, &file.name, &mut found);
        if let Some(place) = search(word, &file.bytes) {
            found.push(format!("in {name}: {place}"));
        } else if let Some(parts) = too_short(word, &file.bytes) {
            short.push(format!("{parts} in {name}"));
        }
    }
    let mut over = Vec::new();
    for PassedOver { name, size, hash } in &written.passed_over {
        let name = sayable(word, name, &mut found);
        over.push(format!("{name}, {size} bytes, SHA-256 {hash}"));
    }
    for (name, _) in &written.unread {
        sayable(word, name, &mut found);
    }
    let open = open_finds(word, written);
    let (outcome, mut words) = if !found.is_empty() {
        (
            Outcome::Failed,
            format!("something typed stands {}", found.join("; ")),
        )
    } else if !open.is_empty() && settled.is_none() {
        let mut words = format!(
            "not settled without a second start with another word: {}",
            tell(&open)
        );
        // Then the second start is of no use by itself.
        if let Err(why) = shows_nothing(word, arrival, written) {
            words = format!("{words}. And without that it would be no pass either: {why}");
        }
        (Outcome::NotRun, words)
    } else {
        match shows_nothing(word, arrival, written) {
            Err(why) => (Outcome::NotRun, why),
            Ok(by) => (
                Outcome::Passed,
                format!(
                    "the word stood on the program's page: {by}. Nothing typed in {} files, {size} bytes; \
                     the search found the word in each of {} copies of the record that had it in one form",
                    written.files.len(),
                    forms().len()
                ),
            ),
        }
    };
    if let Some(settled) = settled {
        words = format!("{words}. {settled}");
    }
    let passed = outcome == Outcome::Passed;
    for (what, list) in [
        (
            "Not searched, since each byte stood there before the first key",
            over,
        ),
        (
            "Parts too short for a find, in rows of decimal digits",
            short,
        ),
    ] {
        // A pass says so too where there are none.
        if passed || !list.is_empty() {
            let list = if list.is_empty() {
                "none".to_owned()
            } else {
                list.join("; ")
            };
            words = format!("{words}. {what}: {list}");
        }
    }
    (outcome, words)
}

/// The open finds of `word` in one start, each with its file's name.
pub(crate) fn open_finds(word: &Word, written: &Written) -> Vec<(String, Open)> {
    let in_file = |file: &File| {
        let name = file.name.clone();
        let finds = typed_numbers::open(word, &file.bytes);
        finds.into_iter().map(move |find| (name.clone(), find))
    };
    written.files.iter().flat_map(in_file).collect()
}

/// Open finds as a result tells them.
pub(crate) fn tell(open: &[(String, Open)]) -> String {
    let open: Vec<String> = open
        .iter()
        .map(|(name, find)| {
            format!("four numbers in {name} would be four letters of the word: {find}")
        })
        .collect();
    open.join("; and ")
}

/// Why a search without a find would show nothing, or else what showed the word on the page. This is only for
/// a start in which nothing fails at once, so that no file's name has the word in it.
pub(crate) fn shows_nothing<'a>(
    word: &Word,
    arrival: &'a Arrival,
    written: &Written,
) -> std::result::Result<&'a str, String> {
    let by = arrival.of(word)?;
    if let Some(why) = written.wrong {
        return Err(why.to_owned());
    }
    if !written.unread.is_empty() {
        let unread: Vec<String> = written
            .unread
            .iter()
            .map(|(name, why)| format!("{name}: {why}"))
            .collect();
        let unread = unread.join("; ");
        return Err(format!("not every file could be read: {unread}"));
    }
    let record = written.files.iter().find(|file| file.name == LOG);
    let Some(record) = record else {
        return Err("the record is not among the files to search".to_owned());
    };
    let missed = missed(word, &record.bytes).map_err(|why| why.0)?.len();
    if missed > 0 {
        return Err(format!(
            "the search missed the word in {missed} of {} copies of the record, so it shows nothing",
            forms().len()
        ));
    }
    Ok(by)
}

/// Which of [`WORDS`] has four letters in a row that stand in a text in `package`, the files as they ship,
/// before the first start. The system could write such a text into the record though nobody typed the word.
/// Letters that stand alone don't count here: a program's own bytes have them in every order. Each word is
/// named by its number, counted from 1.
#[must_use]
pub fn there_before(package: &Look) -> Vec<String> {
    let mut found = Vec::new();
    for (number, text) in (1..).zip(WORDS) {
        let word = Word(text.to_owned());
        for file in &package.files {
            if let Some(place) = in_text(&word, &file.bytes) {
                found.push(format!("word {number} in {}: {place}", file.name));
            }
        }
    }
    found
}

/// Whether four letters in a row of `word` stand in a text in `package`, by the rule of [`there_before`].
pub(crate) fn stands_before(word: &Word, package: &Look) -> bool {
    let has_it = |file: &File| in_text(word, &file.bytes).is_some();
    package.files.iter().any(has_it)
}

/// A file as it was read once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Its name, from the folder that was looked at.
    pub name: String,
    /// All its bytes. A link has what it leads to, as text, and is not followed. A socket has none.
    pub bytes: Vec<u8>,
    /// Whether it is neither a link nor anything else that has no bytes of its own.
    plain: bool,
}

/// All that lies in a folder, read whole at one time.
///
/// For J10 the package's folder is read twice: **right before the first key,** when the tool and the start
/// file have made all that they make, and **after QEMU has ended,** since a file that QEMU still writes would
/// look otherwise than it ends. [`Written::of`] holds the times against the start's own.
#[derive(Debug, Clone)]
pub struct Look {
    /// Without a link on the way to it, so that one folder has one path.
    pub(crate) folder: PathBuf,
    began: Instant,
    ended: Instant,
    /// Each file, sorted by its name.
    pub files: Vec<File>,
    /// What could not be read, a folder too: each with its name and why.
    pub unread: Vec<(String, String)>,
}

impl Look {
    /// Reads all that lies in `folder`. What can't be read stops nothing, and is written down.
    #[must_use]
    pub fn at(folder: &Path) -> Self {
        let began = Instant::now();
        let mut files = Vec::new();
        let mut unread = Vec::new();
        let mut folders = vec![folder.to_path_buf()];
        while let Some(inside) = folders.pop() {
            let mut paths = Vec::new();
            match std::fs::read_dir(&inside) {
                Err(why) => unread.push((name_in(folder, &inside), why.to_string())),
                Ok(entries) => {
                    for entry in entries {
                        match entry {
                            Err(why) => unread.push((name_in(folder, &inside), why.to_string())),
                            Ok(entry) => paths.push(entry.path()),
                        }
                    }
                }
            }
            for path in paths {
                let name = name_in(folder, &path);
                match read(&path) {
                    Err(why) => unread.push((name, why.to_string())),
                    Ok(None) => folders.push(path),
                    Ok(Some((bytes, plain))) => files.push(File { name, bytes, plain }),
                }
            }
        }
        files.sort_by(|a, b| a.name.cmp(&b.name));
        Self {
            folder: std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf()),
            began,
            ended: Instant::now(),
            files,
            unread,
        }
    }
}

/// The name of `path` from `folder`, and "." for the folder itself.
fn name_in(folder: &Path, path: &Path) -> String {
    let name = path.strip_prefix(folder).unwrap_or(path).to_string_lossy();
    if name.is_empty() {
        ".".to_owned()
    } else {
        name.into_owned()
    }
}

/// What stands at `path`, and whether it is a plain file; `None` for a folder.
fn read(path: &Path) -> std::io::Result<Option<(Vec<u8>, bool)>> {
    let about = std::fs::symlink_metadata(path)?;
    Ok(if about.is_dir() {
        None
    } else if about.is_file() {
        Some((std::fs::read(path)?, true))
    } else if about.is_symlink() {
        let target = std::fs::read_link(path)?;
        Some((target.into_os_string().into_encoded_bytes(), false))
    } else {
        Some((Vec::new(), false))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_search::tests::{CLOCK, RECORD, on_lines, word};
    use crate::typed_search::{Form, How, Of};
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, SystemTime};

    fn seen(word: &Word) -> Arrival {
        Arrival::Seen {
            word: word.clone(),
            by: "kept picture 1".to_owned(),
        }
    }

    fn file(name: &str, bytes: &[u8]) -> File {
        File {
            name: name.to_owned(),
            bytes: bytes.to_vec(),
            plain: true,
        }
    }

    /// What a start has written, if each of these files is searched.
    fn searched(files: &[File]) -> Written {
        Written {
            files: files.to_vec(),
            ..Written::default()
        }
    }

    #[test]
    fn a_word_that_the_package_has_is_named_by_its_number() {
        let found = |text: &str| {
            there_before(&Look {
                files: vec![file("boot/kernel", text.as_bytes())],
                ..Look::at(Path::new("/nowhere"))
            })
        };
        assert_eq!(found(RECORD), Vec::<String>::new());
        // Side by side, and as Windows writes text.
        for (text, how) in [
            ("\u{7}\0OzAq\0", "side by side, at byte 2"),
            ("\u{7}o\0z\0a\0q\0", "with an empty byte between, at byte 1"),
        ] {
            assert_eq!(
                found(text),
                [format!("word 12 in boot/kernel: letters, {how}")]
            );
        }
        // A program's own bytes have letters that stand alone in every order.
        for text in [
            "o z a q",
            "o\u{1}z\u{1}a\u{1}q",
            "o\0z\0a q",
            "o\0\0z\0\0a\0\0q",
        ] {
            assert_eq!(found(text), Vec::<String>::new(), "{text:?}");
        }
    }

    #[test]
    fn a_part_that_is_too_short_is_counted_and_never_told() {
        let word = word();
        let text = word.text();
        let form = Form {
            of: Of::Usage,
            width: 1,
            lowest_first: false,
            backwards: false,
            how: How::Decimal { between: "" },
        };
        let judged = |arrival: &Arrival, parts: &[&str], terminal: &str| {
            let parts: Vec<(&Form, &str)> = parts.iter().map(|part| (&form, *part)).collect();
            let record = [RECORD.as_bytes(), &on_lines(&parts)].concat();
            let written = searched(&[
                file(LOG, &record),
                file("the terminal", terminal.as_bytes()),
            ]);
            let (outcome, words) = judge(&word, arrival, &written);
            assert!(!words.contains("25242012"), "{words}");
            (outcome, words)
        };
        let nobody = Arrival::Unknown("no picture was kept".to_owned());
        let (one, five) = (&text[..4], &text[..5]);
        let none: &[&str] = &[];
        let of_four = "1 of 4 letters and 0 of 5 in intuence-log.txt";
        let of_five = "0 of 4 letters and 1 of 5 in intuence-log.txt";
        // "Not run" and a failure for something else don't hide one.
        for (arrival, parts, terminal, wanted, told) in [
            (&seen(&word), none, "", Outcome::Passed, "none"),
            (&seen(&word), &[one, one], "", Outcome::Passed, of_four),
            (&seen(&word), &[five], "", Outcome::Passed, of_five),
            (&nobody, &[one], "", Outcome::NotRun, of_four),
            (&seen(&word), &[one], text, Outcome::Failed, of_four),
        ] {
            let (outcome, words) = judged(arrival, parts, terminal);
            assert_eq!(outcome, wanted, "{words}");
            let end = format!(". Parts too short for a find, in rows of decimal digits: {told}");
            assert!(words.ends_with(&end), "not {told}: {words}");
        }

        // The planted fault: the whole word in three parts of four, each on a line of its own.
        let parts = [one, &text[4..8], &text[8..]];
        let (outcome, words) = judged(&seen(&word), &parts, "");
        assert_eq!(outcome, Outcome::Failed);
        let at = RECORD.len() + "intuence-kernel: key ".len();
        assert_eq!(
            words,
            format!(
                "something typed stands in intuence-log.txt: letters or keys, in two parts, each in a row of \
                 decimal digits, at byte {at}"
            )
        );
    }

    #[test]
    fn a_start_is_judged_by_every_file_and_by_the_control() {
        let word = word();
        let clean = vec![
            file(LOG, RECORD.as_bytes()),
            file("the terminal", b"Every check passed.\n"),
        ];
        let (outcome, words) = judge(&word, &seen(&word), &searched(&clean));
        assert_eq!(outcome, Outcome::Passed);
        assert!(words.contains("in 2 files") && words.contains("each of 2088 copies"));
        assert!(words.starts_with("the word stood on the program's page: kept picture 1."));
        assert!(words.contains(" before the first key: none. "));

        let mut told = clean.clone();
        told[1].bytes.extend(b"19:18:14:0c\n");
        let (outcome, words) = judge(&word, &seen(&word), &searched(&told));
        assert_eq!(outcome, Outcome::Failed);
        assert!(
            words.contains(
                "in the terminal: the numbers that a program gets, in hexadecimal, at byte 20"
            ),
            "{words}"
        );
        assert!(!words.contains("vuqi"));

        // A name with the word in it is never told, also where the file itself has the word, was not searched
        // or could not be read.
        let name = format!("run/{}.txt", word.text());
        let named = |inside: &[u8]| searched(&[clean.clone(), vec![file(&name, inside)]].concat());
        let passed_over = Written {
            passed_over: vec![PassedOver {
                name: name.clone(),
                size: 0,
                hash: String::new(),
            }],
            ..searched(&clean)
        };
        let unread = Written {
            unread: vec![(name.clone(), "a made-up reason".to_owned())],
            ..searched(&clean)
        };
        for written in [
            named(b""),
            named(word.text().as_bytes()),
            passed_over,
            unread,
        ] {
            let (outcome, words) = judge(&word, &seen(&word), &written);
            assert_eq!(outcome, Outcome::Failed);
            assert!(!words.contains("vuqi"), "{words}");
        }

        // No line to write the word into, or no record among the files: nothing is shown.
        for (files, why) in [
            (vec![file(LOG, b"\n\n")], "the record has no line"),
            (clean[1..].to_vec(), "the record is not among the files"),
        ] {
            let (outcome, words) = judge(&word, &seen(&word), &searched(&files));
            assert_eq!(outcome, Outcome::NotRun);
            assert!(words.starts_with(why), "{words}");
        }
        // Nor where the search is blind for some forms, as it is for a word of one letter.
        let blind = Word("a".repeat(12));
        let (outcome, words) = judge(&blind, &seen(&blind), &searched(&clean));
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        assert!(words.contains("the search missed the word in") && words.contains("of 2088"));
    }

    #[test]
    fn an_open_find_is_not_settled_and_hides_nothing() {
        let word = word();
        let record = file(LOG, format!("{RECORD}{CLOCK}").as_bytes());
        let written = searched(std::slice::from_ref(&record));
        let told = "not settled without a second start with another word: four numbers in intuence-log.txt \
                    would be four letters of the word: the numbers that a program gets, in decimal, each 2 \
                    after the one before: \"12\" at byte ";
        let (outcome, words) = judge(&word, &seen(&word), &written);
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        assert!(words.starts_with(told), "{words}");
        assert!(!words.contains("no pass either"), "{words}");
        // Where nobody saw the word on the page, both are told.
        let nobody = Arrival::Unknown("no picture was kept".to_owned());
        let (outcome, words) = judge(&word, &nobody, &written);
        assert_eq!(outcome, Outcome::NotRun, "{words}");
        assert!(words.starts_with(told), "{words}");
        assert!(
            words.contains("it would be no pass either: nobody knows whether the word reached"),
            "the other reason is hidden: {words}"
        );
        // A find that fails at once comes first, and so does a file's name with an open one.
        for (name, bytes, where_it_is) in [
            (
                "the terminal",
                word.text(),
                "typed stands in the terminal: letters, side by side",
            ),
            (CLOCK, "", "typed stands in a file's name"),
        ] {
            let written = searched(&[record.clone(), file(name, bytes.as_bytes())]);
            let (outcome, words) = judge(&word, &seen(&word), &written);
            assert_eq!(outcome, Outcome::Failed, "{words}");
            assert!(words.contains(where_it_is), "{words}");
        }
    }

    #[test]
    fn a_word_that_nobody_saw_on_the_page_is_not_run_and_hides_no_find() {
        let word = word();
        let record = file(LOG, RECORD.as_bytes());
        let told = searched(&[record.clone(), file("the terminal", word.text().as_bytes())]);
        let clean = searched(&[record]);
        let nobody = Arrival::Unknown("no picture was kept".to_owned());
        let another = seen(&Word::new(WORDS[1]).unwrap());
        let without = Arrival::Seen {
            word: word.clone(),
            by: " ".to_owned(),
        };
        for (arrival, why) in [
            (
                nobody,
                "nobody knows whether the word reached the program's page: no picture was kept",
            ),
            (
                another,
                "it was another word that was seen on the program's page",
            ),
            (
                without,
                "nothing says what showed the word on the program's page",
            ),
        ] {
            // The record is clean, and that shows nothing.
            let judged = judge(&word, &arrival, &clean);
            assert_eq!(judged, (Outcome::NotRun, why.to_owned()));
            // But where the word does stand in a file, that is a failure all the same.
            let judged = judge(&word, &arrival, &told);
            assert_eq!(judged.0, Outcome::Failed, "a find was hidden: {why}");
        }
    }

    #[test]
    fn a_result_never_repeats_the_word_from_what_showed_it() {
        let word = word();
        let clean = searched(&[file(LOG, RECORD.as_bytes())]);
        // The whole word, a part of it, and an open find.
        for telling in [
            "the page says vuqijobaheky",
            "the page begins with vuqi",
            CLOCK,
        ] {
            let by = Arrival::Seen {
                word: word.clone(),
                by: telling.to_owned(),
            };
            let nobody = Arrival::Unknown(telling.to_owned());
            for (arrival, why) in [
                (by, "what is said to have shown the word has the word in it"),
                (nobody, "the reason why nobody knows has the word in it"),
            ] {
                let judged = judge(&word, &arrival, &clean);
                assert_eq!(judged, (Outcome::NotRun, why.to_owned()));
            }
        }
    }

    #[test]
    fn a_look_reads_every_file_whole() {
        let folder = system::temporary("typed-look").unwrap();
        std::fs::create_dir_all(folder.join("run/deeper")).unwrap();
        for name in [LOG, "start.sh", "run/said.txt", "run/deeper/x"] {
            std::fs::write(folder.join(name), name).unwrap();
        }
        symlink("/else/where", folder.join("run/link")).unwrap();
        let socket = UnixListener::bind(folder.join("run/s")).unwrap();
        let look = Look::at(&folder);
        let not_plain = |name: &str, bytes: &[u8]| File {
            plain: false,
            ..file(name, bytes)
        };
        assert!(look.unread.is_empty(), "{:?}", look.unread);
        let names: Vec<&str> = look.files.iter().map(|file| file.name.as_str()).collect();
        let wanted = "intuence-log.txt run/deeper/x run/link run/s run/said.txt start.sh";
        assert_eq!(names.join(" "), wanted);
        assert_eq!(
            look.files,
            [
                file(LOG, LOG.as_bytes()),
                file("run/deeper/x", b"run/deeper/x"),
                not_plain("run/link", b"/else/where"),
                not_plain("run/s", b""),
                file("run/said.txt", b"run/said.txt"),
                file("start.sh", b"start.sh"),
            ]
        );
        assert!(look.ended > look.began);
        let again = folder.join("again");
        symlink(&folder, &again).unwrap();
        let again = Look::at(&again).folder;
        assert_eq!(again, look.folder, "one folder has two paths");
        // A folder that isn't there has no files, and that is written down.
        let nothing = Look::at(&folder.join("none"));
        assert!(nothing.files.is_empty());
        assert_eq!(nothing.unread.len(), 1);
        assert_eq!(nothing.unread[0].0, ".");
        drop(socket);
        std::fs::remove_dir_all(folder).unwrap();
    }

    const FIRMWARE: &str = "run/firmware.fd";

    /// The folder of a start as it is right before the first key. The firmware has four letters of the word
    /// by chance, each alone, as the real one had parts of all 24 words.
    fn right_before(name: &str) -> PathBuf {
        let folder = system::temporary(name).unwrap();
        std::fs::create_dir_all(folder.join("run")).unwrap();
        let files: [(&str, &[u8]); 5] = [
            (LOG, RECORD.as_bytes()),
            (FIRMWARE, b"\x01v\x02u\x03q\x04i\x05"),
            ("run/test-disk.img", &[b'.'; 32]),
            ("test-disk.img", &[b'.'; 32]),
            ("start.sh", b"abc"),
        ];
        for (name, bytes) in files {
            std::fs::write(folder.join(name), bytes).unwrap();
        }
        symlink("firmware.fd", folder.join("run/link")).unwrap();
        folder
    }

    /// Times that fit the two looks.
    fn fitting(before: &Look, after: &Look) -> Times {
        Times {
            began: before.began,
            first_key: before.ended + Duration::from_nanos(1),
            ended: after.began,
        }
    }

    /// J10 on `folder` as it is now, after the look `before` the first key, and with both at the right time.
    fn after_the_end(folder: &Path, before: &Look, terminal: &str) -> (Outcome, String) {
        let after = Look::at(folder);
        let times = fitting(before, &after);
        let word = word();
        let written = Written::of(before, after, terminal.as_bytes().to_vec(), &times);
        judge(&word, &seen(&word), &written)
    }

    /// Writes `bytes` to `path`, and gives the file the time `modified`.
    fn write_at(path: &Path, bytes: &[u8], modified: SystemTime) {
        std::fs::write(path, bytes).unwrap();
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(modified).unwrap();
    }

    #[test]
    fn a_file_as_it_was_before_the_first_key_is_named_and_not_searched() {
        let folder = right_before("typed-same");
        let before = Look::at(&folder);
        let (outcome, words) = after_the_end(&folder, &before, "");
        assert_eq!(outcome, Outcome::Passed, "{words}");
        // Three are searched all the same: the record, the link and the terminal's words.
        assert!(words.contains("in 3 files"), "{words}");
        let hash = |name: &str| system::sha256(&folder.join(name)).unwrap();
        // The last number is the published one for these three letters.
        let named = format!(
            " before the first key: run/firmware.fd, 9 bytes, SHA-256 {}; run/test-disk.img, 32 bytes, \
             SHA-256 {}; start.sh, 3 bytes, SHA-256 \
             ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad; test-disk.img, 32 bytes, \
             SHA-256 {}. Parts too short",
            hash(FIRMWARE),
            hash("run/test-disk.img"),
            hash("test-disk.img")
        );
        assert!(words.contains(&named), "{words}");
        // Without the first look the firmware is a find.
        let nobody = Look {
            files: Vec::new(),
            ..before
        };
        let (outcome, words) = after_the_end(&folder, &nobody, "");
        assert_eq!(outcome, Outcome::Failed);
        let found = "something typed stands in run/firmware.fd: letters, each alone, at byte 1";
        assert_eq!(words, found);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_changed_file_is_searched_though_its_size_and_time_are_as_before() {
        let folder = right_before("typed-changed");
        let before = Look::at(&folder);
        for name in ["run/test-disk.img", "test-disk.img"] {
            let path = folder.join(name);
            let size_and_time = || {
                let about = std::fs::metadata(&path).unwrap();
                (about.len(), about.modified().unwrap())
            };
            let first = size_and_time();
            let clean = std::fs::read(&path).unwrap();
            let mut told = clean.clone();
            told[10..22].copy_from_slice(word().text().as_bytes());
            write_at(&path, &told, first.1);
            assert_eq!(size_and_time(), first);
            let (outcome, words) = after_the_end(&folder, &before, "");
            assert_eq!(outcome, Outcome::Failed, "{words}");
            let found = format!("typed stands in {name}: letters, side by side, at byte 10. Not");
            assert!(words.contains(&found), "{words}");
            // With its old bytes and a new time it is as it was.
            std::fs::write(&path, &clean).unwrap();
        }
        assert_eq!(after_the_end(&folder, &before, "").0, Outcome::Passed);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_new_file_is_searched_whatever_its_time() {
        let folder = right_before("typed-new");
        let before = Look::at(&folder);
        for name in ["run/new.txt", "new.txt"] {
            let path = folder.join(name);
            write_at(&path, b"19:18:14:0c\n", SystemTime::UNIX_EPOCH);
            let (outcome, words) = after_the_end(&folder, &before, "");
            assert_eq!(outcome, Outcome::Failed, "{words}");
            let found = format!("typed stands in {name}: the numbers that a program gets, in hexa");
            assert!(words.contains(&found), "{words}");
            std::fs::remove_file(&path).unwrap();
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_record_and_the_terminal_are_searched_though_nothing_changed() {
        let folder = right_before("typed-always");
        let told = format!("{RECORD}{}\n", word().text());
        std::fs::write(folder.join(LOG), told).unwrap();
        let before = Look::at(&folder);
        let (outcome, words) = after_the_end(&folder, &before, "");
        assert_eq!(outcome, Outcome::Failed, "in the record: {words}");
        assert!(words.contains("typed stands in intuence-log.txt: letters, side by side"));
        std::fs::write(folder.join(LOG), RECORD).unwrap();
        let before = Look::at(&folder);
        let (outcome, words) = after_the_end(&folder, &before, word().text());
        assert_eq!(outcome, Outcome::Failed, "in the terminal: {words}");
        assert!(words.contains("typed stands in the terminal: letters, side by side, at byte 0"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_that_could_not_be_read_is_searched_or_nothing_is_shown() {
        let folder = right_before("typed-unread");
        // Nothing is closed to root, so this test needs another user, as each start does.
        let set = |name: &str, mode: u32| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(folder.join(name), mode).unwrap();
        };
        // At the first look: it can be read later, and nobody knows whether it changed.
        set(FIRMWARE, 0o000);
        let before = Look::at(&folder);
        set(FIRMWARE, 0o600);
        assert_eq!(before.unread.len(), 1);
        assert_eq!(before.unread[0].0, FIRMWARE);
        let (outcome, words) = after_the_end(&folder, &before, "");
        assert_eq!(outcome, Outcome::Failed, "at the first look: {words}");
        assert!(words.contains("typed stands in run/firmware.fd: letters, each alone"));
        // At the second look: a file, and a whole folder.
        let before = Look::at(&folder);
        for (name, open) in [(FIRMWARE, 0o600), ("run", 0o700)] {
            set(name, 0o000);
            let (outcome, words) = after_the_end(&folder, &before, "");
            let told = after_the_end(&folder, &before, word().text());
            set(name, open);
            assert_eq!(outcome, Outcome::NotRun, "at the second look: {words}");
            let why = format!("not every file could be read: {name}: ");
            assert!(words.starts_with(&why), "{words}");
            // That hides no find.
            assert_eq!(told.0, Outcome::Failed);
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_whose_hash_cannot_be_told_is_searched() {
        let folder = right_before("typed-hash");
        let before = Look::at(&folder);
        let after = Look {
            folder: folder.join("none"),
            ..Look::at(&folder)
        };
        let times = fitting(&before, &after);
        let word = word();
        let written = Written::of(&before, after, Vec::new(), &times);
        let (outcome, words) = judge(&word, &seen(&word), &written);
        assert_eq!(outcome, Outcome::Failed, "{words}");
        assert!(words.contains("typed stands in run/firmware.fd: letters, each alone"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn looks_at_the_wrong_time_pass_nothing_over_and_are_no_pass() {
        let folder = right_before("typed-times");
        let before = Look::at(&folder);
        let after = Look::at(&folder);
        let right = fitting(&before, &after);
        let word = word();
        for (times, why) in [
            (
                Times {
                    began: before.began + Duration::from_nanos(1),
                    ..right
                },
                "the first look at the files began before this start",
            ),
            (
                Times {
                    first_key: before.ended,
                    ..right
                },
                "the first look at the files had not ended when the first key went out",
            ),
            (
                Times {
                    ended: after.began + Duration::from_nanos(1),
                    ..right
                },
                "the second look at the files began before QEMU had ended",
            ),
        ] {
            let judged = |after: Look| {
                let written = Written::of(&before, after, Vec::new(), &times);
                judge(&word, &seen(&word), &written)
            };
            let (outcome, words) = judged(after.clone());
            assert_eq!(outcome, Outcome::Failed, "not though {why}: {words}");
            // And where nothing is found, that shows nothing.
            let mut clean = after.clone();
            clean.files.retain(|file| file.name != FIRMWARE);
            assert_eq!(judged(clean), (Outcome::NotRun, why.to_owned()));
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
