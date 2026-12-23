# TASKS item 378: the kernel's two halts as stop lines of xtask's, and package-test's starts that end on them

- **Files:**
  - `src/package.rs`: `STOP_INVALID_IMAGE`, "intuence-kernel: invalid image", a sixth line of what the loader handed the kernel; `STOP_BOOT_FLOW`, `kernel.rs`'s line whole, the one halted line. The stop lines' test holds both to the kernel's source, and to `report::RELOCATIONS_NOT_APPLIED` as `write_str` writes it.
  - `developer-tools/xtask/src/main.rs`: `boot_failures` gains `package::STOP_BOOT_FLOW`, one line, so a boot that meets it fails at once and not at its timeout. `every_boot_fails_on_each_stop_line`, unchanged, holds every stop line, these two included, to `boot_failures`. Edited with the Edit tool, from windows read through the guarded reader's forms, each command cleared by the coordinating session.
  - `src/package_test.rs`: the case `ends_on_the_kernel_s_own_halts`, which plants each line in the record the start keeps (`kept_record`).
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20, from lane C's plan.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 378, on lane C's plan `t378-plan-lane-c.md` (`a3014939…`), accepted by the Founder session, (a) on its four questions, under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** as in alpha-package's entry for this item (`378-kernel-halts-rows.md`): xtask's host tests in each of lane C2's turns, 1,319 passed at C1 `58bc9ac7` (turn c1-test, summary `be494bf4…`), and package-test's two starts on the development Mac and on CI's Windows job, with control PR 548.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

`ends_on_the_kernel_s_own_halts` starts the package twice, without a window, each time with a record whose last line is one of the two halts. Each start must end with status 1 within 30 s, say its rows, make no file and leave nothing running. On the development Mac that is `start.sh`; on CI's Windows job, `start.cmd`. **Correction, 2026-12-22:** that nothing is left running was not checked until TASKS item 414. The check knows only a QEMU that was seen while the start ran, and these starts never looked.

`boot_failures` takes the boot-flow line, so xtask's own boots fail at once on it. The relocations halt's line, "intuence-kernel: invalid image", becomes a sixth line of what the loader handed the kernel, `STOP_INVALID_IMAGE`.
