//! Which lines the package's kernel still writes once its checks have ended (ADR-0021 Amendment 2, P5; TASKS item 444).
//!
//! Behind the record's last line stand the lines about the program that a person types into, and the report of a stop,
//! and nothing else of the kernel's. The start files and QA's tool read them, and somebody has typed by then. So no
//! other part of the kernel says anything there, whatever it is: a line that nobody has thought of stays out as well.
//!
//! **It is a net, and no rule rests on it.** What may never stand in the record stays forbidden without it (P5, P6).
//!
//! Each writer of the console has a [`Line`] and asks it for each piece, in the section in which that piece would be
//! handed over, since another processor can write the last line in between. A report of a stop asks nobody. Pure, and
//! tested on the host.
#![forbid(unsafe_code)]

use crate::alpha_page::TYPING_PROGRAM;

/// What one writer of the console knows of the line that it is in. A long line leaves it in pieces, and the first one
/// says whose line it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// The last piece did not end its line.
    begun: bool,
    /// That line is about the program.
    ours: bool,
}

impl Line {
    /// Of a writer that has written nothing yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            begun: false,
            ours: false,
        }
    }

    /// Whether `piece`, the writer's next bytes, goes out. It holds one line at the most. `ended` says that the
    /// record's last line has been handed over.
    ///
    /// A line of another part of the kernel that was begun before stops there: the last line's section ended it, so
    /// that nothing of it stands behind the last line.
    #[must_use]
    pub fn goes_out(&self, piece: &[u8], ended: bool) -> bool {
        !ended || self.is_ours(piece)
    }

    /// `piece` is done with, whether it went out or not. Not called for one that found no room and is tried again.
    pub fn is_past(&mut self, piece: &[u8]) {
        if let Some(&last) = piece.last() {
            self.ours = self.is_ours(piece);
            self.begun = last != b'\n';
        }
    }

    fn is_ours(&self, piece: &[u8]) -> bool {
        if self.begun {
            self.ours
        } else {
            piece.starts_with(TYPING_PROGRAM.as_bytes())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::format;
    use std::vec::Vec;

    use super::*;

    /// The line that comes in every start, as a program that has the screen ends.
    const SCREEN: &str =
        "intuence-kernel: display: process 416 ended; the console has the screen again\n";

    /// Which of `pieces`, each with whether the record's last line has gone, a writer hands over.
    fn handed_over(pieces: &[(&str, bool)]) -> Vec<bool> {
        let mut line = Line::default();
        pieces
            .iter()
            .map(|(piece, ended)| {
                let goes = line.goes_out(piece.as_bytes(), *ended);
                line.is_past(piece.as_bytes());
                goes
            })
            .collect()
    }

    #[test]
    fn before_the_last_line_every_line_goes_out() {
        let pieces = [SCREEN, "\n", "a long li", "ne\n"].map(|piece| (piece, false));
        assert_eq!(handed_over(&pieces), [true; 4]);
    }

    #[test]
    fn after_it_only_the_lines_about_the_program_go_out() {
        let ours = format!("{TYPING_PROGRAM}started\n");
        // One that has the words further back is no such line, and neither is one that has not all of them.
        let further_back = format!("process 416: {TYPING_PROGRAM}started\n");
        let cut = format!("{}\n", &TYPING_PROGRAM[..TYPING_PROGRAM.len() - 1]);
        let pieces = [SCREEN, &ours, "\n", &further_back, &ours, &cut].map(|line| (line, true));
        assert_eq!(
            handed_over(&pieces),
            [false, true, false, false, true, false]
        );
    }

    /// Another processor can write the last line while this one is in the middle of a line. Its own section ends that
    /// line, so the rest would stand behind it as a line that nobody knows.
    #[test]
    fn a_line_that_was_begun_before_has_no_rest_behind_the_last_line() {
        let pieces = [
            ("a long li", false),
            ("ne that goes o", true),
            ("n\n", true),
            (SCREEN, true),
        ];
        assert_eq!(handed_over(&pieces), [true, false, false, false]);
    }

    /// The first piece says whose line it is: the second one of a line about the program doesn't begin with its words,
    /// and the second one of another line can.
    #[test]
    fn the_first_piece_of_a_long_line_decides_for_all_of_it() {
        let words = "x".repeat(200);
        let ours = [TYPING_PROGRAM, &words, "\n"].map(|piece| (piece, true));
        assert_eq!(handed_over(&ours), [true; 3]);
        let first = "y".repeat(160);
        let second = format!("{TYPING_PROGRAM}started\n");
        let other = [first.as_str(), &second].map(|piece| (piece, true));
        assert_eq!(handed_over(&other), [false; 2]);
    }

    /// A piece that finds no room is asked for again, and the last line can go meanwhile.
    #[test]
    fn a_piece_that_is_tried_again_is_judged_anew() {
        let line = Line::default();
        assert!(line.goes_out(SCREEN.as_bytes(), false));
        assert!(!line.goes_out(SCREEN.as_bytes(), true));
    }
}
