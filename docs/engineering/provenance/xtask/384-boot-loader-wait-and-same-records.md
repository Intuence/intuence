# TASKS items 384 and 386: the loader for a real computer under QEMU, and the refusal records compared

- **Files:**
  - `developer-tools/xtask/src/real_computer.rs` (new): `cargo xtask boot-loader-wait`, its build of the loader with the cfg, Clippy on it, its three boots and their checks, the cfg's gate lists, and the key lines' and hand-back line's copies tied to the loader's source; with host tests;
  - `developer-tools/xtask/src/same_records.rs` (new): `cargo xtask same-records BEFORE AFTER --count N`; with host tests, which are its controls;
  - `developer-tools/xtask/src/toolchain.rs`: `real_computer_config`, the cfg for the UEFI target alone;
  - `developer-tools/xtask/src/bench.rs`: the cfg and its configuration function in the bench gate's list (F1); a test's `Completed` given the new field;
  - `developer-tools/xtask/src/reproducible.rs`: the reproducible gate holds the build's words out of every other image (F2);
  - `developer-tools/xtask/src/alpha.rs`: `REFUSED_PROCESSORS`, `LOADER_REFUSES` and `LOADER_BANNER` made `pub(crate)`;
  - `developer-tools/xtask/src/package_test.rs`: its `Completed` given the new field, one line;
  - `developer-tools/xtask/src/main.rs`, through the guard's windows: the two modules; `Loader::RealComputer` and its arms; `Completed`'s field `first_after_markers` and the quiet loop that sets it; and the two commands.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-19.
- **Applicable specifications:** UEFI 2.11 (the local copy; its download record names a third-party file store, and it was not compared with the publisher's file), read on 2026-12-19: §3.1.1 and §3.1.2, for the bounds the boots check. QEMU's monitor command `sendkey` is used as xtask's other boots already use it; its documentation was not read for this task.
- **Architecture decision:** ADR-0002 Amendment 9 as the Founder session revised it under owner item 440 on 2026-12-19; TASKS items 384 and 386's plan (`b36-plan-386-384.md`, SHA-256 `68574da9…`) with the Founder session's three additions; the coordinating session's rulings on `same-records` (N fixed at 13) and its two limits, accepted by the Founder session (owner item 441).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** to be run in batch b36's pre-check and turn, and recorded here before it lands:
  - xtask's host tests, the new modules' among them. `same_records`'s controls are each a test: one byte planted, a record on one side only, a trailing byte, too few and too many, a log that is no refusal's left out, one folder given twice, and the tie of the two lines it looks for to the loader's `ending.rs`;
  - `cargo xtask boot-loader-wait`'s three boots, and the controls on edited copies of the loader that TASKS item 384's loader entry lists;
  - `cargo xtask same-records` over the 13 refusal records of main `446a636a`'s run and the batch's.
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF) in the boots; the firmware's line "BdsDxe: loading Boot", at which the early key is typed, is seen in its boots, not read in its source.
- **Open-source references consulted (§3):** none.

## Narrative

**`boot-loader-wait`** builds the loader with `intuence_real_computer` alone, into a target directory of its own, and boots it three times on a processor without AVX2, which the loader refuses before it reads the kernel:
- **early:** a key typed at the firmware's "BdsDxe: loading Boot" line, before the loader starts. The loader's `Reset` must discard it, so nothing may follow the key lines for 30 s;
- **Enter:** `sendkey ret` once the second key line is in the record. The firmware's line after a return must follow within the boot's 180 s;
- **no key:** COM1 alone, read for 340 s. The first output after the key lines must come between 295 s and 330 s after them, and QEMU must not reset.

The new field `first_after_markers` is the time from the last marker to the first output after it, so the third boot judges the timeout and not the boot's length.

**`same-records`** is the Founder session's first addition to the plan: for every start the loader refuses in the tests, the whole serial record with the batch's loader equals main's, byte for byte. It reads two folders, each from one side's own run, and picks the records holding the loader's first closing line or its hand-back line. The two sides must have the same such records by name, exactly N of them, and every pair the same bytes. Each stop prints a `STOP:` line, naming the first line that differs, and it compares every pair before it stops. It boots nothing.

**Stated limits** (the Founder session, owner item 441):
- `boot-alpha`'s two refusals share one label, so its record of the processor without BMI2 replaces the one without AVX2. AVX2's refusal is compared through `boot-loader-hold`'s record. A label change waits for a task that may open that span of xtask's main file.
- `package-test`'s four loader refusals keep no raw record, so they are not compared. They still run as pass or fail in CI's four package jobs, and the same loader paths are in the records compared: a rejected kernel in `boot-test`'s, and a processor below the baseline in `boot-alpha`'s and `boot-loader-hold`'s.
