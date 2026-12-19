//! The loader's lines, written to each console device apart (TASKS item 386).
//!
//! The firmware's console output passes each string to every device that makes it up (UEFI 2.11
//! §12.4), the serial terminal that is the record among them. [`Split`] writes to each device apart
//! instead:
//!
//! - a record device ([`Kind::Record`]) gets every write as it comes, in the very chunks
//!   [`text::encode_str`] makes for the console today;
//! - a screen ([`Kind::Screen`]) gets each line in the rows [`wrap::rows`] makes, once the line is
//!   whole.
//!
//! Only screens are cleared, and only screens get the empty row before the closing lines
//! ([`Split::screens_empty_row`]). So nothing reaches the record that did not reach it before (the
//! coordinating session's ruling: breaks for the screen only, the record whole).
//!
//! The devices are [`Device`]s: the firmware's text-output protocol in the loader (`console.rs`), a
//! fake in the host tests. Nothing here allocates.
#![forbid(unsafe_code)]

use core::fmt;

use crate::devpath::{Kind, MAX_INSTANCES};
use crate::text;
use crate::wrap::{self, INDENT, SPACE};

/// One console device, as the loader writes to it.
pub trait Device {
    /// Passes one NUL-terminated chunk of UCS-2 units on, as `OutputString` takes it (§12.4.3).
    fn output(&mut self, chunk: &[u16]) -> fmt::Result;
    /// Clears the device's display (`ClearScreen`, §12.4.8). Called on screens only.
    fn clear(&mut self) -> fmt::Result;
}

/// The units of one line that a screen's rows are made from. A longer line goes to the screens as
/// it comes, unbroken, as it would through the console today.
pub const LINE_UNITS: usize = 512;

/// The units of one row's chunk: the indent, a row of at most [`wrap::MAX_WIDTH`] units, CR, LF and
/// the NUL.
const ROW_UNITS: usize = INDENT + wrap::MAX_WIDTH + 3;

/// U+000D CARRIAGE RETURN.
const CR: u16 = 0x000D;
/// U+000A LINE FEED: where a line ends.
const LF: u16 = 0x000A;
/// An empty row: CR, LF and the NUL.
const EMPTY_ROW: [u16; 3] = [CR, LF, 0];

/// One device and what it is.
#[derive(Debug)]
struct Slot<D> {
    kind: Kind,
    /// A screen's row width ([`wrap::width`]); `None` on a record device, and on a screen too
    /// narrow to break lines for, which then gets each line unbroken.
    width: Option<usize>,
    device: D,
}

/// The console's devices, each written apart: see the module's documentation.
#[derive(Debug)]
pub struct Split<D: Device> {
    slots: [Option<Slot<D>>; MAX_INSTANCES],
    /// The part of the current line the screens have not had yet.
    line: [u16; LINE_UNITS],
    len: usize,
    /// The current line outgrew [`LINE_UNITS`]: the rest of it goes to the screens unbroken.
    spilling: bool,
}

impl<D: Device> Default for Split<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D: Device> Split<D> {
    /// No devices yet.
    pub const fn new() -> Self {
        Self {
            slots: [const { None }; MAX_INSTANCES],
            line: [0; LINE_UNITS],
            len: 0,
            spilling: false,
        }
    }

    /// Adds a device: a record device, or a screen `columns` wide (from `QueryMode` on its current
    /// mode, §12.4.5). `Err` gives the device back when all [`MAX_INSTANCES`] places are taken.
    pub fn add(&mut self, kind: Kind, columns: usize, device: D) -> Result<(), D> {
        let width = match kind {
            Kind::Record => None,
            Kind::Screen => wrap::width(columns),
        };
        match self.slots.iter_mut().find(|slot| slot.is_none()) {
            Some(slot) => {
                *slot = Some(Slot {
                    kind,
                    width,
                    device,
                });
                Ok(())
            }
            None => Err(device),
        }
    }

    /// How many devices of `kind` there are.
    pub fn count(&self, kind: Kind) -> usize {
        self.slots
            .iter()
            .flatten()
            .filter(|slot| slot.kind == kind)
            .count()
    }

    /// The devices, in the order they were added.
    pub fn devices(&self) -> impl Iterator<Item = &D> {
        self.slots.iter().flatten().map(|slot| &slot.device)
    }

    /// Clears every screen, and never a record device. `Err` if a screen failed; the others are
    /// still cleared.
    pub fn clear_screens(&mut self) -> fmt::Result {
        let mut result = Ok(());
        for slot in self.slots.iter_mut().flatten() {
            if slot.kind == Kind::Screen && slot.device.clear().is_err() {
                result = Err(fmt::Error);
            }
        }
        result
    }

    /// Writes UCS-2 `units`, such as the firmware's vendor string: to each record device as the
    /// console gets them today ([`text::encode_units`]), and into the line for the screens. `Err`
    /// if a device failed; the others are still written.
    pub fn write_units(&mut self, units: &[u16]) -> fmt::Result {
        let mut result = Ok(());
        for slot in self.slots.iter_mut().flatten() {
            if slot.kind == Kind::Record
                && text::encode_units(units, |chunk| slot.device.output(chunk)).is_err()
            {
                result = Err(fmt::Error);
            }
        }
        for &unit in units {
            let unit = if unit == 0 { text::REPLACEMENT } else { unit };
            if self.screen_unit(unit).is_err() {
                result = Err(fmt::Error);
            }
        }
        result
    }

    /// One empty row on each screen, and nothing on a record device: the space the HCI Architect
    /// session put before the closing lines, on the screen only. Written only between lines: with
    /// part of a line still gathered, nothing is written.
    pub fn screens_empty_row(&mut self) -> fmt::Result {
        if self.len != 0 || self.spilling {
            return Ok(());
        }
        let mut result = Ok(());
        for slot in self.slots.iter_mut().flatten() {
            if slot.kind == Kind::Screen && slot.device.output(&EMPTY_ROW).is_err() {
                result = Err(fmt::Error);
            }
        }
        result
    }

    /// Gives the screens the part of a line they have not had, with no line end after it: before
    /// `ExitBootServices`, after which no device is written again.
    pub fn flush(&mut self) -> fmt::Result {
        if self.len == 0 && !self.spilling {
            return Ok(());
        }
        self.end_line(false)
    }

    /// One unit for the screens: into the line, or the line's end.
    fn screen_unit(&mut self, unit: u16) -> fmt::Result {
        if unit == LF {
            return self.end_line(true);
        }
        let mut result = Ok(());
        if self.len == LINE_UNITS {
            // The line outgrew the buffer: what is gathered goes out unbroken, and so does the rest.
            self.spilling = true;
            result = self.write_screens(false);
            self.len = 0;
        }
        if let Some(place) = self.line.get_mut(self.len) {
            *place = unit;
            self.len += 1;
        }
        result
    }

    /// The line's end, or with `newline` false what is gathered of it: to each screen, then the line
    /// starts again.
    fn end_line(&mut self, newline: bool) -> fmt::Result {
        let result = self.write_screens(newline);
        self.len = 0;
        self.spilling = false;
        result
    }

    /// The gathered units to each screen: in rows, or unbroken where the line outgrew the buffer or
    /// the screen is too narrow; with a line end after them if `newline`.
    fn write_screens(&mut self, newline: bool) -> fmt::Result {
        let line = self.line.get(..self.len).unwrap_or(&[]);
        let mut result = Ok(());
        for slot in self.slots.iter_mut().flatten() {
            if slot.kind != Kind::Screen {
                continue;
            }
            let written = match (slot.width, self.spilling) {
                (Some(width), false) => in_rows(&mut slot.device, line, width, newline),
                _ => unbroken(&mut slot.device, line, newline),
            };
            if written.is_err() {
                result = Err(fmt::Error);
            }
        }
        result
    }
}

impl<D: Device> fmt::Write for Split<D> {
    /// `s` to each record device as the console gets it today ([`text::encode_str`]), and into the
    /// line for the screens. `Err` if a device failed; the others are still written.
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut result = Ok(());
        for slot in self.slots.iter_mut().flatten() {
            if slot.kind == Kind::Record
                && text::encode_str(s, |chunk| slot.device.output(chunk)).is_err()
            {
                result = Err(fmt::Error);
            }
        }
        for c in s.chars() {
            let unit = if c == '\n' { LF } else { text::unit(c) };
            if self.screen_unit(unit).is_err() {
                result = Err(fmt::Error);
            }
        }
        result
    }
}

/// `line` in rows of at most `width` units, one `OutputString` call a row; a line end after each
/// row but the last, and after the last too if `newline`. Stops at the first failed call.
fn in_rows(device: &mut impl Device, line: &[u16], width: usize, newline: bool) -> fmt::Result {
    if line.is_empty() && !newline {
        return Ok(());
    }
    let mut rows = wrap::rows(line, width).peekable();
    while let Some(row) = rows.next() {
        let end = newline || rows.peek().is_some();
        let mut chunk = [0u16; ROW_UNITS];
        let mut n = 0;
        let indent: &[u16] = if row.indent { &[SPACE; INDENT] } else { &[] };
        let crlf: &[u16] = if end { &[CR, LF] } else { &[] };
        for &unit in indent.iter().chain(row.text).chain(crlf) {
            // A row is never longer than its width (`wrap::rows`), so it always fits; a unit that
            // did not would be left out rather than overrun the chunk.
            if let Some(place) = chunk.get_mut(n) {
                *place = unit;
                n += 1;
            }
        }
        if n == 0 {
            continue;
        }
        // `chunk` was zeroed, so the unit after the row is its NUL.
        device.output(chunk.get(..=n).ok_or(fmt::Error)?)?;
    }
    Ok(())
}

/// `line` unbroken, in `OutputString`'s chunks ([`text::encode_units`]), with a line end after it
/// if `newline`. Stops at the first failed call.
fn unbroken(device: &mut impl Device, line: &[u16], newline: bool) -> fmt::Result {
    text::encode_units(line, |chunk| device.output(chunk))?;
    if newline {
        device.output(&EMPTY_ROW)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::fmt::Write;

    /// A device that records every call, its chunks without their NULs.
    #[derive(Default)]
    struct Fake {
        calls: Vec<String>,
        fail: bool,
    }

    impl Device for Fake {
        fn output(&mut self, chunk: &[u16]) -> fmt::Result {
            assert_eq!(chunk.last(), Some(&0), "every chunk ends in its NUL");
            let text = chunk.get(..chunk.len() - 1).unwrap_or(&[]);
            self.calls
                .push(format!("out {}", String::from_utf16(text).expect("UCS-2")));
            if self.fail { Err(fmt::Error) } else { Ok(()) }
        }
        fn clear(&mut self) -> fmt::Result {
            self.calls.push("clear".into());
            if self.fail { Err(fmt::Error) } else { Ok(()) }
        }
    }

    /// The chunks the console gets today for the same writes: what a record device must get.
    fn today(writes: &[&str]) -> Vec<String> {
        let mut calls = Vec::new();
        for s in writes {
            text::encode_str::<()>(s, |chunk| {
                let text = &chunk[..chunk.len() - 1];
                calls.push(format!("out {}", String::from_utf16(text).unwrap()));
                Ok(())
            })
            .unwrap();
        }
        calls
    }

    /// A split of one screen `columns` wide and one record device, in that order (the order QEMU's
    /// `ConOut` variable names them in is not assumed: the tests run both).
    fn split(columns: usize, screen_first: bool) -> Split<Fake> {
        let mut s = Split::new();
        let order = if screen_first {
            [Kind::Screen, Kind::Record]
        } else {
            [Kind::Record, Kind::Screen]
        };
        for kind in order {
            assert!(s.add(kind, columns, Fake::default()).is_ok());
        }
        s
    }

    fn calls(s: &Split<Fake>, kind: Kind) -> Vec<String> {
        s.slots
            .iter()
            .flatten()
            .filter(|slot| slot.kind == kind)
            .flat_map(|slot| slot.device.calls.clone())
            .collect()
    }

    const REASON: &str = "intuence-boot: this processor is below the x86-64-v3 baseline Intuence \
                          Operating System requires; missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE \
                          XSAVE; the kernel is not started";

    /// The writes a refusal below the baseline makes, as `fmt` splits `writeln!` into pieces.
    fn refusal_writes() -> Vec<&'static str> {
        vec![
            "intuence-boot: Intuence Operating System loader",
            "\n",
            REASON,
            "\n",
            crate::ending::CLOSING[0],
            "\n",
            crate::ending::CLOSING[1],
            "\n",
        ]
    }

    /// Check of TASKS item 386: the record device gets, call for call, what the console gets today.
    #[test]
    fn the_record_gets_what_the_console_gets_today() {
        for screen_first in [false, true] {
            let mut s = split(80, screen_first);
            s.clear_screens().unwrap();
            let writes = refusal_writes();
            for (i, w) in writes.iter().enumerate() {
                if i == 4 {
                    s.screens_empty_row().unwrap();
                }
                s.write_str(w).unwrap();
            }
            assert_eq!(calls(&s, Kind::Record), today(&writes));
        }
    }

    /// Check of TASKS item 386: the screen is cleared, gets the reason in the HCI Architect
    /// session's rows, and the empty row before the closing lines.
    #[test]
    fn the_screen_gets_rows_a_clear_and_the_empty_row() {
        let mut s = split(80, false);
        s.clear_screens().unwrap();
        let writes = refusal_writes();
        for (i, w) in writes.iter().enumerate() {
            if i == 4 {
                s.screens_empty_row().unwrap();
            }
            s.write_str(w).unwrap();
        }
        assert_eq!(
            calls(&s, Kind::Screen),
            [
                "clear".to_string(),
                "out intuence-boot: Intuence Operating System loader\r\n".into(),
                "out intuence-boot: this processor is below the x86-64-v3 baseline Intuence\r\n"
                    .into(),
                "out   Operating System requires; missing: AVX AVX2 FMA F16C BMI1 BMI2 LZCNT MOVBE\r\n"
                    .into(),
                "out   XSAVE; the kernel is not started\r\n".into(),
                "out \r\n".into(),
                format!("out {}\r\n", crate::ending::CLOSING[0]),
                format!("out {}\r\n", crate::ending::CLOSING[1]),
            ]
        );
    }

    #[test]
    fn only_screens_are_cleared() {
        let mut s = split(80, true);
        s.clear_screens().unwrap();
        assert_eq!(calls(&s, Kind::Record), Vec::<String>::new());
        assert_eq!(calls(&s, Kind::Screen), ["clear"]);
    }

    /// With no screen, the record device gets today's calls and nothing else: no clear, no empty row.
    #[test]
    fn with_no_screen_every_call_is_today_s() {
        let mut s: Split<Fake> = Split::new();
        assert!(s.add(Kind::Record, 80, Fake::default()).is_ok());
        s.clear_screens().unwrap();
        let writes = refusal_writes();
        for (i, w) in writes.iter().enumerate() {
            if i == 4 {
                s.screens_empty_row().unwrap();
            }
            s.write_str(w).unwrap();
        }
        assert_eq!(calls(&s, Kind::Record), today(&writes));
    }

    /// A line is gathered until it ends, however `fmt` splits it.
    #[test]
    fn a_line_in_pieces_is_one_line_on_the_screen() {
        let mut s = split(80, false);
        write!(s, "intuence-boot: {} of four", 3).unwrap();
        assert_eq!(calls(&s, Kind::Screen), Vec::<String>::new());
        writeln!(s).unwrap();
        assert_eq!(
            calls(&s, Kind::Screen),
            ["out intuence-boot: 3 of four\r\n"]
        );
    }

    #[test]
    fn the_empty_row_waits_for_a_line_s_end() {
        let mut s = split(80, false);
        s.write_str("half a line").unwrap();
        s.screens_empty_row().unwrap();
        assert_eq!(calls(&s, Kind::Screen), Vec::<String>::new());
    }

    #[test]
    fn a_line_longer_than_the_buffer_goes_out_unbroken() {
        let mut s = split(80, false);
        let long = "y".repeat(LINE_UNITS + 10);
        writeln!(s, "{long}").unwrap();
        let shown: String = calls(&s, Kind::Screen)
            .iter()
            .map(|c| c.strip_prefix("out ").unwrap().to_string())
            .collect();
        assert_eq!(shown, format!("{long}\r\n"));
        // The next line is broken in rows again.
        writeln!(s, "{REASON}").unwrap();
        assert!(
            calls(&s, Kind::Screen)
                .iter()
                .any(|c| c.starts_with("out   Operating System"))
        );
    }

    #[test]
    fn a_screen_too_narrow_gets_lines_unbroken() {
        let mut s = split(3, false);
        writeln!(s, "{REASON}").unwrap();
        let shown: String = calls(&s, Kind::Screen)
            .iter()
            .map(|c| c.strip_prefix("out ").unwrap().to_string())
            .collect();
        assert_eq!(shown, format!("{REASON}\r\n"));
    }

    #[test]
    fn units_from_the_firmware_go_to_both() {
        let mut s = split(80, false);
        let vendor: Vec<u16> = "EDK II".encode_utf16().collect();
        s.write_units(&vendor).unwrap();
        writeln!(s).unwrap();
        assert_eq!(calls(&s, Kind::Record), ["out EDK II", "out \r\n"]);
        assert_eq!(calls(&s, Kind::Screen), ["out EDK II\r\n"]);
    }

    #[test]
    fn flush_gives_the_screens_a_partial_line_without_an_end() {
        let mut s = split(80, false);
        s.write_str("no end yet").unwrap();
        s.flush().unwrap();
        assert_eq!(calls(&s, Kind::Screen), ["out no end yet"]);
        s.flush().unwrap();
        assert_eq!(calls(&s, Kind::Screen), ["out no end yet"]);
    }

    /// A device that fails makes the write fail, and the other device is still written.
    #[test]
    fn a_failing_device_fails_the_write_and_the_other_is_still_written() {
        let mut s: Split<Fake> = Split::new();
        assert!(
            s.add(
                Kind::Screen,
                80,
                Fake {
                    fail: true,
                    ..Fake::default()
                }
            )
            .is_ok()
        );
        assert!(s.add(Kind::Record, 80, Fake::default()).is_ok());
        assert!(writeln!(s, "a line").is_err());
        assert!(writeln!(s, "next").is_err());
        assert_eq!(calls(&s, Kind::Record), today(&["a line\n", "next\n"]));
    }

    /// The reverse (review (d) of TASKS item 384, Part 3): a record device that fails makes the write
    /// fail, and the screen is still written, line after line.
    #[test]
    fn a_failing_record_fails_the_write_and_the_screens_are_still_written() {
        let mut s: Split<Fake> = Split::new();
        assert!(
            s.add(
                Kind::Record,
                80,
                Fake {
                    fail: true,
                    ..Fake::default()
                }
            )
            .is_ok()
        );
        assert!(s.add(Kind::Screen, 80, Fake::default()).is_ok());
        assert!(writeln!(s, "a line").is_err());
        assert!(writeln!(s, "next").is_err());
        assert_eq!(calls(&s, Kind::Screen), ["out a line\r\n", "out next\r\n"]);
        assert_eq!(calls(&s, Kind::Record), today(&["a line\n", "next\n"]));
    }

    #[test]
    fn at_most_max_instances_devices() {
        let mut s: Split<Fake> = Split::new();
        for _ in 0..MAX_INSTANCES {
            assert!(s.add(Kind::Screen, 80, Fake::default()).is_ok());
        }
        assert!(s.add(Kind::Record, 80, Fake::default()).is_err());
        assert_eq!(s.count(Kind::Screen), MAX_INSTANCES);
        assert_eq!(s.count(Kind::Record), 0);
    }
}
