//! The rows a line is shown in on a screen (TASKS item 386).
//!
//! The rule is the HCI Architect session's, accepted with lane A's plan by the Founder session
//! (owner item 440):
//!
//! - A row is at most [`width`] columns: 79, or the screen's width minus 1 where it is narrower
//!   than 80 columns.
//! - A line breaks at the last space that keeps the row within that width, and that space is not
//!   written. A word longer than a row is cut at the row's end, the only break inside a word.
//! - Rows after the first start two spaces in ([`INDENT`]), which shows that they go on from the
//!   row above.
//!
//! Only screens get rows. The record keeps each line whole: the loader writes a line to a serial
//! terminal exactly as before, and the rows to the screens only (the coordinating session's
//! ruling).
//!
//! The units are UCS-2, as `OutputString` takes them (`text.rs` makes one unit of each character),
//! and each counts as one column.
#![forbid(unsafe_code)]

/// U+0020 SPACE, where a line may break.
pub const SPACE: u16 = 0x0020;

/// The spaces a continuation row starts with.
pub const INDENT: usize = 2;

/// The widest row: the 80 columns the project's texts keep to, minus the one that UEFI 2.11
/// §12.4.3 reserves (a character that moves the cursor past the right edge wraps the line by
/// itself, so a row that filled the screen would leave an empty row after it).
pub const MAX_WIDTH: usize = 79;

/// The width rows are made to on a screen `columns` wide: [`MAX_WIDTH`], or `columns - 1` where the
/// screen is narrower than 80 columns. `None` where that leaves no room for a continuation row's
/// indent and one character: the line is then shown unbroken.
pub const fn width(columns: usize) -> Option<usize> {
    let w = if columns > MAX_WIDTH {
        MAX_WIDTH
    } else {
        columns.saturating_sub(1)
    };
    if w > INDENT { Some(w) } else { None }
}

/// One row of a line: whether it starts [`INDENT`] spaces in, and its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row<'a> {
    /// The row goes on from the one above, and starts two spaces in.
    pub indent: bool,
    /// The row's text, without the indent.
    pub text: &'a [u16],
}

/// The rows of `line` at `width` columns. `line` holds no line break. An empty line is one empty
/// row.
pub fn rows(line: &[u16], width: usize) -> Rows<'_> {
    Rows {
        rest: line,
        width,
        first: true,
    }
}

/// The rows of a line, in order: see [`rows`].
#[derive(Debug, Clone)]
pub struct Rows<'a> {
    rest: &'a [u16],
    width: usize,
    first: bool,
}

impl<'a> Iterator for Rows<'a> {
    type Item = Row<'a>;

    fn next(&mut self) -> Option<Row<'a>> {
        if !self.first && self.rest.is_empty() {
            return None;
        }
        let indent = !self.first;
        self.first = false;
        // At least one unit a row, so each row takes some of the line.
        let room = if indent {
            self.width.saturating_sub(INDENT)
        } else {
            self.width
        }
        .max(1);
        let rest = self.rest;
        let Some(window) = rest.get(..=room) else {
            // The rest fits in one row.
            self.rest = &[];
            return Some(Row { indent, text: rest });
        };
        // The last space at most `room` units in: the row is what comes before it.
        let (text, next) = match window.iter().rposition(|&u| u == SPACE) {
            Some(at) if at > 0 => {
                let mut text = rest.get(..at).unwrap_or(&[]);
                while let [head @ .., SPACE] = text {
                    text = head;
                }
                let skip = rest
                    .get(at..)
                    .map_or(0, |after| after.iter().take_while(|&&u| u == SPACE).count());
                (text, rest.get(at + skip..).unwrap_or(&[]))
            }
            // No space to break at: a word longer than a row, cut at the row's end.
            _ => (
                rest.get(..room).unwrap_or(rest),
                rest.get(room..).unwrap_or(&[]),
            ),
        };
        self.rest = next;
        Some(Row { indent, text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// The rows of `line` as they look on the screen: the indent written out.
    fn shown(line: &str, width: usize) -> Vec<String> {
        let line = units(line);
        rows(&line, width)
            .map(|row| {
                let mut s = String::from(if row.indent { "  " } else { "" });
                s.push_str(&String::from_utf16(row.text).expect("UCS-2 of ASCII"));
                s
            })
            .collect()
    }

    /// The HCI Architect session's example (`t386-wrap-and-clear.md`), row for row.
    #[test]
    fn the_hci_architect_s_example_row_for_row() {
        let line = "intuence-boot: this processor is below the x86-64-v3 baseline Intuence \
                    Operating System requires; missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE \
                    XSAVE; the kernel is not started";
        assert_eq!(
            shown(line, MAX_WIDTH),
            [
                "intuence-boot: this processor is below the x86-64-v3 baseline Intuence",
                "  Operating System requires; missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE",
                "  XSAVE; the kernel is not started",
            ]
        );
    }

    /// The closing lines and the hand-back line are 76 to 78 columns: none of them breaks.
    #[test]
    fn the_lines_under_a_reason_do_not_break() {
        for line in crate::ending::CLOSING
            .iter()
            .chain([&crate::ending::HAND_BACK])
        {
            assert_eq!(shown(line, MAX_WIDTH), [*line]);
        }
    }

    #[test]
    fn a_line_of_exactly_the_width_stays_whole_and_one_more_breaks() {
        let w = "a".repeat(MAX_WIDTH);
        assert_eq!(shown(&w, MAX_WIDTH), std::slice::from_ref(&w));
        let line = format!("{} b", "a".repeat(MAX_WIDTH - 1));
        assert_eq!(
            shown(&line, MAX_WIDTH),
            ["a".repeat(MAX_WIDTH - 1), "  b".into()]
        );
    }

    #[test]
    fn a_word_longer_than_a_row_is_cut_at_the_row_s_end() {
        let rows = shown(&"x".repeat(200), MAX_WIDTH);
        let widths: Vec<usize> = rows.iter().map(String::len).collect();
        assert_eq!(widths, [79, 79, 46]);
        assert!(rows.iter().skip(1).all(|r| r.starts_with("  x")));
    }

    #[test]
    fn every_row_fits_none_ends_with_a_space_and_nothing_is_lost() {
        let line = "intuence-boot: one two  three    four five six seven eight nine ten eleven \
                    twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty";
        for width in [10, 40, 79, 100] {
            let rows = shown(line, width);
            for row in &rows {
                assert!(row.len() <= width, "{width}: {row:?}");
                assert!(!row.ends_with(' '), "{width}: {row:?}");
            }
            assert!(rows.iter().skip(1).all(|r| r.starts_with("  ")));
            // Only spaces are dropped (at the breaks, and the indents added): the rest is all
            // there, in order, a word cut at a row's end included.
            let kept: String = rows.concat().chars().filter(|&c| c != ' ').collect();
            let all: String = line.chars().filter(|&c| c != ' ').collect();
            assert_eq!(kept, all, "{width}");
        }
    }

    #[test]
    fn an_empty_line_is_one_empty_row() {
        assert_eq!(shown("", MAX_WIDTH), [String::new()]);
    }

    #[test]
    fn the_width_of_a_screen() {
        assert_eq!(width(80), Some(79));
        assert_eq!(width(100), Some(79));
        assert_eq!(width(240), Some(79));
        assert_eq!(width(79), Some(78));
        assert_eq!(width(40), Some(39));
        assert_eq!(width(4), Some(3));
        assert_eq!(width(3), None);
        assert_eq!(width(0), None);
    }
}
