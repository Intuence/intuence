# QEMU 11.2 and the firmware's variables (TASKS item 389, 2026-12-19)

Read on 2026-12-19 (UTC) by lane C, through GitHub's API (read only) and public pages. Nothing was downloaded or installed. QEMU's changelog wiki answers an automated reader with a bot check, so it was not read; a person may read it.

## What QEMU 11.2.0 installs, and what it names

- **The tags.** `v11.1.3` is tag object `34105b228c52`, `VERSION` 11.1.3. `v11.2.0` is tag object `107fb7726d3a`, `VERSION` 11.2.0. The release's archive, `qemu-11.2.0.tar.xz`, is on `download.qemu.org`: 183,816,732 bytes, of 2026-12-18 04:20:48 UTC, with its signature.
- **At `v11.1.3`,** `pc-bios/` has `edk2-i386-vars.fd.bz2` (190 bytes). `roms/edk2-build.config`'s 32-bit OVMF build copies `FV/OVMF_VARS.fd` to it (its `cpy2`), and its x86-64 build copies its code alone.
- **At `v11.2.0`,** `pc-bios/` has no variables file for i386 or x86-64; only `aarch64`, `loongarch64` and `riscv64` keep one. The x86-64 build's section of `roms/edk2-build.config` is unchanged, so nothing installs a variables file for x86-64.
- **The commits:** `403337f1e661` ("edk2: drop 32-bit binaries (ia32 and arm)", 2026-09-01) removed the files, and `1f03378bb49f` ("edk2: drop 32-bit build config (ia32 and arm), update aarch64 vars", 2026-09-01) their build and install lines.
- **The list that still names it:** `pc-bios/descriptors/60-edk2-x86_64.json` names `@DATADIR@/edk2-i386-vars.fd` as its `nvram-template` at `v11.2.0`, and at `master` `fed0d8d56bfb` (2026-12-17).
- **Not yet seen:** a QEMU 11.2.0 built and installed. TASKS item 389's control branch builds one from the archive in CI and lists what it installs, and the length of its code file.

## Who has 11.2.0

- **Homebrew:** its `qemu` formula moved to 11.2.0 in commit `2614f8978a` (2026-12-18 05:48 UTC), with bottles in `a4a14374d8` (06:43 UTC). It builds the archive with `./configure` and `make install`, and adds nothing for EDK2. It gives the archive's SHA-256 as `baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5`.
- **CI's macOS package job** installs QEMU with `brew install qemu`. In `main`'s run 50400773987, on 2026-12-18 at 22:22 UTC and again in the coordinating session's rerun, its runner's Homebrew still gave 11.1.4.
- **Windows:** QEMU's page leads to `qemu.weilnetz.de/w64/`. Its newest installer, of 2026-12-18, is one the site labels 12.0.0, built from its own sources that follow QEMU's `master`. It has no 11.2 installer. Whether that installer has a variables file is not known here.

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

## What TASKS item 389 takes from this

**From the README:** only the sizes. The package's empty stores are 0xFF in every byte, the state of erased NOR flash, which QEMU's `pflash` device models. They carry nothing of EDK2's.

**What the boots must show:**
- that the firmware formats such a store at its first start;
- that a store one block short or long does not start (TASKS item 389's controls K1 and K1b).

**Licences:**
- the README is EDK2's, under BSD-2-Clause-Patent;
- QEMU's build files and lists are QEMU's, under GPL-2.0-or-later.

Each was read for the facts above alone, and nothing of either is in the repository.
