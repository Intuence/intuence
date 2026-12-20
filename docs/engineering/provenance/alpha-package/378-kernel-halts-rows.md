# TASKS item 378: a start without a window ends on the kernel's two halts, and says rows for them

- **Files:**
  - `src/launcher.rs`: `Stops`'s `halted`, the lines after which the system halts on an error in its own code with no place to name; `all()` looks for them after a panic's and an exception's lines; `@HALTED@` and `@CMD_HALTED@`; and the test `the_kernel_s_own_halts_have_rows_in_both_files`, with its helper `unusable_rows_saying`.
  - `src/start.sh` and `src/start.cmd`: a halted branch after the panic and exception branch, with a fault's rows and the record's line said as its row. In `start.cmd`, `:halted` is made as `:unusable` is, under delayed expansion only.
  - `tests/start_script.rs`: both halts among its cases, run in `sh`, `bash` and `dash`.
  - `tests/download_lines.rs`: its `Stops` takes the new field.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.5), 2026-12-20, from lane C's plan.
- **Applicable specifications:** none.
- **Architecture decision:** none; TASKS item 378, on lane C's plan `t378-plan-lane-c.md` (`a3014939…`), accepted by the Founder session, (a) on its four questions, under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, QEMU 11.1.3, 2026-12-20: lane C2's turn c1-test at C1 `58bc9ac7` (summary `be494bf4…`), alpha-package's tests, 91 passed, 0 failed, `the_kernel_s_own_halts_have_rows_in_both_files` among them; package-test's two starts each ended by itself in 3.4 s and said its rows; the same in each later turn. On CI, draft PR 547 at C2 `b68d2f82`: "Test the package" run 50603144233, all six jobs passed; on its Windows job 156142405809 (QEMU 11.1.0), each start ended by itself in 4.6 s and said its rows, through `start.cmd`. The control, draft CONTROL PR 548 (`start.cmd` with its `goto halted` deleted), run 50604085269: the Windows job 156145358952 failed on the boot-flow record, "it did not say "it stopped on an error in its own\ncode."", and the four other hosts passed; its host check (job 156147774003) failed in `the_kernel_s_own_halts_have_rows_in_both_files` and `the_windows_file_is_whole`. TASKS item 378's entry in `docs/engineering/TASKS.md` has the sources of each figure.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The kernel halts in two places without a stop line: where its loader did not apply its relocations, before the console exists, and where it did not start on its boot flow. A start without a window that met either ran on until the record's quiet bound. Both start files now know the two lines: after a panic's and an exception's, they look for them, end the start with status 1 at once, and say a fault's rows with the record's line as its row.

Neither halt is provoked here. No QEMU option reaches them, and no kernel or loader file changed, so the images are byte for byte the same. The starts that show the branch plant the line in the record the start keeps.

Both halts come before the framebuffer is attached, so a window shows neither. The start file's rows, once the window is closed, are where a person reads them. That limit is stated in `docs/design/ALPHA_SCREENS.md`, not changed.
