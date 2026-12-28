# TASKS item 246: the tests of the kernel's interface follow it

- **Files:** `developer-tools/vidl/src/tests/definitions.rs`, `tests/generated.rs`, `tests/programs/kernel_differential.rs`,
  `tests/programs/syscall_api.rs` and `tests/programs/two_sides.rs`; and the interface itself, `sdk/interfaces/system.kernel.iface` with
  its lock. No code of the generator changes
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-25 to 2026-12-27
- **Applicable specifications:** ADR-0005 Amendment 13, K1 to K4 and K9, with its notes of 2026-12-04, 2026-12-23 and
  2026-12-27
- **Architecture decision:** owner item 468 and the Founder session's rulings of 2026-12-23 and 2026-12-26 (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session (an AI session) read the plan and every commit, 2026-12-25 to 2026-12-27. An AI agent
  that had no part in the work read these changes on 2026-12-27. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** on the host: 87 tests passed (2026-12-27). `one_kernel_call_returns_a_new_process_and_needs_the_right_to_launch`
  takes the place of `no_kernel_call_returns_a_new_process_or_thread`
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The old test held that no call of the kernel returns a process or a thread, and pinned the interface's version. The new one holds that
one call does, that it asks for the right to launch, and that no other does. It pins the version too, so the next one has to look at row
O2 of the threat model again.

The differential test compares the generated decoder with the kernel's checks as they were written by hand. The two new calls never
existed in that form, so what they check was written for this test from K1 to K3: the right to launch before all else, then the handle,
then each list's bound of 64. It's the same author's reading of the same text, and no independent one.

One test builds the kernel's types and a program's types and holds what both print equal to the definition. Its program names each set of
rights by hand. The new set, `child_process_rights`, was missing from that list when the step was first tested, and the test was red. The
list has it now, by the constant's name, and nothing else in the test changed. The first boot then found a second gap of this kind, in
xtask's list of a boot's lines (its entry says which).
