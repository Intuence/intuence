# TASKS item 394: package-test lets only three named checks go unmeasured

- **Files:** `src/package_test.rs`: `MAY_GO_UNMEASURED`, `unmeasured`, and the test
  `only_the_checks_with_a_rule_for_it_may_go_unmeasured`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-22, from its plan of 2026-12-20
- **Applicable specifications:** none
- **Architecture decision:** ADR-0013's notes under TASKS item 278; decision item 576
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the plan was accepted under owner item 440. The coordinating session, an AI session, read the whole
  change on 2026-12-22 (diff `24334704…`, six files): it adds no `unsafe`, no assembly and no atomic ordering. What
  it found on the kernel's limits is in this item's entries for `intuence-frame` and `framekernel`. Read whole by the
  Founder session, by reading only, the same AI model; no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, 1345 passed and 3 ignored, the new one by name; control P1 through
  `package-test` on the development Mac. TASKS item 394's entry has its run
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

A tester's start may leave a check not measured where its record shows by another sign that the host was slow. Until now
`package-test` accepted that of any check. It now accepts it of three, each by its whole name as the kernel's own `Proof`
gives it: scheduler weights, wait timing and CPU accounting, the ones whose rule in the kernel allows it. Any other name
fails the start until it is put on the list with its rule.

Control P1 planted "not measured" for the scheduler's fairness, which has no such rule, and `package-test` refused the start
and named it.
