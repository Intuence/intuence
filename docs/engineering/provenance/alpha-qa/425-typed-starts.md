# TASKS item 425: alpha-qa types into a start, step by step

- **Files:** `src/typed_start.rs`, `src/typed_twin.rs` (new); `src/keys.rs`, `src/typed_search.rs`, `src/start.rs`, `src/groups.rs`,
  `src/options.rs`, `src/lib.rs`, `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-24
- **Applicable specifications:** the USB HID Usage Tables' keyboard page, for Esc's number
- **Architecture decision:** ADR-0024, for the program and for how it's left
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** turns of `cargo xtask exclusive` on 2026-12-24 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1), in throwaway copies of
  this tree, on the code as it is here
  - **The crate:** format, Clippy with `-D warnings` and the provenance gate clean; 210 unit tests pass, 18 of them new
  - **Its conditions:** 71 changes, one at a time: 46 to the steps and the judgment, 17 to what the test program's strip tells, 4 to the
    watch and 4 to the keys. Each makes the test fail that is for it, with the words that were written down before
  - **One real run,** on the published Alpha 1 (`22b4106f…`) with QEMU 11.2.0, in 5 starts without a window. Its counts are for no
    report. The four starts of the group `start` came as in the last run on this file, in every status and every row but the four on
    page 1's marks. Those hang on when the page is read, and were "not run" here (TASKS item 426). The fifth is the first start of the
    group `typing`. That file has no program to type into, so after 30 s its seven rows were "not run" with the missing line named, the
    key log was empty, and no second start was made
  - **What went wrong before that:** the first turn stopped at the compiler. In `whole`, a chained call asked for names that live
    longer than the rows do, and a loop that does the same took its place. The control for that place plants the same fault as before.
    Then a turn stopped before its first control, by a mistake in its script and not in this code. The script gave the controls a
    temporary folder of their own, and in it the path of a test's socket had 115 bytes. macOS allows 103. The next script has a
    shorter folder, and checks that length before it builds anything
  - **Not tried:** a real machine with the program in it, since no such package exists yet. The real run shows only that nothing is
    typed where the program is missing. Everything after the first key was tried with a made-up machine alone
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none. QEMU's source was not read

## Narrative

**What it is for.** J10 asks whether anything that somebody types is left behind once the program is gone. The search for typed text was
there before, and so were the keys. This joins them with a start.

**The order is the test.** The first look at the package's folder comes once the program's own line is in the record and its page has
stood for a second. By then the tool and the start file have made everything that they make, and no key has gone out. The picture of the
page with the word comes right before the way out, with no key between them. The second look comes once QEMU and the start file have both
ended.

**The steps only decide,** and another part does what they say. So they are tested with made-up pictures, lines and times, without a wait.

**A start with keys is watched in another way than the others.** Once the checks' last line is in the record, the screen may be the
program's. Nothing of it goes into a result, and neither of the two limits that end an ordinary start holds: two seconds on the last page,
and ten seconds after that line without one. Up to that line nothing differs.

**A step that isn't reached makes the row "not run",** never a failure and never a pass. What was typed by then is searched all the same.
A start that the tool had to end by force is no pass either.

**The program's two lines stand in one place.** They can still change with TASKS item 444. A row says which line it missed.

**A second start is made at most once,** and only where the first has an open find and nothing in it fails at once. It's made also where
the first shows nothing by itself, since the second can still show a leak.

**J9 is judged by the tool's own times first,** so that what the program did can't decide whether the test counts. Under 250 ms from the
first Esc's press to the second one's release, the second came before the question could have stood for 300 ms. The tool's times don't
show that the second one arrived. A program that counts its key events can, and `typed_twin.rs` judges what it tells. That file reads no
picture yet. If the program ends on the second Esc, J9 has failed. A machine that stood still between the two could excuse it, and only the
kernel's own times show that, so the row's words say it and its outcome doesn't change.

**What this does not show:**
- How QEMU's `sendkey` answers: when the key is pressed, or when it's let go. The first real start with the program tells. If it answers
  late, J9 is "not run", and never a pass.
- That the page with the word is right. A picture counts only once somebody has read it, and none is kept yet.
- The three ways out that need a package built for them: a program that hangs, one that crashes, and one that ends with an exit code.
- The status rows at the run's end call a record that goes on after the checks' last line wrong. With the program in a package, its lines
  come there. That is changed once the lines are fixed.
