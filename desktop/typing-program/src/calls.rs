//! The kernel's calls that the program makes, and no others: what the screen is, one mapping, the
//! keyboard and the clock.

use intuence_abi::start::{StartRecord, role};
use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::kernel::server::KeyboardReadError;
use intuence_kernel_client::system_kernel::types::{KeyEvent, Signals};
use intuence_kernel_client::vidl_rt::{CallError, Handle};
use intuence_lent_screen::{CallFailed, Form, KEYS, Kernel, RawKey, Read, ReportedScreen, Screen};

use crate::mapped;
use crate::program::Start;
use crate::shape;

/// A deadline that never comes.
const NEVER: u64 = u64::MAX;

/// What the program was lent, and itself.
pub(crate) struct Lent {
    own: Handle,
    display: Handle,
    keyboard: Handle,
}

impl Lent {
    /// `None` if one of the three isn't in the start record.
    pub(crate) fn of(record: &StartRecord<'_>) -> Option<Self> {
        let find = |role| Some(Handle::from_abi(record.find(role)?.handle));
        Some(Self {
            own: find(role::SELF_PROCESS)?,
            display: find(role::DISPLAY)?,
            keyboard: find(role::KEYBOARD)?,
        })
    }
}

impl Start for Lent {
    type Kernel = Calls;

    fn screen(&mut self) -> Result<ReportedScreen, CallFailed> {
        let info = client::display_info(self.display).map_err(|_| CallFailed)?;
        Ok(shape::reported(&info))
    }

    fn map(self, form: &Form) -> Result<(Screen, Calls), CallFailed> {
        let screen = mapped::screen(self.own, self.display, form)?;
        let keyboard = self.keyboard;
        Ok((screen, Calls { keyboard }))
    }
}

/// The calls that the program makes while it runs.
pub(crate) struct Calls {
    pub(crate) keyboard: Handle,
}

impl Kernel for Calls {
    fn wait(&mut self) -> Result<(), CallFailed> {
        let waited = client::wait_one(self.keyboard, Signals::READABLE, NEVER);
        waited.map(|_| ()).map_err(|_| CallFailed)
    }

    fn read(&mut self, keys: &mut [RawKey; KEYS]) -> Result<Read, CallFailed> {
        const NONE: KeyEvent = KeyEvent {
            time: 0,
            page: 0,
            usage: 0,
            kind: 0,
            modifiers: 0,
            flags: 0,
            reserved: 0,
        };
        let mut events = [NONE; KEYS];
        let count = match client::keyboard_read(self.keyboard, &mut events) {
            Ok(read) => read.events,
            Err(CallError::Method(KeyboardReadError::ShouldWait)) => return Ok(Read::Nothing),
            Err(CallError::Method(KeyboardReadError::LoanEnded)) => return Ok(Read::LoanEnded),
            Err(_) => return Err(CallFailed),
        };
        for (key, event) in keys.iter_mut().zip(&events).take(count) {
            *key = RawKey {
                time: event.time,
                page: event.page,
                usage: event.usage,
                kind: event.kind,
                modifiers: event.modifiers,
                flags: event.flags,
                reserved: event.reserved,
            };
        }
        Ok(Read::Keys(count.min(KEYS)))
    }

    fn clock(&mut self) -> Result<u64, CallFailed> {
        client::clock_read().map_err(|_| CallFailed)
    }
}
