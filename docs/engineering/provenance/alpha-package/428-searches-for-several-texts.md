# TASKS item 428: on Windows, a search for several texts heeds no upper and lower case

- **Files:**
  - `src/launcher.rs`: `/i` before every list of more than one text that it fills into `start.cmd`; and a test that holds each search of the whole file to that, with planted copies.
  - `src/start.cmd`: `/i` in the two searches whose texts stand in the file itself: whether the record has a line of the system's or its loader's, before QEMU's own words are said; and the last such line, at the quiet ending.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rule is the coordinating session's.
- **Applicable specifications:** none.
- **Architecture decision:** none.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.cmd` by its text:
  - The crate's 135 tests passed on this commit's code (main log `dfce9dc9…`).
  - One planted fault, on the last of the five commits, caught by the test and the line that were named before the run: one `/i` taken away.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** `findstr` can look for several texts at once. If it looks for them as they are, they have different lengths and overlap, and it heeds upper and lower case, it can miss a line that has the shorter one. `/i` takes the last of these conditions away. The start files' lists have such texts, and TASKS item 428 brings more: the loader's two closing lines begin alike.

**What a miss would do.** In most places a start would get the rows of another ending. In one it would matter more: `start.cmd` would take a record with our lines for one without, and would say QEMU's own words, which a program in the machine can cause (SF-47).

**What `/i` costs:** a line would count too if it had one of these texts in other capitals. No line of the system's or its loader's is known to.

**Limits:**
- **The reason comes from general knowledge.** Nobody looked it up in Microsoft's documents, and nobody has seen `findstr` miss a line here.
- `start.cmd` runs on Windows alone, so here it is held by its text. In CI, two planted records of `package-test` end by the lists that this is about: a refusal of the loader's without rows of its own, and one that found no kernel.
- The search for a loader without memory has two patterns, and not two texts as they are. It is left as it was.
