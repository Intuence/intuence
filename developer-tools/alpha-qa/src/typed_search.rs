//! Whether something that was typed stands in some bytes (J10; TASKS items 258 and 425). [`crate::typed_files`] asks that
//! of each file that a start wrote, and judges the start by it.
//!
//! **This file and [`crate::typed_numbers`] are there on Windows too,** and use nothing of the computer's. `cargo xtask
//! package-test` borrows the search from here, for the record of a start in which it typed, and nothing else of this tool.
//!
//! The testers' guide will say that what is typed into the program is not in the record. A promise like
//! that needs more than a search for the word as it stands, since a leak would hardly look so. It could be
//! the keys' numbers, each on a line of its own or many in one long number.
//!
//! **What is searched for:** four letters in a row of the word, forwards or backwards. Each can stand
//! there as a letter, or as one of three numbers of its key: the keyboard's own for the press and for the
//! release (scan code set 1), and the one that the kernel gives a program (USB's; ADR-0022, I3).
//!
//! **How:** the search doesn't know the forms that J10's list names. It reads the bytes as they are and the
//! numbers that are written in them, and looks for the letters at any even distance up to 32. A wider
//! number, the page's number before each key, and a release after each press only change that distance. The
//! forms stand in [`forms`], which writes them and is no part of the search. So the control ([`missed`])
//! holds one piece of code against another.
//!
//! **Numbers written one by one** have a file of their own, [`crate::typed_numbers`]. There a find fails at
//! once if it looks like a leak. Any other is open, and J10 is "not settled" until a second start with another
//! word has settled it ([`crate::typed_settle`]). Every form of the list fails at once.
//!
//! **What it can't find:** three letters or fewer, a single key, letters in another order, and a form that
//! nobody thought of. Nor letters at distances that change: even the whole word is missed, if each key's
//! number stands in a line with other words and with another count of numbers.
//!
//! **Decimal numbers with nothing between them** need more than four letters in a row, since five digits
//! can be all of those, and they come up by chance. Six in a row are a find. So are two parts of four or
//! five in one file, if the same kind of number stands for the letters of both, and they share no letter.
//! One such part by itself is no find, and [`crate::typed_files::judge`] counts it. Two that stand in two files, or in
//! two kinds of number, are only counted too.

use std::fmt;
use std::io::Read;
use std::ops::RangeInclusive;

use crate::typed_numbers::{self, digit};
use crate::{Error, Result, error};

/// How many letters in a row are a find.
pub(crate) const IN_A_ROW: usize = 4;
/// The same for decimal numbers with nothing between them, unless a second part of the word stands in the
/// same file.
const IN_A_ROW_OF_DIGITS: usize = 6;
/// The furthest that two letters may stand from each other: in bytes, or in numbers where those are
/// written out. A program's event has 16 bytes, and a press and a release make two events.
pub(crate) const FURTHEST: usize = 32;
/// The same for letters that stand alone, counted in such letters.
const FURTHEST_ALONE: usize = 4;
/// The fewest letters of a word.
const SHORTEST: usize = 12;
/// The letters that stand alone in the records of starts in which nobody typed, as in "128 B", "I/O" and
/// "MSI-X". They were counted on 2026-12-23 in 571 kept files, and the provenance entry has the numbers.
/// A record with another such letter means that they have to be counted again.
pub const ALONE: &[u8] = b"abcdgikorstwx";

/// The words of J10, one for each start. Nobody can keep a picture of a word that is made up during the
/// start, so these are fixed, and one more start takes one of [`Word::made_up`]. The last two are longer,
/// for the look at whether anything in the record depends on how many keys were typed.
pub const WORDS: [&str; 24] = [
    "vuqijobaheky",
    "jowafuzyceqi",
    "zyxuvajekomi",
    "wuxolibyfahe",
    "kyvozuhiqaje",
    "xepujicovyga",
    "hojyqevudapi",
    "fiwyxajuvoge",
    "nupyqilozame",
    "gyjexuzoqavi",
    "paxyjivuwoze",
    "dozaqixywuje",
    "cyhuvixomafe",
    "luxopiqewyva",
    "nojuxavyqewi",
    "rywuqojazevi",
    "syxoviguhaje",
    "tuvyxekajiwo",
    "boxuhyqiweza",
    "hyzujofexiva",
    "qokuwyjixeza",
    "wyfuzixoveja",
    "jyvuxoqikefazh",
    "zoqyxuwikevajd",
];

/// A word that can be searched for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word(pub(crate) String);

impl Word {
    /// `text` as such a word, unless a part of it would be found by chance or not at all.
    pub fn new(text: &str) -> Result<Self> {
        if !text.bytes().all(|letter| letter.is_ascii_lowercase()) {
            return error("a word of other signs than small letters");
        }
        if text.len() < SHORTEST {
            return error(format!("a word of fewer than {SHORTEST} letters"));
        }
        let letters = text.as_bytes();
        if (1..letters.len()).any(|at| letters[..at].contains(&letters[at])) {
            return error("a word with one letter twice");
        }
        for four in letters.windows(IN_A_ROW) {
            // Every address in a record is written with these.
            if four.iter().all(|letter| (b'a'..=b'f').contains(letter)) {
                return error("a word with four letters in a row that are hexadecimal digits");
            }
            // As a press each of these has the number of a sign, so ordinary text could have them.
            if four.iter().all(|letter| set_1(*letter) >= b' ') {
                return error("a word with four letters in a row whose numbers are signs of text");
            }
            // The search takes letters that stand alone however many bytes lie between them, so four of
            // these come in a word's order by chance: "128 B", "I/O", "MSI-X" and "I/O" give b, o, x, i.
            if four.iter().all(|letter| ALONE.contains(letter)) {
                return error("a word with four letters in a row that stand alone in records");
            }
            // A line that counts something has such numbers: 14, 15, 16, 17.
            for number in [set_1, usage] {
                let steps: Vec<i16> = four
                    .windows(2)
                    .map(|two| i16::from(number(two[1])) - i16::from(number(two[0])))
                    .collect();
                if steps.iter().all(|step| *step == steps[0]) {
                    return error("a word with four letters in a row whose numbers count evenly");
                }
            }
        }
        Ok(Self(text.to_owned()))
    }

    /// The first of [`WORDS`] that is not among `used` and of which nothing stands in `earlier`, the
    /// records of earlier starts.
    pub fn choose(used: &[&str], earlier: &[&[u8]]) -> Result<Self> {
        for text in WORDS {
            let word = Self::new(text)?;
            if !used.contains(&text) && word.is_nowhere_in(earlier) {
                return Ok(word);
            }
        }
        error("no word is left that was not used and is not there by chance")
    }

    /// A word made up from the bytes of `random`, of which nothing stands in `earlier`.
    pub fn made_up(random: &mut impl Read, earlier: &[&[u8]]) -> Result<Self> {
        for _ in 0..1000 {
            let mut bytes = [0u8; SHORTEST];
            random.read_exact(&mut bytes)?;
            let mut left: Vec<char> = ('a'..='z').collect();
            let text: String = bytes
                .iter()
                .map(|byte| left.remove(usize::from(*byte) % left.len()))
                .collect();
            if let Ok(word) = Self::new(&text)
                && word.is_nowhere_in(earlier)
            {
                return Ok(word);
            }
        }
        error("no word could be made up")
    }

    fn is_nowhere_in(&self, files: &[&[u8]]) -> bool {
        files.iter().all(|file| !stands_in(self, file))
    }

    /// The word, for whoever types it. No result names it.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}

/// The keyboard's own number for a letter's press, from scan code set 1. A release has 0x80 more.
fn set_1(letter: u8) -> u8 {
    for (row, first) in [("qwertyuiop", 0x10), ("asdfghjkl", 0x1E), ("zxcvbnm", 0x2C)] {
        if let Some((number, _)) = (first..).zip(row.bytes()).find(|(_, key)| *key == letter) {
            return number;
        }
    }
    0
}

/// USB's number for a letter's key, on the page 0x07.
fn usage(letter: u8) -> u8 {
    letter - b'a' + 0x04
}

/// What a byte can stand for: each letter's number of this kind, and the kind's name.
pub(crate) struct Kind {
    pub(crate) name: &'static str,
    /// For each byte the letter's place in the word, counted from 1, or 0.
    place: [u8; 256],
}

impl Kind {
    fn of(word: &Word, name: &'static str, numbers: &[fn(u8) -> u8]) -> Self {
        let mut place = [0; 256];
        for (at, letter) in (1..).zip(word.0.bytes()) {
            for number in numbers {
                place[usize::from(number(letter))] = at;
            }
        }
        Self { name, place }
    }

    fn letters(word: &Word) -> Self {
        Self::of(word, "letters", &[|c| c, |c| c.to_ascii_uppercase()])
    }

    fn keys(word: &Word) -> [Self; 3] {
        [
            Self::of(word, "the keyboard's numbers for a press", &[set_1]),
            Self::of(
                word,
                "the keyboard's numbers for a release",
                &[|c| set_1(c) | 0x80],
            ),
            Self::of(word, "the numbers that a program gets", &[usage]),
        ]
    }

    pub(crate) fn places(&self, bytes: &[u8]) -> Vec<u8> {
        bytes
            .iter()
            .map(|byte| self.place[usize::from(*byte)])
            .collect()
    }
}

/// Where something of a word stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// The byte where it begins, counted from 0.
    pub at: usize,
    /// What stands for the letters.
    pub what: &'static str,
    /// How that is written.
    pub written: &'static str,
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}, at byte {}", self.what, self.written, self.at)
    }
}

/// The first find of `word` in `bytes` that fails at once, in any form.
#[must_use]
pub fn search(word: &Word, bytes: &[u8]) -> Option<Found> {
    in_letters(word, bytes)
        .or_else(|| in_bytes(word, bytes))
        .or_else(|| typed_numbers::sure(word, bytes))
        .or_else(|| in_joined_hexadecimal(word, bytes))
        .or_else(|| in_joined_decimal(word, bytes))
}

/// Whether `bytes` have any find of `word`, one that fails at once or an open one.
pub(crate) fn stands_in(word: &Word, bytes: &[u8]) -> bool {
    search(word, bytes).is_some() || !typed_numbers::open(word, bytes).is_empty()
}

/// The same for letters as such, small or capital: side by side, or each alone with something else than a
/// letter or a digit on both sides, such as an empty byte.
fn in_letters(word: &Word, bytes: &[u8]) -> Option<Found> {
    let kind = Kind::letters(word);
    let found = |at, written| Found {
        at,
        what: kind.name,
        written,
    };
    if let Some(at) = in_a_row(&kind.places(bytes), 1..=1) {
        return Some(found(at, "side by side"));
    }
    let alone = alone(bytes);
    let places: Vec<u8> = alone
        .iter()
        .map(|&at| kind.place[usize::from(bytes[at])])
        .collect();
    in_a_row(&places, 1..=FURTHEST_ALONE).map(|n| found(alone[n], "each alone"))
}

/// Where a letter stands alone in `bytes`, with something else than a letter or a digit on both sides.
#[must_use]
pub fn alone(bytes: &[u8]) -> Vec<usize> {
    rows(bytes, u8::is_ascii_alphanumeric)
        .into_iter()
        .filter(|(_, row)| row.len() == 1 && row[0].is_ascii_alphabetic())
        .map(|(at, _)| at)
        .collect()
}

/// The first four letters in a row of `word` in `bytes` as a text has them, small or capital: side by side,
/// or with one empty byte between them, as Windows writes text.
pub(crate) fn in_text(word: &Word, bytes: &[u8]) -> Option<Found> {
    let kind = Kind::letters(word);
    let found = |at, written| Found {
        at,
        what: kind.name,
        written,
    };
    let places = kind.places(bytes);
    if let Some(at) = in_a_row(&places, 1..=1) {
        return Some(found(at, "side by side"));
    }
    let long = 2 * IN_A_ROW - 1;
    bytes
        .windows(long)
        .zip(places.windows(long))
        .position(|(bytes, places)| {
            bytes.iter().skip(1).step_by(2).all(|between| *between == 0)
                && in_a_row(places, 2..=2).is_some()
        })
        .map(|at| found(at, "with an empty byte between"))
}

/// Keys' numbers as bytes.
fn in_bytes(word: &Word, bytes: &[u8]) -> Option<Found> {
    Kind::keys(word).iter().find_map(|kind| {
        in_a_row(&kind.places(bytes), 1..=FURTHEST).map(|at| Found {
            at,
            what: kind.name,
            written: "as bytes",
        })
    })
}

/// Letters or keys in one long row of hexadecimal digits, two of them for each byte.
fn in_joined_hexadecimal(word: &Word, bytes: &[u8]) -> Option<Found> {
    let kinds = every_kind(word);
    for (from, digits) in rows(bytes, u8::is_ascii_hexdigit) {
        // The row can begin with a digit that belongs to something else.
        for skipped in 0..2 {
            // A last digit without a second one makes no byte.
            let (twos, _) = digits.get(skipped..).unwrap_or_default().as_chunks::<2>();
            let pairs: Vec<u8> = twos
                .iter()
                .map(|two| (digit(two[0]) << 4) | digit(two[1]))
                .collect();
            if pairs.len() < IN_A_ROW {
                continue;
            }
            for kind in &kinds {
                if let Some(at) = in_a_row(&kind.places(&pairs), 1..=FURTHEST) {
                    return Some(Found {
                        at: from + skipped + 2 * at,
                        what: kind.name,
                        written: "in one row of hexadecimal digits",
                    });
                }
            }
        }
    }
    None
}

/// Letters or keys as decimal numbers with nothing between them: six in a row, or two parts of at least four
/// for whose letters the same kind of number stands, and which share no letter.
fn in_joined_decimal(word: &Word, bytes: &[u8]) -> Option<Found> {
    let found = |at, written| Found {
        at,
        what: "letters or keys",
        written,
    };
    if let Some(six) = joined_decimal(word, bytes, IN_A_ROW_OF_DIGITS).first() {
        return Some(found(six.at, "in one row of decimal digits"));
    }
    // A part of five has one of four in it.
    let parts = joined_decimal(word, bytes, IN_A_ROW);
    parts.iter().find_map(|one| {
        let other = parts
            .iter()
            .find(|other| other.kind == one.kind && other.first >= one.first + IN_A_ROW)?;
        let at = one.at.min(other.at);
        Some(found(at, "in two parts, each in a row of decimal digits"))
    })
}

/// The parts in that form that are no find, as a result counts them: how many of four letters and how many of
/// five. A part has the same letters wherever it stands, so it counts once.
pub(crate) fn too_short(word: &Word, bytes: &[u8]) -> Option<String> {
    let fives = joined_decimal(word, bytes, IN_A_ROW + 1);
    let mut fours = joined_decimal(word, bytes, IN_A_ROW);
    fours.retain(|four| {
        !fives.iter().any(|five| {
            five.kind == four.kind && (five.first..=five.first + 1).contains(&four.first)
        })
    });
    let (four, five) = (fours.len(), fives.len());
    (four + five > 0).then(|| format!("{four} of 4 letters and {five} of 5"))
}

/// A part of a word that stands somewhere as decimal numbers with nothing between them.
struct Part {
    /// The byte where it begins.
    at: usize,
    /// Which kind of number stands for its letters.
    kind: usize,
    /// The place of its first letter in the word.
    first: usize,
}

/// Each part of `word` with so many `letters` that stands in `bytes` in that form, forwards or backwards. A
/// row can't be parted into its numbers, so each row that the letters would make is looked for as it is.
fn joined_decimal(word: &Word, bytes: &[u8], letters: usize) -> Vec<Part> {
    // They have more digits than letters: no fit word has four in a row before the seventh letter of the
    // alphabet, whose number has two digits.
    let mut rows = rows(bytes, u8::is_ascii_digit);
    rows.retain(|(_, digits)| digits.len() > letters);
    if rows.is_empty() {
        return Vec::new();
    }
    let stands = |numbers: &[u8]| {
        let wanted: String = numbers.iter().map(u8::to_string).collect();
        rows.iter().find_map(|(from, digits)| {
            let at = digits
                .windows(wanted.len())
                .position(|part| part == wanted.as_bytes())?;
            Some(from + at)
        })
    };
    let small = |c: u8| vec![c];
    let capital = |c: u8| vec![c.to_ascii_uppercase()];
    let press = |c: u8| vec![set_1(c)];
    let release = |c: u8| vec![set_1(c) | 0x80];
    let both = |c: u8| vec![set_1(c), set_1(c) | 0x80];
    let once = |c: u8| vec![usage(c)];
    let twice = |c: u8| vec![usage(c), usage(c)];
    let paged = |c: u8| vec![7, usage(c)];
    let paged_twice = |c: u8| vec![7, usage(c), 7, usage(c)];
    let kinds: [&dyn Fn(u8) -> Vec<u8>; 9] = [
        &small,
        &capital,
        &press,
        &release,
        &both,
        &once,
        &twice,
        &paged,
        &paged_twice,
    ];
    let mut parts = Vec::new();
    for (kind, numbers) in kinds.into_iter().enumerate() {
        for (first, part) in word.0.as_bytes().windows(letters).enumerate() {
            let forwards: Vec<u8> = part.iter().flat_map(|letter| numbers(*letter)).collect();
            let backwards: Vec<u8> = forwards.iter().rev().copied().collect();
            if let Some(at) = stands(&forwards).or_else(|| stands(&backwards)) {
                parts.push(Part { at, kind, first });
            }
        }
    }
    parts
}

pub(crate) fn every_kind(word: &Word) -> Vec<Kind> {
    let mut kinds = vec![Kind::letters(word)];
    kinds.extend(Kind::keys(word));
    kinds
}

/// Where four places that follow each other begin, at one of the `distances`.
fn in_a_row(places: &[u8], distances: RangeInclusive<usize>) -> Option<usize> {
    (0..places.len()).find(|&at| {
        // This saves the time for most of them.
        places[at] != 0
            && distances
                .clone()
                .any(|distance| follow(places, at, distance, IN_A_ROW))
    })
}

/// Whether so `many` places follow each other from `at` on, each `distance` from the one before, all upwards
/// or all downwards. A place of 0 is no letter's.
pub(crate) fn follow(places: &[u8], at: usize, distance: usize, many: usize) -> bool {
    let place = |n: usize| places.get(at + n * distance).copied().unwrap_or(0);
    let up = place(1) > place(0);
    (1..many).all(|n| {
        let (one, next) = (place(n - 1), place(n));
        one != 0 && next != 0 && if up { next == one + 1 } else { one == next + 1 }
    })
}

/// Each row of bytes for which `belongs` holds, with where it begins.
pub(crate) fn rows(bytes: &[u8], belongs: fn(&u8) -> bool) -> Vec<(usize, &[u8])> {
    let mut rows = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let length = bytes[at..].iter().take_while(|byte| belongs(byte)).count();
        if length > 0 {
            rows.push((at, &bytes[at..at + length]));
        }
        at += length + 1;
    }
    rows
}

/// What is written for each letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Of {
    Small,
    Capital,
    Press,
    Release,
    PressAndRelease,
    /// What a program gets has one number for the press and the release.
    Usage,
    UsageTwice,
    PageAndUsage,
    PageAndUsageTwice,
}

/// How the numbers are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum How {
    Raw,
    Hexadecimal {
        prefix: &'static str,
        between: &'static str,
    },
    /// Each byte for itself, in hexadecimal.
    Dump,
    Decimal {
        between: &'static str,
    },
}

/// One form in which J10's list says that a typed word could stand in a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Form {
    pub(crate) of: Of,
    /// How many bytes a number has.
    pub(crate) width: usize,
    pub(crate) lowest_first: bool,
    pub(crate) backwards: bool,
    pub(crate) how: How,
}

/// Every form of J10's list, each combination once. Some are written alike: a decimal number of two bytes
/// looks like one of eight.
#[must_use]
pub fn forms() -> Vec<Form> {
    let mut hows = vec![How::Raw, How::Dump];
    for between in ["", " ", ",", ":", "\n"] {
        hows.push(How::Decimal { between });
        for prefix in ["", "0x"] {
            hows.push(How::Hexadecimal { prefix, between });
        }
    }
    let mut forms = Vec::new();
    for of in [
        Of::Small,
        Of::Capital,
        Of::Press,
        Of::Release,
        Of::PressAndRelease,
        Of::Usage,
        Of::UsageTwice,
        Of::PageAndUsage,
        Of::PageAndUsageTwice,
    ] {
        for width in [1, 2, 4, 8] {
            for lowest_first in [false, true] {
                for backwards in [false, true] {
                    for how in &hows {
                        // One byte has no order. And decimal numbers with nothing between them are
                        // searched for as they are alone, not with their bytes turned round.
                        if lowest_first && (width == 1 || *how == (How::Decimal { between: "" })) {
                            continue;
                        }
                        forms.push(Form {
                            of,
                            width,
                            lowest_first,
                            backwards,
                            how: *how,
                        });
                    }
                }
            }
        }
    }
    forms
}

impl Form {
    /// `letters` in this form. This takes nothing from the search but the keys' numbers.
    fn write(&self, letters: &str) -> Vec<u8> {
        let mut numbers: Vec<u8> = Vec::new();
        for c in letters.bytes() {
            match self.of {
                Of::Small => numbers.push(c),
                Of::Capital => numbers.push(c.to_ascii_uppercase()),
                Of::Press => numbers.push(set_1(c)),
                Of::Release => numbers.push(set_1(c) + 0x80),
                Of::PressAndRelease => numbers.extend([set_1(c), set_1(c) + 0x80]),
                Of::Usage => numbers.push(usage(c)),
                Of::UsageTwice => numbers.extend([usage(c); 2]),
                Of::PageAndUsage => numbers.extend([0x07, usage(c)]),
                Of::PageAndUsageTwice => numbers.extend([0x07, usage(c), 0x07, usage(c)]),
            }
        }
        if self.backwards {
            numbers.reverse();
        }
        let wide: Vec<Vec<u8>> = numbers
            .iter()
            .map(|number| {
                let mut bytes = vec![0; self.width];
                let at = if self.lowest_first { 0 } else { self.width - 1 };
                bytes[at] = *number;
                bytes
            })
            .collect();
        let hex = |bytes: &[u8]| -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() };
        let written: Vec<String> = match self.how {
            How::Raw => return wide.concat(),
            How::Dump => wide.concat().iter().map(|byte| hex(&[*byte])).collect(),
            How::Hexadecimal { prefix, .. } => wide
                .iter()
                .map(|bytes| format!("{prefix}{}", hex(bytes)))
                .collect(),
            How::Decimal { .. } => wide
                .iter()
                .map(|bytes| {
                    bytes
                        .iter()
                        .fold(0u64, |value, byte| (value << 8) | u64::from(*byte))
                        .to_string()
                })
                .collect(),
        };
        let between = match self.how {
            How::Hexadecimal { between, .. } | How::Decimal { between } => between,
            How::Raw | How::Dump => " ",
        };
        written.join(between).into_bytes()
    }
}

/// The search's own control: the forms in which it does not find the word. For each form it writes the word
/// once into a copy of `record`, in the middle of a line, and searches the copy. The record is not touched.
pub fn missed(word: &Word, record: &[u8]) -> Result<Vec<Form>> {
    let at = in_a_line(record)
        .ok_or_else(|| Error("the record has no line to write the word into".into()))?;
    Ok(forms()
        .into_iter()
        .filter(|form| {
            let copy = [&record[..at], &form.write(word.text()), &record[at..]].concat();
            search(word, &copy).is_none()
        })
        .collect())
}

/// The middle of the line that is nearest to the record's own middle, among those that have two signs.
fn in_a_line(record: &[u8]) -> Option<usize> {
    rows(record, |byte| *byte != b'\n')
        .into_iter()
        .filter(|(_, line)| line.len() >= 2)
        .map(|(from, line)| from + line.len() / 2)
        .min_by_key(|at| at.abs_diff(record.len() / 2))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::time::{Duration, Instant};

    /// A made-up record, with the kinds of lines that a real one has.
    pub(crate) const RECORD: &str = "intuence-boot: loader begins\n\
        intuence-kernel: memory: 512 MiB in 2 nodes, frames 0x100 to 0x1ff00, 14 15 16 17 18\n\
        intuence-kernel: processors: 4 of 4 started, APIC 0 1 2 3, 0a 0b 0c 0d 0e\n\
        intuence-kernel: a page fault at 0xffff800000123000, as planned: rip=0xffffffff80201e30\n\
        intuence-kernel: timers: 1000 in 1003 ms, late by 12 us at most, 3 us in the middle\n\
        intuence-kernel: the marked disk: block 2048 read, CRC32C 5f3c9a1e, as it was written\n\
        intuence-kernel: keyboard: 30 bytes from the controller, 16 events, 0 dropped\n\
        intuence-kernel: RESULT: every check passed\n";

    /// A line of a kept record: 12, 13, 18 and 005 would be the first word's letters 4 to 7. Nobody typed it.
    pub(crate) const CLOCK: &str = "intuence-kernel: wall clock: 2026-12-23T13:41:18Z (Unix time 1798033278.005), from \
        the CMOS RTC\n";

    pub(crate) fn word() -> Word {
        Word::new(WORDS[0]).unwrap()
    }

    #[test]
    fn the_words_are_fit_and_no_part_stands_in_two() {
        let mut parts = BTreeSet::new();
        for text in WORDS {
            let word = Word::new(text).unwrap();
            assert!(!stands_in(&word, RECORD.as_bytes()), "{text}");
            for four in text.as_bytes().windows(4) {
                let backwards: Vec<u8> = four.iter().rev().copied().collect();
                assert!(!parts.contains(&backwards), "{text}");
                assert!(parts.insert(four.to_vec()), "{text}");
            }
        }
        // 22 words of 12 letters and two of 14: nine and eleven parts each.
        assert_eq!(parts.len(), 22 * 9 + 2 * 11);
    }

    #[test]
    fn an_unfit_word_is_refused() {
        for (text, why) in [
            ("Vuqijobaheky", "small letters"),
            ("vuqijobahek", "fewer than 12"),
            ("vuqijobahekv", "twice"),
            ("vuqixofadeky", "hexadecimal digits"),
            ("vuqikbhgoyea", "signs of text"),
            // This was the first of the 24 until two starts in which nobody typed had x, o, b and i in
            // their records, each alone.
            ("vuqixobaheky", "stand alone"),
            // USB's numbers go by the alphabet, and the keyboard's by the rows of keys.
            ("vuqwxomkihay", "count evenly"),
            ("vqwerumaxjoh", "count evenly"),
        ] {
            let error = Word::new(text).unwrap_err();
            assert!(error.0.contains(why), "{text}: {error}");
        }
    }

    #[test]
    fn a_word_is_chosen_that_was_not_used_and_is_not_there() {
        assert_eq!(Word::choose(&[], &[]).unwrap().text(), WORDS[0]);
        let used = [WORDS[0], WORDS[2]];
        // A part of the second word stands in an earlier record, as numbers.
        let form = Form {
            of: Of::Usage,
            width: 1,
            lowest_first: false,
            backwards: false,
            how: How::Decimal { between: " " },
        };
        let earlier = form.write(&WORDS[1][3..7]);
        let chosen = Word::choose(&used, &[RECORD.as_bytes(), &earlier]).unwrap();
        assert_eq!(chosen.text(), WORDS[3]);
        assert!(Word::choose(&WORDS, &[]).is_err());
        // An open find of the first word is enough too.
        assert_eq!(search(&word(), CLOCK.as_bytes()), None);
        let chosen = Word::choose(&[], &[CLOCK.as_bytes()]).unwrap();
        assert_eq!(chosen.text(), WORDS[1], "an open find did not count");
    }

    #[test]
    fn a_made_up_word_is_fit_and_not_there() {
        // Made-up "random" bytes: every start of a row gives another word.
        let bytes: Vec<u8> = (0..=255u8)
            .cycle()
            .map(|n| n.wrapping_mul(167).wrapping_add(n >> 3))
            .take(12 * 200)
            .collect();
        let first = Word::made_up(&mut bytes.as_slice(), &[]).unwrap();
        assert_eq!(Word::new(first.text()).unwrap(), first);
        let second = Word::made_up(&mut bytes.as_slice(), &[first.text().as_bytes()]).unwrap();
        assert_ne!(second, first);
        // The bytes run out before a word is fit: no endless wait, and no unfit word.
        assert!(Word::made_up(&mut [0u8; 24].as_slice(), &[]).is_err());
    }

    #[test]
    fn the_keys_numbers_are_the_published_ones() {
        // Written from the two tables' own figures, not worked out as above.
        for (letter, press) in [
            (b'q', 0x10),
            (b'p', 0x19),
            (b'a', 0x1E),
            (b'l', 0x26),
            (b'z', 0x2C),
            (b'm', 0x32),
        ] {
            assert_eq!(set_1(letter), press);
        }
        // USB's stand a second time in the tool, in the table of the keys.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        for letter in 'a'..='z' {
            let key = crate::keys::Press::sign(letter).unwrap();
            assert_eq!(key.usages(), [usage(letter as u8)]);
        }
    }

    #[test]
    fn every_form_is_found_and_the_record_is_clean() {
        let word = word();
        assert_eq!(search(&word, RECORD.as_bytes()), None);
        // Nine rows; one order for one byte and two for each wider number; forwards and backwards;
        // and 17 ways to write, one of them in one order alone.
        assert_eq!(forms().len(), 9 * 2 * (7 * 16 + 4));
        let missed = missed(&word, RECORD.as_bytes()).unwrap();
        assert!(missed.is_empty(), "{} missed: {missed:?}", missed.len());
    }

    #[test]
    fn four_letters_are_enough_and_three_are_not() {
        let text = word().text().to_owned();
        let row_of_digits = How::Decimal { between: "" };
        for form in forms() {
            let enough = if form.how == row_of_digits { 6 } else { 4 };
            for from in [0, 5, text.len() - enough] {
                let find = |many: usize| {
                    let part = form.write(&text[from..from + many]);
                    let copy = [b"kernel: ".as_slice(), &part, b" ok\n"].concat();
                    search(&word(), &copy)
                };
                assert!(find(enough).is_some(), "{form:?} from {from}");
                assert!(find(3).is_none(), "{form:?} from {from}");
            }
        }
    }

    /// Each form that has decimal numbers with nothing between them, once forwards and once backwards.
    pub(crate) fn joined_forms() -> Vec<Form> {
        let joined = How::Decimal { between: "" };
        let mut forms = forms();
        forms.retain(|form| form.width == 1 && form.how == joined);
        forms
    }

    /// What a record would have if each of these parts stood on a line of its own.
    pub(crate) fn on_lines(parts: &[(&Form, &str)]) -> Vec<u8> {
        let mut lines: Vec<u8> = Vec::new();
        for (form, part) in parts {
            lines.extend(b"intuence-kernel: key ");
            lines.extend(form.write(part));
            lines.extend(b".\n");
        }
        lines
    }

    #[test]
    fn two_parts_in_rows_of_digits_are_a_find_and_one_is_not() {
        let word = word();
        let text = word.text();
        let forms = joined_forms();
        assert_eq!(forms.len(), 9 * 2);
        for (n, form) in forms.iter().enumerate() {
            // The same kind of number the other way round, and the next kind the same way round.
            let turned = &forms[n ^ 1];
            let other = &forms[(n + 2) % forms.len()];
            assert!(turned.of == form.of && turned.backwards != form.backwards);
            assert!(other.of != form.of && other.backwards == form.backwards);
            let (one, two, three) = (&text[..4], &text[4..8], &text[8..]);
            for (what, parts) in [
                (
                    "three parts of four",
                    &[(form, one), (form, two), (form, three)][..],
                ),
                (
                    "two parts of five",
                    &[(form, &text[7..]), (form, &text[..5])],
                ),
                // As a program's numbers the second has five digits, and none can have fewer.
                ("the fewest digits", &[(form, one), (form, &text[6..10])]),
                ("one of them turned round", &[(form, one), (turned, two)]),
            ] {
                let found = search(&word, &on_lines(parts));
                assert!(found.is_some(), "{what}: {form:?}");
            }
            for (what, parts) in [
                ("one part of four", &[(form, one)][..]),
                ("the same four letters twice", &[(form, one), (form, one)]),
                ("the same four turned round", &[(form, one), (turned, one)]),
                ("one part of five", &[(form, &text[..5])]),
                (
                    "two that share a letter",
                    &[(form, one), (form, &text[3..7])],
                ),
                ("two kinds of number", &[(form, one), (other, two)]),
            ] {
                let found = search(&word, &on_lines(parts));
                assert_eq!(found, None, "{what}: {form:?}");
            }
        }
    }

    #[test]
    fn whole_events_are_found() {
        // ADR-0022, I3: the time, the page, the usage, the kind, the modifiers, the flags and a zero.
        let word = word();
        let mut raw = Vec::new();
        let mut pairs = String::new();
        let mut lines = String::new();
        let mut time = 1_234_567u64;
        for letter in word.text()[4..8].bytes() {
            for kind in [1u8, 2] {
                time += 40_321;
                let mut event = time.to_le_bytes().to_vec();
                event.extend([0x07, 0, usage(letter), 0, kind, 0, 0, 0]);
                let second = u64::from_le_bytes(event[8..].try_into().unwrap());
                pairs += &format!("{time:016x} {second:016x}\n");
                lines += &format!(
                    "KeyEvent {{ time: {time}, page: 7, usage: {}, kind: {kind}, modifiers: 0, flags: 0 }}\n",
                    usage(letter)
                );
                raw.extend(event);
            }
        }
        for (name, bytes) in [
            ("raw", raw.as_slice()),
            ("pairs", pairs.as_bytes()),
            ("lines", lines.as_bytes()),
        ] {
            let found = search(&word, bytes);
            assert!(
                found.is_some_and(|f| f.what.contains("a program gets")),
                "{name}: {found:?}"
            );
        }
    }

    #[test]
    fn letters_among_other_words_are_found() {
        let word = word();
        for text in [
            "key 'v' pressed, key 'u' pressed, key 'q' pressed, key 'i' pressed",
            "V u Q i",
            "['i', 'q', 'u', 'v']",
            "v: s, u: s, q: s, i: s",
            // The presses, after a digit that belongs to something else, and with a capital X.
            "f2f161017",
            "0X2F 0X16 0X10 0X17",
        ] {
            assert!(search(&word, text.as_bytes()).is_some(), "{text}");
        }
        // Other letters, or the same in another order.
        for text in ["v u i q", "vuq iqu", "a v b u c", "uvqi jbao"] {
            assert_eq!(search(&word, text.as_bytes()), None, "{text}");
        }
    }

    #[test]
    fn a_long_record_is_searched_in_time() {
        // The longest kept record has 184,503 bytes, and J10 searches 2,088 copies of a record. The limit is
        // wide, since a test has no optimized code and shares its computer.
        let long = RECORD.repeat(200_000 / RECORD.len() + 1);
        let began = Instant::now();
        assert!(!stands_in(&word(), long.as_bytes()));
        let took = began.elapsed();
        assert!(took < Duration::from_secs(10), "it took {took:?}");
    }

    #[test]
    fn the_word_is_written_into_a_line_and_not_at_its_beginning() {
        let at = in_a_line(RECORD.as_bytes()).unwrap();
        let line = RECORD[..at].rfind('\n').unwrap() + 1;
        assert!(at > line && !RECORD[line..at].is_empty());
        assert!(at.abs_diff(RECORD.len() / 2) < 80);
        assert_eq!(in_a_line(b"\na\n\n"), None);
    }
}
