# TASKS item 246: a comment that counts the stubs' ends

- **Files:** `runtime/core/src/lib.rs`, its text alone. The library's code is generated from the interface, and has two stubs more
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23 and 2026-12-26 (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work and the Chief Security Architect's session (an AI session) each read the change on 2026-12-27. No person
  has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** in the linked image, 14 stubs are followed by the next one, 8 by `int3`, and 1 is the last (`iface-4`, 2026-12-27)
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The library has one stub for each call of the kernel, so it has two more now. The text says how many of the stubs that return are
followed by the next stub, by the linker's `int3`, and by neither. The figures are the linked image's.
