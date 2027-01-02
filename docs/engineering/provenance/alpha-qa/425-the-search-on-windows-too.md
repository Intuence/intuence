# TASKS item 425: alpha-qa's search for what was typed is there on Windows too

- **Files:** `src/typed_files.rs` (new) and `tests/no_other_crate.rs` (new); `src/typed_search.rs`, `src/typed_settle.rs`,
  `src/typed_start.rs`, `src/groups.rs`, `src/options.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2027-01-01
- **Applicable specifications:** none
- **Architecture decision:** none new. TASKS item 302's contract stays as it was, and a test holds one sentence of it now: `alpha-qa`
  depends on no other crate
- **Source dependencies:** unchanged: `alpha-qa` has none. That `xtask` depends on it comes with `package-test`'s own change
- **Toolchain requirements:** unchanged. The library compiles for `x86_64-pc-windows-msvc` as well
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on 2027-01-01 on one Mac (macOS 27.3.1, Apple M1 Max, Rust 1.100.1), inside `cargo xtask exclusive`, on a draft with
  the same change. What ran on the commits themselves stands in their pull request
  - **22:59:53Z to 23:00:36Z:** Clippy with `-D warnings` clean for the whole crate. Clippy with `-D warnings` clean for the library and
    the program on Windows, from the Mac. 382 tests of the library passed, as many as before, and 11 in `tests/`, two of them new
  - **Two turns before it were red,** and both showed what was still missing. In the first one the tests didn't compile, since they
    lacked three types of the other file. In the second one Clippy complained for Windows alone: of four functions that nobody uses there,
    and of a type whose one variant is much larger than the other there. That type now says that its size costs nothing
  - **No planted fault was run** for this change. What takes the place of one in the new test is its own control, which finds the
    dependencies of other crates with the same look
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What it is for.** `cargo xtask package-test` types into the typing program on the package that it has built, and then asks whether the
record has something of what was typed. That question has an answer in `alpha-qa` already, with its own tests and its own controls. A second
search beside it would be another one to keep right. So `package-test` borrows `typed_search::search`, with the type of the word that it
takes, and nothing else of this tool. One host test of `xtask` also asks whether its word stands on this tool's list. The search has to
run on Windows too, where `alpha-qa` starts nothing.

**How the file was parted.** `typed_search.rs` had two things in it. The search takes bytes and a word, and uses nothing of the computer's.
The other half reads the files that a start wrote, leaves out what was there before the first key, and judges the start. It uses the
system's own programs, which the tool has for macOS and Linux alone. That half is `typed_files.rs` now.

**What changed in the code itself.** Who may see what: eleven more names of the search, and five helpers of its tests, can be seen by the
rest of the crate now. One loop of a test uses the tool's table of keys, and is left out off macOS and Linux, where that table isn't. Every
other line of code was moved as it stood, and only comments and `use` lines follow the parting. The 26 tests of the old file are there
under their old names, 12 in `typed_search.rs` and 14 in `typed_files.rs`. A program counted all that, by holding the old file against the
two new ones.

**What is there on Windows.** `typed_search` and `typed_numbers` are. The module that plants faults isn't any more: it uses a module that
Windows never had, so the library didn't compile there before. Off macOS and Linux the library allows names that nobody uses, in one line,
since what only the tool's own starts need is needed by nobody there. The program still says on Windows that it does nothing there, and
exits non-zero.

**The test on other crates.** `alpha-qa` judges the package, so it must never use the package's own code (TASKS item 302). Until now a
comment in its manifest said so. Since `xtask` borrows from it, the other direction would also be a circle. `tests/no_other_crate.rs` asks
`Cargo.lock`, which names the dependencies for tests, for a build script and for other systems as well. The list for `alpha-qa` has to be
empty, and its manifest may have no table for any. The control: the same look has to find more than one dependency of `xtask`'s, and
`alpha-package` among all of them. A second test reads a made-up lock file with a version behind a name.

**Limits.** Nothing of this ran on a Windows computer: Clippy looked at the code from the Mac, which shows that it compiles and no more.
What `package-test` does with the search is its own, and its entry says it. The search can't find three letters or fewer, letters in another
order, or a form that nobody thought of.
