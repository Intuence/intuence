//! The part of QEMU's screen that a planted copy draws on: D9's two built files (owner item 627).
//!
//! `small-screen` and `page-screen` give the kernel a smaller screen than the loader found, from the same top
//! left corner. QEMU's picture stays as large as before, and outside the part stands what the firmware left
//! there. So only the part is read. How large it is comes from the kernel's own line in the record and never
//! from the plant's name, or a plant that changes nothing would look right.
//!
//! On a screen too small for the pages, the kernel's lines are the screen. The console never scrolls: a bar
//! marks where the next line goes, the oldest row stands below it and the newest above it. [`lines_of`] holds
//! each row against the record, so that a cut row is seen, and not only counted.

use crate::letters::UNKNOWN;
use crate::ppm::Image;
use crate::record::Record;

/// A width and a height in pixels.
pub type Size = (usize, usize);

/// The kernel's line on the screen that it draws on, after its prefix.
pub const CONSOLE: &str = "console: framebuffer ";
/// The kernel's line on the loan of the screen to another program, after its prefix.
const LOAN: &str = "display: lent as ";
/// What stands in that line before the size that the program was told.
const TOLD: &str = "display_info told its holder ";

/// Two numbers at the head of `text`, with `between` between them.
fn numbers(text: &str, between: &str) -> Option<Size> {
    let (width, rest) = text.split_once(between)?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    Some((width.parse().ok()?, rest[..end].parse().ok()?))
}

/// The size of the screen that the kernel draws on, as it says itself.
#[must_use]
pub fn drawn_on(record: &Record) -> Option<Size> {
    record
        .kernel()
        .find_map(|line| numbers(line.strip_prefix(CONSOLE)?, "x"))
}

/// The size of the screen that the kernel lent to another program, as that program was told.
#[must_use]
pub fn lent(record: &Record) -> Option<Size> {
    record.kernel().find_map(|line| {
        let (_, told) = line.strip_prefix(LOAN)?.split_once(TOLD)?;
        numbers(told, " by ")
    })
}

/// The part of QEMU's picture `image` that the kernel draws on, from the top left corner. `None` until the
/// record says how large it is.
#[must_use]
pub fn of(image: &Image, record: &Record) -> Option<Image> {
    let (width, height) = drawn_on(record)?;
    Some(image.crop(0, 0, width, height))
}

/// Holds a screen of the kernel's lines, `columns` wide, against the record. Each row must be the record's,
/// letter for letter, broken where the screen's edge breaks it, in the record's order and with none missing
/// between them. Gives how many rows there are, and how many the record has behind the last of them.
pub fn lines_of(
    rows: &[String],
    record: &Record,
    columns: usize,
) -> std::result::Result<(usize, usize), String> {
    let is_bar = |row: &String| row.chars().count() == columns && row.chars().all(|c| c == UNKNOWN);
    let bars: Vec<usize> = (0..rows.len()).filter(|&i| is_bar(&rows[i])).collect();
    let &[bar] = bars.as_slice() else {
        return Err(format!(
            "{} bars that mark where the next line goes, not one",
            bars.len()
        ));
    };
    // From below the bar, the oldest, round to above it, the newest. Rows never written are the oldest.
    let shown: Vec<&str> = rows[bar + 1..]
        .iter()
        .chain(&rows[..bar])
        .map(String::as_str)
        .skip_while(|row| row.is_empty())
        .collect();
    if shown.is_empty() {
        return Err("no row has any text".to_owned());
    }
    let broken: Vec<String> = record
        .lines
        .iter()
        .flat_map(|line| broken(line, columns))
        .collect();
    let place = broken
        .windows(shown.len())
        .rposition(|window| window.iter().zip(&shown).all(|(row, seen)| row == seen));
    match place {
        Some(at) => Ok((shown.len(), broken.len() - at - shown.len())),
        None => Err(
            match shown.iter().find(|&&row| !broken.iter().any(|b| b == row)) {
                Some(row) => format!("a row reads {row:?}, and the record has none like it"),
                None => "each row is one of the record's, but not in its order".to_owned(),
            },
        ),
    }
}

/// The rows that the console makes of `line` on a screen `columns` wide. It draws a mark that the table of
/// letters doesn't have for anything but ASCII.
fn broken(line: &str, columns: usize) -> Vec<String> {
    let cells: Vec<char> = line
        .chars()
        .map(|c| if c.is_ascii() { c } else { UNKNOWN })
        .collect();
    if cells.is_empty() {
        return vec![String::new()];
    }
    cells
        .chunks(columns.max(1))
        .map(|row| row.iter().collect::<String>().trim_end().to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters::{HEIGHT, Letters, WIDTH};

    const LINES: &str = "\
        intuence-kernel: console: framebuffer 640x360 at 0x80000000, stride 5120, red 0xff0000: 80x22 text cells, scale 1\r\n\
        intuence-kernel: display: lent as 450 pages, read and write; display_info told its holder 640 by 360 pixels, 5120 bytes a line\r\n\
        intuence-kernel: console: framebuffer: 973 lines drawn since the timer started\r\n\
        intuence-kernel: display: process 437 ended; the console has the screen again\r\n\
        intuence-kernel: alpha: RESULT: 85 of 89 checks passed. 1 FAILED and 3 had nothing to test, as expected here.\r\n\
        intuence-kernel: M1 entry complete; halting\r\n";

    fn record() -> Record {
        Record::parse(LINES.as_bytes())
    }

    /// A screen of `count` rows with the record's last rows on it, up to `behind` rows before its end. The
    /// bar stands at row `bar`.
    fn screen(count: usize, texts: usize, behind: usize, bar: usize) -> Vec<String> {
        let all: Vec<String> = record().lines.iter().flat_map(|l| broken(l, 80)).collect();
        let end = all.len() - behind;
        let mut rows = vec![String::new(); count];
        rows[bar] = UNKNOWN.to_string().repeat(80);
        for (i, text) in all[end - texts..end].iter().rev().enumerate() {
            rows[(bar + 2 * count - 1 - i) % count].clone_from(text);
        }
        rows
    }

    #[test]
    fn both_sizes_come_from_the_record_and_from_the_right_lines() {
        assert_eq!(drawn_on(&record()), Some((640, 360)));
        assert_eq!(lent(&record()), Some((640, 360)));
        // The two lines are told apart: each size is read from its own.
        let other = LINES.replace("holder 640 by 360", "holder 1280 by 800");
        let other = Record::parse(other.as_bytes());
        assert_eq!(drawn_on(&other), Some((640, 360)));
        assert_eq!(lent(&other), Some((1280, 800)));
        // The line on how long drawing took names no size, and a program's own line isn't the kernel's.
        let none = Record::parse(
            b"intuence-kernel: console: framebuffer: 973 lines drawn\n\
              intuence-kernel: user mode: write: console: framebuffer 640x360 at 0\n",
        );
        assert_eq!((drawn_on(&none), lent(&none)), (None, None));
    }

    #[test]
    fn only_the_part_is_read_and_not_before_the_record_gives_its_size() {
        let letters = Letters::parse(include_str!("../tests/fixtures/letters.txt")).unwrap();
        let mut image = Image::filled(1280, 800, [0, 0, 0]);
        let text = letters
            .draw(&["the kernel's own"], 80, 1, [255; 3], [0; 3])
            .unwrap();
        for y in 0..HEIGHT {
            for x in 0..80 * WIDTH {
                image.set(x, y, text.pixel(x, y).unwrap());
            }
        }
        // What the firmware left there: a letter right of the part, and one below it.
        for x in 640..648 {
            image.set(x, 3, [255; 3]);
        }
        for x in 0..8 {
            image.set(x, 370, [255; 3]);
        }
        let part = of(&image, &record()).unwrap();
        assert_eq!((part.width, part.height), (640, 360));
        let read = letters.read(&part);
        assert_eq!((read.rows.len(), read.scale), (22, 1));
        assert_eq!(read.text(), "the kernel's own\n");
        assert!(read.unknown.is_empty());
        // The whole picture reads otherwise, so the part is what makes the difference.
        assert!(!letters.read(&image).unknown.is_empty());
        assert!(of(&image, &Record::parse(b"intuence-boot: hello\n")).is_none());
        // Another size in the record gives another part, so the size has no other source.
        let larger = Record::parse(LINES.replace("640x360", "640x400").as_bytes());
        assert_eq!(of(&image, &larger).unwrap().height, 400);
    }

    #[test]
    fn a_screen_of_lines_is_whole_wherever_its_bar_stands() {
        // The text at the top, then the bar, then rows never written; and round the screen's lower edge.
        for bar in [5, 11, 0, 3, 21] {
            assert_eq!(
                lines_of(&screen(22, 5, 0, bar), &record(), 80),
                Ok((5, 0)),
                "{bar}"
            );
        }
        // A full screen, and one that stands two rows before the record's end.
        assert_eq!(lines_of(&screen(6, 5, 0, 2), &record(), 80), Ok((5, 0)));
        assert_eq!(lines_of(&screen(22, 4, 2, 9), &record(), 80), Ok((4, 2)));
    }

    #[test]
    fn a_cut_a_missing_and_a_moved_row_are_seen() {
        let whole = screen(22, 5, 0, 5);
        let refused = |rows: &[String]| {
            let why = format!("these rows are not whole: {rows:?}");
            lines_of(rows, &record(), 80).expect_err(&why)
        };
        // A row cut at the screen's edge: its rest is on no row, as if the console broke no line.
        let mut cut = whole.clone();
        let at = cut
            .iter()
            .position(|r| r.contains("as expected here."))
            .unwrap();
        cut.remove(at);
        cut.push(String::new());
        assert!(
            refused(&cut).contains("not in its order"),
            "{}",
            refused(&cut)
        );
        // A row with its last letter gone, and one with a letter that doesn't read.
        for (from, to) in [("halting", "haltin"), ("halting", "halt\u{fffd}ng")] {
            let bad: Vec<String> = whole.iter().map(|r| r.replace(from, to)).collect();
            assert!(refused(&bad).contains(to), "{}", refused(&bad));
        }
        // Two rows in the other order.
        let mut moved = whole.clone();
        moved.swap(0, 1);
        assert!(refused(&moved).contains("not in its order"));
        // No bar, two of them, and a bar alone.
        let none: Vec<String> = whole.iter().map(|r| r.replace(UNKNOWN, "")).collect();
        assert!(refused(&none).starts_with("0 bars"));
        let mut two = whole.clone();
        two[20] = UNKNOWN.to_string().repeat(80);
        assert!(refused(&two).starts_with("2 bars"));
        assert_eq!(refused(&screen(22, 0, 0, 5)), "no row has any text");
    }
}
