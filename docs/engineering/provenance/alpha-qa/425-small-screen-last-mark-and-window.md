# TASKS item 425: more of the last page's cases, a small screen, and QEMU's own window

- **Files:** `src/part.rs`, new: the part of QEMU's screen that a planted copy draws on; `src/plant.rs`: four planted faults more;
  `src/groups.rs`: the rows for them, a row for a late timer, and tests; `src/window.rs`: row D7; `src/status.rs`: three cases more;
  `src/start.rs`: the marks behind a dash, and what macOS says of the window twice; `src/host_checks.rs`: the kinds of places of open
  files; `src/record.rs`; `src/options.rs`; `src/lib.rs`; `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on drafts of this
  change. The last draft has the same code as these four commits, file by file. The one before it differs in `src/plant.rs` alone, in where
  the two small screens are planted. What ran on the commits themselves, here and on GitHub, stands in their pull request.
  - **Tests:** `cargo test --locked --package alpha-qa` passed with 344 tests, 335 of the library and 9 of `tests/`, and Clippy had no
    complaint, on both drafts, at 14:25Z and at 15:21Z. Twelve tests are new.
  - **Planted faults:** 42 in this tool, on the draft before the last, from 14:46:50Z on. All 42 were caught by the test that was named for
    each. One of the 42 forecasts had the words wrong: an assertion with a message of its own prints that alone, and the forecast had a
    colon before it. The words of all 42 were then held against all the kept logs, and none stands in another fault's log of the same
    test. The one fault in the lines that the last draft changed was planted there again, and caught as forecast.
  - **Four planted copies of the system,** each built and started. The two for page 1's last mark ran on the draft before the last, from
    14:58:41Z on: all 10 rows of each as forecast, with 89 of 89 marks seen, the last one an X in one copy and a question mark in the
    other. The X had stood for 1.54 s. The two small screens in their first form had left the row "not run" (below). They ran on the last
    draft from 16:36:47Z on: with 640 by 360 the last 13 rows were whole and the record's, and with 640 by 400 both pages read as the
    screens' page has them.
  - **QEMU's window:** three starts opened one on the development Mac's screen, on the owner's word. macOS's list had none of them on the
    screen, though its own log says that they opened. So row D7 was "not run" by its old question. The new one hasn't been tried with
    QEMU. A trial with a small program's window, on the owner's word too, gave one size while macOS showed it and after it was taken away.
  - **A late timer:** ten starts of the group `timer` with the tool before this change. Five had a late timer beside a good result, and the
    terminal said that the computer was probably busy or slow. Three had one beside a result that asks for a report, and it didn't.
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**A screen too small for the pages.** No start gave the kernel one: QEMU 11.2.0 on macOS has no such screen for the package's own device. So
two planted copies give the kernel the top left part of the real one, 640 by 360 and, as the control, 640 by 400 (owner item 627). QEMU's
picture stays as large as before, and outside the part stands what the firmware left. The tool reads the part alone. Its size comes from the
kernel's own line, and must be the size of the screen that the kernel lent to another program. On the small one each row at the end must be
the record's, letter for letter, round the bar that marks the console's next line. The rows say what they don't show: the loader and
the firmware with a really small screen.

**The first form of that fault changed the screen for the console alone.** The loan kept the whole screen, and the tool noticed it by
itself: the row was "not run", with both sizes. The fault stands now where the kernel copies what the loader handed it, and both take the
size from there.

**Page 1's last mark.** The page stays for a second after its last mark (TASKS item 426). In every start so far that mark was a dot, so a
second that is kept after a dot alone would have passed. Two planted copies make it an X and a question mark. If a later check comes behind
the planted one, the row is "not run".

**The tool stopped counting page 1's marks at a dash,** since TASKS item 430 gave the page that sign. That made C2's longest pause look
longer than it was, in two runs of 2026-12-30. No row judges that figure, and it could only be too long.

**QEMU's window.** Row D7 asks macOS for the window's first size. A window can be open and not on the screen that is shown, and the old
question took that for no window. The new one tells a shown, a hidden and no window apart, and is asked twice. The size of a hidden
window is judged by the same bounds, and the row says which of the two it was. Whether a person sees the window is a row for a person.
The tool also notes whether QEMU was in front, and judges nothing by it.

**Three cases of the exit status.** A start that a panic ended was filed as "a window that was gone before a result", and so was one whose
timer the kernel refused. The status was right, 1, and the words were not. Each has a case of its own now, by the kernel's own line. A
terminal that takes a stop or a refusal for a closed window fits no status.

**Limits.** The first trial with a window that was never shown gave a size of 0 by 0, most likely since the small program didn't give macOS
a moment. A window without an area counts as none now. The trial's window wasn't QEMU's, and it was hidden by being taken away, not by
another desktop.
