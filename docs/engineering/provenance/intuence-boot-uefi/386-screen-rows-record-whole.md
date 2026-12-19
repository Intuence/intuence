# TASKS item 386: the refusal screen in rows, the record whole

- **Files:**
  - `boot/uefi/src/devpath.rs` (new): the console's device paths read with checked lengths, split into instances, and each told a screen or the record by whether it has a UART node; with host tests;
  - `boot/uefi/src/wrap.rs` (new): `rows()`, a line broken into rows of a screen's width; with host tests;
  - `boot/uefi/src/split.rs` (new): `Split`, which writes the record devices each line as it is and each screen its rows, clears only screens, and gives only screens the empty row before the closing lines; with host tests over fake devices;
  - `boot/uefi/src/console.rs`: `Instance`, one device's `OutputString`, `QueryMode` and `ClearScreen`; `Consoles`, today's `ConOut` or the split; after review (d), `Consoles::unsplit` and `Instance::new`'s Safety section on `HandleProtocol`'s interfaces;
  - `boot/uefi/src/main.rs`: `split_console` before the banner, `Consoles` in place of `ConOut`, and the screens' empty row in `refused`; after review (d), `get_variable` an `unsafe fn` with a Safety section, and `console_protocol`'s Safety section on the path's form; after review (d2), issue E, its one call's SAFETY comment on the path built just above;
  - `boot/uefi/src/uefi.rs`: the text output protocol's `QueryMode`, `ClearScreen` and `Mode`, with layout asserts;
  - `boot/uefi/src/protocols.rs`: `GetVariable`, through a runtime-services table checked by its signature; `LocateDevicePath`; the global variables' and the text output protocol's GUIDs;
  - `boot/uefi/src/text.rs`: `unit` and `REPLACEMENT`, shared with the rows;
  - `boot/uefi/src/ending.rs`: the screen-only empty row's test;
  - `boot/uefi/src/lib.rs`: the three modules.
- **Authoring agent or contributor:** lane A (Claude Opus 5.5), 2026-12-19. The rows' rule is the HCI Architect session's (`t386-wrap-and-clear.md`, SHA-256 `1aa168eb…`), with the coordinating session's ruling that the record keeps each line whole.
- **Applicable specifications:** UEFI 2.11 (the local copy; its download record names a third-party file store, and it was not compared with the publisher's file), read on 2026-12-19: §3.3 (the `ConOut` variable), §8.2.1 (`GetVariable`), §10.2 and §10.3 (device paths, their nodes and end nodes), §10.3.4 (the UART node), §7.3.8 (`LocateDevicePath`), §12.4 with §12.4.3, §12.4.5 and §12.4.8 (`OutputString`, `QueryMode`, `ClearScreen`), and Appendix B.2 (the console's escape sequences, which `ClearScreen` sends to a serial terminal).
- **Architecture decision:** TASKS item 386's plan (`b36-plan-386-384.md`, SHA-256 `68574da9…`), accepted by the coordinating session and the Founder session under owner item 440 on 2026-12-19, with the Founder session's three additions; ADR-0002 B5 and Amendment 9, whose "nothing between" gains a clause for the record and an unsplit screen, and ADR-0002's section on this item's screens (accepted by the Founder session under owner item 440 on 2026-12-19, after review (d)).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it. The new unsafe calls (`GetVariable`, `LocateDevicePath`, `HandleProtocol`, `QueryMode`, `ClearScreen` and `OutputString` on each device) went to review (d), by a separate AI session given only the code, the UEFI sections it cites and its invariants (`b36-review-d-C2-report.md`, SHA-256 `c45e3990…`). Its findings for this item, I-1, I-4, I-6, D2 and D3, are fixed or stated as limits in C4, as TASKS item 386's entry says, and C4's interdiff goes back to the same reviewer. The same shape of `boot_services`, a safe function that reads through a table pointer it cannot vouch for, stays on main, a stated limit, for TASKS item 396. Review (d2), by the same session, read C4 `4ef38277` (`b36-review-d2-C4-report.md`, SHA-256 `cfc4378f…`); its findings for this item, D (I-6 moved to `split_console`, a stated limit for TASKS item 396), E (a SAFETY comment) and K (ADR-0002's row widths and empty row), are answered in C5.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** to be run in batch b36's pre-check and turn, and recorded here before it lands:
  - the crate's host tests: the HCI Architect session's example row for row; rows at widths 40, 79 and 100; no row ends with a space; a word longer than a row is cut; device paths with and without a UART node, and malformed ones; the record device given byte for byte what `ConOut` was given; only screens cleared; the fallback; a failing device fails the write and the others are still written, a failing screen and a failing record each, with a planted control for each;
  - `cargo xtask same-records`: the 13 records of the loader's refusals in `boot-test`, `boot-alpha` and `boot-loader-hold`, from main `446a636a`'s run and the batch's, the same byte for byte (the Founder session's first addition, owner item 441).
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF) in the tests, as for every boot test; which device paths its `ConOut` variable names was seen in its boots, not read in its source.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** QA's report 9 saw the loader's reason cut mid-word at a window's edge. The loader wrote through `ConOut`, which passes each string to every console device, so a break written for the screen would have reached the serial record too, whose readers need whole lines.

**What the loader does now.** Before its banner, it reads the `ConOut` variable and splits its device path into instances. An instance with a UART node is the record; any other is a screen. Each is found by `LocateDevicePath`, which must match it to its end node, and opened on its own handle. The record gets each line as `ConOut` would have; each screen gets it in rows of at most 79 columns, or its width less one, broken at the last space, with continuation rows two spaces in. Screens alone are cleared once, before the banner, and get one empty row before the closing lines or the key lines; where the disarm, the arm or the reason failed, the hand-back line comes right under the reason on screens too. A line over 512 units, or a screen too narrow for a continuation row, gets lines unbroken. Any step that fails keeps today's single `ConOut`, unwrapped and uncleared. Bench builds do not split.

**Stated limits.**
- A panic's words are not wrapped on a screen: the panic handler gets no device's pointers.
- `HandleProtocol` gives the loader no hold on a device it finds (UEFI 2.11 §7.3.7, §7.3.9), so it relies on none being removed during its own run, before any wait; after a wait it writes through the system table's `ConOut` alone (review (d), I-1).
- A firmware whose `ConOut` variable is missing or unreadable gets today's screen.
- Whether `ClearScreen` removes the firmware's picture is unmeasured. The specification does not say, and `package-test`'s screen case, which measures it, comes in a later piece of TASKS item 386, after lane C's second pull request (the Founder session's choice, owner item 441).
