# TASKS item 424: start.sh names a QEMU that an earlier start left running, and starts no other beside it

- **Files:**
  - `src/start.sh`:
    - QEMU's own process number stands in `run/machine` from before QEMU runs until the start file has seen it end;
    - the next start looks at that number first. Where `ps` shows this folder's QEMU, it names the process and the line that ends it, and starts nothing. Where `ps` says nothing, it says so, and tells nobody to end the process. Where the number is another program's, it goes on;
    - a `run/machine` that can't be written stops the start before QEMU runs.
  - `tests/start_script.rs`: four tests, named below.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The rows' words are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The HCI Architect's rows (`t424-leftover-qemu-rows.md`, `dddc502d…`), and the Founder session's ruling under owner item 440: where `ps` can't say what the living number is, the rows must not tell a person to end it.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23, with a small program in QEMU's place:
  - The crate's 124 tests passed on this commit's code, four more than before it, and xtask's 1355 (main log `c85975f7…`). A run before that one had 123 of the 124: it found the fault in the first draft that the narrative tells of (main log `7efe3ba4…`).
  - `a_machine_that_outlived_its_start_is_named_and_gets_no_other_beside_it`, `a_process_that_cannot_be_looked_at_is_never_to_be_ended`, `a_number_that_is_not_this_folder_s_qemu_stops_no_start` and `a_start_that_cannot_write_its_machine_s_number_starts_none` passed.
  - Seven planted faults in `start.sh` as the pull request's last commit has it, one at a time, each caught by the test and the line that were named before the run: nobody looks at an earlier start's QEMU; any living program counts as it; any QEMU counts as this folder's; the start goes on where `ps` says nothing; the start file's own number is looked at first; the number stays after QEMU has ended; and the file for the number is not made before QEMU is begun.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**What was wrong.** A start file that is killed outright can't end its QEMU. That QEMU goes on, and a new start from the same folder would write to the same record and the same disk image. The start file already refused a second start while the first start file lives. It did not see a QEMU whose start file had gone.

**The number is there before QEMU is.** A small shell writes its own number and then becomes QEMU, so there is no moment in which QEMU runs and its number is not written.

**The file is made before that, in the step that copies the disk image.** So a `run/machine` that can't be written gets the rows on the folder, and not those for an error of QEMU's, which never ran. The shell's own line about it, which has this folder's whole path, is put away. In the first draft it wasn't, and `a_start_that_cannot_write_its_machine_s_number_starts_none` failed on it: that test wants our last row to be the last thing said.

**The start file ends no process.** It names one and leaves the decision to the person.

**One harmless race.** The earlier QEMU can end between the look and the refusal. Then the rows name a process that has just gone, and `kill` on it does nothing. Both sets of rows tell the person how to start again, so no test was added.

**Limits:**
- macOS and Linux only. `start.cmd` has its own way with `run\qemu.pid` (TASKS item 399).
- A system gives a number to another program in time. If that program is itself a QEMU whose command names a `run/test-disk.img`, from another folder of this package, the rows name it as this folder's. The start is then refused where it could have gone on.
- An earlier start whose start file still lives is told of by the check that was there before, where this one does not stop the start first.
