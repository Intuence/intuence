# TASKS item 425: the files that QEMU is given, and every byte that a start prints

- **Files:** `src/printed.rs` (new); `src/host_checks.rs`: `elsewhere`, `leads_out`, `open_files`, `files` and `where_they_lie`;
  `src/groups.rs`: `Context::hold` (before: `hold_status`), `open_files`, H2 in `host_safety`, and H4's row at a run's end;
  `src/start.rs`: `Seen::printed` and `Seen::open_files`; `src/lib.rs`; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged. The tool runs the system's `lsof` once more in each start whose page 1 it reads
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0 with
  its software processor), on the code as it is here.
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 139 tests pass, 9 of them new here and checked by
    name.
  - **Its conditions:** 42 changes to the code, one at a time in a copy. The planned test caught each of the 42, with the planned
    words.
  - **Real starts:** the groups `start` and `fullscreen` on two files, 12 starts each, none of them in a window on the screen. On the
    published Alpha 1 (`22b4106f…`) H2 fails, as it must, and names `edk2-x86_64-code.fd` alone. On a trial package with the start
    file of TASKS items 390, 391 and 424 H2 passes. H4 passes on both, with 9966 and 9969 bytes. `wc` and `tr`, which know nothing
    of this tool, find the same number of bytes in the kept terminals, and no other byte but the two backspaces of the ended input.
    Every other row had the outcome that was planned for it.
  - **The trial package is not what goes into Alpha 2.** So H2's pass is shown for that one file, and has to be shown again on
    Alpha 2's own.
  - **The look at what QEMU itself had open,** without a window: 38 files and folders with Alpha 1's file, and 37 with the trial
    package. 29 of them are the system's and of installed programs each time. Elsewhere lay one file, with Alpha 1's alone: the
    terminal that this tool keeps of the start, which that start file hands on to QEMU.
  - **Not tried:** the look at QEMU's files with a window on the screen; both tests on Linux; a real start that prints another byte
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** Since TASKS item 390 the start file gives QEMU no file from outside the package's folder: it copies the firmware's code
there first, since QEMU's own lines name the files that it is given, and such a name can hold the person's. H2 still allowed QEMU's
own folder, so it would not have seen that copy get lost.

**H2 knows no list of options.** The first form looked behind `file=`, `file:`, `tftp=` and `fat:` alone. A file behind any other
option passed. Now every argument is parted at `,`, `=`, `:` and `"`, and each part counts. That can give a false alarm. A file from
elsewhere could pass only if its name came after some other sign.

**A result never has the folder.** The words of the first form had the whole name of a file, and the whole argument where it had
`host=`. Both can say who the person is or where they are.

**What QEMU opens by itself is only a look.** Its libraries, its fonts and what macOS adds are no part of the package. What is usual
there has to be seen first, on macOS and on Linux, before a test can say what is wrong.

**H4 reads bytes.** The tool read a terminal as UTF-8 text before, and one byte that is not valid in it made the whole text empty.
Now that byte is one sign of the text, and H4 names it.

**No start may print nothing.** The start file prints its name, or why it refuses, before it looks for QEMU. A test ends a start
only later than that.
