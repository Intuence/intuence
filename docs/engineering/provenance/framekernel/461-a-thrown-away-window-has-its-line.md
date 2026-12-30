# TASKS item 461: the kernel says how uneven a window was that it throws away

- **Files:** `framekernel/src/preemption_window.rs`: `beyond_two_to_one`, `Seen`, `ThrownAway`, `ThrownAwayLine`, `Spread`, `Shown`, `LeftOut` and their tests; `framekernel/src/sched.rs`: `say_thrown_away`, `say_shares`, and `prove`, which calls both; `framekernel/src/first_file/run.rs`: the comment at `PATIENCE`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-26 to 2026-12-30, from its plan of 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013, with the note of TASKS item 461; the item itself (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the whole change in the kernel and in xtask on 2026-12-30. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** six new host tests and three with the new words in them; ten planted faults, each caught by the tests that were named for it (2026-12-28, and again on 2026-12-30); planted boots in QEMU, by name in ADR-0013's table "The controls of TASKS item 461" (2026-12-28 and 2026-12-30); on the code that landed, 987 host tests of the kernel, and `boot-matrix` with 324 starts, 68 of which measured a preemption window and threw none away (2026-12-30); the whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Where the computer's own stalls held a preemption window up, the kernel measures it again and judges fairness on the last window alone. What a window that is thrown away had shown was lost. Now one line says it, read before the next run sets the workers' counts to zero. The choice of the processor, the counts and the words are in the window's own file, so that the host tests them. The function that writes the line only reads.

A processor whose share failed now gets its own window's line on a large machine too, up to eight beyond the two limits of TASKS item 402. That `prove` hands over the check's own answer for it is shown by reading alone: `prove` runs in the kernel, and no boot with this code has had so many uneven processors that one of the eight lines was needed.

The comment at `PATIENCE`, the longest wait for the Loader Service, said that nothing had been measured yet. It has the figure of TASKS item 247 now. The bound is the same.
