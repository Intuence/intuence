# TASKS item 428: every start's status is held against the rule

- **Files:** `src/status.rs` (new); `src/groups.rs`: `Context::hold_status` and its places, the rows at a run's end, and G4's folder;
  `src/start.rs`: `says_after`, and `Plan::at_limit`'s default; `src/record.rs`: `Record::around_last` and `PARTS`; `src/lib.rs`;
  `README.md`
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-23
- **Applicable specifications:** none
- **Architecture decision:** none. The Founder session gave the rule on 2026-12-23 (owner items 440 and 622)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two turns of `cargo xtask exclusive` on 2026-12-23 (macOS 27.0.1, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0
  with its software processor). The first showed the rule's gap (below), and the second ran on the code as it is here.
  - **The crate, in the second turn:** format, Clippy with `-D warnings` and the provenance gate clean; 130 tests pass, 14 of them
    checked by name.
  - **Its conditions:** 67 changes to the code, to the kernel's file and to the start files, one at a time in a copy. The planned
    test caught each of the 67, with the planned words. Three of them put the gap back.
  - **Real starts:** the start file of Alpha 1 (`22b4106f…`) is from before TASKS item 428, so it has to fail. In the first turn 77
    starts were made of it and of nine files built with a planted fault: 60 had the right status and 17 a wrong one. 16 of the 17
    were named beforehand: 0, where the rule asks for 1. The 17th showed the gap. In the second turn the window group ran again:
    3 of its 5 starts were right, and 2 wrong, each with the words that were planned for it.
  - **What the real starts did not come to:** 4 of the rule's 11 cases. They are another result and then Control and C; finished
    checks without a result; a record that goes on after the checks' last line; and an error of QEMU's in place of the result. Only a
    unit test with a made-up record and a made-up terminal holds each today. 10 of that test's 27 made-up terminals don't have the
    start file's own words yet.
  - **Not tried:** a start file with TASKS item 428 in it; the signals HUP and TERM; Linux; Windows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** `start.sh` gave 0 for every result, and for every window that was gone before one, so its status told nobody
whether the checks had gone well. TASKS item 428 changes that. No test of this tool looked at the status itself.

**The rule.** 0 only if there is a whole result, and it asks for no report and no new start; 130 exactly where the start file says
"Stopped." and there is no result; 1 for everything else. The tool works out from the record and the terminal which of eleven
cases a start came to, and only then looks at its status. It does so for every start of every group.

**"Stopped." and 130 belong together.** The start file says it where somebody told it to stop: Control and C, Control and \, any
answer but Enter at a full screen's question, or the signals HUP and TERM. If a start was told to stop before a result and
doesn't say the word, no status is right, and nor is one if it says the word and nobody told it.

**A real start corrected this rule's first form.** Alpha 1's `start.sh` gives 130 and no word where Control and C ends a start in
an ordinary window. The first form failed that start for a misleading reason, and would have passed one that gave 1 without the
word. The test's made-up terminal had the word in it, since test and plan came from one wrong reading of `start.sh`.

**What it does not take on trust.** A result that asks for nothing is held against the verdict, the rows of the failed checks and
the line of the parts. The terminal has to give the same result, and may not ask for anything after it. If one of them says
something else, no status is right. A start that the tool ended itself is "not run", which is no pass.

**Three places say which results are good:** the kernel's `alpha_page::is_good`, the two start files, and `asks_for_nothing` here.
A test reads the kernel's file and the start files, and fails if one of them changes alone.

**What changed for that.** A start that has not ended at its limit is now ended as closing its window does. Before, the tool
ended its processes, and the status was not the start file's.

**The window group keeps what its starts said.** Its last test, G4, deletes the package's folder, and took the terminals and the
records of the group's five starts with it. They now stay.
