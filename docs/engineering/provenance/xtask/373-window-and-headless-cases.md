# TASKS item 373: package-test holds a refused start in a window, and its early endings refuse the firmware's lines

- **Files:**
  - `developer-tools/xtask/src/package_test.rs`: `begin` (a start with or without a window), `stand_in`, `HELD`, `APART`, `holds_a_refusal_in_a_window` and its twin where Unix is not, and `ends_early`'s closing lines and its refusal of the firmware's lines, with its four callers;
  - `developer-tools/xtask/src/second_monitor.rs`: `SecondMonitor::quit`.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none.
- **Architecture decision:** ADR-0002 Amendment 9, accepted by the Founder session under owner item 440 on 2026-12-17, with TASKS item 373's plan (`t373-plan.md`, SHA-256 `e2b7424c…`), whose start files' side is lane C's.
- **Source dependencies:** unchanged. `alpha::LOADER_CLOSING` and `alpha::FIRMWARE_AFTER` are lane A's, in `373-refused-start-stays.md` beside this file.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.0, QEMU 11.1.3, 2026-12-17, at `b6e0b80a`, lane A's final head merged:
  - `package-test` passed. Its window case held the loader's reason and closing lines for 25 s, with the terminal quiet, and closing the window gave the processor's rows; the changed kernel and the processor below the baseline ended by themselves in 5.5 s each, with the closing lines and none of the firmware's;
  - xtask's tests: 1,266 passed, 0 failed, 2 ignored; Clippy with `-D warnings` is clean;
  - `boot-test` (20 of 20), the product-name gate, the quick gates and `cargo xtask check` passed;
  - no planted control was run for these cases.
- **Known external firmware/data dependencies:** QEMU's EDK2 firmware (OVMF), which the start file finds through the real QEMU's own firmware lists, as for every start of the package.
- **Open-source references consulted (§3):** none.

## Narrative

QA's report 8 found that a start refused in a window left the firmware's shell on the screen. Lane A's loader now writes why and two closing lines, and holds. This is the start files' side of the test.

**In a window.** `package-test` starts the package with `start.sh` and no `--headless`, on a processor the loader refuses. A stand-in for QEMU, written by xtask first in `PATH`:
- answers `-display help` as the real QEMU does, adding `sdl` where that lists no window of its own, so that the start file takes its window's path;
- gives QEMU `-display none` in place of the window the start file chose, and a second monitor in place of `-monitor none`;
- then becomes the real QEMU, which is the one the start file would take: the first in `PATH`, or else one in the start file's own folders.

So the case runs where no window can be shown, as on CI. 15 s after the refusal:
- the record must have the loader's two closing lines and none of the firmware's lines after a return;
- the terminal must have none of the start file's rows yet (the plan's answer Q5 (a));
- two pictures of the screen 10 s apart, through the second monitor, must be the same and of more than one colour.

`quit` on the monitor, as closing the window does, must then end the start with status 0 and the processor's rows, and leave nothing running. A case that fails ends QEMU before it reports. Where no POSIX shell runs the stand-in, on Windows, the case says "not run".

**Without a window.** `ends_early` now takes the closing lines a case must have. The changed kernel and the processor below the baseline require the loader's two. Every early ending refuses the firmware's lines after a return, which followed the loader's refusals before TASKS item 373.
