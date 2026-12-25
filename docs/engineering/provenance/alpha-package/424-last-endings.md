# TASKS item 424: the last endings of a start without a result, in both start files

- **Files:**
  - `src/start.sh` and `src/start.cmd`:
    - a loader that got no memory has rows of its own, with the loader's line;
    - a record with the firmware's lines alone, and an empty one, have rows of their own after 2 minutes with nothing new;
    - where the start file's memory was changed and there is no result, the rows that say what happened stay, and one piece of advice takes the place of all others: start again from the start file, unchanged.
  - `src/launcher.rs`: the loader's words that both files look for, and two tests that hold `start.cmd`'s text with planted copies.
  - `tests/start_script.rs`: two tests of `start.sh`, named below.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rows' words are the HCI Architect's.
- **Applicable specifications:** none. The loader's words are its own, in `boot/uefi/src/main.rs` and `boot/uefi/src/uefi.rs`.
- **Architecture decision:** none. The HCI Architect's words (`t424-little-memory-three-endings.md`, `f4144a47…`), on lane A's table of 14 starts with little memory, accepted by the Founder session under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, `start.sh` with a small program in QEMU's place, and `start.cmd` by its text:
  - The crate's 129 tests passed on this commit's code, four more than before it, and xtask's 1355 (main log `c85975f7…`).
  - `a_loader_without_memory_is_told_of_by_its_own_line_and_no_other`, `a_changed_start_file_is_what_every_ending_without_a_result_speaks_of`, `the_windows_file_knows_a_loader_without_memory_by_its_own_line` and `a_changed_windows_file_is_never_told_to_report_or_to_try_anything_else` passed.
  - Eight planted faults in `start.sh` as the pull request's last commit has it, one at a time, each caught by the test and the line that were named before the run: a changed start file is never noticed; the firmware's word on memory is enough by itself; every file that the loader could not read counts as too little memory; the loader's rows on memory never come; an empty record counts as one of the firmware's; a fault's rows ask for a report whatever was changed; the sentence on a refused kernel is left without its end; and a closed window asks its questions whatever was changed.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** With very little memory a start can end before the system's first line. The loader may find no memory for the kernel, or the firmware may never start the loader. The start file then said "nothing new came in its record" and no more. A tester who had changed the start file's memory was asked to report it.

**The loader's line is known by its beginning, and not by the firmware's word for no memory.** Another line of the loader's can hold that word, and the start goes on after it. A test has such a record with a good result.

**In `start.cmd` that takes a pattern of `findstr`,** with any characters between "cannot read " and the firmware's word. A file's name that held the word would match as well. It can't happen here, since the loader reads one fixed name.

**The rows for the firmware's lines name no memory.** Those lines are the same whatever kept the firmware from starting the loader, so the start file can't tell. It quotes none of them, because they are not ours.

**Limits:**
- **A start that the loader refuses for memory waits its 2 minutes without a window, as before.** The loader's line is no stop line yet. TASKS item 428 is to change that, and to give each of the loader's refusals rows of its own.
- In a window, a start that ends with the firmware's lines alone has today's rows for a closed window, since a person may have closed it in the first second.
- Nobody has tried the words with people.
