# TASKS item 443: the test of the start files' rows knows the number of the machine's process

- **Files:**
  - `src/package.rs`: the table of the values that stand in the start files' rows, each with its longest length, has `$machine`, with the 10 characters that it has for an earlier start's number too.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. TASKS item 391's rule: no row of a start file is wider than a window of 80 columns.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1366 tests passed on this commit's code (`f8378885…`).
  - A run before it (`e7b8adf6…`) had failed there: the row on the process's number had a value that the table did not know. With 10 characters for it, the row would have had 80, one too many, so one word moved to the next row.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why the table has to change with `start.sh`.** The test counts each row of the start files with the longest value that can stand in it. It refuses a row with a value that has no limit in the table, since nobody would know then how wide that row can get. One of the five new rows in `start.sh`, for a QEMU that may still be running, says the number of its process, `$machine`.

**Why 10 characters.** That is the limit that the table has already for `$left`, the number of an earlier start's QEMU. Both are numbers of processes, and 10 digits hold any number that 32 bits can.
