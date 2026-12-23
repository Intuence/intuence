# TASKS item 424: start.cmd names too little memory in the same two forms

- **Files:**
  - `src/start.cmd`: the two forms of too little memory, with each figure of 1 to 4 digits, and the rows on enough memory. They have the same words and the same line breaks as in `start.sh`.
  - `src/launcher.rs`: the test `the_windows_file_says_too_little_memory_in_its_two_forms`, with planted copies of the file that it must catch.
  - What `package-test` expects of these rows is in xtask's own entry, `docs/engineering/provenance/xtask/424-package-test.md`.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rows' words are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The HCI Architect's words (`t424-memory-and-ctrl-c-words.md`, `d516aae8…`) and lane C2's plan (`t424-alpha2-start-files-plan-v2.md`, `e93df1c6…`), both accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23. `start.cmd` does not run there, so its tests read its text.
  - The crate's 125 tests passed on this commit's code, one more than before it, and xtask's 1355 (main log `c85975f7…`).
  - What CI's Windows job runs of these rows comes with `package-test`'s planted records, in a later commit of the same pull request.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**The words are the same in both files, and the way to them is not.** `cmd.exe` has no program like `sed`. The file takes the record's line apart with its own functions, and says a figure only where its function for digits accepts it. A line in neither form gives the sentence without figures.

**Limits:**
- No person has run this file on a Windows computer of their own.
- `start.cmd` after Ctrl+C in a window is not part of this. TASKS item 415 has it.
