# EDK2's data in the package (TASKS item 389)

`edk2-i386-vars.fd` is QEMU 11.1.3's empty template for the variables of its UEFI firmware for x86-64. It is a formatted variable store, made by the build of EDK2 (TianoCore) that QEMU 11.1.3 ships, and it holds no variable. The package carries it as `firmware-variables/528k.fd` and copies it into `run/` for a start whose QEMU has no template of its own, as QEMU 11.2 has none. The firmware does not start from an erased store, so the package carries this formatted one (TASKS item 389, choice 2b).

- **Bytes:** 540,672, SHA-256 `5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e`. 126 of them are not 0xFF, in 6 runs. Every other byte is 0xFF.
- **Where it came from:** QEMU 11.1.3's `share/qemu/edk2-i386-vars.fd`, as Homebrew's `qemu` 11.1.3 installs it on the development Mac, copied on 2026-12-19. Nothing was downloaded. QEMU's release has it as `pc-bios/edk2-i386-vars.fd.bz2` and unpacks it when it installs.
- **Checked twice:** CI's build of the pinned QEMU 11.1.3, from QEMU's release archive, makes the same file. `.github/ci/install-qemu.sh` compares the two byte for byte and stops on any difference. alpha-package's host test pins this file's SHA-256.
- **Licence:** BSD-2-Clause-Patent, in `LICENSE` beside it: edk2's and OvmfPkg's `License.txt`, each word for word, from QEMU 11.1.3's own `share/qemu/edk2-licenses.txt`. The package's `THIRD-PARTY.txt` carries the same text.
- **EDK2 commit:** not known. QEMU 11.1.3's file says which EDK2 it was built from only in QEMU's repository, which was not read.
- **Recorded in:** `docs/engineering/FIRMWARE_INVENTORY.md`, and alpha-package's provenance entry for TASKS item 389.
