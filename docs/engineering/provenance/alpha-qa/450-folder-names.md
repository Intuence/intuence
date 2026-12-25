# TASKS item 450: no temporary folder's name is given twice in one process

- **Files:** `src/system.rs`: `temporary`, `numbered`; `src/leftover.rs`: its tests alone
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one turn of `cargo xtask exclusive` on 2026-12-24 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in a throwaway
  copy of this tree, on the code as it is here. It started no machine
  - **The crate:** format and Clippy with `-D warnings` clean; 142 unit tests pass, one of them new,
    `system::tests::no_temporary_folders_name_is_given_twice`
  - **Its conditions:** 6 changes, one at a time, five of them to the counter and one to the notes' names. Each makes the test fail
    that is for it, with the words that were written down before
  - **The race itself** came by itself twice, as the narrative says. No test sets it off on purpose, since it needs two tests at the
    same moment. Shown is its cause, a name that is given again
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The fault.** The tool took the lowest number that was free for each new temporary folder. So a name that one part of the process had
just given back went to the next one that asked. A whole `cargo xtask check` on the development computer failed by it twice. Each time
two tests of `leftover::tests` ran side by side and had the same folder, and one of them removed the other's: on 2026-12-23
`alpha-qa-21633-start-3`, and on 2026-12-24 `alpha-qa-92804-start-0`.

**The mend.** One counter for the whole process gives the numbers, and each try takes one, also a try that finds a folder there already.
Making the folder still has the last word, since an earlier process with the same process number can have left one. A call gives up after
1000 tries, whatever the numbers are by then.

**What it closes besides the tests.** `start::start` removes the folder of its start by its path, after `Note::done` has removed it once
already. If another start had been given that name in between, its folder would have been removed. No real run does that today: the only
two starts at once are B6's, and both ask for their folder at their beginning. With the counter it cannot happen.

**The notes** know a folder by its name, and by its device and inode numbers. The name's check takes a number of any length. Two tests
that need such a name, and make the folder or the link themselves, write a 0 before the number, which the counter never does.
