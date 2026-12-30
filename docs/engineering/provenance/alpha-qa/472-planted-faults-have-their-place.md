# TASKS item 472: each planted fault has its place in the kernel, and a host test keeps it

- **Files:** `src/plant.rs`: the anchor that seven plants share, the lines that they put in, `check`, and tests; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-30
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-30 (macOS, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, on a draft of this change with
  the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 305 tests, 296 of the library and 9 of `tests/`, and Clippy had no
    complaint. No older test changed. By the new host test, each of the nine planted faults had its place in that checkout's kernel
  - **Faults planted in the change itself:** 8, in 8 runs, each caught as forecast. Two are in the seven plants' own lines: the old words of
    the anchor, and a name that the kernel doesn't have. The host test of this checkout caught both. Three are in `check` and three in the
    two functions that find the names for it, and the test on the made-up kernel caught all six. The same tests passed without a fault right
    before and right after these runs.
  - **No planted copy** has been built or started with these lines yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** Seven of the tool's nine planted faults share one line of the kernel, the head of `Tally::record`. TASKS item 430
changed it on 2026-12-27: a check gives an answer there in place of a yes or no. Since then none of the seven had a place. The tool refuses
such a fault by its name, and `plant --check` would have said so, but nobody had to run it.

**The mend.** The seven have the line as it is now. Five of them make a check fail, and put `Answer::Failed` in place of whatever the check
answered, so none can turn into a check that had nothing to test. Two faults still go together at one place.

**A host test asks the same function of its own checkout.** So a change of the kernel that takes a fault's place away fails in that change.
Its controls go through the same function, on a made-up kernel: everything in its place, the anchor's words twice, the anchor's words gone,
and one name gone.

**The names are looked for too.** A check that is renamed leaves the anchor where it was, and the planted copy then doesn't build. So each
path into a type that a planted line names, such as `Proof::Raster`, must stand in the kernel's code. It is looked for as a whole path and
outside comments, and not by the words that a page shows.

**What it can't see:** that a path stands only in a piece of text or in code that isn't built, that the name of a static or a function is
gone, that a planted copy builds, and that its fault is seen. All nine are built and started before QA's list for Alpha 2 begins.
