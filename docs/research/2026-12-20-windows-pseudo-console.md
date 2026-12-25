# A Windows pseudo console for `cargo xtask package-ctrl-c` (TASKS items 400 and 416, 2026-12-20)

Read on 2026-12-20 (UTC) for lane C2's crate `pseudo-console`, on the coordinating session's word and, for the one constant, the Founder session's. Seven documentation-only subagents, one for each read below, read the pages in memory. They downloaded nothing, saved no file, and carried over no code. Page 16's sample was neither read into this note nor used. This note is in the project's words. A page's date is the "last updated" date it shows. Reads 8 to 10, at the end, were added on 2026-12-22, each by one more subagent. Read 11, which lane C2 did itself, and what CI showed were added on 2026-12-23, for TASKS item 416. "The probe" is a program that ran on control branches and is not in the repository.

## The pages

**Read 1 (about 12:06Z).** All 17 pages answered with no redirect.

| # | Page | URL | Updated |
|---|---|---|---|
| 1 | CreatePseudoConsole | https://learn.microsoft.com/en-us/windows/console/createpseudoconsole | 2024-02-23 |
| 2 | ClosePseudoConsole | https://learn.microsoft.com/en-us/windows/console/closepseudoconsole | 2025-07-09 |
| 3 | COORD | https://learn.microsoft.com/en-us/windows/console/coord-str | 2020-10-29 |
| 4 | CreatePipe | https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-createpipe | 2024-11-20 |
| 5 | InitializeProcThreadAttributeList | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-initializeprocthreadattributelist | 2025-07-01 |
| 6 | UpdateProcThreadAttribute | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute | 2025-07-01 |
| 7 | DeleteProcThreadAttributeList | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-deleteprocthreadattributelist | 2025-08-27 |
| 8 | CreateProcessW | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw | 2025-07-01 |
| 9 | STARTUPINFOEXW | https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-startupinfoexw | 2024-11-20 |
| 10 | STARTUPINFOW | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-startupinfow | 2024-11-20 |
| 11 | PROCESS_INFORMATION | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/ns-processthreadsapi-process_information | 2024-02-22 |
| 12 | Process Creation Flags | https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags | 2025-07-16 |
| 13 | WaitForSingleObject | https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject | 2024-11-20 |
| 14 | GetExitCodeProcess | https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getexitcodeprocess | 2025-07-01 |
| 15 | CloseHandle | https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-closehandle | 2024-02-22 |
| 16 | Creating a Pseudoconsole session | https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session | 2025-08-05 |
| 17 | CTRL+C and CTRL+BREAK Signals | https://learn.microsoft.com/en-us/windows/console/ctrl-c-and-ctrl-break-signals | 2025-08-05 |

**Read 2 (about 12:10Z).**
- The Requirements tables of pages 1, 2, 4, 5, 6, 7, 8, 13, 14 and 15.
- "Windows Data Types", https://learn.microsoft.com/en-us/windows/win32/winprog/windows-data-types (updated 2026-11-06).

**Read 3 (about 12:11Z).** One constant's value, from Microsoft's documentation of its `windows` crate, version 0.62.2:
- https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/System/Threading/constant.PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE.html
- The page names no header or metadata as the value's source.

## What the crate rests on

- **Where the functions live:** every function used is in Kernel32.dll (import library Kernel32.lib).
- **The pseudo console** needs Windows 10 1809 or Windows Server 2019, for desktop applications (pages 1 and 2).
- **The calls in order** (page 16):
  - two pipe pairs for synchronous I/O;
  - the pseudo console, given the input pipe's read end and the output pipe's write end;
  - a process attribute list sized by a first call that fails by design, then made, then given the pseudo console's attribute;
  - the process, created with the extended start-up information;
  - input written to the input pipe's write end, output read from the output pipe's read end;
  - the pseudo console closed at the end.
- **Handles:**
  - once the process exists, the host closes the pipe ends it gave the pseudo console, so that a closed channel is seen as one (page 16);
  - the process's and its thread's handles are closed once (pages 11, 15);
  - the attribute list is deleted when it is no longer needed, and its attribute's value must stay valid until then (pages 6, 7).
- **Reading and closing:**
  - each channel is served on a thread of its own, since one thread for both can deadlock (page 16);
  - closing the pseudo console ends its client and the client's own children, and its last output must be drained;
  - before Windows 11 24H2 (build 26100), closing waits until the clients have gone, unless the output pipe is closed first or read on another thread (pages 2 and 16).
- **Ctrl+C:**
  - a creation flag for a new process group turns Ctrl+C off for the new process, so it is not used (pages 8, 12);
  - by default Ctrl+C is a signal to every process attached to the console, not input (page 17).
  - **No page says what a 0x03 written to the pseudo console's input becomes.** Page 1 says only that control keys arrive as VT input. That is what the probe shows.
- **The streams** are UTF-8, with VT sequences in the output (page 1).
- **Values given by the pages:**
  - EXTENDED_STARTUPINFO_PRESENT is 0x00080000 (page 12);
  - WAIT_OBJECT_0 is 0, WAIT_TIMEOUT 0x102 and WAIT_FAILED 0xFFFFFFFF (page 13);
  - STILL_ACTIVE is 259 (page 14);
  - CreatePseudoConsole's flags take 0 (page 1);
  - PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE is 131094, given as u32 (read 3). It is passed widened to DWORD_PTR, the parameter's type (page 6).
- **Types** ("Windows Data Types"):
  - HANDLE is a pointer to void;
  - DWORD is 32-bit unsigned;
  - BOOL is int;
  - SHORT is 16-bit signed;
  - HRESULT is a 32-bit signed LONG;
  - WORD is 16-bit unsigned;
  - LPWSTR is a pointer to 16-bit characters;
  - LPBYTE is a pointer to BYTE;
  - SIZE_T and DWORD_PTR are ULONG_PTR.
  - The attribute list is the caller's buffer of the size the first call gives, passed by its address (page 5).
- **Read 4 (about 12:12Z), "Windows Data Types" again:**
  - ULONG_PTR is an unsigned LONG_PTR: an unsigned 64-bit integer in a 64-bit build, and an unsigned long otherwise. So SIZE_T and DWORD_PTR are 64-bit unsigned on x86-64;
  - LONG is a 32-bit signed integer;
  - BYTE is 8 bits, unsigned;
  - WCHAR is a 16-bit Unicode character;
  - PVOID is a pointer to any type.
- **Read 5 (about 12:13Z), on the Founder session's word:** HPCON is a transparent wrapper of one signed pointer-sized integer, `isize`.
  - The source is the `windows` crate 0.62.2's page for it, https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/System/Console/struct.HPCON.html.
  - Its size is not stated there; as an `isize` it is 8 bytes on x86-64.
- **Read 6 (about 12:14Z), page 10 again:** STARTUPINFOW's 18 members, in order, with their types, as the crate's `StartupInfoW` has them.
  - The page's member text gives no types, so they were taken from the page's own syntax listing, by name only.
- **How the pseudo console is given to the attribute:** the pages are not plain.
  - Page 6 says the attribute's value is given by a pointer to it.
  - Page 16 says the attribute is given the pseudo console's handle and its size.
  - So the crate offered both forms at first. The probe's first round tried page 16's form first, and page 6's only if page 16's did not reach the child. Neither child's word came out of the pseudo console (Windows job 157264971985, at `10ac1094`, 2026-12-22). The second round gave each form in starts of its own, after a start that was given none, each with three settings of the standard handles (read 8). Page 16's form reached the child. With the standard handles named and null, its standard output and input went to the pseudo console too; with none named, they stayed the job's. Page 6's form did not reach the child, which ended in 4 ms with 0xc0000142 (Windows job 157288268804, at `013a3601`, 2026-12-22). This is shown by CI, not documented. Since TASKS item 416 the crate has page 16's form alone, with the three standard handles named and null.
- **Read 7 (about 12:20Z):** "Common HRESULT Values", https://learn.microsoft.com/en-us/windows/win32/seccrypto/common-hresult-values (updated 2025-07-10), gives S_OK as 0x00000000, "Operation successful".

## Read 8 (2026-12-22, about 01:34Z): the standard handles

On the coordinating session's word, after the probe's first round. One more documentation-only subagent read three pages, on the same terms, and all three answered with no redirect:
- **page 18,** GetStdHandle, https://learn.microsoft.com/en-us/windows/console/getstdhandle (updated 2021-12-30);
- **page 19,** Creation of a Console, https://learn.microsoft.com/en-us/windows/console/creation-of-a-console (updated 2025-08-05);
- **page 10,** STARTUPINFOW, again.

**The question:** which standard input, output and error a process gets when it is attached to a console and its parent's are redirected. **No page answers it for a pseudo console, and none of the three mentions one.** What they say:
- **Page 18:**
  - on attaching to a new console, the standard handles are always replaced with console handles, unless STARTF_USESTDHANDLES was given when the process was created;
  - a standard handle that is null, or looks like a console pseudohandle, is replaced with a console handle, with no case named;
  - it does not say whether a process created already attached counts as attaching, or what becomes of a handle that is a pipe or a file;
  - a process whose standard handles are redirected can still open its console by the names CONIN$ and CONOUT$ with CreateFile. The page gives no access rights for that.
- **Page 19:** without a flag for a new console, a process shares its parent's.
- **Page 10:**
  - STARTF_USESTDHANDLES is 0x00000100. With it, the structure's three handle members are the process's standard handles, they must be inheritable, and `bInheritHandles` must be TRUE;
  - without it, they default to the keyboard buffer and the console window's buffer;
  - it does not say whether a member may be null with the flag set.

## Read 9 (2026-12-22, about 02:29Z): who ignores Ctrl+C

On the coordinating session's word, after the probe's second round. One more documentation-only subagent read pages 17, 8 and 12 again. All three answered with no redirect.
- A process ignores Ctrl+C after `SetConsoleCtrlHandler` with no handler and TRUE, and its children inherit that. With FALSE it takes Ctrl+C again (page 17).
- When a console's `ENABLE_PROCESSED_INPUT` mode is off, Ctrl+C is plain input, and no handler is called (page 17).
- A new process group has Ctrl+C turned off for itself and its descendants (pages 8 and 12). The crate doesn't ask for one.
- None of the three says how to ask whether a process ignores Ctrl+C, and none mentions a pseudo console.

## Read 10 (2026-12-22, about 02:36Z): the handler and the input mode

On the same terms, one more subagent read three pages. All three answered at the exact address. Their dates are the pages' own metadata, since their text gives none:
- **page 20,** SetConsoleCtrlHandler, https://learn.microsoft.com/en-us/windows/console/setconsolectrlhandler (updated 2021-12-30);
- **page 21,** HandlerRoutine, https://learn.microsoft.com/en-us/windows/console/handlerroutine (updated 2024-02-23);
- **page 22,** GetConsoleMode, https://learn.microsoft.com/en-us/windows/console/getconsolemode (updated 2026-11-09).

What they say:
- **Page 20:**
  - a handler with TRUE is added, and with FALSE removed. No handler with TRUE makes the process ignore Ctrl+C, which its children inherit; with FALSE it takes Ctrl+C again;
  - the answer is a BOOL, and zero is a failure whose code GetLastError gives;
  - handlers are called last added first, until one returns TRUE. If none does, the default one ends the process;
  - attaching to, making or leaving a console removes the handlers;
  - it is in Kernel32.dll.
- **Page 21:**
  - a handler takes the signal's number: 0 for Ctrl+C, 1 for Ctrl+Break, 2 for the console's closing;
  - TRUE means it handled the signal, and FALSE passes it on;
  - Windows makes a new thread in the process to run it, and Ctrl+C has no time limit.
- **Page 22:**
  - the handle is a console input's or a screen buffer's, with read access;
  - `ENABLE_PROCESSED_INPUT` is 0x0001. With it, Ctrl+C goes to the system and not into the input.
  - the rest of it is in read 11.

**What they don't say:** whether a process's own handler is called while it ignores Ctrl+C (page 20 lists ignoring among the ways that keep handlers from being called); how to ask whether a process ignores it; and anything about a pseudo console.

## Read 11 (2026-12-22, about 09:45Z): page 22 again

On the coordinating session's word, before the crate landed. Page 22 answered at its address. It gives the same date as before.
- **It says:**
  - the function is in Kernel32.dll;
  - an answer that isn't zero is success. Zero is a failure, whose code GetLastError gives;
  - the handle needs the right to read, `GENERIC_READ`;
  - the flags have one meaning for an input buffer's handle, and another for a screen buffer's.
- **It doesn't say:**
  - that a handle which is not a console's gives a failure. The crate takes zero for a failure whatever the handle was, so nothing rests on it;
  - whether the call keeps the handle. The crate's note on safety says only what the page does.

## What CI showed and no page says

All of it on GitHub's Windows Server 2025, in a console that a program held. None of it was tried on a desktop Windows.
- **A 0x03 written to the pseudo console's input is Ctrl+C,** if the program in it takes Ctrl+C. The runner's own processes pass on that it is ignored, so at first nothing happened. After `SetConsoleCtrlHandler` with no handler and FALSE, in the process that starts the console's program, each of six starts got it (run 51003814917, 2026-12-22).
- **`cmd.exe` can ask its question about a batch file more than once** for one Ctrl+C, two to four times in those starts. A console can also draw it again in part, without its first letter (run 51016801894, 2026-12-22).
- **A control sequence can stand behind that question,** and is no character of its row: ESC `[?9001l` did (the same run).
- **Page 16's form of the attribute** is the one that reaches the program (above, under "How the pseudo console is given to the attribute").
