# TASKS item 476: package-test names an ending in the loader

- **Files:** `src/package_test.rs`: which ending a start with 64 MiB had, what the start file must say of it, and tests
- **Authoring agent or contributor:** lane D (Claude Opus 5.6), 2026-12-31
- **Applicable specifications:** none
- **Architecture decision:** none
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's, an AI session's, on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** all on 2026-12-31 (macOS, Apple M1 Max, Rust 1.100.1, QEMU 11.2.0), inside `cargo xtask exclusive`, on a draft of this
  change with the same code. What ran on the commit itself, here and on GitHub, stands in its pull request.
  - **Tests:** xtask's tests passed, 1594 with 3 ignored, the 94 of `package_test` among them, and Clippy had no complaint.
  - **Planted faults:** 10, each caught as forecast, from 05:20:13Z to 05:20:57Z. Five are in which line counts as the loader's ending, and
    five in what the start file must say.
  - **The 94 tests were not run again after the faults,** since the turn had stopped at a red test of `alpha-qa`'s before (TASKS item 473).
  - **`cargo xtask package-test`** passed on this Mac, from 06:58:15Z to 07:06:02Z. The start with 64 MiB ended in the loader, with the line
    "cannot allocate 1806 pages for the kernel".
  - **GitHub's four systems** have not run this change yet
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** `package-test` starts the package once with 64 MiB. It knew the kernel's two endings and called every other one
"another", with any reason good enough. In the package jobs of pull request 689 three of the four systems showed "another". That is most
likely the loader's place, as on the development Mac, but those logs don't have the loader's line, so nobody has seen it there.

**A third ending has a name now:** in the loader, which could not get the memory it needs. It counts where the loader's last line says so
and the record has no line of the kernel. The words are those by which both start files find that line. The start file must say its whole
sentence there, with the line below it.

**"Another" fails,** whatever the start file said, and shows the record's last three lines. Nobody knows then that memory was the reason.

**The loader's line on the program's file is no ending.** The loader goes on after it, and the system's own last word names the place.

**A limit.** For the kernel's two endings it still doesn't compare the figures with the record's. The rows of `alpha-qa` do.

`docs/toolchain/QEMU_BUILD.md` names the three endings now, in the sentence on what is compared before the pinned QEMU moves.
