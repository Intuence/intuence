# TASKS item 428: alpha-qa takes the start file's words from the start file itself

- **Files:** `src/start_sh.rs` (new, for tests alone); `src/groups.rs`: `told_of_leaving`, the constants with the start file's
  sentences, and the tests; `src/status.rs`: the tests alone; `src/lib.rs`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged. The tests read `developer-tools/alpha-package/src/start.sh` of the tree that is tested
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in a throwaway
  copy of this tree, on the code as it is here. It started no machine
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 136 unit tests pass
  - **Its conditions:** 39 changes, one at a time, 13 of them to `start.sh` alone. Each makes the test fail that is for it, with
    the words that were written down before. The 67 changes for the rule on a start's status and the 16 for a second start, which
    are older, are caught as before
  - **Real starts:** none. One on a package with TASKS item 428's start file has to show page 1's test
  - **Not tried:** Linux; Windows; the start file for Windows, whose sentences nothing here holds
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** TASKS item 428 moved the question "Did it end by itself" to the starts without a window. The test of Control and C
on page 1 looked for it in a full screen, so it would have failed a start file that is right. No unit test could show that: each
held this tool against a terminal that somebody had made up.

**What page 1's test asks for now:** the row "Stopped.", that there is no result, that leaving is no fault, and which file to keep.
It must not say that nothing was started, since a machine ran.

**A made-up terminal has the start file's own rows.** Each row of it must stand in `start.sh` as it is spelled there. One that
doesn't ends the test. 10 of the 27 made-up terminals of the status rule had other words before.

**Every sentence that this tool looks for is held against `start.sh`.** A test reads the searches from the tool's own code. A
search has its sentence in quotation marks or by a name, and the test has a table of those names, in the code's order. So a new
search by a name fails until somebody has written down what it takes. The sentence on not having started needed that most: page 1's
test asks that it is NOT there, so no real start would show that the start file says it in other words.

**Three sentences are held as whole rows.** One of them stands inside another, and a search for a phrase would have found it there.

**What this does not show:**
- That the start file prints its rows one after the other, and in the case that a made-up terminal is for. Only a real start does.
- That a reason in the table is right. Where a name stands for no sentence of the start file's, the test holds that somebody wrote a
  reason down, and a reader has to judge it.
- A search that the code doesn't call by `start::`. The test doesn't see one.
- Anything about `start.cmd`, the start file for Windows. The module is compiled for macOS and Linux alone.
