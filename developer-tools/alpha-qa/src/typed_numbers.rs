//! Letters of a typed word in numbers that are written one by one (J10; TASKS items 258 and 425).
//!
//! A record is full of small counters, and now and then four of them are four letters of a word. So a find
//! in written numbers is one of two:
//!
//! - **It looks like a leak, and fails at once** ([`sure`]). Whoever writes a number for each key writes the
//!   same kind of text around each. So the four numbers follow one another directly, whatever stands between
//!   them; or the text between them is alike; or they stand at the same place in lines of one shape, whatever
//!   other lines stand between those. For this each word is read as one sign, so "rax" and "rbx" are alike.
//!   Six letters in a row are such a find in any text, and so are two parts of four that share no letter.
//! - **Any other four letters are an open find** ([`open`]): chance, or a leak that this cannot tell from it.
//!   A second start with another word settles it ([`crate::typed_settle`]). It is never passed over.
//!
//! No distance is left out for that: each number may stand up to 32 after the one before, as raw bytes may.
//!
//! **The numbers are read in four ways,** since a line can have both kinds: a key in decimal beside a time in
//! hexadecimal is read wrongly by a reader that knows only one of them. Each way is used once more without the
//! first number of each line, so that the addresses of a dump don't count. A find by any of these counts if it
//! fails at once. An open find counts in the first two alone, which read every number and leave none out.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;

use crate::typed_search::{FURTHEST, Found, IN_A_ROW, Kind, Word, every_kind, follow, rows};

/// How many letters in a row fail at once, whatever stands between their numbers.
const IN_A_ROW_OF_ANY: usize = 6;
/// How far lines of one shape may stand from each other, counted in such lines: one line for each key; one for
/// its press and one for its release; and two for each of these.
const LINES_APART: [usize; 3] = [1, 2, 4];
/// How much of a line an open find shows before and after its number: all of it, for a line of a record.
const AROUND: usize = 500;

/// A number as a text has it: where it begins and ends, and what it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Number {
    at: usize,
    end: usize,
    /// 0 for a number that is too long for 64 bits.
    value: u64,
}

/// One way to read the numbers of a text.
struct Reading {
    read: fn(&[u8]) -> Vec<Number>,
    /// How a find says it.
    name: &'static str,
    /// The same without the first number of each line.
    cut: &'static str,
    /// Whether an open find counts.
    open: bool,
}

const READINGS: [Reading; 4] = [
    Reading {
        read: hexadecimal,
        name: "in hexadecimal",
        cut: "in hexadecimal, without each line's first number",
        open: true,
    },
    Reading {
        read: decimal,
        name: "in decimal",
        cut: "in decimal, without each line's first number",
        open: true,
    },
    Reading {
        read: beside_letters,
        name: "in hexadecimal, beside letters that stand alone",
        cut: "in hexadecimal, beside letters that stand alone, without each line's first number",
        open: false,
    },
    Reading {
        read: as_written,
        name: "in decimal or hexadecimal, as each is written",
        cut: "in decimal or hexadecimal, as each is written, without each line's first number",
        open: false,
    },
];

/// The first find of `word` in the written numbers of `bytes` that fails at once.
#[must_use]
pub fn sure(word: &Word, bytes: &[u8]) -> Option<Found> {
    let kinds = every_kind(word);
    let whole = |reading: &Reading| Text::of(bytes, reading.read).sure(&kinds, reading.name);
    let cut = |reading: &Reading| {
        Text::of(bytes, reading.read)
            .without_first_numbers(reading.read)
            .sure(&kinds, reading.cut)
    };
    READINGS
        .iter()
        .find_map(whole)
        .or_else(|| READINGS.iter().find_map(cut))
}

/// Every open find of `word` in the written numbers of `bytes`. They count only where nothing fails at once.
#[must_use]
pub fn open(word: &Word, bytes: &[u8]) -> Vec<Open> {
    let mut open = Vec::new();
    for reading in READINGS.iter().filter(|reading| reading.open) {
        let text = Text::of(bytes, reading.read);
        for kind in every_kind(word) {
            for part in text.at_one_distance(&kind) {
                if !part.sure {
                    open.push(Open {
                        what: kind.name,
                        written: reading.name,
                        distance: part.distance,
                        letters: part.letters,
                        numbers: part.numbers.map(|n| text.in_its_line(n)),
                    });
                }
            }
        }
    }
    open
}

/// Four numbers that would be four letters of a word, each among other words: chance, or a leak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    what: &'static str,
    written: &'static str,
    distance: usize,
    /// The places of the four letters in the word, counted from 1, in the order of the numbers.
    letters: [u8; IN_A_ROW],
    numbers: [InLine; IN_A_ROW],
}

/// One of the four, with the line where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
struct InLine {
    /// The byte in the file where the number begins, counted from 0.
    at: usize,
    /// The line, counted from 1.
    line: usize,
    /// Which of the line's numbers it is, counted from 0.
    place: usize,
    /// As it is written.
    digits: String,
    /// What stands around it in the line.
    around: String,
    /// The line, with each of its numbers as one sign.
    text: Vec<u8>,
}

impl Open {
    /// Whether `other`, a find of another word, stands in the same kind of number, read in the same way and at
    /// the same distance.
    pub(crate) fn has_the_form_of(&self, other: &Self) -> bool {
        (self.what, self.written, self.distance) == (other.what, other.written, other.distance)
    }

    /// Whether `other`, a find of the same word in another start, is the same letters in the same rows: each
    /// at the same place in a line that differs in its numbers alone.
    pub(crate) fn stands_in_the_rows_of(&self, other: &Self) -> bool {
        self.has_the_form_of(other)
            && self.letters == other.letters
            && self
                .numbers
                .iter()
                .zip(&other.numbers)
                .all(|(one, two)| (one.place, &one.text) == (two.place, &two.text))
    }
}

impl fmt::Display for Open {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            what,
            written,
            distance,
            ..
        } = self;
        write!(f, "{what}, {written}, each {distance} after the one before")?;
        let mut last = "";
        for (n, number) in self.numbers.iter().enumerate() {
            let InLine {
                at,
                line,
                digits,
                around,
                ..
            } = number;
            let begin = if n == 0 { ": " } else { "; " };
            write!(f, "{begin}\"{digits}\" at byte {at}")?;
            // A line with more than one of them is told once.
            if around != last {
                write!(f, " in line {line}, \"{around}\"")?;
            }
            last = around;
        }
        Ok(())
    }
}

/// Four letters in a row of a word, in four of a text's numbers.
struct Part {
    /// Their places in the word, counted from 1, in the order of the numbers.
    letters: [u8; IN_A_ROW],
    /// Which numbers of the text.
    numbers: [usize; IN_A_ROW],
    distance: usize,
    /// Whether this fails at once.
    sure: bool,
}

/// A text with its numbers, read in one way.
struct Text<'a> {
    bytes: Cow<'a, [u8]>,
    numbers: Vec<Number>,
    /// Each line, and which numbers stand in it.
    lines: Vec<(Range<usize>, Range<usize>)>,
    /// Where each piece of this text begins, here and in the file.
    from: Vec<(usize, usize)>,
}

impl<'a> Text<'a> {
    fn of(bytes: &'a [u8], read: fn(&[u8]) -> Vec<Number>) -> Self {
        Self::pieces(Cow::Borrowed(bytes), read, vec![(0, 0)])
    }

    fn pieces(
        bytes: Cow<'a, [u8]>,
        read: fn(&[u8]) -> Vec<Number>,
        from: Vec<(usize, usize)>,
    ) -> Self {
        let numbers = read(&bytes);
        let mut lines = Vec::new();
        let (mut begin, mut first) = (0, 0);
        for line in bytes.split(|byte| *byte == b'\n') {
            let end = begin + line.len();
            let here = numbers[first..].iter().take_while(|n| n.at < end).count();
            lines.push((begin..end, first..first + here));
            begin = end + 1;
            first += here;
        }
        Self {
            bytes,
            numbers,
            lines,
            from,
        }
    }

    /// The same text with each line that has numbers cut to begin at its second one. A line with one number
    /// is left out.
    fn without_first_numbers(&self, read: fn(&[u8]) -> Vec<Number>) -> Text<'static> {
        let mut bytes = Vec::new();
        let mut from = Vec::new();
        for (line, numbers) in &self.lines {
            let begin = match numbers.len() {
                0 => line.start,
                1 => continue,
                _ => {
                    let second = self.numbers[numbers.start + 1].at;
                    let before = &self.bytes[line.start..second];
                    if before.ends_with(b"0x") || before.ends_with(b"0X") {
                        second - 2
                    } else {
                        second
                    }
                }
            };
            from.push((bytes.len(), begin));
            bytes.extend(&self.bytes[begin..line.end]);
            bytes.push(b'\n');
        }
        Text::pieces(Cow::Owned(bytes), read, from)
    }

    /// Where the byte `at` of this text stands in the file.
    fn in_the_file(&self, at: usize) -> usize {
        let after = self.from.partition_point(|(here, _)| *here <= at);
        let (here, there) = self.from[after - 1];
        there + (at - here)
    }

    /// The first of `kinds` that has a find which fails at once.
    fn sure(&self, kinds: &[Kind], written: &'static str) -> Option<Found> {
        let found = |kind: &Kind, part: &Part| Found {
            at: self.in_the_file(self.numbers[part.numbers[0]].at),
            what: kind.name,
            written,
        };
        let mut parts: Vec<Vec<Part>> = Vec::new();
        for kind in kinds {
            let here = self.at_one_distance(kind);
            if let Some(part) = here.iter().find(|part| part.sure) {
                return Some(found(kind, part));
            }
            parts.push(here);
        }
        let lines = self.lines_of_one_shape();
        kinds.iter().zip(parts).find_map(|(kind, mut parts)| {
            parts.extend(self.in_lines(kind, &lines));
            let sure = parts.iter().find(|part| part.sure);
            // The other part begins behind the last letter of this one.
            let one_of_two = || {
                parts.iter().find(|one| {
                    let last = one.letters.iter().max();
                    parts.iter().any(|other| other.letters.iter().min() > last)
                })
            };
            sure.or_else(one_of_two).map(|part| found(kind, part))
        })
    }

    /// The letters that this kind of number has in one byte of each number that `which` names.
    fn row(&self, kind: &Kind, column: usize, which: impl Iterator<Item = usize>) -> Vec<u8> {
        let bytes: Vec<u8> = which
            .map(|n| self.numbers[n].value.to_be_bytes()[column])
            .collect();
        kind.places(&bytes)
    }

    /// Every four letters in a row whose numbers stand at one distance from each other.
    fn at_one_distance(&self, kind: &Kind) -> Vec<Part> {
        let mut parts = Vec::new();
        for column in 0..8 {
            let row = self.row(kind, column, 0..self.numbers.len());
            for (at, distance) in fours(&row, 1..=FURTHEST) {
                let numbers = std::array::from_fn(|n| at + n * distance);
                parts.push(Part {
                    letters: numbers.map(|n| row[n]),
                    numbers,
                    distance,
                    sure: distance == 1
                        || self.are_alike(&numbers)
                        || follow(&row, at, distance, IN_A_ROW_OF_ANY),
                });
            }
        }
        parts
    }

    /// Whether the text between each of these numbers and the next is alike.
    fn are_alike(&self, numbers: &[usize; IN_A_ROW]) -> bool {
        let between = |two: &[usize]| {
            let bytes = self.numbers[two[0]].end..self.numbers[two[1]].at;
            self.shape(bytes, two[0] + 1..two[1])
        };
        let mut stretches = numbers.windows(2).map(between);
        let first = stretches.next();
        stretches.all(|stretch| Some(&stretch) == first.as_ref())
    }

    /// These bytes with each of these numbers as one sign.
    fn with_signs(&self, bytes: Range<usize>, numbers: Range<usize>) -> Vec<u8> {
        let mut text = Vec::new();
        let mut at = bytes.start;
        for number in &self.numbers[numbers] {
            text.extend(&self.bytes[at..number.at]);
            text.push(0);
            at = number.end;
        }
        text.extend(&self.bytes[at..bytes.end]);
        text
    }

    /// The same with each word, or row of words, as one sign too, and each run of blanks and line ends as one
    /// blank.
    fn shape(&self, bytes: Range<usize>, numbers: Range<usize>) -> Vec<u8> {
        let mut shape = Vec::new();
        for byte in self.with_signs(bytes, numbers) {
            let sign = match byte {
                byte if byte.is_ascii_alphanumeric() => b'W',
                byte if byte.is_ascii_whitespace() => b' ',
                byte => byte,
            };
            match (shape.as_slice(), sign) {
                ([.., b'W'], b'W') | ([.., b' '], b' ') => {}
                ([.., b'W', b' '], b'W') => {
                    shape.pop();
                }
                _ => shape.push(sign),
            }
        }
        shape
    }

    /// The lines that have one shape with at least three others: how many numbers each has, and which number
    /// is the first of each.
    fn lines_of_one_shape(&self) -> Vec<(usize, Vec<usize>)> {
        let mut shapes: BTreeMap<(usize, Vec<u8>), Vec<usize>> = BTreeMap::new();
        for (bytes, numbers) in &self.lines {
            if !numbers.is_empty() {
                let shape = self.shape(bytes.clone(), numbers.clone());
                shapes
                    .entry((numbers.len(), shape.trim_ascii().to_vec()))
                    .or_default()
                    .push(numbers.start);
            }
        }
        shapes
            .into_iter()
            .filter(|(_, firsts)| firsts.len() >= IN_A_ROW)
            .map(|((many, _), firsts)| (many, firsts))
            .collect()
    }

    /// Every four letters in a row at the same place of such `lines`.
    fn in_lines(&self, kind: &Kind, lines: &[(usize, Vec<usize>)]) -> Vec<Part> {
        let mut parts = Vec::new();
        for (many, firsts) in lines {
            for place in 0..*many {
                for column in 0..8 {
                    let row = self.row(kind, column, firsts.iter().map(|first| first + place));
                    for (at, distance) in fours(&row, LINES_APART) {
                        let lines: [usize; IN_A_ROW] = std::array::from_fn(|n| at + n * distance);
                        parts.push(Part {
                            letters: lines.map(|n| row[n]),
                            numbers: lines.map(|n| firsts[n] + place),
                            distance,
                            sure: true,
                        });
                    }
                }
            }
        }
        parts
    }

    /// The number `n` as an open find shows it.
    fn in_its_line(&self, n: usize) -> InLine {
        let number = self.numbers[n];
        let line = self.lines.partition_point(|(_, here)| here.end <= n);
        let (bytes, here) = &self.lines[line];
        let from = number.at.saturating_sub(AROUND).max(bytes.start);
        let to = (number.end + AROUND).min(bytes.end);
        let printable = |bytes: &[u8]| -> String {
            let sign = |byte: &u8| match byte {
                b' '..=b'~' => char::from(*byte),
                _ => '.',
            };
            bytes.iter().map(sign).collect()
        };
        InLine {
            at: self.in_the_file(number.at),
            line: line + 1,
            place: n - here.start,
            digits: printable(&self.bytes[number.at..number.end]),
            around: printable(&self.bytes[from..to]),
            text: self.with_signs(bytes.clone(), here.clone()),
        }
    }
}

/// Where four letters in a row begin in a `row` of a word's places, and at which of the `distances`. A place of 0
/// is no letter's.
fn fours(row: &[u8], distances: impl IntoIterator<Item = usize> + Clone) -> Vec<(usize, usize)> {
    let mut fours = Vec::new();
    for (at, first) in row.iter().enumerate() {
        if *first == 0 {
            continue;
        }
        for distance in distances.clone() {
            if follow(row, at, distance, IN_A_ROW) {
                fours.push((at, distance));
            }
        }
    }
    fours
}

/// The numbers written in hexadecimal, with or without `0x`. A word made of such digits, such as "added",
/// counts too.
fn hexadecimal(bytes: &[u8]) -> Vec<Number> {
    let mut numbers = Vec::new();
    for (from, row) in rows(bytes, u8::is_ascii_alphanumeric) {
        let mut begin = 0;
        let mut at = 0;
        while at <= row.len() {
            let prefix = row[at..].starts_with(b"0x") || row[at..].starts_with(b"0X");
            if !prefix && at < row.len() {
                at += 1;
                continue;
            }
            let piece = &row[begin..at];
            if !piece.is_empty() && piece.iter().all(u8::is_ascii_hexdigit) {
                numbers.push(Number {
                    at: from + begin,
                    end: from + at,
                    value: value(piece, 16),
                });
            }
            at += if prefix { 2 } else { 1 };
            begin = at;
        }
    }
    numbers
}

/// The numbers written in decimal, whatever stands beside them.
fn decimal(bytes: &[u8]) -> Vec<Number> {
    rows(bytes, u8::is_ascii_digit)
        .into_iter()
        .map(|(at, digits)| Number {
            at,
            end: at + digits.len(),
            value: value(digits, 10),
        })
        .collect()
}

/// The same as [`hexadecimal`], but a single letter that stands alone is a letter. In "key a, code 1E" and
/// "key q, code 10" there is then one number for each key.
fn beside_letters(bytes: &[u8]) -> Vec<Number> {
    let mut numbers = hexadecimal(bytes);
    numbers.retain(|number| {
        let one = number.end - number.at == 1 && bytes[number.at].is_ascii_alphabetic();
        // With `0x` before it, it is a number.
        !one || bytes[..number.at]
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
    });
    numbers
}

/// Each number as it is written: `0x` with digits is hexadecimal, and so is a word of hexadecimal digits that
/// has a digit and a letter. Any other row of digits is decimal.
fn as_written(bytes: &[u8]) -> Vec<Number> {
    let mut numbers = Vec::new();
    for (from, row) in rows(bytes, u8::is_ascii_alphanumeric) {
        let digits = match row {
            [b'0', b'x' | b'X', digits @ ..] => digits,
            _ => row,
        };
        let prefix = row.len() - digits.len();
        let mixed =
            digits.iter().any(u8::is_ascii_digit) && digits.iter().any(u8::is_ascii_alphabetic);
        let is_one = !digits.is_empty() && digits.iter().all(u8::is_ascii_hexdigit);
        if is_one && (prefix > 0 || mixed) {
            numbers.push(Number {
                at: from + prefix,
                end: from + row.len(),
                value: value(digits, 16),
            });
        } else {
            numbers.extend(decimal(row).into_iter().map(|number| Number {
                at: from + number.at,
                end: from + number.end,
                value: number.value,
            }));
        }
    }
    numbers
}

fn value(digits: &[u8], base: u64) -> u64 {
    digits
        .iter()
        .try_fold(0u64, |value, d| {
            value.checked_mul(base)?.checked_add(u64::from(digit(*d)))
        })
        .unwrap_or(0)
}

/// What a hexadecimal digit stands for.
pub(crate) fn digit(d: u8) -> u8 {
    match d {
        b'0'..=b'9' => d - b'0',
        _ => (d | 0x20) - b'a' + 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_search::WORDS;

    /// For its twelve letters a program gets 25, 24, 20, 12, 13, 18, 5, 4, 11, 8, 14 and 28.
    fn word() -> Word {
        Word::new(WORDS[0]).unwrap()
    }

    /// Four letters of the word, each beside another number and among other signs.
    const FOUR: &str = "took 25 (1)\nafter 24, 1\nqueue 20: 1\nmoved 12/1\n";

    /// Each text must fail at once, in numbers that are written like this.
    fn all_fail(texts: &[(&str, &str, &str)]) {
        for (what, text, written) in texts {
            let found = sure(&word(), text.as_bytes()).map(|found| found.written);
            assert_eq!(found, Some(*written), "{what}");
        }
    }

    #[test]
    fn numbers_in_text_that_is_alike_fail_at_once() {
        all_fail(&[
            (
                "one after the other, in any text",
                "took 25, after 24; queue 20: moved 12\n",
                "in decimal",
            ),
            (
                "what stood in four registers",
                "rax 0x19 rbx 0x18 rcx 0x14 rdx 0x0c\n",
                "in hexadecimal",
            ),
            (
                "the same with another number behind each",
                "rax 0x19 (7), rbx 0x18 (9), rcx 0x14 (7), rdx 0x0c (9)\n",
                "in hexadecimal",
            ),
            (
                "text that goes on in the next line",
                "took 25 (7)  after 24 (9)\nqueue 20 (7) moved 12 (9)\n",
                "in decimal",
            ),
            (
                "numbers with a capital X",
                "0X2F 0X16 0X10 0X17\n",
                "in hexadecimal",
            ),
            (
                "a line for each key",
                "key 0: usage 25, at 1000 ms\nkey 1: usage 24, at 1007 ms\n\
                 key 2: usage 20, at 1014 ms\nkey 3: usage 12, at 1021 ms\n",
                "in decimal",
            ),
            (
                "the same in other words for each key",
                "took 25, step 200\nafter 24, last step 201\nqueue 20, step 202\nmoved 12, now 203\n",
                "in decimal",
            ),
            (
                "the same with other lines between them",
                "took 25, step 200\nscheduler: 253 moves\nafter 24, last step 201\nqueue 20, step 202\n\
                 timers: 252 late, 251 lost, 250 in time\nmoved 12, now 203\n",
                "in decimal",
            ),
            (
                "the same with each key in the third place",
                "step 200, lane 3, took 25\nscheduler: 253 moves\nlast step 201, lane 3, after 24\n\
                 step 202, lane 3, queue 20\ntimers: 252 late, 251 lost, 250 in time\n\
                 now 203, lane 3, moved 12\n",
                "in decimal",
            ),
            (
                "the same with each key in the second place, and in a higher byte",
                "step 200, took 0x1900\nscheduler: 253 moves\nlast step 201, after 0x1800\n\
                 step 202, queue 0x1400\ntimers: 252 late, 251 lost, 250 in time\nnow 203, moved 0x0c00\n",
                "in hexadecimal",
            ),
            (
                "a line for each press and one for each release, with other lines between them",
                "pressed: key 25 at 1000\nreleased: key 25 at 1040\nscheduler: 253 moves\n\
                 pressed: key 24 at 1090\nreleased: key 24 at 1130\npressed: key 20 at 1180\n\
                 timers: 252 late, 251 lost, 250 in time\nreleased: key 20 at 1220\n\
                 pressed: key 12 at 1270\nreleased: key 12 at 1310\n",
                "in decimal",
            ),
            (
                "two lines for each of these, with other lines between them",
                "down 25, 1\nmap 7, 1\nup 25, 0\nmap 7, 0\nscheduler: 253 moves\n\
                 down 24, 1\nmap 7, 1\nup 24, 0\nmap 7, 0\ndown 20, 1\nmap 7, 1\n\
                 timers: 252 late, 251 lost, 250 in time\nup 20, 0\nmap 7, 0\n\
                 down 12, 1\nmap 7, 1\nup 12, 0\nmap 7, 0\n",
                "in decimal",
            ),
            (
                "the keyboard's number in hexadecimal, and a time in decimal",
                "key 0x2f at 4821\nkey 0x16 at 5192\nkey 0x10 at 5563\nkey 0x17 at 5934\n",
                "in hexadecimal",
            ),
            (
                "both kinds in one line, after an address",
                "0x7f3a41b2: key 25, code 0x2f at 4821\n0x7f3bcdc4: key 24, code 0x16 at 5192\n\
                 0x7f40d1e7: key 20, code 0x10 at 5563\n0x7f5a9c3e: key 12, code 0x17 at 5934\n",
                "in hexadecimal",
            ),
            (
                "lines that name the key, for its press and its release",
                "key o pressed, code 18\nkey o released, code 98\nkey b pressed, code 30\n\
                 key b released, code B0\nkey a pressed, code 1E\nkey a released, code 9E\n\
                 key h pressed, code 23\nkey h released, code A3\n",
                "in hexadecimal, beside letters that stand alone",
            ),
        ]);
    }

    #[test]
    fn six_letters_and_two_parts_fail_in_any_text() {
        all_fail(&[
            (
                "six letters",
                &format!("{FOUR}lost 13 - 1\nheld 18; 1\n"),
                "in decimal",
            ),
            (
                "two parts of four",
                &format!("{FOUR}253 moves, 3 to 7\nlost 13 - 1\nheld 18; 1\nby 5 [1]\non 4 = 1\n"),
                "in decimal",
            ),
        ]);
        for (what, more, many) in [
            ("four letters", "", 1),
            ("five letters", "lost 13 - 1\n", 2),
            (
                "two parts that share a letter",
                "253 moves, 3 to 7\nlost 12 - 1\nheld 13; 1\nby 18 [1]\non 5 = 1\n",
                2,
            ),
        ] {
            let text = format!("{FOUR}{more}");
            assert_eq!(sure(&word(), text.as_bytes()), None, "{what}");
            assert_eq!(open(&word(), text.as_bytes()).len(), many, "{what}");
        }
    }

    #[test]
    fn each_reading_finds_what_the_others_miss() {
        all_fail(&[
            (
                "numbers of one digit that is a letter",
                "held 14 c d 12 now\n",
                READINGS[0].name,
            ),
            (
                "decimal numbers with a letter behind",
                "slots 25f, 24f, 20f, 12f\n",
                READINGS[1].name,
            ),
            (
                "lines that name the key",
                "key o, code 18\nkey b, code 30\nkey a, code 1E\nkey h, code 23\n",
                READINGS[2].name,
            ),
            (
                "the same with numbers of one digit",
                "key b, usage 0x5\nkey a, usage 0x4\nkey h, usage 0xb\nkey e, usage 0x8\n",
                READINGS[2].name,
            ),
            (
                "a key in decimal and a time in hexadecimal",
                "took 25 at 0x7f3a41b2\nadded 24 at 0X7F3BCDC4\ntook 20 at 0x7f40d1e7\ntook 12 at 0x7f5a9c3e\n",
                READINGS[3].name,
            ),
            (
                "numbers of one digit that is a letter, behind an address",
                "1000: 14 c\n1010: d 12\n",
                READINGS[0].cut,
            ),
            (
                "a dump of bytes, with 8 bytes for each key and an address in front of each line",
                "00001000: 19 00 00 00 00 00 00 00 18 00 00 00 00 00 00 00\n253 moves\n\
                 00001010: 14 00 00 00 00 00 00 00 0c 00 00 00 00 00 00 00\n253 moves\n\
                 00001020: 0d 00 00 00 00 00 00 00 12 00 00 00 00 00 00 00\n",
                READINGS[0].cut,
            ),
            (
                "decimal numbers with a letter behind, behind an address",
                "4096: 25f 24f\n4104: 20f 12f\n",
                READINGS[1].cut,
            ),
            (
                "such a dump in decimal",
                "4096: 25 0 0 0 24 0 0 0\n4104: 20 0 0 0 12 0 0 0\n",
                READINGS[1].cut,
            ),
            (
                "keys by their letters and numbers, behind an address",
                "1000: o 18 b 30\n1010: a 1e h 23\n",
                READINGS[2].cut,
            ),
            (
                "keys in decimal and what else there is in hexadecimal, behind an address",
                "7f3a41b2: 25 0x1c 24 0x1d\n7f3bcdc4: 20 0x1e 12 0x1f\n",
                READINGS[3].cut,
            ),
            (
                "keys with 0x behind an address",
                "1000: 0x19 added 0x18\n1010: 0X14 took 0x0c\n",
                READINGS[3].cut,
            ),
        ]);
        // The place that is told is the one in the file.
        let text = "begins\n4096: 25 0 0 0 24 0 0 0\n4104: 20 0 0 0 12 0 0 0\n";
        let found = sure(&word(), text.as_bytes()).unwrap();
        assert_eq!(found.at, 13, "another place than in the file");
    }

    #[test]
    fn an_open_find_is_told_with_its_lines() {
        let clock =
            "wall clock: 2026-12-23T13:41:18Z (Unix time 1798033278.005), from the CMOS RTC";
        let told = |text: &str| {
            assert_eq!(sure(&word(), text.as_bytes()), None);
            let open = open(&word(), text.as_bytes());
            open.iter().map(Open::to_string).collect::<Vec<_>>()
        };
        // Four letters by chance, in one line that is told once. This was in a kept record.
        assert_eq!(
            told(clock),
            [format!(
                "the numbers that a program gets, in decimal, each 2 after the one before: \"12\" at byte 17 \
                 in line 1, \"{clock}\"; \"13\" at byte 23; \"18\" at byte 29; \"005\" at byte 55"
            )]
        );
        assert_eq!(
            told(&format!("begins\n{FOUR}")),
            [
                "the numbers that a program gets, in decimal, each 2 after the one before: \"25\" at byte 12 \
                 in line 2, \"took 25 (1)\"; \"24\" at byte 25 in line 3, \"after 24, 1\"; \"20\" at byte 37 \
                 in line 4, \"queue 20: 1\"; \"12\" at byte 49 in line 5, \"moved 12/1\""
            ]
        );
        assert_eq!(
            told("took 19 (1)\nafter 18, 1\nqueue 14: 1\nmoved 0c/1\n"),
            [
                "the numbers that a program gets, in hexadecimal, each 2 after the one before: \"19\" at byte 5 \
                 in line 1, \"took 19 (1)\"; \"18\" at byte 18 in line 2, \"after 18, 1\"; \"14\" at byte 30 \
                 in line 3, \"queue 14: 1\"; \"0c\" at byte 42 in line 4, \"moved 0c/1\""
            ]
        );
        // What fails at once is not open too.
        assert!(sure(&word(), b"25 24 20 12").is_some());
        assert!(open(&word(), b"25 24 20 12").is_empty(), "open as well");
    }

    #[test]
    fn the_same_rows_are_known_and_others_are_not() {
        let one = |text: &str| {
            let mut open = open(&word(), text.as_bytes());
            assert_eq!(open.len(), 1, "{text}");
            open.remove(0)
        };
        let first = one(FOUR);
        for (what, text, same) in [
            (
                "other numbers beside them, and another line before them",
                "begins\ntook 25 (9)\nafter 24, 2\nqueue 20: 3\nmoved 12/6\n",
                true,
            ),
            (
                "other words",
                "took 25 (1)\nafter 24, 1\nwaits 20: 1\nmoved 12/1\n",
                false,
            ),
            (
                "another place in each line",
                "took 1 (25)\nafter 1, 24\nqueue 1: 20\nmoved 1/12\n",
                false,
            ),
            (
                "the other way round",
                "took 12 (1)\nafter 20, 1\nqueue 24: 1\nmoved 25/1\n",
                false,
            ),
            (
                "numbers in hexadecimal",
                "took 19 (1)\nafter 18, 1\nqueue 14: 1\nmoved 0c/1\n",
                false,
            ),
            (
                "the keyboard's numbers",
                "took 47 (1)\nafter 22, 1\nqueue 16: 1\nmoved 23/1\n",
                false,
            ),
            (
                "another distance",
                "took 25 (1)\nof 9\nafter 24, 1\nin 9\nqueue 20: 1\nby 9\nmoved 12/1\n",
                false,
            ),
        ] {
            assert_eq!(one(text).stands_in_the_rows_of(&first), same, "{what}");
        }
    }

    #[test]
    fn what_no_rule_finds() {
        // The whole word, each key in other words and with another count of numbers in its line. If this is
        // found one day, the list may say so.
        let text = "took 25\nafter 24 of 250\nqueue behind 251 and 252: 20\nmoved 12\nlost 13 of 250\n\
                    held behind 251 and 252: 18\nby 5\non 4 of 250\nfor what 251 and 252: 11\nto 8\n\
                    with 14 of 250\nat last 251 and 252: 28\n";
        assert_eq!(sure(&word(), text.as_bytes()), None);
        assert!(open(&word(), text.as_bytes()).is_empty());
    }
}
