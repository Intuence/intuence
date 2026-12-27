# TASKS item 246: the numbers and the layouts of the two calls

- **Files:** `runtime/abi/src/lib.rs`
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23 and 2026-12-26 (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work read these changes on 2026-12-27. The Chief Security Architect's session (an AI session) read the
  interface's definition on 2026-12-27, which a test holds this file against, and not the file itself. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the host: 15 tests passed (2026-12-27). `framekernel/syscalls/tests/against_intuence_abi.rs` holds each number,
  right and offset against what is generated from the interface
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The call numbers `PROCESS_CREATE` and `PROCESS_START`, the rights of a child's handle, and the layouts `process_limits`, `start_request`
and `start_grant`. The numbers belong to one release (CLAUDE.md §42), and no program outside it may rely on them.
