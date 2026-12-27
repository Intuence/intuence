# TASKS item 439: the gate on the returns to ring 3, one program's IRETQ, and whole words

- **Files:** `developer-tools/xtask/src/tsa.rs`: `is_program`, the constants that it holds the block against, `without_comment`
  and `hidden_word`, new; `statements`, `blocks`, `check` and `check_exit`'s message. `developer-tools/xtask/src/main.rs`, by the
  coordinating session: the lines that the kernel boots ask for. The three tables of the kernel's stops,
  `developer-tools/xtask/src/kernel_stops.tsv`, `kernel_stops_sites.tsv` and `kernel_stops_digests.tsv`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26 and 2026-12-27, and the coordinating session (an AI session),
  2026-12-27
- **Applicable specifications:** none beyond those of ADR-0017 Amendment 3
- **Architecture decision:** ADR-0017 Amendment 3 with its note of 2026-12-27 by the Chief Security Architect session, and Z10;
  TASKS item 439; TASKS items 350 and 413 for the tables and their tool
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect and the coordinating session, both AI sessions, read the gate's change, 2026-12-26 and
  2026-12-27. The coordinating session read the change to the tables, 2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the gate's own twelve tests, three of them new, the gate over the kernel's tree, and three planted faults. That the
  gate takes a comment as the assembler does was looked at on 2026-12-26, with three small templates and the listing of what was assembled.
  For the tables, `cargo xtask kernel-stops` over both kernels, and a control that failed as it was written down before
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The gate allows IRETQ in one block of the kernel's assembly, the trap exit. One of the boot proof's programs asks IRETQ for flags
that ring 3 may not change, so the gate lets that one pass too, and nothing else: one IRETQ with an INT3 right behind it, between
that program's two labels, each of which stands once in the file. The whole block has to lie in a section without the right to
execute. Its bytes are data that the kernel copies, and a copy runs in ring 3, so this is no return of the kernel's.

Between the block's first and last line, two directives may stand: `.globl`, and the one line `.byte 0xF1`. That byte is INT1,
whose name the assembler does not take. So nothing there changes the section, and no other instruction is given as bytes.

The gate leaves out comments now, and refuses a block with a comment between `/*` and `*/`. Its rules go by the first word of a
line, so it refuses a line that holds IRETQ, HLT, STI, VERW or one of the instructions that it forbids behind anything else: a
prefix, for example. It can't see an instruction that is given as bytes, and the head of the file says so.

**Run** on 2026-12-27, in turn `compile-3`, on the development Mac. The gate passed over the kernel's tree, and all of xtask's host tests
passed: 1,536, with 3 marked as not run by default.

**Planted faults,** each alone. Each failed the one test that was named for it before:

- **The program's block lies in a section with the right to execute:** `the_kernel_as_it_stands_passes`.
- **The labels are not counted over the whole file:** `one_program_of_the_boot_proof_may_have_an_iretq`.
- **More than one IRETQ may stand in the block:** the same test.

`cargo xtask check` holds both kernels that it builds against the tables. They change in a commit after the code of the item.

**The tables, run** on 2026-12-27, in turn `tables-1`, on the development Mac. `cargo xtask kernel-stops` found that both kernels hold them.
As a control it held the same tables against the two kernels of an earlier commit of this item, in which the check of where an entry
from ring 3 landed was a function of its own. It refused both, with exactly the lines that were written down before the run. So the tables
also notice when the compiler makes a function of that check again.
