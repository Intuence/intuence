# TASKS item 439: the debug exception's entry, and one more bit of CR4

- **Files:** `framekernel/frame/src/cpu.rs`: `debug_stub`, `on_own_stack`, `forget_debug_frame` and `debug_entry_steps`, new, and the
  table of stubs, `dispatch`, `check_landing`'s comment, `init_cpu_state` and `cpu_state_holds`; `framekernel/frame/src/trap.rs`: the
  hook for a program's fault, and the comment on `is_entry_step`; `framekernel/frame/src/proof_programs.rs`: four programs
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26 and 2026-12-27, from its plan of 2026-12-23
- **Applicable specifications:** the Intel SDM (order 325384-093US, September 2026), Vol. 3A §7.14.4 and §7.14.5, for the stacks
  that an interrupt is taken on, and the chapter on debug exceptions; the instructions INT1, POPF, IRET, CLI and SWAPGS in Vol. 2.
  The AMD64 Architecture Programmer's Manual, Vol. 2 (24593, rev. 3.46), for CLI and for POPF and the interrupt flag
- **Architecture decision:** ADR-0005, P4; ADR-0013, the row "IPC and handles"; ADR-0017, Z10; ADR-0018, V1; TASKS item 439
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect and the coordinating session, both AI sessions, read the change, 2026-12-26 and
  2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, the kernel boot of `cargo xtask boot-test`, the planted faults and the control by hand. The
  narrative says what each shows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Every end of a program's thread runs on that thread's own kernel stack, and begins with interrupts on. The gate of the debug
exception names an interrupt stack of its own. For one from ring 3, its entry moves the processor's frame to the thread's kernel stack
before any Rust code runs, and from there on it is a fault like every other.

The #DB entry ends the program when the trap arrives at the entry's own first instruction. It counts such a case, and the boot
prints the count.

One place in `dispatch` checks where an entry from ring 3 landed, #DB's too. With a second place the compiler makes a function of the
check, and every entry from ring 3 pays for one more call.

The kernel clears CR4.PVI on every processor as it starts, beside the two bits that it cleared there already, and every boot
reads it back. With it clear, and the I/O privilege level at 0, `cli` and `sti` fault in ring 3.

This vector's stub is written out by hand, in a file that may hold assembly already (decision item 111). What it relies on stands
above it. Whoever changes this entry runs both controls by hand again, which are described below.

**Built and tested without a machine** on 2026-12-27, in turn `compile-3`, on the development Mac, over `main`'s commit 4ec59e60. rustfmt,
nine gates that read the source, and Clippy, on the host and on the kernel's own target, had nothing to say. The host tests passed: 531 of
this crate, with 1 marked as not run by default, and 932 of `framekernel`, with 2. The release kernel's file and the alpha's each grew by
5,264 bytes, with the alignment of their pages and their symbols.

**In boots,** on 2026-12-27, in turn `boots-2`, on the development Mac, in QEMU's software processor: 24 starts of the kernel boot of
`boot-test`. Three had nothing planted, two with two processors and one with one, and passed. The other 21 had one change planted each,
and each went as it was written down before the run. Fifteen of these changes are faults, named here and in `framekernel`'s entry, and each
ended the boot where it was to. The other six are controls.

**Planted faults in this crate:**

- **CR4.PVI is set, and read back as set,** in a machine with one processor: the boot ends at the line that says how many processors'
  registers hold what the kernel put there.
- **The frame isn't moved, or it is moved to a wrong place:** the check of where an entry from ring 3 landed ends the boot.
- **The frame isn't moved, and that check is out too; or interrupts stay off:** the proof of "IPC and handles" fails, since ends of
  programs' threads began off their own kernel stacks, or with interrupts off.
- **The entry loads the program's flags:** such a kernel reports a #DB of its own and stops.

**The control by hand** puts the processor at the entry's first instruction, in the state that the entry's own case for it looks for. The
program ends by #DB, the count is 1, and no end began with interrupts off or off its own kernel stack. With another selector in that case,
and with the case out, the control fails. The control is in no commit.

**A second control by hand** sends a trap at the system call's entry, the case of TASKS item 305, through the new entry. The program goes on,
and that case's count is 1. With the new entry's comparison always saying yes, it fails. This control is in no commit either.

**What no run has shown.** No physical processor had run it when this was written. That the boot also ends when one processor of several has
CR4.PVI set, and the others don't, rests on reading.
