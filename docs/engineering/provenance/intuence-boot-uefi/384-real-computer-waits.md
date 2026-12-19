# TASKS item 384: a build for a real computer waits for a key or 5 minutes, then returns

- **Files:**
  - `boot/uefi/src/ending.rs`: `KEY_LINES`, `KEY_WAIT_SECONDS`, `KEY_WAIT_100NS`, `Waited`, the `Keyboard` trait and `close_and_wait`, with host tests and a compile-fail doctest;
  - `boot/uefi/src/main.rs`, under the cfg `intuence_real_computer` only: `refused`'s wait; the module `real_computer` with `FirmwareKeyboard` (`Reset`, `CreateEvent`, `SetTimer`, `WaitForEvent`, `ReadKeyStroke`, `CloseEvent`), `panic_ending` and `exit`; `PANIC_IMAGE` and `PANIC_SYSTEM_TABLE`; the panic handler's ending through `Exit`; and a `compile_error!` if the cfg comes with the bench cfg;
  - `boot/uefi/src/uefi.rs`: `Status::ABORTED`, `Event`, `InputKey` and the text input protocol, with layout asserts;
  - `boot/uefi/src/protocols.rs`: the event services' and `Exit`'s types and indexes, `EVT_TIMER` and `TIMER_RELATIVE`, with asserts of the arrays' offsets.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-19. The key lines are the HCI Architect session's words (`t384-key-lines.md`, SHA-256 `7213f95c…`), accepted by the Founder session (owner item 440).
- **Applicable specifications:** UEFI 2.11 (the local copy; its download record names a third-party file store, and it was not compared with the publisher's file), read on 2026-12-19: §3.1.1 and §3.1.2 (the boot manager and its watchdog), §4.4.1 (the boot services table's order), §7.1.1, §7.1.3, §7.1.5 and §7.1.7 (`CreateEvent`, `CloseEvent`, `WaitForEvent`, `SetTimer`), §7.4.5 (`Exit`), §7.5.1 (`SetWatchdogTimer`), §12.3 with §12.3.2 and §12.3.3 (the text input protocol's `Reset`, `ReadKeyStroke` and `WaitForKey`), and Appendix D (`EFI_ABORTED`, `EFI_NOT_READY`).
- **Architecture decision:** ADR-0002 Amendment 9 as the Founder session revised it under owner item 440 on 2026-12-19: a key or 300 s, whichever comes first, with the watchdog disarmed and the loader's own timer event; TASKS items 384 and 386's plan (`b36-plan-386-384.md`, SHA-256 `68574da9…`).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** a new cfg, `intuence_real_computer`, declared in the workspace's `check-cfg`; no build sets it yet.
- **Code review:** no person has reviewed it. The new unsafe code, the keyboard's and the panic path's, goes to an independent review by a separate AI session, given only the code, the UEFI sections it cites and its invariants, which the coordinating session arranges before it lands.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** to be run in batch b36's pre-check and turn, and recorded here before it lands:
  - the crate's host tests: the key lines' widths and characters and the 300 s; the ending with a key, with the timeout, with a keyboard that cannot be reset, and with a wait the firmware refused; the compile-fail doctest that only a `Said` and a `Disarmed` reach `close_and_wait`;
  - `cargo xtask boot-loader-wait`: with no key, nothing for 295 s, then the firmware's lines by 330 s and no reset; Enter after the key lines, the firmware's lines at once; a key typed before the loader starts, discarded;
  - controls on edited copies of the loader: no disarm, a reset at about 5 minutes; no `Reset`, the early key ends the wait at once; no timer event, nothing returns before 330 s.
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF) in the tests; that its keyboard events and timer events work while the loader waits is measured by the boots, not read in its source.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** TASKS item 373's hold is the development snapshot's ending, for QEMU. On a real computer it would stop the firmware from trying its other boot options until the power is cut.

**What a build for a real computer does.** After the reason and the disarm, the loader discards any key already typed, writes the two key lines under the reason, and waits on two events: the keyboard's, and a timer of its own set for 300 s. Whichever comes first ends the wait, and the loader returns the refusal's status, so the boot manager tries its next option. Where the keyboard or a service cannot be used, it writes the hand-back line and returns at once. A panic before `ExitBootServices` waits the same way, then calls `Exit` with `EFI_ABORTED`.

**Deviations from the plan's words,** named in the hand-over:
- the check-cfg entry is in the workspace's `Cargo.toml`, where every other loader cfg is declared, not in `boot/uefi/Cargo.toml` as the plan's table said;
- the panic path keeps the image handle and the system table, whose keyboard and boot services it validates again, not the keyboard alone.

**Stated limits.**
- On an unattended computer with no serial record, the reason is gone once the firmware goes on.
- A panic's `Exit` leaves the loader's own allocations unfreed, as a refusal's return does today.
- After the key lines, a wait that fails writes the hand-back line under them, not right under the reason.
- A panic's words are not wrapped on a screen, and no empty row comes before its key lines.
- No usability test of the key lines has been run.
