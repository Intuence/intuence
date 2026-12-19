# TASKS item 384: a build for a real computer waits for a key or 5 minutes, then returns

- **Files:**
  - `boot/uefi/src/ending.rs`: `KEY_LINES`, `KEY_WAIT_SECONDS`, `KEY_WAIT_100NS`, `Waited`, the `Keyboard` trait and `close_and_wait`, with host tests and a compile-fail doctest; after review (d), design B: `WAIT_WATCHDOG_SECONDS`, the token `ArmedForWait` and `armed`, the record `Watchdog`, the HCI Architect session's `RESTART` and `BY_HAND`, the `PanicFirmware` trait and `panic_close`, with host tests and a compile-fail doctest;
  - `boot/uefi/src/main.rs`, under the cfg `intuence_real_computer` only: `refused`'s arm and wait; the module `real_computer` with `FirmwareKeyboard` (`Reset`, `CreateEvent`, `SetTimer`, `WaitForEvent`, `ReadKeyStroke`, `CloseEvent`), `arm_watchdog`, `panic_ending`, `Firmware` and `exit`; `PANIC_IMAGE`, `PANIC_SYSTEM_TABLE` and `WATCHDOG`; the panic handler's ending through `Exit`; and a `compile_error!` if the cfg comes with the bench cfg. In every non-bench build, `disarm_watchdog` became `set_watchdog`, with a timeout, 0 to disarm;
  - `boot/uefi/src/uefi.rs`: `Status::ABORTED`, `Event`, `InputKey` and the text input protocol, with layout asserts; three comments that said "not used yet";
  - `boot/uefi/src/protocols.rs`: the event services' and `Exit`'s types and indexes, `EVT_TIMER` and `TIMER_RELATIVE`, with asserts of the arrays' offsets.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-19. The key lines are the HCI Architect session's words (`t384-key-lines.md`, SHA-256 `7213f95c…`), and so are the panic's restart and by-hand lines (`t384-panic-restart-lines.md`, SHA-256 `ccc6e82c…`, copied into the code by script), each accepted by the Founder session (owner item 440).
- **Applicable specifications:** UEFI 2.11 (the local copy; its download record names a third-party file store, and it was not compared with the publisher's file), read on 2026-12-19: §3.1.1 and §3.1.2 (the boot manager and its watchdog), §4.4.1 (the boot services table's order), §7.1.1, §7.1.3, §7.1.5 and §7.1.7 (`CreateEvent`, `CloseEvent`, `WaitForEvent`, `SetTimer`), §7.4.5 (`Exit`), §7.5.1 (`SetWatchdogTimer`), §12.3 with §12.3.2 and §12.3.3 (the text input protocol's `Reset`, `ReadKeyStroke` and `WaitForKey`), and Appendix D (`EFI_ABORTED`, `EFI_NOT_READY`).
- **Architecture decision:** ADR-0002 Amendment 9 as the Founder session revised it under owner item 440 on 2026-12-19: a key or 300 s, whichever comes first, with the loader's own timer event; its watchdog step revised the same day under owner item 440 after review (d), design B: armed for 360 s, never disarmed, in a build for a real computer; TASKS items 384 and 386's plan (`b36-plan-386-384.md`, SHA-256 `68574da9…`), and the plan for review (d)'s findings (`plan-d-C4.md`, SHA-256 `6e0b23a7…`; `plan-d-C4-I2-v2.md`, `4c2596aa…`; `plan-d-C4-B.md`, `90f267fd…`).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** a new cfg, `intuence_real_computer`, declared in the workspace's `check-cfg`; no build sets it yet, and none that sets it ships before TASKS item 395 has passed.
- **Code review:** no person has reviewed it. Review (d), by a separate AI session given only the code, the UEFI sections it cites and its invariants, read C2 `bcd9b762` (`b36-review-d-C2-report.md`, SHA-256 `c45e3990…`): the unsafe code, the panic statics and the cfg's attributes sound; I-1 moderate; I-2, I-4, I-6 and D1–D8 low. Each is fixed or stated as a limit in C4, as TASKS item 384's entry says, and C4's interdiff goes back to the same reviewer.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** to be run in batch b36's pre-check, c8w and turn, and recorded here before it lands:
  - the crate's host tests: the key lines' widths and characters, the 300 s and the 360 s; the ending with a key, with the timeout, with a keyboard that cannot be reset, and with a wait the firmware refused; the compile-fail doctests that only a `Said` and an `ArmedForWait` reach `close_and_wait`, and that only `armed` makes the token; the panic's two closing lines' widths and characters; the arm's answer, its token and its record, `EFI_UNSUPPORTED` recorded as a call that failed; and `panic_close` over a fake firmware: the arm, the wait and `Exit`; no watchdog; a failed wait; no `Exit`; tables gone after a refusal's arm, with the boot manager's untouched, and after a failed call; and no words;
  - `cargo xtask boot-loader-wait`: with no key, nothing for 295 s, then the firmware's lines by 330 s, and no reset and one start of the loader to 450 s; Enter after the key lines, the firmware's lines at once; a key typed before the loader starts, discarded;
  - controls (c8w, each a hashed patch to the loader booted once with `boot-loader-wait`, then restored): W1, no arm, the boot manager's watchdog resets QEMU before the wait ends; W2, a spin after the wait, the loader's arm resets QEMU within 360 s of it; W3, no `Reset`, the early key ends the wait at once; W4, no timer event, the loader's arm resets QEMU about 360 s in.
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF) in the tests; that its keyboard events and timer events work while the loader waits is measured by the boots, not read in its source.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** TASKS item 373's hold is the development snapshot's ending, for QEMU. On a real computer it would stop the firmware from trying its other boot options until the power is cut.

**What a build for a real computer does.** After the reason, the loader arms the watchdog for 360 s, never disarming it, discards any key already typed, writes the two key lines under the reason, and waits on two events: the keyboard's, and a timer of its own set for 300 s. Whichever comes first ends the wait, and the loader returns the refusal's status, so the boot manager tries its next option and disables the watchdog (UEFI 2.11 §3.1.2). After the wait it writes only through the system table's console output. Where the keyboard or a service cannot be used, it writes the hand-back line and returns at once. A panic before `ExitBootServices` arms and waits the same way, then calls `Exit` with `EFI_ABORTED`; where `Exit` cannot be called or is refused, it writes the restart line where a watchdog is known to run, or the by-hand line, and spins until the watchdog resets the machine.

**Why the arm (review (d), design B).** The disarm left any hold after it in place for good: a panic during the wait, or in the panic's own ending, under key lines promising the next way to start. With the arm past the wait, every such hold ends in the watchdog's reset, and the boot manager disables it on a normal return. A table of every spin path, and what ends each, is in ADR-0002's Revision of Amendment 9.

**Deviations from the plan's words,** named in the hand-over:
- the check-cfg entry is in the workspace's `Cargo.toml`, where every other loader cfg is declared, not in `boot/uefi/Cargo.toml` as the plan's table said;
- the panic path keeps the image handle and the system table, whose keyboard and boot services it validates again, not the keyboard alone.

**Stated limits.**
- On an unattended computer with no serial record, the reason is gone once the firmware goes on.
- On firmware that leaves the watchdog armed when a boot option returns, against §3.1.2, a refusal is followed by a reset about 60 s later: a refusing first boot option loops about every 6 minutes, with that minute in the firmware's own menu.
- A hold with no console left ends in the watchdog's reset with no line of its own. After a reset the same panic can come again if this boot option is still first, and the firmware menu's key differs between computers.
- A panic's `Exit` leaves the loader's own allocations unfreed, as a refusal's return does today, and any file-system handle open at the panic.
- A fired `WaitForKey` followed by `EFI_NOT_READY` counts as a failed wait; the specification does not settle whether that can happen.
- After the key lines, a wait that fails writes the hand-back line under them, not right under the reason.
- A panic's words are not wrapped on a screen, and no empty row comes before its key lines.
- No boot exercises a panic's ending or `Exit` in a build with the cfg, and the firmware keyboard's calls have no host test: TASKS item 395.
- No usability test of the key lines or of the panic's two closing lines has been run.
