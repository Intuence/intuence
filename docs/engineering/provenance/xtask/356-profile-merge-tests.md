# TASKS item 356: profile_merge's tests write nothing to the real standard output, and the provenance gate's line agrees in number

- **Files:** `developer-tools/xtask/src/profile_merge/tests.rs`; `developer-tools/xtask/src/provenance/items.rs` and its tests (`provenance/items/tests.rs`).
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-14.
- **Applicable specifications:** none. That the test harness captures `print!` and `println!` and not a write to `io::stdout()` is as Rust 1.100.0's harness behaves, shown by the live run below, not read from a specification.
- **Architecture decision:** none; TASKS item 356 under the Founder session's word (owner item 440), on the plan `t356-plan.md`, with a static check (Q1), the line's three forms (Q2), and the coordinating session's addition for child processes.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** 11 tests of `profile_merge` (2 new) and 49 of the provenance module (1 new), passing with the rest of `xtask`'s; the live run of `profile_merge`'s tests with `--nocapture`, whose standard output held two "profile merge:" lines on `main` at `cc5effd6` and none on the branch; the 31 quick gates and `cargo xtask check` once before it landed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Three of `profile_merge`'s tests called `merge`, which writes its lines to `io::stdout()`, and the test harness captures `print!` and `println!` but not such a write. So two "profile merge:" lines, one of them "failed", reached the real standard output, where CI's coverage log showed them among the merges of coverage data. The three tests now call `merge_to` with a buffer, and check what it holds: the line of counts, the one line of failure, and nothing for a refusal. A new test, `no_test_here_writes_to_the_real_standard_output`, reads the module's tests with the gates' lexer and refuses a call of `merge(`, a free `stdout(`, `stderr(` or `inherit(` (as in `Stdio::inherit()`, the real standard output even under a `.stdout(`), and a `.status(` or `.spawn(` with no `.stdout(` before it in its statement, since such a child inherits the standard output. Its control finds each in a planted source by its line, and not the same words in a string or a comment, nor `merge_to(`, `.output()` or a `.stdout(Stdio::null())` before `.status()`. It does not see a helper in another module that a test calls and that writes to the real standard output; a child's inherited standard error; or, in one statement with two children, the first's `.stdout(` taken for the second's. A `{` or `}` inside a chain of calls starts a new statement, which can only refuse, never pass. The provenance gate's line now agrees in number: one pair "waits for its item's Closed row (TASKS item 358)", several pairs of one item "wait for their item's Closed row", and several items "wait for their items' Closed rows (TASKS items 6, 349 and 353)", each with a case in its test.
