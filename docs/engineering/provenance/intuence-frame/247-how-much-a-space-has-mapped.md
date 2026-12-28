# TASKS item 247: an address space says how many pages it has mapped, and how many page tables that takes

- **Files:** `framekernel/frame/src/userspace.rs`: `Extent` and `UserSpace::extent`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 247's plan.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** no host test of its own; the check "program from its file" uses it in every boot. It passed on 2026-12-28 in QEMU on a Mac, with an emulated processor.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

Before a program from the boot medium's file runs, the kernel compares each page that it has with what it has to be. That goes through the program's own list of mappings, and would miss a page that is in none of them. So the space says how many pages it has in all, and the two sums have to agree. A page of a sealed image counts before its first touch, too.

The number of page tables is there for the boot's line. It is held by no check: a space has 32 at the most, and one that needs more gets no mapping.

The function only reads two lengths under the space's lock. It holds no `unsafe` code and can't stop the kernel.

**What ran** on 2026-12-28, 02:24Z to 02:57Z, in QEMU on a Mac with an emulated processor: the check, in each start that had a program. The program has 41 pages in 5 mappings, and took 13 page tables of the 32. No planted fault was aimed at this function.
