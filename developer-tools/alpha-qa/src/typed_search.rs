//! Whether something that was typed stands in a file that a start wrote (J10; TASKS items 258 and 425).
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
//! **A word that never arrived is in no file either.** A key that QEMU's control line took may still be
//! lost on its way. So nobody gets a pass here without saying what showed the whole word on the program's
//! page, in this very start ([`Arrival`]).
//!
//! **What it can't find:** three letters or fewer, a single key, letters in another order, and a form that
//! nobody thought of. Nor letters at distances that change: even the whole word is missed, if each key's
//! number stands in a line with other words and with another count of numbers.
//!
//! **Decimal numbers with nothing between them** need more than four letters in a row, since five digits
//! can be all of those, and they come up by chance. Six in a row are a find. So are two parts of four or
//! five in one file, if the same kind of number stands for the letters of both, and they share no letter.
//! One such part by itself is no find, and [`judge`] counts it. Two that stand in two files, or in two kinds
//! of number, are only counted too.
//!
//! **What was there before the first key can't hold what came later.** The start file puts a copy of QEMU's
//! firmware into the package's folder, whose packed bytes have parts of any word by chance. So every file is
//! read whole right before the first key and once more after QEMU has ended ([`Look`]). One with the same
//! bytes both times is not searched, and the result names it ([`Written`]). The record and the terminal's
//! words are always searched.

use std::fmt;
use std::io::Read;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::report::Outcome;
use crate::system;
use crate::typed_numbers::{self, Open, digit};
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
/// The record's name in the package's folder.
const LOG: &str = "intuence-log.txt";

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
pub struct Word(String);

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
fn stands_in(word: &Word, bytes: &[u8]) -> bool {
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
fn in_text(word: &Word, bytes: &[u8]) -> Option<Found> {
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
fn too_short(word: &Word, bytes: &[u8]) -> Option<String> {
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
enum Of {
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
enum How {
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
    of: Of,
    /// How many bytes a number has.
    width: usize,
    lowest_first: bool,
    backwards: bool,
    how: How,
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
    use std::collections::BTreeSet;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::os::unix::net::UnixListener;
    use std::time::{Duration, SystemTime};

    /// A made-up record, with the kinds of lines that a real one has.
    const RECORD: &str = "intuence-boot: loader begins\n\
        intuence-kernel: memory: 512 MiB in 2 nodes, frames 0x100 to 0x1ff00, 14 15 16 17 18\n\
        intuence-kernel: processors: 4 of 4 started, APIC 0 1 2 3, 0a 0b 0c 0d 0e\n\
        intuence-kernel: a page fault at 0xffff800000123000, as planned: rip=0xffffffff80201e30\n\
        intuence-kernel: timers: 1000 in 1003 ms, late by 12 us at most, 3 us in the middle\n\
        intuence-kernel: the marked disk: block 2048 read, CRC32C 5f3c9a1e, as it was written\n\
        intuence-kernel: keyboard: 30 bytes from the controller, 16 events, 0 dropped\n\
        intuence-kernel: RESULT: every check passed\n";

    /// A line of a kept record: 12, 13, 18 and 005 would be the first word's letters 4 to 7. Nobody typed it.
    const CLOCK: &str = "intuence-kernel: wall clock: 2026-12-23T13:41:18Z (Unix time 1798033278.005), from \
        the CMOS RTC\n";

    fn word() -> Word {
        Word::new(WORDS[0]).unwrap()
    }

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
    fn joined_forms() -> Vec<Form> {
        let joined = How::Decimal { between: "" };
        let mut forms = forms();
        forms.retain(|form| form.width == 1 && form.how == joined);
        forms
    }

    /// What a record would have if each of these parts stood on a line of its own.
    fn on_lines(parts: &[(&Form, &str)]) -> Vec<u8> {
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
    fn the_word_is_written_into_a_line_and_not_at_its_beginning() {
        let at = in_a_line(RECORD.as_bytes()).unwrap();
        let line = RECORD[..at].rfind('\n').unwrap() + 1;
        assert!(at > line && !RECORD[line..at].is_empty());
        assert!(at.abs_diff(RECORD.len() / 2) < 80);
        assert_eq!(in_a_line(b"\na\n\n"), None);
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
