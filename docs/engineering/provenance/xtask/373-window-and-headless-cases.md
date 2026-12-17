# TASKS item 373: package-test holds a refused start in a window, and its early endings refuse the firmware's lines

- **Files:**
  - `developer-tools/xtask/src/package_test.rs`: `begin` (a start with or without a window), `stand_in`, `HELD`, `APART`, `CLOSED`, `holds_a_refusal_in_a_window` and its twin where Unix is not, and `ends_early`'s closing lines and its refusal of the firmware's lines, with its four callers;
  - `developer-tools/xtask/src/second_monitor.rs`: `SecondMonitor::quit` and `quit_on`, which waits for the monitor's prompt and for QEMU's end, and their three tests.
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
  - at `0e1befab`, where `quit` waits for the monitor's prompt and for QEMU's end: xtask's tests, 1,269 passed, 0 failed, 2 ignored, `second_monitor`'s three among them; Clippy with `-D warnings` is clean; `package-test` passed, its window case held for 25 s. With the old `quit` put back, `quit_waits_for_the_prompt_and_for_qemu_to_end` failed;
  - on CI, the control branch `ci-control/t373-ubuntu` at `0e1befab`, package run 50078711886: the window case passed with the pinned QEMU 11.1.3 (built with neither SDL nor GTK, so the stand-in added `sdl`), with Ubuntu's QEMU 8.2.2 and with Homebrew's QEMU 11.1.4, and said "not run" on Windows. Before the fix, in package run 50074150413, Ubuntu's job hung in this case for its 600 s.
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

`quit` on the monitor, as closing the window does, must then end QEMU within 15 s, and the start within 30 s after, with status 0 and the processor's rows, and leave nothing running. `quit` waits for the monitor's prompt and keeps the connection until QEMU closes it: on CI's Ubuntu job, that system's QEMU 8.2.2 never acted on a `quit` whose connection closed at once, and the case hung for 600 s. A case that fails asks QEMU to quit, and what is left of the start is stopped. Where no POSIX shell runs the stand-in, on Windows, the case says "not run".

**Without a window.** `ends_early` now takes the closing lines a case must have. The changed kernel and the processor below the baseline require the loader's two. Every early ending refuses the firmware's lines after a return, which followed the loader's refusals before TASKS item 373.
