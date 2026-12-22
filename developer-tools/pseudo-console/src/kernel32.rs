//! Kernel32's declarations, types and constants that this crate uses, and nothing else (TASKS item 400).
//!
//! Each is written from Microsoft's own reference for it, read on 2026-12-20 and, for the standard handles'
//! flag and for Ctrl+C's two functions, on 2026-12-22. The pages, their dates and what each gave are in
//! `docs/research/2026-12-20-windows-pseudo-console.md`, numbered there as here.
//! No sample code was read into this file. Every function is in Kernel32.dll (each page's Requirements
//! table; TO CHECK BEFORE THIS LANDS: GetConsoleMode's), and the pseudo console's two need Windows 10 1809 or
//! Windows Server 2019 (pages 1 and 2).

use core::ffi::c_void;

/// HANDLE: a pointer to void ("Windows Data Types").
pub(crate) type Handle = *mut c_void;

/// HPCON: a transparent wrapper of one signed pointer-sized integer (the `windows` crate 0.62.2's page for
/// HPCON). Only `CreatePseudoConsole` makes one, and only `ClosePseudoConsole` and the process attribute
/// take one.
#[repr(transparent)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hpcon(pub(crate) isize);

/// COORD: X, the column, then Y, the row, each a SHORT, a 16-bit signed integer (page 3; "Windows Data
/// Types").
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Coord {
    pub(crate) x: i16,
    pub(crate) y: i16,
}

/// STARTUPINFOW's 18 members, in the page's order and with its types (page 10): DWORD is 32-bit
/// unsigned, WORD 16-bit unsigned, LPWSTR a pointer to 16-bit characters, LPBYTE a pointer to a byte, and
/// HANDLE a pointer ("Windows Data Types"). This crate sets `cb` and `flags`, and leaves the rest zero or
/// null.
#[repr(C)]
pub(crate) struct StartupInfoW {
    pub(crate) cb: u32,
    pub(crate) reserved: *mut u16,
    pub(crate) desktop: *mut u16,
    pub(crate) title: *mut u16,
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) x_size: u32,
    pub(crate) y_size: u32,
    pub(crate) x_count_chars: u32,
    pub(crate) y_count_chars: u32,
    pub(crate) fill_attribute: u32,
    pub(crate) flags: u32,
    pub(crate) show_window: u16,
    pub(crate) reserved2_size: u16,
    pub(crate) reserved2: *mut u8,
    pub(crate) std_input: Handle,
    pub(crate) std_output: Handle,
    pub(crate) std_error: Handle,
}

/// STARTUPINFOEXW: the start-up information, then the address of a process attribute list (page 9).
/// `cb` is set to this structure's size when it is given as one (page 9), and to its first member's when the
/// process gets no list.
#[repr(C)]
pub(crate) struct StartupInfoExW {
    pub(crate) startup_info: StartupInfoW,
    pub(crate) attribute_list: *mut c_void,
}

/// PROCESS_INFORMATION: the new process's handle and its first thread's, then their numbers, each a DWORD
/// (page 11).
#[repr(C)]
pub(crate) struct ProcessInformation {
    pub(crate) process: Handle,
    pub(crate) thread: Handle,
    pub(crate) process_id: u32,
    pub(crate) thread_id: u32,
}

/// PHANDLER_ROUTINE: a function of the process's own that takes a DWORD, the signal's number, and returns a
/// BOOL: TRUE if it handled the signal, FALSE to pass it to the next handler (page 21). It is declared WINAPI
/// there, which is this crate's `extern "system"`. Every one this crate gives is a safe function.
pub(crate) type HandlerRoutine = extern "system" fn(u32) -> i32;

/// The creation flag that says `lpStartupInfo` is a STARTUPINFOEX (page 12).
pub(crate) const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;

/// The start-up information's flag that names the process's standard handles by its three handle members, and
/// asks that they be inheritable and that handles be inherited (page 10, read 8).
pub(crate) const STARTF_USESTDHANDLES: u32 = 0x0000_0100;

/// The process attribute that gives the new process a pseudo console: 131094, given as a u32 on the
/// `windows` crate 0.62.2's page for it (read 3), and passed as a DWORD_PTR, the parameter's type (page 6),
/// which is a ULONG_PTR, an unsigned 64-bit integer in a 64-bit build ("Windows Data Types").
pub(crate) const PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE: usize = 131_094;

/// WaitForSingleObject's answers (page 13).
pub(crate) const WAIT_OBJECT_0: u32 = 0x0000_0000;
pub(crate) const WAIT_TIMEOUT: u32 = 0x0000_0102;

/// CreatePseudoConsole's success (page 1), an HRESULT, a 32-bit signed integer ("Windows Data Types"):
/// 0x00000000, "Common HRESULT Values" (read 7).
pub(crate) const S_OK: i32 = 0x0000_0000;

/// The signal's number for Ctrl+C, as a handler is given it (page 21).
pub(crate) const CTRL_C_EVENT: u32 = 0;

/// The input mode with which Ctrl+C goes to the system and is not put in the console's input (page 22).
pub(crate) const ENABLE_PROCESSED_INPUT: u32 = 0x0001;

// Each function is declared under a Rust name of this crate's, linked to Kernel32's own name by
// `link_name`, which is the name each page gives.
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Page 1: the size, the input's read end, the output's write end, flags (0), and where the pseudo
    /// console's handle goes. An HRESULT: S_OK on success.
    #[link_name = "CreatePseudoConsole"]
    pub(crate) fn create_pseudo_console(
        size: Coord,
        input: Handle,
        output: Handle,
        flags: u32,
        console: *mut Hpcon,
    ) -> i32;

    /// Page 2: ends the pseudo console and its clients. No return value.
    #[link_name = "ClosePseudoConsole"]
    pub(crate) fn close_pseudo_console(console: Hpcon);

    /// Page 4: the read end, the write end, the attributes (null: neither inheritable) and a size (0: the
    /// default). Nonzero on success; on failure, GetLastError's code.
    #[link_name = "CreatePipe"]
    pub(crate) fn create_pipe(
        read: *mut Handle,
        write: *mut Handle,
        attributes: *mut c_void,
        size: u32,
    ) -> i32;

    /// Page 5: the list (null to ask its size), the number of attributes, flags (0), and the size in
    /// bytes, in and out. Nonzero on success.
    #[link_name = "InitializeProcThreadAttributeList"]
    pub(crate) fn initialize_proc_thread_attribute_list(
        list: *mut c_void,
        count: u32,
        flags: u32,
        size: *mut usize,
    ) -> i32;

    /// Page 6: the list, flags (0), the attribute's key, its value, the value's size, and two reserved
    /// pointers that must be null. Nonzero on success.
    #[link_name = "UpdateProcThreadAttribute"]
    pub(crate) fn update_proc_thread_attribute(
        list: *mut c_void,
        flags: u32,
        attribute: usize,
        value: *const c_void,
        value_size: usize,
        previous_value: *mut c_void,
        return_size: *mut usize,
    ) -> i32;

    /// Page 7: releases a list that InitializeProcThreadAttributeList made. No return value.
    #[link_name = "DeleteProcThreadAttributeList"]
    pub(crate) fn delete_proc_thread_attribute_list(list: *mut c_void);

    /// Page 8: the module (null: the command line names it), the command line (writable), two security
    /// attributes (null), whether handles are inherited, the creation flags, the environment (null: the
    /// caller's), the working directory (null: the caller's), the start-up information and where the
    /// process's information goes. Nonzero on success.
    #[link_name = "CreateProcessW"]
    pub(crate) fn create_process_w(
        application: *const u16,
        command_line: *mut u16,
        process_attributes: *const c_void,
        thread_attributes: *const c_void,
        inherit_handles: i32,
        creation_flags: u32,
        environment: *const c_void,
        current_directory: *const u16,
        startup_info: *const StartupInfoW,
        process_information: *mut ProcessInformation,
    ) -> i32;

    /// Page 13: a handle and a time in milliseconds. WAIT_OBJECT_0, WAIT_TIMEOUT or WAIT_FAILED.
    #[link_name = "WaitForSingleObject"]
    pub(crate) fn wait_for_single_object(handle: Handle, milliseconds: u32) -> u32;

    /// Page 14: a process's handle and where its exit code goes. Nonzero on success.
    #[link_name = "GetExitCodeProcess"]
    pub(crate) fn get_exit_code_process(process: Handle, exit_code: *mut u32) -> i32;

    /// Page 20: a handler, and whether it is added (TRUE) or removed (FALSE). With no handler (null), TRUE makes
    /// this process ignore Ctrl+C, which its children inherit, and FALSE makes it take Ctrl+C again. Nonzero on
    /// success; on failure, GetLastError's code.
    #[link_name = "SetConsoleCtrlHandler"]
    pub(crate) fn set_console_ctrl_handler(handler: Option<HandlerRoutine>, add: i32) -> i32;

    /// Page 22: a handle to a console's input or screen buffer, with read access, and where its mode goes.
    /// TO CHECK BEFORE THIS LANDS, with the DLL's name above: that it is nonzero on success, that a failure's code
    /// is GetLastError's, and that a handle which is not a console's is a failure.
    #[link_name = "GetConsoleMode"]
    pub(crate) fn get_console_mode(console: Handle, mode: *mut u32) -> i32;
}
