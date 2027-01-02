//! Windows' own windows, keys and clicks, for the package's try in QEMU's own window (TASKS item 425). On a control branch
//! alone, never merged.
//!
//! The try finds the window that the package's QEMU opened, presses keys in it and clicks in it, as a person does. This file
//! has the functions of Windows' for that, and nothing that judges: `xtask`'s `package_test/own_window.rs` does.
//!
//! **Each function and each structure follows Microsoft's own page for it,** read on 2027-01-01 and 2027-01-02. Some of the
//! pages show a short sample, and nothing here is taken from one. **From memory,** and not from a page: the numbers of
//! the two virtual keys, of the messages on keys and clicks, and of the style that keeps [`Beside`]'s window on top. A wrong one can't
//! make a wrong step look right, since the try first has to see each of them work: a key that reads as down after it was
//! pressed, a press and a release that the other window counts, and a click that it gets.
//!
//! A window is kept as its number ([`Window`]), and nobody looks behind it.

use core::ffi::c_void;
use core::ptr;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

type Handle = *mut c_void;

/// An ordinary window with a title and a frame, which can be seen.
const VISIBLE_WINDOW: u32 = 0x10CF_0000;
/// Above every window that hasn't this style too.
const ON_TOP: u32 = 0x0000_0008;

/// Takes a message out of the queue.
const REMOVE: u32 = 1;
/// The messages that [`Beside`] counts, and the one that asks a window to close, as its X does.
const KEY_DOWN: u32 = 0x0100;
const KEY_UP: u32 = 0x0101;
const SYSTEM_KEY_DOWN: u32 = 0x0104;
const SYSTEM_KEY_UP: u32 = 0x0105;
const LEFT_DOWN: u32 = 0x0201;
const CLOSE: u32 = 0x0010;

/// The kinds of an [`Input`], and the flags of each.
const MOUSE: u32 = 0;
const KEYBOARD: u32 = 1;
const MOVED: u32 = 0x0001;
const LEFT_PRESSED: u32 = 0x0002;
const LEFT_RELEASED: u32 = 0x0004;
const ABSOLUTE: u32 = 0x8000;
const EXTENDED: u32 = 0x0001;
const RELEASED: u32 = 0x0002;
const BY_SCAN_CODE: u32 = 0x0008;

/// `GetSystemMetrics`'s indices for the main screen's width and height.
const WIDTH: i32 = 0;
const HEIGHT: i32 = 1;

/// How many windows are gone through at most.
const WINDOWS: usize = 10_000;
/// Between a click's steps, as a person's finger takes its time.
const STEP: Duration = Duration::from_millis(60);
/// How often [`Beside`]'s thread looks for a message.
const LOOKS: Duration = Duration::from_millis(5);

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// A place on the screen, in its pixels from the upper left.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    word: usize,
    long: isize,
    time: u32,
    place: Point,
    /// The page lists it, and says nothing of it. The structure is as large with it as without.
    private: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput {
    x: i32,
    y: i32,
    data: u32,
    flags: u32,
    time: u32,
    extra: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct KeyInput {
    virtual_key: u16,
    scan_code: u16,
    flags: u32,
    time: u32,
    extra: usize,
}

/// The third member of the page's, for a hardware event, is smaller than the first and isn't used here.
#[repr(C)]
union Event {
    mouse: MouseInput,
    key: KeyInput,
}

#[repr(C)]
struct Input {
    kind: u32,
    event: Event,
}

const _: () = assert!(size_of::<Input>() == 40 && size_of::<MouseInput>() == 32);

#[link(name = "user32")]
unsafe extern "system" {
    /// The window in front, or null, as while one is losing its place.
    #[link_name = "GetForegroundWindow"]
    safe fn foreground() -> Handle;

    /// Asks that a window come to the front. Nonzero if it did.
    #[link_name = "SetForegroundWindow"]
    safe fn set_foreground(window: Handle) -> i32;

    /// The parent (null: the desktop), the window to begin behind (null: at the first), a class and a title (null: any). The
    /// next window, or null.
    #[link_name = "FindWindowExW"]
    fn find_window(parent: Handle, behind: Handle, class: *const u16, title: *const u16) -> Handle;

    /// Nonzero if a window has the style that lets it be seen, also where another one covers it.
    #[link_name = "IsWindowVisible"]
    safe fn is_visible(window: Handle) -> i32;

    /// A window, and where its process's number goes. The number of its thread, or 0.
    #[link_name = "GetWindowThreadProcessId"]
    fn thread_and_process(window: Handle, process: *mut u32) -> u32;

    /// A window, where its title goes, and how many characters that has room for, its zero among them. How many it copied.
    #[link_name = "GetWindowTextW"]
    fn window_text(window: Handle, to: *mut u16, room: i32) -> i32;

    /// A window, and where its place goes. Nonzero on success.
    #[link_name = "GetWindowRect"]
    fn window_rect(window: Handle, to: *mut Rect) -> i32;

    /// The topmost window at a place, or null.
    #[link_name = "WindowFromPoint"]
    safe fn window_from_point(place: Point) -> Handle;

    /// A number about the system, by its index.
    #[link_name = "GetSystemMetrics"]
    safe fn system_metrics(index: i32) -> i32;

    /// Where the pointer's place goes. Nonzero on success.
    #[link_name = "GetCursorPos"]
    fn cursor_place(to: *mut Point) -> i32;

    /// Negative if a key is down.
    #[link_name = "GetAsyncKeyState"]
    safe fn key_state(virtual_key: i32) -> i16;

    /// How many events, the events, and the size of one. How many went in.
    #[link_name = "SendInput"]
    fn send_input(count: u32, events: *const Input, size: i32) -> u32;

    /// Puts a message into a window's queue and doesn't wait. Nonzero on success.
    #[link_name = "PostMessageW"]
    safe fn post_message(window: Handle, message: u32, word: usize, long: isize) -> i32;

    /// More style, the class, the title, the style, the place and the size, the parent, the menu, the module and a value of
    /// the caller's. The new window, or null.
    #[link_name = "CreateWindowExW"]
    fn create_window(
        more_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        module: Handle,
        value: *mut c_void,
    ) -> Handle;

    /// Takes a window of this thread's away. Nonzero on success.
    #[link_name = "DestroyWindow"]
    safe fn destroy_window(window: Handle) -> i32;

    /// Where a message goes, for which window (null: any of this thread's), the first and the last kind (0 and 0: all), and
    /// whether it is taken out. Nonzero if there was one.
    #[link_name = "PeekMessageW"]
    fn peek_message(to: *mut Message, window: Handle, first: u32, last: u32, take: u32) -> i32;

    /// Gives a message to its window.
    #[link_name = "DispatchMessageW"]
    fn dispatch_message(message: *const Message) -> isize;
}

/// `text` as Windows takes it: in 16-bit characters, with a zero behind them.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A window, by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window(usize);

impl Window {
    fn of(handle: Handle) -> Option<Window> {
        (!handle.is_null()).then(|| Window(handle.addr()))
    }

    fn handle(self) -> Handle {
        ptr::without_provenance_mut(self.0)
    }

    /// The number of the process that it belongs to, or `None` once it is gone.
    #[must_use]
    pub fn process(self) -> Option<u32> {
        let mut process = 0;
        // SAFETY: the place is this function's own and lives through the call. A window that is gone is an error of the
        // call's.
        let thread = unsafe { thread_and_process(self.handle(), &raw mut process) };
        (thread != 0).then_some(process)
    }

    /// Its title, cut after 255 characters. Empty where it has none.
    #[must_use]
    pub fn title(self) -> String {
        let mut title = [0_u16; 256];
        // SAFETY: the place is this function's own, lives through the call, and has room for 256 characters.
        let copied = unsafe { window_text(self.handle(), title.as_mut_ptr(), 256) };
        let copied = usize::try_from(copied).unwrap_or(0).min(title.len());
        String::from_utf16_lossy(&title[..copied])
    }

    /// Its upper left corner, and the first place beyond its lower right one.
    pub fn place(self) -> io::Result<(Point, Point)> {
        let mut rect = Rect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: the place is this function's own and lives through the call.
        if unsafe { window_rect(self.handle(), &raw mut rect) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let (from, to) = (
            Point {
                x: rect.left,
                y: rect.top,
            },
            Point {
                x: rect.right,
                y: rect.bottom,
            },
        );
        Ok((from, to))
    }

    /// Asks Windows to bring it to the front, and gives Windows' own answer.
    #[must_use]
    pub fn ask_for_the_front(self) -> bool {
        set_foreground(self.handle()) != 0
    }

    /// Asks it to close, as its X does.
    pub fn ask_to_close(self) -> io::Result<()> {
        if post_message(self.handle(), CLOSE, 0, 0) == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// The window in front.
#[must_use]
pub fn front() -> Option<Window> {
    Window::of(foreground())
}

/// The topmost window at `place`.
#[must_use]
pub fn at(place: Point) -> Option<Window> {
    Window::of(window_from_point(place))
}

/// The windows of the process `process` that can be seen and stand in no other window.
#[must_use]
pub fn of_process(process: u32) -> Vec<Window> {
    let mut found = Vec::new();
    let mut behind = ptr::null_mut();
    // A window can go while this looks, and then the next one isn't found: the caller looks again.
    for _ in 0..WINDOWS {
        // SAFETY: no text is given, and the window is null or one that the call before gave. One that is gone by now is an
        // error of the call's.
        behind = unsafe { find_window(ptr::null_mut(), behind, ptr::null(), ptr::null()) };
        let Some(window) = Window::of(behind) else {
            break;
        };
        if is_visible(behind) != 0 && window.process() == Some(process) {
            found.push(window);
        }
    }
    found
}

/// The main screen's width and height, in pixels.
#[must_use]
pub fn screen() -> (i32, i32) {
    (system_metrics(WIDTH), system_metrics(HEIGHT))
}

/// Where the pointer is.
pub fn pointer() -> io::Result<Point> {
    let mut place = Point { x: 0, y: 0 };
    // SAFETY: the place is this function's own and lives through the call.
    if unsafe { cursor_place(&raw mut place) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(place)
}

/// A key, by the code that a keyboard sends for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    code: u16,
    /// Whether the code stands behind 0xE0.
    extended: bool,
}

/// The left one of each.
pub const CONTROL: Key = Key::plain(0x1D);
pub const ALT: Key = Key::plain(0x38);
pub const ESCAPE: Key = Key::plain(0x01);
/// The one that stands apart from the digits, and not the number pad's.
pub const DELETE: Key = Key {
    code: 0x53,
    extended: true,
};

/// The numbers that Windows itself has for Control and Alt, whichever of the two.
pub const VIRTUAL_CONTROL: u32 = 0x11;
pub const VIRTUAL_ALT: u32 = 0x12;

impl Key {
    const fn plain(code: u16) -> Key {
        Key {
            code,
            extended: false,
        }
    }

    /// The key that QEMU's `sendkey` gives this name, on an American keyboard: a small letter, a digit, or one of a few more.
    #[must_use]
    pub fn named(name: &str) -> Option<Key> {
        const ROWS: [(u16, &str); 4] = [
            (0x02, "1234567890"),
            (0x10, "qwertyuiop"),
            (0x1E, "asdfghjkl"),
            (0x2C, "zxcvbnm"),
        ];
        const OTHERS: [(u16, &str); 5] = [
            (0x0E, "backspace"),
            (0x1C, "ret"),
            (0x2A, "shift"),
            (0x33, "comma"),
            (0x39, "spc"),
        ];
        if let Some(&(code, _)) = OTHERS.iter().find(|(_, other)| *other == name) {
            return Some(Key::plain(code));
        }
        let mut letters = name.chars();
        let (Some(letter), None) = (letters.next(), letters.next()) else {
            return None;
        };
        ROWS.iter().find_map(|&(first, row)| {
            let place = row.chars().position(|one| one == letter)?;
            Some(Key::plain(first + u16::try_from(place).ok()?))
        })
    }
}

/// Whether Windows takes the key with this number of its own for held.
#[must_use]
pub fn is_down(virtual_key: u32) -> bool {
    i32::try_from(virtual_key).is_ok_and(|key| key_state(key) < 0)
}

/// Gives Windows one event, as from a keyboard or a mouse. Whichever window is in front gets it.
fn send(kind: u32, event: Event) -> io::Result<()> {
    let input = Input { kind, event };
    let size = i32::try_from(size_of::<Input>()).map_err(io::Error::other)?;
    // SAFETY: one event is given, which lives through the call, and its size.
    if unsafe { send_input(1, &raw const input, size) } != 1 {
        return Err(io::Error::other(format!(
            "SendInput took nothing: {}",
            io::Error::last_os_error()
        )));
    }
    Ok(())
}

/// Presses `key`, or lets it go.
pub fn key(key: Key, down: bool) -> io::Result<()> {
    let mut flags = BY_SCAN_CODE;
    if key.extended {
        flags |= EXTENDED;
    }
    if !down {
        flags |= RELEASED;
    }
    let key = KeyInput {
        virtual_key: 0,
        scan_code: key.code,
        flags,
        time: 0,
        extra: 0,
    };
    send(KEYBOARD, Event { key })
}

fn mouse(x: i32, y: i32, flags: u32) -> io::Result<()> {
    let mouse = MouseInput {
        x,
        y,
        data: 0,
        flags,
        time: 0,
        extra: 0,
    };
    send(MOUSE, Event { mouse })
}

/// Moves the pointer to `place` on the main screen. It may stop a pixel beside it, or stay where something holds it: the
/// caller asks [`pointer`].
pub fn point_at(place: Point) -> io::Result<()> {
    let (width, height) = screen();
    let part = |at: i32, size: i32| {
        // The middle of the pixel, in 65,536ths of the screen.
        let of = i64::from(size).max(1);
        let part = ((2 * i64::from(at) + 1) * 65_536) / (2 * of);
        i32::try_from(part.clamp(0, 65_535)).unwrap_or(0)
    };
    mouse(
        part(place.x, width),
        part(place.y, height),
        MOVED | ABSOLUTE,
    )
}

/// Presses the left button where the pointer is, and lets it go.
pub fn click() -> io::Result<()> {
    mouse(0, 0, LEFT_PRESSED)?;
    thread::sleep(STEP);
    mouse(0, 0, LEFT_RELEASED)
}

/// What came to [`Beside`]'s window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The key with this number of Windows' own was pressed. A key that is held comes again and again.
    Pressed(u32),
    /// It was let go.
    Released(u32),
    /// The left button was pressed in it.
    Clicked,
}

/// The other window: a small one of this process's, above all others by our wish, with a thread that answers for it. It goes
/// with this.
#[derive(Debug)]
pub struct Beside {
    window: Window,
    heard: Arc<Mutex<Vec<Heard>>>,
    over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Beside {
    /// Opens it, with this title, at the screen's upper left.
    pub fn open(title: &str) -> io::Result<Beside> {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let over = Arc::new(AtomicBool::new(false));
        let (to, opened) = mpsc::channel();
        let (title, its_heard, its_over) = (wide(title), Arc::clone(&heard), Arc::clone(&over));
        let thread = thread::spawn(move || {
            // A plain text window would let a click fall through to the one below it (the page on `WindowFromPoint`).
            let class = wide("BUTTON");
            // SAFETY: both texts end with a zero and live through the call. The class is one that Windows itself has for
            // every process. Null is right for the parent, the menu, the module and the value.
            let window = unsafe {
                create_window(
                    ON_TOP,
                    class.as_ptr(),
                    title.as_ptr(),
                    VISIBLE_WINDOW,
                    0,
                    0,
                    280,
                    160,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            if window.is_null() {
                // Nobody listens any more only where `open` has gone.
                let _ = to.send(Err(io::Error::last_os_error()));
                return;
            }
            let _ = to.send(Ok(window.addr()));
            while !its_over.load(Ordering::Acquire) {
                answer(&its_heard);
                thread::sleep(LOOKS);
            }
            destroy_window(window);
        });
        let window = opened
            .recv()
            .map_err(|_| io::Error::other("the other window's thread said nothing"))??;
        Ok(Beside {
            window: Window(window),
            heard,
            over,
            thread: Some(thread),
        })
    }

    #[must_use]
    pub fn window(&self) -> Window {
        self.window
    }

    /// What came to it since the last time that this was asked.
    #[must_use]
    pub fn heard(&self) -> Vec<Heard> {
        std::mem::take(&mut *self.heard.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Drop for Beside {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            // It can't panic but where Windows gives what its page excludes, and then the window is gone all the same.
            let _ = thread.join();
        }
    }
}

/// Takes what has come for this thread's windows, and writes the keys and clicks down. A key isn't passed on: Windows would
/// open the window's own menu once Alt is let go alone, and wait in it.
fn answer(heard: &Mutex<Vec<Heard>>) {
    let mut message = Message {
        window: ptr::null_mut(),
        message: 0,
        word: 0,
        long: 0,
        time: 0,
        place: Point { x: 0, y: 0 },
        private: 0,
    };
    // SAFETY: the place is this function's own and lives through the call.
    while unsafe { peek_message(&raw mut message, ptr::null_mut(), 0, 0, REMOVE) } != 0 {
        let key = u32::try_from(message.word).unwrap_or(0);
        let one = match message.message {
            KEY_DOWN | SYSTEM_KEY_DOWN => Some(Heard::Pressed(key)),
            KEY_UP | SYSTEM_KEY_UP => Some(Heard::Released(key)),
            LEFT_DOWN => Some(Heard::Clicked),
            _ => None,
        };
        if let Some(one) = one {
            heard
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(one);
        }
        if matches!(one, None | Some(Heard::Clicked)) {
            // SAFETY: the call above filled it in, and it lives through this one.
            unsafe { dispatch_message(&raw const message) };
        }
    }
}
