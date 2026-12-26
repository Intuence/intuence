# TASKS item 435: `package-test` prints the timer's lines of every start that can reach its proof

- **Files:** `src/package_test.rs`: `TIMER_LINE`, `timer_said` and its test; `whole`, `ends_early` and
  `asks_for_a_report_where_parts_are_missing`, which print what it gives
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** none new; ADR-0013's dated note of 2026-12-26 has the rule whose use these lines show
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the code and its test, 2026-12-26 (one AI review). No person
  has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** one new host test; 1,516 host tests of xtask passed (2026-12-26); six runs of `cargo xtask package-test`
  with planted faults of the timer or with none, at TASKS item 435, whose starts showed the lines that were written down before
  (2026-12-26); the whole `cargo xtask check` on the commit that lands, named in its pull request
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why.** `boot-test` and `boot-matrix` refuse every start whose timer came late under a hypervisor, so a start that measured
a run again doesn't pass there. `package-test` lets such a start pass, since a tester's computer may be slow. Its log showed
the timer's lines of one good start alone, the one with one processor. So nobody could read from a green job whether a start
had passed by TASKS item 435's rule.

**What it prints.** Each start says how many lines the timer's proof wrote in its record, and those lines, before the start is
judged. A start that is then refused has them in its log as well. That holds for every whole start, for the start without a
disk, device protection and second processor, and for those that end early. Of these the one with 64 MiB can come as far as
the kernel's checks, and then it has the timer's proof behind it. The start that a signal ends in its first seconds prints
none. The start with one processor also has a line for its beginning now, as every other one has.

**What it doesn't do.** The lines judge nothing. The command asks for no more and no less of a start than before.
