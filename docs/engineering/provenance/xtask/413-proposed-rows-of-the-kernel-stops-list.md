# TASKS item 413: the tool that proposes the rows of the kernel stops' list, better reasons, and the role `read`

- **Files:** `src/kernel_stops_propose.rs` (new); `src/kernel_stops.rs`: the tables' form, the role `read`, the head's
  steps for a kernel change and its sentences on the bounds, with their tests; `src/instances.rs`: the command; xtask's
  main file: the help and the call; and the list's three tables, `src/kernel_stops.tsv`, `src/kernel_stops_sites.tsv` and
  `src/kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-23, from its own plan of the same day
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's condition for the first use, 2026-12-23 (owner items 440 and 615), and
  the coordinating session's rulings on the plan. TASKS item 413's entry has them
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the tool whole with its tests, the changes in the three
  other files, and the runs' scripts. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests passed on the code of each of the three commits: 1,375, 1,376 and 1,379. 28
  faults planted one at a time in the tool and the gate were each caught by the test that was predicted. Both kernels hold
  the list. TASKS item 413's entry lists every run with its log's hash, those on planted kernels among them. All ran on one
  Mac with Rust 1.100.1
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The tool has two halves. One makes the facts of a kernel from its image: which stop, where, in which function, how often,
each function's digest, and each indirect call. It isn't given the tables. The other sets those facts beside the tables and
takes over what somebody wrote, where the facts are the same.

What it can't know, it says. Each row that is new or changed gets a mark, and the gate refuses a table that holds one. Only
whoever has read the row takes the mark away.

**The reasons.** They were read again beside the code of `5067f416`, one after the other, and the new words were put in by a
script that changes the last column alone. A name in place of an address was looked up in the symbols of both kernels.

**The role `read`.** Its rows were proposed by the tool from the kernels of `5067f416`, the commit at which the stops were
read. The mark was taken from them on the strength of that reading, all at once and by a script.
