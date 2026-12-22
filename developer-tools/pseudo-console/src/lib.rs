//! A Windows pseudo console for package-test (TASKS item 400).
//!
//! It starts one command inside a pseudo console, as Windows Terminal runs a shell, so that package-test
//! can type into it (Ctrl+C, then an answer) and read what a person would see. package-test uses it, and so does
//! this crate's own test, which starts the crate's one program, the Ctrl+C listener. It is never linked into the
//! system or put in the package.
//!
//! Its code is built only for a Windows target; for every other target this crate is empty. CI's Windows job
//! links and runs it. The development Mac lints it for the Windows target first, after each edit (TASKS item
//! 400's plan, v2.2, §6.4).
//!
//! Every call follows Microsoft's reference pages, listed in `docs/research/2026-12-20-windows-pseudo-console.md`
//! and numbered there as in [`kernel32`]'s notes. Each `unsafe` block holds one call or one conversion, with
//! the reason it is sound.

#![cfg(windows)]

mod kernel32;

use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};
use std::ffi::OsStr;
use std::fmt;
use std::fs::File;
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, BorrowedHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::time::Duration;

use kernel32::{Coord, Handle, Hpcon, ProcessInformation, StartupInfoExW, StartupInfoW};

/// How the pseudo console's handle is given to the process attribute.
///
/// Pages 6 and 16 do not say plainly which form the system reads: page 6 says an attribute's value is given
/// by a pointer to it, and page 16 says the pseudo console's attribute is given "the pseudo console's handle,
/// and its size". So the probe's second round gave each form in starts of its own. Page 16's form reached the
/// child, and page 6's did not (CI's Windows job 157288268804, at `013a3601`, 2026-12-22). That is shown by CI,
/// not documented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeValue {
    /// The probe's negative control: a pseudo console is made and read, and the process is not given it.
    NotGiven,
    /// Page 16's form: the handle's own value, as the attribute's value.
    HandleItself,
    /// Page 6's general rule read for this attribute: a pointer to the handle.
    PointerToHandle,
}

/// What the start-up information says of the process's standard handles.
///
/// No page read says which standard handles a process gets when it is given a pseudo console and its parent's
/// are redirected (read 8). So each setting differs from the one before it by one thing, and the probe shows
/// what each gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardHandles {
    /// STARTF_USESTDHANDLES not set, and no handle inherited.
    NotNamed,
    /// STARTF_USESTDHANDLES set with the three handles null, and no handle inherited. Page 10 asks for
    /// inheritance with that flag, so the system may refuse this one.
    NamedNull,
    /// As [`StandardHandles::NamedNull`], with inheritance, as page 10 asks. The process gets every
    /// inheritable handle of its parent's, so the parent must end it.
    NamedNullInherited,
}

/// How one start gives its process the pseudo console and the standard handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Given {
    /// The form in which the process gets the pseudo console, or that it gets none.
    pub console: AttributeValue,
    /// What the start-up information says of its standard handles.
    pub handles: StandardHandles,
}

/// One command started with a pseudo console.
///
/// Dropping it closes the output (if it was not taken), then the pseudo console, which ends the command and
/// the programs it started (page 16), then the input and the process's handle. A command started with
/// [`AttributeValue::NotGiven`] is not in the pseudo console, so closing it ends nothing: the caller does.
pub struct PseudoConsole {
    console: Option<Hpcon>,
    input: Option<File>,
    output: Option<File>,
    process: OwnedHandle,
    process_id: u32,
}

impl fmt::Debug for PseudoConsole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PseudoConsole")
            .field("process_id", &self.process_id)
            .field("input_open", &self.input.is_some())
            .field("output_held", &self.output.is_some())
            .finish()
    }
}

/// A NUL-terminated string of 16-bit characters, as the wide functions take it.
fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(Some(0)).collect()
}

/// A new pipe: its read end, then its write end, each owned, so each is closed exactly once (page 15), and
/// neither inheritable, since no attributes are given (page 4). So no child ever gets one, whatever it
/// inherits, and none can keep a pipe open that this side is reading to its end.
fn pipe() -> io::Result<(OwnedHandle, OwnedHandle)> {
    let mut read: Handle = ptr::null_mut();
    let mut write: Handle = ptr::null_mut();
    // SAFETY: page 4: both out-pointers point at this function's own locals, the attributes are null (no
    // handle is inheritable) and the size 0 asks for the default.
    let made = unsafe { kernel32::create_pipe(&mut read, &mut write, ptr::null_mut(), 0) };
    if made == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: CreatePipe succeeded, so `read` is a new handle of the pipe that nothing else owns (page 4).
    let read = unsafe { OwnedHandle::from_raw_handle(read) };
    // SAFETY: as above, for the pipe's write end.
    let write = unsafe { OwnedHandle::from_raw_handle(write) };
    Ok((read, write))
}

/// A process attribute list with room for one attribute, in a buffer of the size the first call gives
/// (page 5), aligned for any field it may hold. Deleted when dropped (page 7).
struct AttributeList {
    buffer: Vec<u64>,
}

impl AttributeList {
    fn with_one() -> io::Result<AttributeList> {
        let mut size = 0usize;
        // SAFETY: page 5: a null list asks for the size, which is written to `size`. This first call fails
        // by design, so its result is not checked here; `size` is.
        unsafe {
            kernel32::initialize_proc_thread_attribute_list(ptr::null_mut(), 1, 0, &mut size)
        };
        if size == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut buffer = vec![0u64; size.div_ceil(8)];
        let mut given = buffer.len() * 8;
        // SAFETY: page 5: the list is this buffer, at least `size` bytes, and `given` says how many.
        let made = unsafe {
            kernel32::initialize_proc_thread_attribute_list(
                buffer.as_mut_ptr().cast(),
                1,
                0,
                &mut given,
            )
        };
        if made == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(AttributeList { buffer })
    }

    fn address(&mut self) -> *mut c_void {
        self.buffer.as_mut_ptr().cast()
    }
}

impl Drop for AttributeList {
    fn drop(&mut self) {
        let list = self.address();
        // SAFETY: page 7: the list was made by InitializeProcThreadAttributeList in `with_one`, and is
        // deleted once, here, before its buffer is freed.
        unsafe { kernel32::delete_proc_thread_attribute_list(list) };
    }
}

impl PseudoConsole {
    /// Makes a pseudo console of `columns` by `rows` and starts `command_line` in `directory`, giving the
    /// process the pseudo console and its standard handles as `given` says.
    pub fn start(
        command_line: &OsStr,
        directory: &Path,
        columns: i16,
        rows: i16,
        given: Given,
    ) -> io::Result<PseudoConsole> {
        let (input_read, input_write) = pipe()?;
        let (output_read, output_write) = pipe()?;
        let mut console = Hpcon(0);
        // SAFETY: page 1: the input's read end and the output's write end are open pipes made above, the
        // flags are 0, and the handle is written to this function's own local.
        let result = unsafe {
            kernel32::create_pseudo_console(
                Coord {
                    x: columns,
                    y: rows,
                },
                input_read.as_raw_handle(),
                output_write.as_raw_handle(),
                0,
                &mut console,
            )
        };
        if result != kernel32::S_OK {
            return Err(io::Error::other(format!(
                "CreatePseudoConsole returned the HRESULT {result:#010x}"
            )));
        }
        // From here, an early return closes the output's read end and then the pseudo console, in page 2's
        // order: `Started` holds both, and is emptied only when `start` succeeds.
        let mut started = Started {
            output: Some(output_read),
            console: Some(console),
        };

        let console_value: Option<*const c_void> = match given.console {
            AttributeValue::NotGiven => None,
            AttributeValue::HandleItself => Some(console.0 as *const c_void),
            AttributeValue::PointerToHandle => Some((&raw const console).cast()),
        };
        let mut list = match console_value {
            None => None,
            Some(value) => {
                let mut list = AttributeList::with_one()?;
                // SAFETY: page 6: the list was made for one attribute, its flags are 0, the key is the
                // pseudo console's attribute (read 3), the size is the handle's, and the two reserved
                // pointers are null. Pages 6 and 16 do not say plainly whether the system reads the handle
                // itself or a pointer to it: `given` names the form, and the probe's report shows which
                // reached the child ([`AttributeValue`]). Either way the value stays valid until
                // DeleteProcThreadAttributeList (page 6): `console` lives on this stack frame, and the list
                // is dropped below, before it.
                let updated = unsafe {
                    kernel32::update_proc_thread_attribute(
                        list.address(),
                        0,
                        kernel32::PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
                        value,
                        size_of::<Hpcon>(),
                        ptr::null_mut(),
                        ptr::null_mut(),
                    )
                };
                if updated == 0 {
                    return Err(io::Error::last_os_error());
                }
                Some(list)
            }
        };

        // With a list, the start-up information is the extended one and says so (pages 9 and 12); without
        // one, it is STARTUPINFOW alone, the extended one's first member (page 10).
        let (size, creation_flags) = if list.is_some() {
            (
                size_of::<StartupInfoExW>(),
                kernel32::EXTENDED_STARTUPINFO_PRESENT,
            )
        } else {
            (size_of::<StartupInfoW>(), 0)
        };
        let (startup_flags, inherit_handles) = match given.handles {
            StandardHandles::NotNamed => (0, 0),
            StandardHandles::NamedNull => (kernel32::STARTF_USESTDHANDLES, 0),
            StandardHandles::NamedNullInherited => (kernel32::STARTF_USESTDHANDLES, 1),
        };
        let startup = StartupInfoExW {
            startup_info: StartupInfoW {
                cb: u32::try_from(size).expect("the structure's size fits a DWORD"),
                reserved: ptr::null_mut(),
                desktop: ptr::null_mut(),
                title: ptr::null_mut(),
                x: 0,
                y: 0,
                x_size: 0,
                y_size: 0,
                x_count_chars: 0,
                y_count_chars: 0,
                fill_attribute: 0,
                flags: startup_flags,
                show_window: 0,
                reserved2_size: 0,
                reserved2: ptr::null_mut(),
                std_input: ptr::null_mut(),
                std_output: ptr::null_mut(),
                std_error: ptr::null_mut(),
            },
            attribute_list: list
                .as_mut()
                .map_or(ptr::null_mut(), AttributeList::address),
        };
        let mut line = wide(command_line);
        let directory = wide(directory.as_os_str());
        let mut information = ProcessInformation {
            process: ptr::null_mut(),
            thread: ptr::null_mut(),
            process_id: 0,
            thread_id: 0,
        };
        // SAFETY: page 8: the command line is this function's own writable buffer, NUL-terminated; the
        // module, both security attributes and the environment are null; the directory is NUL-terminated;
        // and the process's information is written to this function's own local.
        // The start-up information: with a list, the flags say it is the extended one (page 12), whose `cb`
        // is its size (page 9) and whose list holds the pseudo console. Without one, the flags are 0 and
        // `cb` is STARTUPINFOW's size, so nothing past that first member is offered. The pointer is made from
        // the whole structure, not from its first member, so it may reach the list that is read past it.
        // The standard handles: all three are null in every setting, so none of this process's is named.
        // Page 10 does not say whether they may be null with STARTF_USESTDHANDLES; the system may refuse the
        // call, which is an error returned below, or give the child what the probe then shows.
        // Inheritance: only `NamedNullInherited` asks for it, and then the child gets every inheritable
        // handle of this process's. This function's four pipe ends are never among them ([`pipe`]), so the
        // child can't keep open the pipe that is read to its end. The pages do not say whether a handle that
        // CreatePseudoConsole keeps for itself is inheritable, so the caller ends the child within a bound
        // and does not wait for the reader without one.
        let created = unsafe {
            kernel32::create_process_w(
                ptr::null(),
                line.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                inherit_handles,
                creation_flags,
                ptr::null(),
                directory.as_ptr(),
                (&raw const startup).cast::<StartupInfoW>(),
                &mut information,
            )
        };
        if created == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateProcessW succeeded, so this is the new process's handle, which nothing else owns
        // and which is closed once, when the owner is dropped (page 11).
        let process = unsafe { OwnedHandle::from_raw_handle(information.process) };
        // SAFETY: as above, for the process's first thread, which this crate does not use (page 11).
        drop(unsafe { OwnedHandle::from_raw_handle(information.thread) });

        // Page 16: once the process exists, the ends given to the pseudo console are closed here, so that
        // the host sees a broken channel when the pseudo console closes its own.
        drop(input_read);
        drop(output_write);
        drop(list);

        Ok(PseudoConsole {
            console: started.console.take(),
            input: Some(File::from(input_write)),
            output: started.output.take().map(File::from),
            process,
            process_id: information.process_id,
        })
    }

    /// The process's number.
    pub fn process_id(&self) -> u32 {
        self.process_id
    }

    /// The output's read end, for a thread of its own: page 16 says each channel is served on its own
    /// thread, and page 2 that the output is read while the pseudo console closes.
    pub fn take_output(&mut self) -> Option<File> {
        self.output.take()
    }

    /// Writes `bytes` to the pseudo console's input, as if typed: 0x03 for Ctrl+C, then an answer.
    pub fn type_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        match self.input.as_mut() {
            Some(input) => input.write_all(bytes),
            None => Err(io::Error::other("the input is closed")),
        }
    }

    /// Closes the input, as "no answer" does.
    pub fn close_input(&mut self) {
        self.input = None;
    }

    /// The process's exit code once it has ended, or `None` if it has not within `bound`.
    pub fn wait(&self, bound: Duration) -> io::Result<Option<u32>> {
        // Never u32::MAX: page 13 names INFINITE without its value, so the bound stays below the largest one.
        let milliseconds = u32::try_from(bound.as_millis()).unwrap_or(u32::MAX - 1);
        // SAFETY: page 13: the process's handle is open, owned by `self`, and not closed while this waits.
        let answer =
            unsafe { kernel32::wait_for_single_object(self.process.as_raw_handle(), milliseconds) };
        match answer {
            kernel32::WAIT_TIMEOUT => Ok(None),
            kernel32::WAIT_OBJECT_0 => {
                let mut code = 0u32;
                // SAFETY: page 14: the handle is the process's, and the code is written to a local.
                let read = unsafe {
                    kernel32::get_exit_code_process(self.process.as_raw_handle(), &mut code)
                };
                if read == 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(Some(code))
            }
            _ => Err(io::Error::last_os_error()),
        }
    }
}

/// The pseudo console and its output's read end while `start` runs: both closed, the output first, if
/// `start` returns early with an error; both taken out of it when `start` succeeds.
struct Started {
    output: Option<OwnedHandle>,
    console: Option<Hpcon>,
}

impl Drop for Started {
    fn drop(&mut self) {
        // Page 2: the output is closed before the pseudo console is, since nothing reads it on this path.
        self.output = None;
        if let Some(console) = self.console.take() {
            // SAFETY: page 2: the handle came from CreatePseudoConsole and is closed once, here, on an error
            // path where no process was given it, after the output's read end was closed on the line above,
            // which is page 2's order when nothing reads the output.
            unsafe { kernel32::close_pseudo_console(console) };
        }
    }
}

impl Drop for PseudoConsole {
    fn drop(&mut self) {
        // Page 2: the output is closed before the pseudo console, unless a thread of the caller's reads it.
        self.output = None;
        if let Some(console) = self.console.take() {
            // SAFETY: page 2: the handle came from CreatePseudoConsole and is closed once, here.
            unsafe { kernel32::close_pseudo_console(console) };
        }
        self.input = None;
    }
}

/// The bit of a console's input mode that says Ctrl+C goes to the system and not into the input (page 22).
pub const PROCESSED_INPUT: u32 = kernel32::ENABLE_PROCESSED_INPUT;

/// How many Ctrl+C signals [`count_one`] has been given.
static CTRL_C_COUNT: AtomicU32 = AtomicU32::new(0);

/// The one handler this crate gives. It counts a Ctrl+C and says it is handled; it leaves every other signal to the
/// next handler, so that closing the console works as usual. It prints nothing and can't panic: Windows runs it on a
/// new thread of this process's (page 21), and it touches the count alone.
extern "system" fn count_one(signal: u32) -> i32 {
    if signal != kernel32::CTRL_C_EVENT {
        return 0;
    }
    CTRL_C_COUNT.fetch_add(1, Ordering::SeqCst);
    1
}

/// SetConsoleCtrlHandler's answer as a result: nonzero is success, and otherwise the error is GetLastError's
/// (page 20). It is called at once after the call, before anything else can change that error.
fn set(answer: i32) -> io::Result<()> {
    if answer == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Adds the handler that counts each Ctrl+C this process is given ([`ctrl_c_count`]). From then on Ctrl+C no longer
/// ends this process, since the handler says it is handled.
///
/// It is for the whole process, and it can't be undone: this crate has nothing that removes the handler. Attaching to,
/// making or leaving a console removes it (page 20).
pub fn count_ctrl_c() -> io::Result<()> {
    // SAFETY: page 20: a handler with TRUE is added. This crate is linked into programs, and never into a library that
    // can be unloaded, so `count_one` is there for as long as the process is. It has the page's shape (page 21); and it
    // is sound on any thread, since it touches one atomic alone.
    set(unsafe { kernel32::set_console_ctrl_handler(Some(count_one), 1) })
}

/// How many times Ctrl+C has reached this process since [`count_ctrl_c`].
#[must_use]
pub fn ctrl_c_count() -> u32 {
    CTRL_C_COUNT.load(Ordering::SeqCst)
}

/// Makes this process take Ctrl+C if it was ignoring it. Every child it starts afterwards inherits that (page 20).
///
/// It is for the whole process, and it can't be undone: no page read says how to ask whether Ctrl+C was ignored before,
/// so this can't put an earlier state back.
pub fn turn_ctrl_c_on() -> io::Result<()> {
    // SAFETY: page 20: no handler with FALSE restores the normal handling of Ctrl+C. No pointer is given.
    set(unsafe { kernel32::set_console_ctrl_handler(None, 0) })
}

/// Makes this process ignore Ctrl+C. Every child it starts afterwards inherits that (page 20).
///
/// It is for the whole process, and it can't be undone: no page read says how to ask whether Ctrl+C was ignored before,
/// so nothing here can put an earlier state back.
pub fn ignore_ctrl_c() -> io::Result<()> {
    // SAFETY: page 20: no handler with TRUE makes the process ignore Ctrl+C. No pointer is given.
    set(unsafe { kernel32::set_console_ctrl_handler(None, 1) })
}

/// The mode of a console's input, whose handle `input` is ([`PROCESSED_INPUT`]). A screen buffer's handle is not for
/// this: its bits mean something else.
///
/// TO CHECK BEFORE THIS LANDS, on page 22: that an answer of zero is a failure, that its error is GetLastError's, that
/// a handle which is not a console's gives one, that the call keeps no handle, and that a screen buffer's bits mean
/// something else. What the page doesn't say goes.
pub fn console_input_mode(input: BorrowedHandle<'_>) -> io::Result<u32> {
    let mut mode = 0u32;
    // SAFETY: the call keeps no handle (TO CHECK BEFORE THIS LANDS). It writes only to `mode`, this function's own
    // local (page 22). The handle is borrowed, so it isn't closed while the call runs. If it is null or not a
    // console's, the call fails, and `mode` is not used.
    let read = unsafe { kernel32::get_console_mode(input.as_raw_handle(), &mut mode) };
    if read == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(mode)
}
