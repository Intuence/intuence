# TASKS item 476: a start with too little memory is judged by the place where it ended

- **Files:** `src/memory.rs`, new: the four places, by the record alone, and what the terminal must say of each; `src/groups.rs`: row E5, a
  row for each place, the list of rows that rest on Control+C, and tests; `src/start.rs`: a start's last picture is kept; `src/lib.rs`;
  `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on a draft of this
  change with the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 310 tests, 301 of the library and 9 of `tests/`, and Clippy had no
    complaint. That was without TASKS item 473's change, which comes before this one.
  - **Planted faults:** 20 in this tool, each caught as forecast, from 05:18:29Z on. Seven are in which place a record names, and eleven in
    what the terminal must say there. One is in the checksum of a start file with another size, and one in the list of rows that rest on
    Control+C.
  - **The closing run without a fault was red in one test,** `a_planted_start_sh_under_script_is_found_and_signalled_alone`, from 05:20:59Z
    to 05:21:37Z: "start.sh did not end with 0". The same 301 tests had passed before the faults. TASKS item 473 looks into that test, and
    its cause is open. This change doesn't touch the test or the file that it is in. The run was not repeated.
  - **Real starts:** the group `machine` with the package of 4a2bf01a, from 06:07:58Z to 06:31:26Z: 51 starts, and all 57 rows as forecast,
    46 passed, none FAILED, 3 not run and 8 for a person. E5's 14 starts ended before anything of ours with 32 and 48 MiB, in the loader
    with 56 and 64, and in the kernel's measuring with 72 and 96.
  - **A slip in that run's script:** two of its counts of the records that were kept looked into one folder of seven, and said "not as
    forecast", 23 of 29 and 8 of 14. A later count over all of them came to 29 and 14.
  - **No whole size from 64 to 72 MiB ended at the kernel's first tables.** Beside the group's own, four more were tried once each, from
    06:50:49Z and at 08:41:04Z: 66 and 68 MiB ended in the loader, and 69 and 70 MiB in the measuring, with 52 and 53 MiB free of the 104
    that the checks need. 65, 67 and 71 were not tried: each lies between two sizes that ended at one place. So the first tables rest on
    made-up records alone. The sizes around that jump are tried again with Alpha 2's own package, which needs more memory
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** Row E5 starts the package with 64 and 96 MiB and asked for one of the kernel's two sentences on memory. With the
package of 2026-12-31 the start with 64 MiB ended before the kernel ran: the loader could not get the memory for it. The start file said so
rightly, and the row was red, both ways.

**A size doesn't say where a start ends.** A larger kernel moves the places, and so does another version of QEMU. So the record says it,
and it alone: before anything of ours ran, in the loader, at the kernel's first tables, or in the kernel's measuring. Exactly one line
names a place, and it is our last one. Otherwise the row fails and says what it found.

**The terminal must then say that place's own sentence, whole,** with the record's own figures or the loader's own line, and no other
place's words. Where nothing of ours ran, it may not name memory as the reason, since nobody can know it there.

**Six sizes in place of two,** 32, 48, 56, 64, 72 and 96 MiB, each with the memory changed behind the start file's back and in the start
file itself. No row expects a place of a size. A row of its own for each place names the starts that ended there, and is "not run" if none
did.

**The loader's lines on memory go by the rule of both start files:** a line that begins with "cannot allocate ", or one that begins with
"cannot read " and has the firmware's word for no memory in it. The words are the tool's own. The loader's line on the program's file is no
ending, since the loader goes on after it.

**Each start without a window has to end by itself now.** So a start that hangs is FAILED also where Control+C reaches no start, and E5's
two names came off the list of rows that are "not run" there.

**Limits.** A package whose loader never starts would pass the rows for the starts. It shows only in the rows for the places: one that was
"passed" in the run before and is "not run" now is read by a person first. And a new line of the loader's that begins with "cannot
allocate " counts as its ending on memory before anybody has read it.
