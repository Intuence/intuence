# TASKS item 316: an empty list of caches isn't called consistent (finding E-11)

- **Files:** `framekernel/src/cache.rs`: `Listed`, which prints the record's line on the caches, and two tests;
  `framekernel/src/kernel.rs`: `prove_topology`, which calls it
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2027-01-01, from its plan of the same day
- **Applicable specifications:** none new. That AMD reserves CPUID leaf 04H was read for TASKS item 97, in the ledger
  `docs/research/2026-11-21-scheduling-domains.md` (AMD64 APM Volume 3, 24594 revision 3.39, E.3.3)
- **Architecture decision:** none new. The Founder session chose the line's words and what stays out (owner items 440, 441 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Founder session (an AI session) read the two places in the code and the plan on 2027-01-01, and the
  coordinating session (an AI session) the whole change. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** two new host tests, and all of the kernel's passed on 2027-01-01. Three planted faults were each caught by
  the tests meant for them: today's words for an empty list, "consistent true" behind a list, and an undefined type taken for a
  cache. Two boots on QEMU's software processor, on one Mac: one whose processor gives no list had the new words in its record,
  and one whose processor gives a list had its four caches. No physical computer has run it
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** The record's line on the caches ended with "consistent true" on every processor. On an AMD one it read
"0 caches; consistent true", since AMD reserves the leaf that it asks. The check behind the word asked that a cache's size and
its line size are above 0. Both are made of fields plus one, so neither can be 0, on any processor.

**What it says now.** It names the caches that the leaf gave, and no more. Where the leaf gives no list it says that: "CPUID leaf
04H gives no list of caches on this processor". It doesn't say that the processor has none, because that isn't known. The same
line comes where the first entry has a type that nobody has defined, since the decoder takes one for the list's end.

**Earlier records.** The kernel's earlier records on AMD processors called an empty list consistent, those of Alpha 1 among them,
and so did those on QEMU's software processor, which names AMD as its maker. That was a wrong line in a record. It was no fault of
the scheduling, which reads the caches by AMD's own leaf, in `framekernel/frame/src/topology.rs`.

**What it doesn't do.** On an AMD processor the record still has no cache's size. Reading sizes by AMD's own leaf is left to
TASKS item 123. Which processors share a cache stands in the line of the check on the scheduling domains, with the leaf it came
from.
