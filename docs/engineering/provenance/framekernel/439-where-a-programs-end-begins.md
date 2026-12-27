# TASKS item 439: where the end of a program's thread begins

- **Files:** `framekernel/src/process.rs`: `count_end`, `ends` and the three counts, new, and `thread_ended`;
  `framekernel/src/syscall.rs`: `user_fault`; `framekernel/src/ipc_proof.rs`: `flags_and_debug`, `flags_line`,
  `ended_by_debug_exception`, `arrived_on_debug_stack` and `ends_on_own_stacks`, new, `await_end`, `abi_and_entry` and `prove`
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26, from its plan of 2026-12-23
- **Applicable specifications:** as in `intuence-frame`'s entry for the same item
- **Architecture decision:** ADR-0013, the row "IPC and handles"; TASKS item 439
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the Chief Security Architect and the coordinating session, both AI sessions, read the change, 2026-12-26 and
  2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, the kernel boot of `cargo xtask boot-test`, and the planted faults. The narrative says what
  each shows
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Each end of a program's thread is counted before anything else is done for it: whether interrupts were on, and whether it stood
on the thread's own kernel stack. The counting never stops the kernel. The boot proof of "IPC and handles" asks for the counts at
its own end. It fails if one end since boot began otherwise, or if fewer were looked at than the programs that the proof itself saw end.

That number is a lower bound, since some programs have two threads. It shows that the counting ran. That every end is counted
rests on reading: `thread_ended` is the one place where a thread's end is recorded, and it has four callers.

Four programs were added to that proof. Two run INT1 and end by #DB, the second one with the trap flag set. One asks POPF for
interrupts off and for I/O privilege level 3, keeps its own flags, and ends by the fault that CLI raises. One asks IRETQ for the
same, keeps its own flags, and exits. For what IRETQ and the privilege level do, the source is Intel's manual.

**Built, tested and booted** on 2026-12-27, as `intuence-frame`'s entry for the same item says. In each of the three boots with nothing
planted, 27 ends were looked at, for 26 programs that the proof saw end. None began with interrupts off, and none off its thread's own
kernel stack.

**Planted faults in this crate,** each alone, in the kernel boot of `boot-test`. Each went as it was written down before the run:

- **No end is looked at:** the proof fails, since 0 is fewer than the programs that it saw end. With that comparison out as well, the boot
  passes. So it is the comparison that finds it.
- **The arrival of a #DB leaves no note, or leaves one for the first two or three alone:** the proof fails at the first program whose note
  is missing.
- **Other flags are expected** of the program that asks POPF, or of the one that asks IRETQ: the proof fails at that program's line.
- **The program that asks POPF has no CLI behind it:** the proof fails at its line.

**What this does not show.** Programs also run after that proof. Their ends are counted too, and no check asks for them. Two kinds of end
come only there: a call that the kernel refuses because of where it was made from, and a page of a program's image that isn't what its hash
says. That these begin the same way rests on reading.

What a run of the program with POPF or of the one with IRETQ shows, it shows for the processor that it ran on. When this was written,
that was QEMU's software processor alone.
