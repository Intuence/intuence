# QEMU 11.2 and the firmware's variables (TASKS item 389, 2026-12-19)

Read on 2026-12-19 (UTC) by lane C, through GitHub's API (read only) and public pages. Nothing was downloaded or installed. QEMU's changelog wiki answers an automated reader with a bot check, so it was not read; a person may read it.

## What QEMU 11.2.0 installs, and what it names

- **The tags.** `v11.1.3` is tag object `34105b228c52`, `VERSION` 11.1.3. `v11.2.0` is tag object `107fb7726d3a`, `VERSION` 11.2.0. The release's archive, `qemu-11.2.0.tar.xz`, is on `download.qemu.org`: 183,816,732 bytes, of 2026-12-18 04:20:48 UTC, with its signature.
- **At `v11.1.3`,** `pc-bios/` has `edk2-i386-vars.fd.bz2` (190 bytes). `roms/edk2-build.config`'s 32-bit OVMF build copies `FV/OVMF_VARS.fd` to it (its `cpy2`), and its x86-64 build copies its code alone.
- **At `v11.2.0`,** `pc-bios/` has no variables file for i386 or x86-64; only `aarch64`, `loongarch64` and `riscv64` keep one. The x86-64 build's section of `roms/edk2-build.config` is unchanged, so nothing installs a variables file for x86-64.
- **The commits:** `403337f1e661` ("edk2: drop 32-bit binaries (ia32 and arm)", 2026-09-01) removed the files, and `1f03378bb49f` ("edk2: drop 32-bit build config (ia32 and arm), update aarch64 vars", 2026-09-01) their build and install lines.
- **The list that still names it:** `pc-bios/descriptors/60-edk2-x86_64.json` names `@DATADIR@/edk2-i386-vars.fd` as its `nvram-template` at `v11.2.0`, and at `master` `fed0d8d56bfb` (2026-12-17).
- **Not yet seen:** a QEMU 11.2.0 built and installed. TASKS item 389's control branch builds one from the archive in CI and lists what it installs, and the length of its code file.
  *2026-12-22 (TASKS item 379):* seen. CI's build installs 120 files under `share/qemu`, and none is a variables file for i386 or x86-64 (run 51009692950). Its x86-64 code file has 3,653,632 bytes.

## Who has 11.2.0

- **Homebrew:** its `qemu` formula moved to 11.2.0 in commit `2614f8978a` (2026-12-18 05:48 UTC), with bottles in `a4a14374d8` (06:43 UTC). It builds the archive with `./configure` and `make install`, and adds nothing for EDK2. It gives the archive's SHA-256 as `baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5`.
- **CI's macOS package job** installs QEMU with `brew install qemu`. In `main`'s run 50400773987, on 2026-12-18 at 22:22 UTC and again in the coordinating session's rerun, its runner's Homebrew still gave 11.1.4.
- **Windows:** QEMU's page leads to `qemu.weilnetz.de/w64/`. Its newest installer, of 2026-12-18, is one the site labels 12.0.0, built from its own sources that follow QEMU's `master`. It has no 11.2 installer. Whether that installer has a variables file is not known here.
  *2026-12-22 (TASKS item 379):* the site now has an installer for 11.2.0, `qemu-w64-setup-20261218.exe`. Its page says "2026-12-18 : New QEMU installer (11.2.0).", and `microsoft/winget-pkgs` lists the same address for 11.2.0 with a SHA-256 of its own. On CI it had 199,224,856 bytes, the program said "QEMU emulator version 11.2.0 (v11.2.0-12142-g6a538989ad)", and `package-test` found no firmware template of QEMU's own (run 51050578132).

## The layouts, from EDK2's own document

EDK2's `OvmfPkg/README`, section "OVMF Flash Layout", is the source. Its blob is `1dbcaad1ad9c`, last changed in `863d89f31f00` (2026-02-10), and it is the same blob at QEMU 11.2.0's EDK2 submodule, `2970e5699ba6`.

- OVMF builds a flash of 1, 2 or 4 MB, which sits just below 4 GB.
- Its lowest part is the variables store: the variables, an event log, the fault-tolerant write's work block and its spare blocks. The code is the rest.
- In the 1 and 2 MB images the store is 0x20000 bytes. In the 4 MB image it is 0x84000 bytes.

So, as lengths in bytes:

| Code file | Flash | Store |
|---|---|---|
| 917,504 | 1 MB | 131,072 |
| 1,966,080 | 2 MB | 131,072 |
| 3,653,632 | 4 MB | 540,672 |

**On the development Mac,** Homebrew's QEMU 11.1.3 has `edk2-x86_64-code.fd` of 3,653,632 bytes and `edk2-i386-vars.fd` of 540,672 bytes (`ls -l`): together 4 MB, the third row.

## What TASKS item 389 took from this, and what the boots showed

**The first design** took only the sizes from the README. It gave a QEMU without a template an erased store of the code's layout, 0xFF in every byte, the state of erased NOR flash, which QEMU's `pflash` device models. It rested on the premise that the firmware formats such a store at its first start, which the boots were to show.

**The boots showed it false** (2026-12-19). The firmware wrote a 72-byte firmware-volume header into the erased store, then no variable store, and no output on the serial port, and the start did not end. It failed this way on five firmwares, under KVM and the software processor:
- QEMU 11.1.3's, on the development Mac;
- QEMU 11.1.4's, 11.1.0's, Ubuntu's 8.2.2 `ovmf` and QEMU 11.2.0's, in the control of draft pull request 527 (run 50457868282).

In the same control, QEMU 11.2.0's code with QEMU 11.1.3's template started (arm B).

**So the package carries a formatted store (choice 2b): QEMU 11.1.3's own template, EDK2's data, byte for byte,** with its licence beside it (`developer-tools/alpha-package/edk2/`, `docs/engineering/FIRMWARE_INVENTORY.md`). It is for the 4 MB layout alone, since QEMU's own builds have that code; every other code length is refused.

**What the boots must still show** (TASKS item 389's controls):
- that the erased store, if it ever came back, does not start (K4, the only control a start must stop);
- that the package's store is QEMU 11.1.3's template by its SHA-256 (K1, a control of that pin). A store one block short, 536,576 bytes, started and passed on QEMU 11.1.3's firmware under the software processor (2026-12-19), and package-test's SHA-256 check caught it after the starts. So the size alone is not shown to matter at that end; the pin is what holds the store to the template. A store one block long was not tried, and that control (K1b) was dropped.

**Licences:**
- the README is EDK2's, under BSD-2-Clause-Patent. It was read for the sizes alone, and nothing of it is in the repository;
- QEMU's build files and lists are QEMU's, under GPL-2.0-or-later. They were read for the facts above alone, and nothing of them is in the repository;
- the template and its licence text are EDK2's, under BSD-2-Clause-Patent, carried as `developer-tools/alpha-package/edk2/` says.
