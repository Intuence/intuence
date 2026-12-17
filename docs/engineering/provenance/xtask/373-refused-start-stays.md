# TASKS item 373: the refused boots check that the loader stays; `cargo xtask boot-loader-hold`

- **Files:**
  - `developer-tools/xtask/src/alpha.rs`: `LOADER_CLOSING` and `FIRMWARE_AFTER` (both `pub(crate)`, xtask's one copy, which `package_test` reads), `LOADER_BANNER`, `REFUSED_QUIET`, `HOLD_QUIET`; `refused`'s markers, failure words, quiet time and check; `refused_and_stayed`, `refused_before_the_kernel`'s new rules, `held_past_the_watchdog`, and `hold` (`cargo xtask boot-loader-hold`); `boot-alpha`'s summary line; the tests;
  - `developer-tools/xtask/src/doctests.rs`: four controls, one for each `compile_fail` doctest of the loader's `ending.rs`;
  - `developer-tools/xtask/src/main.rs`: one dispatch line, beside `boot-alpha`, as the coordinating session allowed (a guard read of its window, then the Edit tool for that line alone).
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** UEFI 2.11 §3.1.2 (the boot manager's 5-minute watchdog), for the hold's 330 s; read in the local copy on 2026-12-17.
- **Architecture decision:** ADR-0002 Amendment 9, accepted by the Founder session under owner item 440 on 2026-12-17, with TASKS item 373's plan and the coordinating session's conditions.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - at `d57adbf8`: xtask's 14 `alpha` tests; `boot-alpha` in 241 s, its two refused boots 17.2 s each; `boot-loader-hold` in 338 s;
  - the controls C1, C3 and C2′ failing it, and C2″ passing;
  - the four doctest controls in `doctest-controls`;
  - TASKS item 373's entry has the figures.
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF), as for every boot test.
- **Open-source references consulted (§3):** none.

## Narrative

**The refused boots.** `boot-alpha`'s two boots on processors below the baseline (without AVX2, and without BMI2) now require the loader's two closing lines right under its refusal. They read on for 15 s instead of 2, and nothing may follow: none of the firmware's lines after a return ("BdsDxe: failed to start", its shell's), no reset (QEMU runs with `-no-reboot`), no other line. Each boot takes about 17 s, so the boot matrix takes about 26 s more.

**The hold.** `cargo xtask boot-loader-hold` reads one such refusal on for 330 s, past the firmware's 5-minute watchdog: no reset, no second start of the loader, nothing after the closing lines.
- `package.yml` runs it after `package-test`, in its pinned-QEMU Linux job alone, where the loader changes.
- Under `cli; hlt` it cannot see whether the loader disarmed the watchdog, which the loader's `Disarmed` type holds.
- It catches the hold being lost for any reason, for instance a change that turns interrupts on without the disarm, which TASKS item 384's wait for a key risks.

**The doctests' controls.** Each of the four `compile_fail` doctests of `ending.rs` has a control: the smallest plant that lifts its refusal (a field made public, or `close` without its `Disarmed`), under which the doctest must build. They show that each is refused for the reason it names.
