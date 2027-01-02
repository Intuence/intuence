//! A look at the Windows that this runs on (TASKS item 425), on a control branch only, never merged.
//!
//! Can a program here open a window, find it, and bring it to the front, also where another process's window is in front?
//! Six questions ask that. No key is pressed, no QEMU is started, and nothing of the system is needed.
//!
//! **What makes it red:** the control, which looks for a title that no window has; the other process, if it doesn't come or
//! doesn't go within its limit; and a window that stays. Every other answer is a finding: it is written down, and is no
//! failure.
//!
//! **The log names no one:** no person, no computer, and no title of a window that isn't this look's own. Where such a window
//! is in front, it says "another".
//!
//! It holds two `#[test]`s. The first is the look. The second is the other process, which the first one starts by its name:
//! nobody else runs it.
//!
//! **The thirteen functions of Windows' that it declares** follow Microsoft's own page for each, read on 2027-01-01, and so
//! does the structure of a message. No sample code was read into this file. One number is from memory,
//! [`FOREGROUND_LOCK`]: the page's own text was cut off before it. A wrong one would give a wrong answer to question 6, and
//! nothing else.

#![cfg(windows)]

use std::ffi::c_void;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

type Result<T = ()> = std::result::Result<T, String>;

/// A handle of Windows': to a window, a window station or a desktop. Nobody here looks behind one.
type Handle = *mut c_void;

/// How long a window may take to come to the front.
const COMES: Duration = Duration::from_secs(3);
/// How long the other process may take to open its window, and to end.
const OTHER: Duration = Duration::from_secs(30);
/// How long the other process stays at most, if nobody tells it to end.
const STAYS: Duration = Duration::from_secs(120);
/// How often something is looked at.
const LOOKS: Duration = Duration::from_millis(10);

/// The variable that gives the other process its window's title.
const TITLE: &str = "LOOK_425_TITLE";
/// How the other process's line begins that has its window's number.
const OPENED: &str = "the other window: ";

/// `GetUserObjectInformationW`'s index for an object's name, and the one for whether a desktop gets what a person types.
const NAME: i32 = 2;
const GETS_INPUT: i32 = 6;
/// An ordinary window with a title and a frame, which can be seen.
const VISIBLE_WINDOW: u32 = 0x10CF_0000;
/// Takes a message out of the queue.
const REMOVE: u32 = 1;
/// Asks how long, behind the last input, no other process may bring a window to the front. In milliseconds.
const FOREGROUND_LOCK: u32 = 0x2000;

/// A message of Windows' to a window. Windows fills it in and reads it, and nobody here does.
#[repr(C)]
struct Message {
    window: Handle,
    message: u32,
    word: usize,
    long: isize,
    time: u32,
    x: i32,
    y: i32,
    /// The page lists it, and says nothing of it. The structure is as large with it as without.
    private: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    /// The number of the thread that asks.
    #[link_name = "GetCurrentThreadId"]
    safe fn current_thread() -> u32;

    /// A process's number, and where its session's number goes. Nonzero on success.
    #[link_name = "ProcessIdToSessionId"]
    fn session_of(process: u32, session: *mut u32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    /// This process's window station. Nobody closes it.
    #[link_name = "GetProcessWindowStation"]
    safe fn window_station() -> Handle;

    /// The desktop of a thread. Nobody closes it.
    #[link_name = "GetThreadDesktop"]
    safe fn desktop_of(thread: u32) -> Handle;

    /// The object, what is asked, where the answer goes, how many bytes it may have, and how many it has. Nonzero on success.
    #[link_name = "GetUserObjectInformationW"]
    fn object_information(
        object: Handle,
        index: i32,
        to: *mut c_void,
        bytes: u32,
        needed: *mut u32,
    ) -> i32;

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

    /// A class, or null for any, and a title, in whatever case. The window that has both and no parent, or null.
    #[link_name = "FindWindowW"]
    fn find_window(class: *const u16, title: *const u16) -> Handle;

    /// Asks that a window come to the front. Nonzero if it did.
    #[link_name = "SetForegroundWindow"]
    safe fn set_foreground(window: Handle) -> i32;

    /// The window in front, or null, as while one is losing its place.
    #[link_name = "GetForegroundWindow"]
    safe fn foreground() -> Handle;

    /// Where a message goes, for which window (null: any of this thread's), the first and the last kind (0 and 0: all), and
    /// whether it is taken out. Nonzero if there was one.
    #[link_name = "PeekMessageW"]
    fn peek_message(to: *mut Message, window: Handle, first: u32, last: u32, take: u32) -> i32;

    /// Gives a message to its window.
    #[link_name = "DispatchMessageW"]
    fn dispatch_message(message: *const Message) -> isize;

    /// What is asked, a number that it takes, where the answer goes, and whether a change is told to others (0: nothing is
    /// changed). Nonzero on success.
    #[link_name = "SystemParametersInfoW"]
    fn system_parameters(action: u32, number: u32, to: *mut c_void, tell: u32) -> i32;
}

/// `text` as Windows takes it: in 16-bit characters, with a zero behind them.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The name of a window station or a desktop.
fn name_of(object: Handle) -> Result<String> {
    let mut name = [0_u16; 128];
    let bytes = u32::try_from(size_of_val(&name)).map_err(|e| e.to_string())?;
    let mut needed = 0;
    // SAFETY: both places are this function's own, live through the call, and `bytes` is the size of the first. A handle that
    // is none is an error of the call's.
    let told = unsafe {
        object_information(
            object,
            NAME,
            name.as_mut_ptr().cast(),
            bytes,
            &raw mut needed,
        )
    };
    if told == 0 {
        return Err(format!("no name: {}", io::Error::last_os_error()));
    }
    let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    Ok(String::from_utf16_lossy(&name[..end]))
}

/// Whether a desktop is the one that gets what a person types.
fn gets_input(desktop: Handle) -> Result<bool> {
    let mut answer = 0_i32;
    let mut needed = 0;
    // SAFETY: both places are this function's own and live through the call, and four bytes are the first one's size.
    let told = unsafe {
        object_information(
            desktop,
            GETS_INPUT,
            (&raw mut answer).cast(),
            4,
            &raw mut needed,
        )
    };
    if told == 0 {
        return Err(format!("no answer: {}", io::Error::last_os_error()));
    }
    Ok(answer != 0)
}

/// The number of this process's session.
fn session() -> Result<u32> {
    let mut session = 0;
    // SAFETY: the place is this function's own and lives through the call.
    let told = unsafe { session_of(std::process::id(), &raw mut session) };
    if told == 0 {
        return Err(format!("no session: {}", io::Error::last_os_error()));
    }
    Ok(session)
}

/// How long, behind the last input, no other process may bring a window to the front, in milliseconds.
fn foreground_lock() -> Result<u32> {
    let mut time = 0_u32;
    // SAFETY: this question's answer is one 32-bit number, and its place is this function's own and lives through the call. The
    // last 0 says that nothing is changed.
    let told = unsafe { system_parameters(FOREGROUND_LOCK, 0, (&raw mut time).cast(), 0) };
    if told == 0 {
        return Err(format!("no answer: {}", io::Error::last_os_error()));
    }
    Ok(time)
}

/// The window with this title, or null.
fn found(title: &str) -> Handle {
    let title = wide(title);
    // SAFETY: the title ends with a zero and lives through the call. A null class means any.
    unsafe { find_window(ptr::null(), title.as_ptr()) }
}

/// A window of this thread's, which goes with this.
struct Window(Handle);

impl Window {
    fn open(title: &str) -> Result<Window> {
        let (class, title) = (wide("STATIC"), wide(title));
        // SAFETY: both texts end with a zero and live through the call. The class is one that Windows itself has for every
        // process. Null is right for the parent, the menu, the module and the value.
        let window = unsafe {
            create_window(
                0,
                class.as_ptr(),
                title.as_ptr(),
                VISIBLE_WINDOW,
                100,
                100,
                320,
                200,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if window.is_null() {
            return Err(format!("no window: {}", io::Error::last_os_error()));
        }
        Ok(Window(window))
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        destroy_window(self.0);
    }
}

/// Gives this thread's windows what has come for them. Without that none of them answers Windows.
fn answer_messages() {
    let mut message = Message {
        window: ptr::null_mut(),
        message: 0,
        word: 0,
        long: 0,
        time: 0,
        x: 0,
        y: 0,
        private: 0,
    };
    // SAFETY: the place is this function's own and lives through the call.
    while unsafe { peek_message(&raw mut message, ptr::null_mut(), 0, 0, REMOVE) } != 0 {
        // SAFETY: the call above filled it in, and it lives through this one.
        unsafe { dispatch_message(&raw const message) };
    }
}

/// Whether `holds` does before `limit` is over. This thread's windows go on answering.
fn within(limit: Duration, mut holds: impl FnMut() -> bool) -> bool {
    let from = Instant::now();
    loop {
        answer_messages();
        if holds() {
            return true;
        }
        if from.elapsed() >= limit {
            return false;
        }
        thread::sleep(LOOKS);
    }
}

/// The other process, with a window of its own. It ends with this.
struct Other {
    process: Child,
    window: Handle,
}

impl Other {
    fn start(title: &str) -> Result<Other> {
        let itself = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
        let mut process = Command::new(itself)
            .args([
                "--exact",
                "the_other_process",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(TITLE, title)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("the other process: {e}"))?;
        let Some(said) = process.stdout.take() else {
            return Err("the other process has no output".to_owned());
        };
        let (to, lines) = mpsc::channel();
        // It ends with the other process, whose output ends then.
        thread::spawn(move || {
            for line in BufReader::new(said).lines().map_while(io::Result::ok) {
                let number = line.split_once(OPENED).map(|(_, number)| number.to_owned());
                if let Some(number) = number
                    && to.send(number).is_err()
                {
                    return;
                }
            }
        });
        let mut other = Other {
            process,
            window: ptr::null_mut(),
        };
        let mut number = None;
        within(OTHER, || {
            number = lines.try_recv().ok();
            number.is_some()
        });
        let number: usize = number
            .ok_or("the other process said no window within its limit")?
            .trim()
            .parse()
            .map_err(|e| format!("the other window's number: {e}"))?;
        other.window = ptr::without_provenance_mut(number);
        Ok(other)
    }

    /// Tells it to end, and waits until it has.
    fn end(mut self) -> Result {
        drop(self.process.stdin.take());
        let mut ended = None;
        within(OTHER, || {
            ended = self.process.try_wait().ok().flatten();
            ended.is_some()
        });
        match ended {
            Some(status) if status.success() => Ok(()),
            Some(status) => Err(format!("the other process ended with {status}")),
            None => Err("the other process did not end within its limit".to_owned()),
        }
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        // It may have ended already.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// Prints one line of the look's.
fn say(line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "the look: {line}");
    let _ = out.flush();
}

/// `yes` or `no`.
fn word(yes: bool) -> &'static str {
    if yes { "yes" } else { "no" }
}

/// The look. Each answer has a line of its own, and the last line has them together.
#[test]
fn the_runner_says_whether_a_window_comes_to_the_front() -> Result {
    let own = std::process::id();
    let [title_a, title_b, nobodys] =
        ["a", "b", "nobody"].map(|one| format!("look-425-{one}-{own}"));

    say(&format!(
        "1, its session: {}",
        session().map_or_else(|e| e, |number| number.to_string())
    ));

    let station = name_of(window_station());
    let interactive = station.as_deref() == Ok("WinSta0");
    say(&format!(
        "2, the interactive window station: {}, {}",
        word(interactive),
        station.unwrap_or_else(|e| e)
    ));

    let desktop = desktop_of(current_thread());
    let typed = gets_input(desktop);
    let gets = typed == Ok(true);
    say(&format!(
        "3, its desktop gets what is typed: {}, {}",
        word(gets),
        name_of(desktop).unwrap_or_else(|e| e)
    ));

    // The control: a title that no window has.
    if !found(&nobodys).is_null() {
        return Err("NOT RUN: a window was found that nobody has opened".to_owned());
    }

    let b = match Window::open(&title_b) {
        Ok(window) => window,
        Err(e) => {
            say(&format!("4, a window of its own is found: no, {e}"));
            say("5 and 6 are not asked");
            return Ok(());
        }
    };
    let other = Other::start(&title_a)?;
    let a = other.window;
    let found_b = found(&title_b) == b.0;
    let found_a = !a.is_null() && found(&title_a) == a;
    say(&format!(
        "4, a window is found by its title: its own {}, the other process's {}",
        word(found_b),
        word(found_a)
    ));

    let who = |window: Handle| {
        if window.is_null() {
            "nobody"
        } else if window == a {
            "A"
        } else if window == b.0 {
            "B"
        } else {
            "another"
        }
    };
    let mut came = Vec::new();
    for (case, asked, name) in [("5a", b.0, "B"), ("5b", a, "A"), ("5c", b.0, "B")] {
        let before = who(foreground());
        let said = set_foreground(asked) != 0;
        let comes = within(COMES, || foreground() == asked);
        say(&format!(
            "{case}, {before} was in front, and {name} was asked for: {}; Windows said {}, and {} is in front",
            word(comes),
            word(said),
            who(foreground())
        ));
        came.push(format!("{case} {}", word(comes)));
    }

    say(&format!(
        "6, how long a window is kept in front behind the last input: {}",
        foreground_lock().map_or_else(|e| e, |time| format!("{time} ms"))
    ));
    say(&format!(
        "all together: 2 {}, 3 {}, 4 {}, {}",
        word(interactive),
        word(gets),
        word(found_b && found_a),
        came.join(", ")
    ));

    other.end()?;
    drop(b);
    for title in [&title_a, &title_b] {
        if !within(COMES, || found(title).is_null()) {
            return Err(format!("the window {title} stayed"));
        }
    }
    Ok(())
}

/// The other process: one window, until its input ends.
#[test]
#[ignore = "the look starts it, as a process of its own"]
fn the_other_process() -> Result {
    static OVER: AtomicBool = AtomicBool::new(false);
    let title = std::env::var(TITLE).map_err(|e| format!("its title: {e}"))?;
    let window = Window::open(&title)?;
    say(&format!("{OPENED}{}", window.0.addr()));
    // It waits for the end of the input, and ends with this process.
    thread::spawn(|| {
        let _ = io::stdin().read_to_end(&mut Vec::new());
        OVER.store(true, Ordering::Release);
    });
    if within(STAYS, || OVER.load(Ordering::Acquire)) {
        Ok(())
    } else {
        Err("nobody told it to end".to_owned())
    }
}
