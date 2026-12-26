# TASKS item 429: the tool's tests know the words after keys that kept coming

- **Files:** `src/status.rs` and `src/groups.rs`: their tests alone
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** none
- **Architecture decision:** none of its own; ADR-0013's Amendment 7 for what the kernel says
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session, an AI session. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's 261 host tests on one Mac (Apple M1 Max), 2026-12-26, and seven planted faults, each caught by the
  test that was written down before its run: five in `alpha-qa`, one in `start.sh` and one in `alpha_page.rs`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**Why the tests change.** They hold the start file's rows and the pieces of the kernel's result as they stand in the tree, so nobody
can change one side alone. TASKS item 429 changes both. The start file prints its result by another name, since a start without a
window asks for a report where the kernel asks for a new start. And the kernel's result has a new end, "Please start it again."

**What they hold now.**

- The start file's new row, in its two places. The row alone no longer says where its words come from, so a new test,
  `start_sh_shows_the_records_result_or_else_the_verdict`, holds that they are the record's result, or else the verdict's count.
- The new piece of the result, in its place in the list. The pieces don't tell the two ends that ask for something apart, so the same
  test holds the words of both, and that this tool takes no result with either end for a good one.
- One more row of the rule: a start in a window whose keyboard check could not be made, since keys kept coming, ends with the status 1.

Which results are good is unchanged, in the kernel, in the start files and in this tool.

**How it was found.** The whole `cargo xtask check` of 2026-12-26 on TASKS item 429's own commits failed in ten of these tests. The
item's earlier turns had not run them. No fault of the system was behind it: the tests did what they are for.

**What this change leaves out.** Where a start without a window says "Please report it." and its record says "Please start it again.",
this tool finds that the terminal doesn't give the record's result, and calls the start wrong. Such a start is a fault, so that is
right, but the reason that the tool gives is not. That needs a change outside the tests.
