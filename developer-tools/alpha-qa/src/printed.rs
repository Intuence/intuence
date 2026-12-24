//! What a start printed in its terminal, byte by byte (H4; TASKS items 390 and 425).
//!
//! The start files print printable ASCII and line ends, and nothing else: another byte can move
//! the terminal's cursor, change its colours or hide a row, and a program in the machine could try
//! to send one through the record. So every start of every group is read here as the bytes that
//! its terminal took, before anything else reads it as text.
//!
//! The results name the start, the byte's place and its number, and never the byte itself: they
//! are read in a terminal too.

use crate::report::Outcome;

/// What a Mac's own terminal prints where a test ends the input with Control and D: the key's two
/// letters, and a backspace over each. The start file prints none of it.
const END_OF_INPUT: &[u8] = b"^D\x08\x08";
const BACKSPACE: u8 = 0x08;

/// The bytes that no start may print: the first one's place, counted from 1, its number, and how
/// many there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Refused {
    place: usize,
    number: u8,
    all: usize,
}

/// What `bytes` has besides printable ASCII and line ends. A CR is a part of a line's end where it
/// stands right before it. `input_ended` says that a test ended this start's input: then the first
/// two backspaces of [`END_OF_INPUT`] are the terminal's own.
fn refused(bytes: &[u8], input_ended: bool) -> Option<Refused> {
    let own = bytes
        .windows(END_OF_INPUT.len())
        .position(|part| part == END_OF_INPUT)
        .filter(|_| input_ended);
    let mut found: Option<Refused> = None;
    for (at, &byte) in bytes.iter().enumerate() {
        let fine = match byte {
            b'\n' | b' '..=b'~' => true,
            b'\r' => bytes.get(at + 1) == Some(&b'\n'),
            BACKSPACE => own.is_some_and(|from| at == from + 2 || at == from + 3),
            _ => false,
        };
        if !fine {
            let first = found.get_or_insert(Refused {
                place: at + 1,
                number: byte,
                all: 0,
            });
            first.all += 1;
        }
    }
    found
}

/// `bytes`, a start's whole terminal, as the text that every other test reads, with "\n" at each
/// line's end. A byte that is no letter in UTF-8 becomes U+FFFD, so that it takes nothing else of
/// the text away.
#[must_use]
pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// The terminals of every start of a run, for the one row at its end.
#[derive(Debug, Default)]
pub struct Terminals {
    /// Each start's name, how many bytes it printed, and what is wrong with them.
    starts: Vec<(String, usize, Option<String>)>,
}

impl Terminals {
    /// Reads `bytes`, what the start `label` printed.
    ///
    /// No start may print nothing. The start file prints its name, or why it refuses, before it
    /// looks for QEMU. A test ends a start at a page of the machine's, at the start file's own
    /// question or at the start's limit, which is 30 s at the least, and all of them come later.
    /// So an empty terminal is a fault of the start file's, or was not read.
    pub fn add(&mut self, label: &str, bytes: &[u8], input_ended: bool) {
        let wrong = if bytes.is_empty() {
            Some("its terminal is empty, or could not be read".to_owned())
        } else {
            refused(bytes, input_ended).map(|refused| {
                format!(
                    "other bytes: {}, the first at place {} of {}, with the number {}",
                    refused.all,
                    refused.place,
                    bytes.len(),
                    refused.number
                )
            })
        };
        self.starts.push((label.to_owned(), bytes.len(), wrong));
    }

    /// The row H4: FAILED if one start printed another byte, or nothing. `None` in a run that made
    /// no start.
    #[must_use]
    pub fn row(&self) -> Option<(Outcome, String)> {
        if self.starts.is_empty() {
            return None;
        }
        let wrong: Vec<String> = self
            .starts
            .iter()
            .filter_map(|(label, _, wrong)| Some(format!("{label}: {}", wrong.as_ref()?)))
            .collect();
        if wrong.is_empty() {
            let bytes: usize = self.starts.iter().map(|(_, bytes, _)| bytes).sum();
            return Some((
                Outcome::Passed,
                format!(
                    "the terminals of {} starts, {bytes} bytes: printable ASCII and line ends alone",
                    self.starts.len()
                ),
            ));
        }
        Some((
            Outcome::Failed,
            format!(
                "{} of {}: {}",
                wrong.len(),
                self.starts.len(),
                wrong.join(" | ")
            ),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The end of a terminal that a real start of Alpha 1's planted file `never-ending` left on
    /// 2026-12-23, told to stop with Control and C.
    const KEPT: &str = "\
QEMU: 11.2.0. Intuence Operating System was tested with 11.2.0.
Processor: QEMU's software processor, which is much slower than your computer's own.
It is running without a window, and ends when it has finished or has stopped. To leave before, press Ctrl+C.

Stopped.
It had not finished. Its record, intuence-log.txt, says how far it came.
";

    /// `KEPT` with `bytes` put in at the beginning of its last row, and the place there, from 1.
    fn planted(bytes: &[u8]) -> (Vec<u8>, usize) {
        let at = KEPT.find("It had not").unwrap();
        let mut all = KEPT.as_bytes().to_vec();
        all.splice(at..at, bytes.iter().copied());
        (all, at + 1)
    }

    #[test]
    fn a_kept_terminal_has_printable_ascii_and_line_ends_alone() {
        assert_eq!(refused(KEPT.as_bytes(), false), None);
        // A start in a terminal of its own ends its rows with "\r\n".
        let own = KEPT.replace('\n', "\r\n");
        assert_eq!(refused(own.as_bytes(), false), None);
        // What a terminal prints for Control and C is two printable letters.
        assert_eq!(refused(planted(b"^C\r\n").0.as_slice(), false), None);
    }

    #[test]
    fn one_other_byte_is_found_at_its_place() {
        // An ESC, a tab, a NUL, a backspace, a DEL, a CR inside a row, and a byte of no letter.
        for number in [0x1b, b'\t', 0, BACKSPACE, 0x7f, b'\r', 0xff] {
            let (bytes, place) = planted(&[number]);
            let all = 1;
            assert_eq!(
                refused(&bytes, false),
                Some(Refused { place, number, all }),
                "{number}"
            );
        }
        // A letter outside ASCII is no printable ASCII: each of its bytes counts.
        let (bytes, place) = planted("\u{e9}".as_bytes());
        let (number, all) = (0xc3, 2);
        assert_eq!(refused(&bytes, false), Some(Refused { place, number, all }));
        // Of two CRs before a line's end, the first is no part of it.
        let (bytes, place) = planted(b"\r\r\n");
        let (number, all) = (b'\r', 1);
        assert_eq!(refused(&bytes, false), Some(Refused { place, number, all }));
    }

    #[test]
    fn the_two_backspaces_of_an_ended_input_are_the_terminals_own() {
        let (bytes, place) = planted(b"^D\x08\x08\r\n");
        assert_eq!(refused(&bytes, true), None);
        // Not where no test ended the input.
        let number = BACKSPACE;
        let first = Refused {
            place: place + 2,
            number,
            all: 2,
        };
        assert_eq!(refused(&bytes, false), Some(first));
        // Not a third one, not a second time, and not without the key's two letters.
        for (more, before, all) in [
            (&b"^D\x08\x08\x08"[..], 4, 1),
            (b"^D\x08\x08^D\x08\x08", 6, 2),
            (b"\x08\x08", 0, 2),
        ] {
            let (bytes, place) = planted(more);
            let place = place + before;
            assert_eq!(refused(&bytes, true), Some(Refused { place, number, all }));
        }
    }

    #[test]
    fn a_byte_of_no_letter_takes_no_other_text_away() {
        let (bytes, _) = planted(b"\xff\r\n");
        let read = text(&bytes);
        assert!(read.contains("Stopped.\n\u{fffd}\nIt had not finished."));
        assert!(read.starts_with("QEMU: 11.2.0."));
        assert_eq!(text(KEPT.replace('\n', "\r\n").as_bytes()), KEPT);
    }

    #[test]
    fn the_row_names_each_start_that_printed_something_else() {
        let mut terminals = Terminals::default();
        assert_eq!(terminals.row(), None);
        terminals.add("one", KEPT.as_bytes(), false);
        terminals.add("two", KEPT.as_bytes(), false);
        let words = format!(
            "the terminals of 2 starts, {} bytes: printable ASCII and line ends alone",
            2 * KEPT.len()
        );
        assert_eq!(terminals.row(), Some((Outcome::Passed, words)));
        let (bytes, place) = planted(b"\x1b");
        terminals.add("three", &bytes, false);
        terminals.add("four", b"", false);
        let (outcome, words) = terminals.row().unwrap();
        assert_eq!(outcome, Outcome::Failed);
        assert_eq!(
            words,
            format!(
                "2 of 4: three: other bytes: 1, the first at place {place} of {}, with the number 27 | four: its terminal is empty, or could not be read",
                bytes.len()
            )
        );
        // The results are read in a terminal too, so they never have the byte itself.
        assert!(!words.contains('\u{1b}'));
    }
}
