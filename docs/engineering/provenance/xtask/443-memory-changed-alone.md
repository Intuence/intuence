# TASKS item 443: package-test starts the package with its memory changed alone

- **Files:**
  - `src/package_test.rs`:
    - one real start more, with 1G in the line of `-m` and nothing else changed. It has to end with QEMU's own error, and then the two rows on the changed memory, with 1024 MiB;
    - the row on an earlier start's QEMU, in its new form;
    - the test that each change to a start file is in one place of either file has this change too;
    - with the mend of 2026-12-24, one real start more, with `1T` there. It has to end with QEMU's own error and reach the start file's last row, and it may not say how much memory it was started with. The same test holds that each start gets the amount that it names.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23, and the start with `1T` on 2026-12-24. The rows are the HCI Architect's.
- **Applicable specifications:** none.
- **Architecture decision:** none. The Founder session's points on the start files, under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23:
  - xtask's 1366 tests passed on this commit's code (`f8378885…`).
  - `cargo xtask package-test` passed with QEMU 11.2.0, with this start (`3584d596…`).
  - The start with `1T`, on 2026-12-24: the test on the changes to a start file passed, and failed with a planted fault that gives the start another amount (`2ebd08c2…`). The start itself runs in the whole `package-test` that the pull request names.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why QEMU refuses that start.** The package's machine has two nodes of memory, and their sizes have to add up to the whole. A person who changes the one line that says 512M changes the whole alone.

**Why there is a start with 1T.** The start files read a number, and one with M or G. After anything else the amount is empty, and `start.cmd` had one line that `cmd.exe` cannot read then (`alpha-package`'s entry on this item has the reason). No other start here leaves the amount empty.

**Limit:** if a later QEMU took such a start, this check would fail at the row that it asks for. The start files would not be wrong then, and the check would need another change that QEMU refuses. The same holds for `1T`.
