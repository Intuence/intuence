# TASKS item 373: a refused start stays, with its reason on the screen

- **Files:**
  - `boot/uefi/src/ending.rs` (new): `CLOSING`, `HAND_BACK`, `DISARM_CODE`, `Said`, `Refusal`, `Disarmed`, `close`, `Ending` and `ending`, with their host tests and compile-fail doctests;
  - `boot/uefi/src/main.rs`: `efi_main`'s two endings through `refused`; `disarm_watchdog`, an `unsafe fn`; `PANIC_WATCHDOG`; `fail`, which now returns a `Refusal`, and so `boot()` and `MapFailure::report`; the reasons of seven paths that had none; the panic handler while boot services run, which takes its two pointers on entry;
  - `boot/uefi/src/protocols.rs`: `SetWatchdogTimerFn`;
  - `boot/uefi/src/lib.rs`: the module.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-17. The closing lines and the hand-back line are the HCI Architect session's words, accepted by the Founder session (owner item 440).
- **Applicable specifications:** UEFI 2.11 (the local copy; its download record names a third-party file store, and it was not compared with the publisher's file), read on 2026-12-17: §3.1.1 (the boot manager after a boot option returns), §3.1.2 (the watchdog it arms for 5 minutes), §7.5.1 (`SetWatchdogTimer`: its parameters, the firmware's reserved codes 0x0000 to 0xFFFF, and its statuses).
- **Architecture decision:** ADR-0002 Amendment 9, accepted by the Founder session under owner item 440 on 2026-12-17, with TASKS item 373's plan (`t373-plan.md`, SHA-256 `e2b7424c…`) and the coordinating session's answers and rulings.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** an independent read-only review of the loader's diff by a separate agent (Claude Opus 5.5), 2026-12-17. It found four defects, each fixed before the final head: the hand-back line's prefix and place, a reason the console refused, the disarm's unchecked pointer in a safe function, and the panic handler running inside itself. It checked the transmute, the function type against §7.5.1, and `misc[2]`'s offset. No person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - at `d57adbf8`: the crate's 154 host tests and its 8 doctests, 4 of them `compile_fail`; `boot-alpha` and `boot-loader-hold` (330 s past the watchdog) under QEMU's software processor on the development Mac;
  - the doctests' four controls in `doctest-controls`;
  - the controls C1 (the old return), C3 (a reason removed), C2′ (interrupts on, no disarm) failing, and C2″ (interrupts on, the disarm kept) passing;
  - the built loader's disassembly, every `hlt` in a `cli; hlt; jmp` loop;
  - TASKS item 373's entry has the figures.
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF) in the tests, as for every boot test; how its watchdog behaves while interrupts are masked was measured, not read.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** QA's report 8 (fault 1): in a window, a processor the loader refused left the firmware's shell on the screen, which had cleared the reason. Every refusal before `ExitBootServices` returned its status to the firmware, whose next boot option under QEMU is its shell.

**What the loader does now** (ADR-0002 Amendment 9). A refusal, or a panic while boot services run, disarms the watchdog that the boot manager armed for it. If the answer is success, or "unsupported" (no watchdog), and the reason was written, it writes the two closing lines under the reason and halts for good, with `cli` and `hlt` repeated. Otherwise it writes one line saying the firmware's own lines follow, and returns the status, as before. Bench builds are unchanged.

**What holds the order.**
- `Said` and `Refusal` are made only by the functions that write their line, and only when it was written.
- `Disarmed` is made only by `ending`, from `SetWatchdogTimer`'s answer.
- `close` takes both.
- So the closing lines stand only under a written reason, and only after the call answered. No boot under QEMU could show a lost disarm, since a firmware whose watchdog is a timer event cannot fire it while interrupts are masked. The type holds it instead (the coordinating session's ruling, accepted by the Founder session).

**This is the development snapshot's ending, for QEMU.** Before any build meant for a real computer, a refusal waits for a key and returns to the firmware instead: TASKS item 384.
