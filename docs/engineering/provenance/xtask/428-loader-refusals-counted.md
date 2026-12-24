# TASKS item 428: the loader's refusals are counted against the start files' rows

- **Files:**
  - `src/package.rs`:
    - a test reads the loader's source, finds every refusal with its words, and sorts each by the words that the start files look for. One more or one fewer fails, and so does a word that no refusal has any more;
    - a test holds the two closing lines that the start files know to the loader's source;
    - the closing lines are the one kind of stop line that isn't also a failure of every boot test.
  - `src/package_test.rs`: the new rows of a kernel that the loader refused.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's condition under owner item 440: the rows are counted against the loader's own list by a test.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1364 tests passed on this commit's code (main log `dfce9dc9…`).
  - Two planted faults, one at a time on the last of the five commits, each caught by the count and the lines that were named before the run: a refusal more in the loader's source, and a word in the start files that no refusal has.
  - `cargo xtask package-test` passed on this commit's code with QEMU 11.2.0, in 340 s (main log `73f14789…`).
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**The count:** 35 refusals. The processor has 2, memory 7, the kernel's file 3, and the other 23 share one set of rows.

**Limits:**
- The test reads the source as text. It finds the calls of the loader's one function for a refusal, and holds that nothing else there makes one.
- The words of a processor below the baseline come from another file of the loader's, and an older test holds those.
