//! The UEFI console as a `core::fmt::Write` sink (UEFI 2.11 §12.4): through the firmware's console
//! output ([`ConOut`]), or to each device of it apart ([`Consoles`], TASKS item 386).

use core::fmt;

use crate::devpath::Kind;
use crate::split::{Device, Split};
use crate::text;
use crate::uefi::{ClearScreen, SimpleTextOutputProtocol, Status, TextString};

/// One `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL` instance: the firmware's console output, or one device of
/// it.
///
/// Usable only while boot services are active. The loader must stop using every instance,
/// including the panic handler's, before it calls `ExitBootServices` (M1 step 2).
#[derive(Debug)]
pub struct Instance {
    protocol: *mut SimpleTextOutputProtocol,
    output_string: TextString,
    clear_screen: Option<ClearScreen>,
    last_error: Option<Status>,
}

impl Instance {
    /// Wraps a text-output protocol instance. Returns `None` if `protocol` is null or misaligned,
    /// or if its `OutputString` member is null.
    ///
    /// # Safety
    ///
    /// `protocol` must be null or point to a live `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL` instance, from a
    /// validated system table or from `HandleProtocol` on a console device's handle, and the
    /// returned value must only be used on the boot processor while boot services are active, and
    /// while the instance stays live. `HandleProtocol` gives no hold on its interface (UEFI 2.11
    /// §7.3.7, §7.3.9): one from it is used only during the loader's own run, before any wait, which
    /// relies on its device not being removed then (review (d) of TASKS item 384, I-1, a stated
    /// limit); after a wait the loader writes through the system table's instance alone
    /// ([`Consoles::unsplit`]).
    pub unsafe fn new(protocol: *mut SimpleTextOutputProtocol) -> Option<Self> {
        if protocol.is_null() || !protocol.is_aligned() {
            return None;
        }
        // SAFETY: `protocol` is non-null and aligned, and the caller guarantees it points to a
        // live protocol instance. Only its `OutputString` field is read.
        let output_string = unsafe { (*protocol).output_string };
        // SAFETY: the same non-null, aligned pointer to the same live instance. Only its
        // `ClearScreen` field is read.
        let clear_screen = unsafe { (*protocol).clear_screen };
        Some(Self {
            protocol,
            output_string: output_string?,
            clear_screen,
            last_error: None,
        })
    }

    /// The firmware status of the last failed call, if any.
    pub fn last_error(&self) -> Option<Status> {
        self.last_error
    }

    /// The columns of the device's current text mode: `SIMPLE_TEXT_OUTPUT_MODE.Mode`, then
    /// `QueryMode` on it (§12.4.1, §12.4.5). `None` if the device is in no valid text mode (mode
    /// -1), if the firmware left `QueryMode` or the mode structure null or misaligned, or if the
    /// call failed.
    pub fn columns(&mut self) -> Option<usize> {
        // SAFETY: `self.protocol` came from a live protocol instance (see `new`). Only its
        // `QueryMode` field is read.
        let query_mode = unsafe { (*self.protocol).query_mode };
        // SAFETY: the same pointer to the same live instance (see `new`). Only its `Mode` field
        // is read.
        let mode = unsafe { (*self.protocol).mode };
        let query_mode = query_mode?;
        if mode.is_null() || !mode.is_aligned() {
            return None;
        }
        // SAFETY: `mode` is non-null and aligned, and the firmware keeps the mode structure with
        // its protocol instance (§12.4.1). Only its `Mode` field is read.
        let current = unsafe { (*mode).mode };
        let current = usize::try_from(current).ok()?;
        let (mut columns, mut rows) = (0usize, 0usize);
        // SAFETY: a live instance (see `new`), the mode the device reports as current, and two
        // writable `UINTN`s that outlive the call (§12.4.5).
        let status = unsafe { query_mode(self.protocol, current, &mut columns, &mut rows) };
        if status.is_error() {
            self.last_error = Some(status);
            return None;
        }
        Some(columns)
    }
}

impl Device for Instance {
    /// Passes one NUL-terminated chunk to `OutputString`.
    fn output(&mut self, chunk: &[u16]) -> fmt::Result {
        if chunk.last() != Some(&0) {
            return Err(fmt::Error);
        }
        // SAFETY: `self.protocol` and `self.output_string` came from a live protocol
        // instance (see `new`), and `chunk` is NUL-terminated and outlives the call.
        let status = unsafe { (self.output_string)(self.protocol, chunk.as_ptr()) };
        // Warnings such as EFI_WARN_UNKNOWN_GLYPH still printed the rest of the string.
        if status.is_error() {
            self.last_error = Some(status);
            return Err(fmt::Error);
        }
        Ok(())
    }

    /// `ClearScreen` (§12.4.8). `Err` if the firmware left it null or it failed.
    fn clear(&mut self) -> fmt::Result {
        let Some(clear_screen) = self.clear_screen else {
            return Err(fmt::Error);
        };
        // SAFETY: `self.protocol` and `clear_screen` came from a live protocol instance (see
        // `new`); the call takes the instance alone.
        let status = unsafe { clear_screen(self.protocol) };
        if status.is_error() {
            self.last_error = Some(status);
            return Err(fmt::Error);
        }
        Ok(())
    }
}

/// Writes text through the firmware's console output, `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL.OutputString`.
///
/// Usable only while boot services are active. The loader must stop using every `ConOut`,
/// including the panic handler's, before it calls `ExitBootServices` (M1 step 2).
#[derive(Debug)]
pub struct ConOut {
    device: Instance,
}

impl ConOut {
    /// Wraps a console output protocol. Returns `None` if `protocol` is null or misaligned,
    /// or if its `OutputString` member is null.
    ///
    /// # Safety
    ///
    /// `protocol` must be null or point to a live `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL`
    /// instance from a validated system table, and the returned value must only be used
    /// on the boot processor while boot services are active.
    pub unsafe fn new(protocol: *mut SimpleTextOutputProtocol) -> Option<Self> {
        // SAFETY: the caller's guarantee is the one `Instance::new` asks for.
        let device = unsafe { Instance::new(protocol) }?;
        Some(Self { device })
    }

    /// The firmware status of the last failed `OutputString` call, if any.
    pub fn last_error(&self) -> Option<Status> {
        self.device.last_error()
    }

    /// Writes already-encoded `CHAR16` units, such as the firmware vendor string.
    pub fn write_char16(&mut self, units: &[u16]) -> fmt::Result {
        text::encode_units(units, |chunk| self.device.output(chunk))
    }
}

impl fmt::Write for ConOut {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        text::encode_str(s, |chunk| self.device.output(chunk))
    }
}

/// The loader's console (TASKS item 386): through the firmware's console output as before, or,
/// once [`Consoles::split`] has its devices, to each of them apart ([`crate::split`]): the record
/// whole, the screens in rows.
#[derive(Debug)]
pub struct Consoles {
    con: ConOut,
    split: Option<Split<Instance>>,
}

impl Consoles {
    /// Through `con` alone, as before.
    pub const fn new(con: ConOut) -> Self {
        Self { con, split: None }
    }

    /// From now on, writes to `split`'s devices in the place of the console output, if `split`
    /// holds a screen. If it holds none, returns `false` and keeps to the console output: the
    /// fallback, today's path, with no wrap and no clear.
    pub fn split(&mut self, split: Split<Instance>) -> bool {
        if split.count(Kind::Screen) == 0 {
            return false;
        }
        self.split = Some(split);
        true
    }

    /// Whether the lines go to the devices apart.
    pub fn is_split(&self) -> bool {
        self.split.is_some()
    }

    /// From now on, through the firmware's console output alone, as before [`Consoles::split`]: the
    /// devices apart are let go with no call to any of them, so nothing still gathered for a screen is
    /// written. A build for a real computer calls it after its wait, which can last 5 minutes, since a
    /// device found through `HandleProtocol` gives the loader no hold on it (review (d) of TASKS item
    /// 384, I-1).
    pub fn unsplit(&mut self) {
        self.split = None;
    }

    /// The firmware status of the last failed call, if any: the console output's, or the first
    /// device's that has one.
    pub fn last_error(&self) -> Option<Status> {
        match &self.split {
            Some(split) => split.devices().find_map(Instance::last_error),
            None => self.con.last_error(),
        }
    }

    /// Writes already-encoded `CHAR16` units, such as the firmware vendor string.
    pub fn write_char16(&mut self, units: &[u16]) -> fmt::Result {
        match &mut self.split {
            Some(split) => split.write_units(units),
            None => self.con.write_char16(units),
        }
    }

    /// Clears each screen, never the record; nothing in the fallback.
    pub fn clear_screens(&mut self) -> fmt::Result {
        match &mut self.split {
            Some(split) => split.clear_screens(),
            None => Ok(()),
        }
    }

    /// One empty row on each screen, never in the record; nothing in the fallback.
    pub fn screens_empty_row(&mut self) -> fmt::Result {
        match &mut self.split {
            Some(split) => split.screens_empty_row(),
            None => Ok(()),
        }
    }

    /// Gives the screens what they have not had of a line yet: before `ExitBootServices`.
    pub fn flush(&mut self) -> fmt::Result {
        match &mut self.split {
            Some(split) => split.flush(),
            None => Ok(()),
        }
    }
}

impl fmt::Write for Consoles {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        match &mut self.split {
            Some(split) => split.write_str(s),
            None => self.con.write_str(s),
        }
    }
}

/// A refusal's ending in a build for a real computer writes through these (TASKS item 384, review
/// (d2), issue A). Inline, so a build that does not call them, every build but that one, emits
/// nothing of them.
impl crate::ending::RefusalConsole for Consoles {
    #[inline]
    fn screens_empty_row(&mut self) {
        let _ = Consoles::screens_empty_row(self);
    }
    #[inline]
    fn unsplit(&mut self) {
        Consoles::unsplit(self);
    }
}
