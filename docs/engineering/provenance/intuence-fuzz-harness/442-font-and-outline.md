# TASKS item 442: the harness for the font's reader and the filler

- **Files:** `src/font.rs` and `examples/seeds_fonts.rs`, new; `src/lib.rs` (the module and its line in the head); `Cargo.toml`.
- **Authoring agent or contributor:** the R&D Lead session (Claude Opus 5.6), 2026-12-23, and T6 and T7 on 2026-12-30 and 2026-12-31.
- **Applicable specifications:** the pages that `intuence-font`'s entry of TASKS item 442 lists.
- **Architecture decision:** ADR-0024 X4.
- **Source dependencies:** `intuence-font`, `intuence-outline` and `made-fonts` are added.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading, with drafts 3 to 5 and draft 7's T5; draft 6 didn't change these files. The Chief Security Architect session's, another AI review by reading: draft 7's T5, with a small model of its own to look for false alarms. Both sessions also read T6 and T7, and the Chief Security Architect session ran none of it. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** four host tests, with seven controls on the judges T1 to T5 and O1 to O3. T6 and T7 bring eight more. What ran for them is in TASKS item 442's own entry, as `intuence-font`'s entry explains.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Any bytes are opened as a font, a fixed text is set in it, and its drawings are filled. Any lines and curves are filled by themselves. The head of `src/font.rs` names what each run is judged by, T1 to T7 and O1 to O3.

**T6 and T7 came with the release's font,** on 2026-12-31. T6 asks each call again with just the steps that it took, and with one fewer. T7 asks for the outline of each drawing of which the font says that it draws nothing. They don't show that all work is counted. That stays with T1, T5 and libFuzzer's time limit. The seeds are the same as before.

**T5 came with draft 7,** after the reader's steps had been found to grow by the square of the accents on one letter. A line twice as long may take at most two and a half times the steps: twice, and the rest for how a line begins and ends. The lines are the target's own text and a pile of accents, each repeated 16 and 32 times. A font that needs more than 50,000 steps for one of them is not judged by this. On the committed seeds T5 catches the old search for an accent's letter, and not the old sum of what lies between the two. A test of `intuence-font` catches both.

**What ran** before T6 and T7, in the turn that `intuence-font`'s entry of TASKS item 442 names. The four tests passed, with all others of the harness, and the seven controls were each caught by the test named for it, with the words named for it.
