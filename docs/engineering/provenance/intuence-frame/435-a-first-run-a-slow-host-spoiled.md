# TASKS item 435: a first run of the APIC timer's proof that a slow host spoiled is measured again

- **Files:** `framekernel/frame/src/apic.rs`: `ProofRuns`, `RanWith`, `slow_all_along`, `misses_one` and `slow_median`,
  `GoodRun::ran_with`, the field `earlier` of `ChangedLine`, and the tests; `framekernel/frame/src/timer.rs`: `init`'s loop
  over the runs and the line of a changed setting
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-26, from its plan of 2026-12-23
- **Applicable specifications:** none new; the local APIC timer and CPUID leaf 1 (Intel SDM), as TASKS item 266's entry in
  `SOURCE_PROVENANCE.md` cites them
- **Architecture decision:** ADR-0013's dated note of 2026-12-26, under its note of TASKS item 394; owner item 632
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the plan was accepted by the owner (owner item 632). The coordinating session, an AI session, read the plan
  and the join of the code with `main`, 2026-12-26 (one AI review). No person has reviewed the code
- **Licensing status:** unchanged
- **Test evidence:** four new host tests; six planted faults, each caught by the test that was named for it (2026-12-26);
  planted starts in QEMU, by name at TASKS item 435 (2026-12-26); 530 host tests of `intuence-frame` passed (2026-12-26); the
  whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The proof takes 50 timer interrupts in a run and has at most 4 runs. Since TASKS item 394 a good run stands for a later one
that comes short or decides no rate. Before any good run such a run still ended the boot at once, and GitHub's macOS runner
refused a start that way in its first run: 49 of 50 interrupts in two seconds, with the rate right (job 158461956434). On
2026-12-26 it refused another one in its first run, with 43 of 50 and the rate right (job 160718717107). Both are cases of the
host tests, with the figures of their lines. The stamps between those figures are the author's own.

**The rule** is `slow_all_along`. Under a hypervisor, before any good run, a run that misses one thing and no other is
measured again if its median gap is over 150 % of the period. What the one thing may be is the test that TASKS item 394
wrote, now in a function that both rules share (`misses_one`). The limit on the median gap is the one that `judge_ticks` always
had (`slow_median`), and here it works the other way round: it keeps out a timer whose interrupts came at their pace and then
stopped.

**What it never does.** Such a run doesn't count as good: a `RanWith` holds its number and its registers and nothing of how it
went, so nothing can pass on it. The last of the 4 is never spared. No bound moves, and without a hypervisor nothing changes.

**The registers** of every run after such a one are compared with its own before anything else is asked, also where the run
would pass. If they differ, the boot is refused and the line names the setting, in TASKS item 394's words.

**`ProofRuns`** puts together what the loop in `timer.rs` did by itself: the good run it keeps, and now the first run that was
spared. The host's test over every sequence of runs goes through the same function as the loop. The older test's walk had a
copy of the loop's rules.
