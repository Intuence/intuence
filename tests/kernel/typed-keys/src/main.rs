//! The keyboard, as a program is lent it (ADR-0022 I1 and I2; TASKS item 289, K3): a boot proof that the
//! kernel carries in its image, lends the display and the keyboard, and judges
//! (`framekernel/src/keyboard_proof.rs`).
//!
//! It reaches the keyboard as every program will: through `system.core` alone, with a handle the kernel gave
//! it before its first instruction, which it finds in its start record under the role KEYBOARD. It:
//!
//! 1. reports, with `debug_report`, each entry of its start record;
//! 2. looks for the keyboard and its launcher, and ends with [`NO_KEYBOARD`] or [`NO_RECORD`] without them;
//! 3. reads the keyboard once, which is told to wait unless somebody has pressed a key, tries to copy the handle
//!    and to send it to its launcher, which must both be refused, and reports the three statuses;
//! 4. hands on what that read took, and says [`READY`] on BOOTSTRAP;
//! 5. waits for the keyboard's `readable`, by turns with `wait_one` and through a port, and after each wait
//!    reads every event there is, handing each on, until a read answers `loan_ended`;
//! 6. says [`ENDED`] with how often it waited each way, waits until its launcher closes its end, and ends
//!    with [`LET_GO`].
//!
//! **It hands on every key that it reads,** in each way of running, to its launcher, as `keyboard_read` wrote it
//! ([`hand_on`]), and never leaves one out: the proof judges each (ADR-0013 Amendment 7; TASKS item 429). While its
//! launcher's queue is full, it waits for room.
//!
//! Given the argument [`UNREAD`], it stops after step 4: it reads nothing more, so what is typed stays
//! queued until its loan ends, waits until its launcher closes its end, and ends with [`LET_GO`].
//!
//! Given [`BEFORE_KEY`] or [`BEFORE_END`], it shows that a read made before the keyboard's thread has had
//! its round loses no wake-up (TASKS item 289's U1), while its launcher holds the thread's rounds off. It
//! arms a binding for `readable` on a port and says [`READY`]; once its launcher writes to it, it reads
//! once, room for one event, hands that on, and says [`TOOK`] with 1 if the read took one event ([`BEFORE_KEY`]) or
//! answered `loan_ended` ([`BEFORE_END`]), and 0 if not. It then says [`WOKEN`] with 1 if the binding
//! fired within [`WAKE_NS`], and 0 if not. With a key, it reads what is left and hands it on. It waits until its
//! launcher closes its end, and ends with [`LET_GO`].
//!
//! Given [`ALONE`], it maps the display and draws on it, closes its keyboard handle and keeps the display's, and
//! draws something else in the same place. It says [`DREW`] with 1 if it read that back, and [`READY`] with 1 if
//! the close succeeded. From then on it leaves the display alone. It waits until its launcher closes its end, and
//! ends with [`LET_GO`]. Given [`FAULT`], it calls itself until its stack is full, which the page below the stack
//! ends with a page fault (both TASKS item 427).
//!
//! It prints nothing: a key is never written to a console (ADR-0022 KB9). What it reports and says, and its
//! exit codes, are a contract with the proof, which keeps its own copy of every constant below.
#![no_std]
#![no_main]
#![deny(unsafe_code)]

// The display as memory: first-frame's own file, compiled here too, so that there is one copy of its `unsafe`.
#[allow(unsafe_code)]
#[path = "../../first-frame/src/mapped.rs"]
mod mapped;

use intuence_abi::start::role;
use intuence_kernel_client::system_kernel::kernel::client;
use intuence_kernel_client::system_kernel::kernel::server::{ChannelWriteError, KeyboardReadError};
use intuence_kernel_client::system_kernel::types::{KeyEvent, Rights, Signals};
use intuence_kernel_client::vidl_rt::{CallError, Handle};
use intuence_rt::Start;

use crate::mapped::Screen;

intuence_rt::main!(main);

/// Its one argument, if any: read nothing after [`READY`] (the proof's step for TASKS item 289's control 11).
const UNREAD: &[u8] = b"unread";
/// Or: read one event before the keyboard's thread has had its round (U1, case a).
const BEFORE_KEY: &[u8] = b"before-key";
/// Or: read `loan_ended` before the thread has had its round (U1, case b).
const BEFORE_END: &[u8] = b"before-end";
/// Or: close the keyboard, keep the display and draw on (TASKS item 427).
const ALONE: &[u8] = b"alone";
/// Or: end by a page fault of its own (TASKS item 427).
const FAULT: &[u8] = b"fault";

/// Its tag for "it read", with 1 if the read answered as its case expects.
const TOOK: u32 = 0x544F_4F4B;
/// Its tag for "its binding fired", with 1 if it did.
const WOKEN: u32 = 0x574F_4B45;
/// How long it waits for the binding to fire: five seconds, in nanoseconds.
const WAKE_NS: u64 = 5_000_000_000;
/// How long it waits for room in its launcher's queue, for one event: thirty seconds, in nanoseconds. That is as long
/// as its launcher waits for anything that it says.
const ROOM_NS: u64 = 30_000_000_000;

/// Its tag for "it drew without its keyboard", with 1 if it read back what it had drawn.
const DREW: u32 = 0x4452_4557;
/// The pixels it draws, from the display's first word on.
const PIXELS: usize = 64;
/// What it draws there while it has its keyboard.
const WITH_KEYS: u32 = 0x0020_4060;
/// What it draws there once it has closed it.
const WITHOUT_KEYS: u32 = 0x00C0_A080;

/// Its tag for "ready".
const READY: u32 = 0x5245_4144;
/// Its tag for "the loan ended", with its waits in the high half.
const ENDED: u32 = 0x454E_4445;
/// It was let go once its loan had ended.
const LET_GO: u64 = 0x474F_4E45;
/// It was to fault, and did not.
const NO_FAULT: u64 = 0x4E4F_464C;
/// It was not lent the keyboard.
const NO_KEYBOARD: u64 = 0x4E4F_4B42;
/// Its start record has no entry for its launcher, or, given [`ALONE`], none for the display or its own process.
const NO_RECORD: u64 = 0x4D49_5353;
/// A call it needs failed: its low bits say which ([`Step`]).
const FAILED: u64 = 0x4641_0000;

/// What it was doing when a call failed.
#[derive(Clone, Copy)]
pub(crate) enum Step {
    Say = 1,
    Port = 2,
    Arm = 3,
    Wait = 4,
    Read = 5,
    Clock = 6,
    Info = 7,
    MapDisplay = 8,
    // `mapped.rs` names these two for a memory object of a program's own, which this program doesn't make.
    Create = 9,
    MapOwn = 10,
}

/// Events one read takes at most: `keyboard_read`'s bound.
const AT_ONCE: usize = 64;
/// A monotonic deadline that never passes.
const NEVER: u64 = u64::MAX;
/// The key its port's packets carry.
const KEY: u64 = 0x4B45_5953;

fn main(start: &Start) -> u64 {
    for entry in start.record.entries() {
        report(u64::from(entry.role) << 32 | u64::from(entry.object_type));
        report(u64::from(entry.rights) | u64::from(entry.handle != 0) << 32);
    }
    let found = |role| {
        start
            .record
            .find(role)
            .map(|entry| Handle::from_abi(entry.handle))
    };
    let Some(keyboard) = found(role::KEYBOARD) else {
        return NO_KEYBOARD;
    };
    let Some(launcher) = found(role::BOOTSTRAP) else {
        return NO_RECORD;
    };
    let arg = start.record.args.iter().next();
    let ran = match arg {
        Some(BEFORE_KEY) => before(keyboard, launcher, true),
        Some(BEFORE_END) => before(keyboard, launcher, false),
        Some(ALONE) => {
            let (Some(display), Some(own)) = (found(role::DISPLAY), found(role::SELF_PROCESS))
            else {
                return NO_RECORD;
            };
            alone(keyboard, launcher, display, own)
        }
        Some(FAULT) => return NO_FAULT ^ deeper(1),
        _ => lent(keyboard, launcher, arg == Some(UNREAD)),
    };
    match ran {
        Ok(()) => LET_GO,
        Err(step) => FAILED | step as u64,
    }
}

/// Reports one value. A program the kernel launched as a boot proof may (its limits allow the developer
/// calls); a failure is ignored, since the proof then finds a value missing.
fn report(value: u64) {
    let _ = client::debug_report(value);
}

/// A call's status: 0, or the error's.
fn status<T, E: Copy>(result: Result<T, CallError<E>>, of: impl Fn(E) -> i64) -> i64 {
    match result {
        Ok(_) => 0,
        Err(CallError::Method(e)) => of(e),
        Err(CallError::Refused(s) | CallError::Undeclared(s) | CallError::Transport(s)) => s,
        Err(_) => i64::MIN,
    }
}

/// Says `tag` and `value` on BOOTSTRAP, in one word.
fn say(launcher: Handle, tag: u32, value: u32) -> Result<(), Step> {
    let word = u64::from(tag) | u64::from(value) << 32;
    client::channel_write(launcher, &word.to_le_bytes(), &[]).map_err(|_| Step::Say)
}

/// An event's bytes, as `keyboard_read` wrote them.
fn bytes(event: &KeyEvent) -> [u8; 16] {
    let mut out = [0; 16];
    out[..8].copy_from_slice(&event.time.to_le_bytes());
    out[8..10].copy_from_slice(&event.page.to_le_bytes());
    out[10..12].copy_from_slice(&event.usage.to_le_bytes());
    out[12] = event.kind;
    out[13] = event.modifiers;
    out[14] = event.flags;
    out[15] = event.reserved;
    out
}

/// Hands one event on to its launcher, as `keyboard_read` wrote it. If the launcher's queue is full, it waits until
/// there is room, or until the launcher closes its end, which the next write then says.
fn hand_on(launcher: Handle, event: &KeyEvent) -> Result<(), Step> {
    let mut deadline = None;
    loop {
        match client::channel_write(launcher, &bytes(event), &[]) {
            Ok(()) => return Ok(()),
            Err(CallError::Method(ChannelWriteError::ShouldWait)) => {}
            Err(_) => return Err(Step::Say),
        }
        let by = match deadline {
            Some(by) => by,
            None => now()?.saturating_add(ROOM_NS),
        };
        deadline = Some(by);
        let room = Signals::WRITABLE.union(Signals::PEER_CLOSED);
        client::wait_one(launcher, room, by).map_err(|_| Step::Wait)?;
    }
}

/// The program's part once it has its handles.
fn lent(keyboard: Handle, launcher: Handle, unread: bool) -> Result<(), Step> {
    let none = KeyEvent {
        time: 0,
        page: 0,
        usage: 0,
        kind: 0,
        modifiers: 0,
        flags: 0,
        reserved: 0,
    };
    let mut events = [none; AT_ONCE];
    use intuence_kernel_client::vidl_rt::MethodError as _;
    let first = client::keyboard_read(keyboard, &mut events);
    let took = first.as_ref().map_or(0, |read| read.events);
    report(status(first, |e| e.status()) as u64);
    report(
        status(client::handle_duplicate(keyboard, Rights::READ), |e| {
            e.status()
        }) as u64,
    );
    report(
        status(client::channel_write(launcher, &[], &[keyboard]), |e| {
            e.status()
        }) as u64,
    );
    for event in events.iter().take(took) {
        hand_on(launcher, event)?;
    }
    say(launcher, READY, 0)?;
    if unread {
        client::wait_one(launcher, Signals::PEER_CLOSED, NEVER).map_err(|_| Step::Wait)?;
        return Ok(());
    }
    let port = client::port_create().map_err(|_| Step::Port)?;
    let (mut by_wait, mut by_port) = (0_u32, 0_u32);
    loop {
        if (by_wait + by_port).is_multiple_of(2) {
            client::wait_one(keyboard, Signals::READABLE, NEVER).map_err(|_| Step::Wait)?;
            by_wait += 1;
        } else {
            client::object_wait_async(port, keyboard, KEY, Signals::READABLE)
                .map_err(|_| Step::Arm)?;
            client::port_wait(port, NEVER).map_err(|_| Step::Wait)?;
            by_port += 1;
        }
        // Every event there is, until it is told to wait.
        loop {
            match client::keyboard_read(keyboard, &mut events) {
                Ok(read) => {
                    for event in events.iter().take(read.events) {
                        hand_on(launcher, event)?;
                    }
                }
                Err(CallError::Method(KeyboardReadError::ShouldWait)) => break,
                Err(CallError::Method(KeyboardReadError::LoanEnded)) => {
                    say(launcher, ENDED, by_wait | by_port << 16)?;
                    let closed = Signals::PEER_CLOSED;
                    client::wait_one(launcher, closed, NEVER).map_err(|_| Step::Wait)?;
                    return Ok(());
                }
                Err(_) => return Err(Step::Read),
            }
        }
    }
}

/// The program without its keyboard: its loan of the display goes on until something ends it. It draws once
/// before it closes the keyboard's handle and once after, in the same place, so what it reads back can only be the
/// second drawing. Then it leaves the display alone: an access once the display is taken back would end it.
fn alone(keyboard: Handle, launcher: Handle, display: Handle, own: Handle) -> Result<(), Step> {
    let info = client::display_info(display).map_err(|_| Step::Info)?;
    let mut screen = Screen::map(own, display, info.length.ok_or(Step::Info)?)?;
    screen.write(0, &[WITH_KEYS; PIXELS], false);
    screen.fence();
    let closed = client::handle_close(keyboard).is_ok();
    screen.write(0, &[WITHOUT_KEYS; PIXELS], false);
    screen.fence();
    let drew = (0..PIXELS).all(|word| screen.read(word) == Some(WITHOUT_KEYS));
    say(launcher, DREW, u32::from(drew))?;
    say(launcher, READY, u32::from(closed))?;
    client::wait_one(launcher, Signals::PEER_CLOSED, NEVER).map_err(|_| Step::Wait)?;
    Ok(())
}

/// Calls itself, a page of stack each time, so that it soon touches the page below its stack, which is not there.
/// `black_box` keeps the compiler from seeing that nothing is done with what it returns. 0 if it ever returns.
fn deeper(depth: u64) -> u64 {
    let page = core::hint::black_box([depth; 512]);
    if depth == 0 {
        return 0;
    }
    let below = deeper(core::hint::black_box(depth.wrapping_add(1)));
    core::hint::black_box(&page);
    below
}

/// The monotonic clock, in nanoseconds.
fn now() -> Result<u64, Step> {
    client::clock_read().map_err(|_| Step::Clock)
}

/// The U1 step: `key` if its read is to take one event, and not if it is to answer `loan_ended`.
fn before(keyboard: Handle, launcher: Handle, key: bool) -> Result<(), Step> {
    let none = KeyEvent {
        time: 0,
        page: 0,
        usage: 0,
        kind: 0,
        modifiers: 0,
        flags: 0,
        reserved: 0,
    };
    let mut one = [none; 1];
    let port = client::port_create().map_err(|_| Step::Port)?;
    client::object_wait_async(port, keyboard, KEY, Signals::READABLE).map_err(|_| Step::Arm)?;
    say(launcher, READY, 0)?;
    // Its launcher writes once it holds the keyboard thread's rounds off, with the key queued or the
    // loan ended.
    client::wait_one(launcher, Signals::READABLE, NEVER).map_err(|_| Step::Wait)?;
    let took = match client::keyboard_read(keyboard, &mut one) {
        Ok(read) => {
            for event in one.iter().take(read.events) {
                hand_on(launcher, event)?;
            }
            key && read.events == 1
        }
        Err(CallError::Method(KeyboardReadError::LoanEnded)) => !key,
        Err(_) => false,
    };
    say(launcher, TOOK, u32::from(took))?;
    let woke = client::port_wait(port, now()?.saturating_add(WAKE_NS)).is_ok();
    say(launcher, WOKEN, u32::from(woke))?;
    if key {
        while let Ok(read) = client::keyboard_read(keyboard, &mut one) {
            for event in one.iter().take(read.events) {
                hand_on(launcher, event)?;
            }
        }
    }
    client::wait_one(launcher, Signals::PEER_CLOSED, NEVER).map_err(|_| Step::Wait)?;
    Ok(())
}
