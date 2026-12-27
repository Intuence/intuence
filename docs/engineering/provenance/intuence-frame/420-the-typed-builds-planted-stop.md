# TASKS item 420: the typed build's planted stop

- **Files:** `framekernel/frame/src/cpu.rs`: `stop_with`, new
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26
- **Applicable specifications:** the Intel SDM and the AMD64 Architecture Programmer's Manual, for `UD2` and the exception #UD
- **Architecture decision:** ADR-0021's Amendment 2, P6
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-26. The Chief Security Architect's
  session read both parts and the kernel source behind them (one AI review), 2026-12-26. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** `cargo xtask boot-typed-keys`: three of its boots end with this stop
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

`stop_with` puts four values into RAX, RBX, RCX and RDX and runs into `ud2`, an instruction that is undefined on purpose. The kernel
reports the exception and never goes on. `cargo xtask` then looks in the report for the four values.

It is only in the kernel that is built for typed keys. The release image and the alpha's don't have it.

It is one more `unsafe` block, in a file that may hold them already (decision item 111). What it relies on stands beside it: after the
instruction nothing of this code runs, and its options claim nothing about memory, the stack or the flags. RBX can't be named as an
operand, so it is loaded by an instruction of its own.
