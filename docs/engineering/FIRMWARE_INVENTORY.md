# Firmware inventory

Every firmware file, and every firmware data file, that the repository or a package carries and that this project did not write (CLAUDE.md §38 and §47): what it is, its version, where it came from, its SHA-256, its licence, the date it was taken, and the TASKS item that took it. The firmware a person's QEMU brings with it is QEMU's, not ours, and is not listed. The first row came with TASKS item 389 (the Founder session's word, owner item 441).

| File in the repository | In the package as | What it is | Version | Source | SHA-256 | Licence | Taken | TASKS item |
|---|---|---|---|---|---|---|---|---|
| `developer-tools/alpha-package/edk2/edk2-i386-vars.fd` (540,672 bytes) | `firmware-variables/528k.fd` | QEMU's empty template for the variables of its UEFI firmware for x86-64: a formatted variable store that EDK2's build made, holding no variable | QEMU 11.1.3's; EDK2 commit: not known | Homebrew's `qemu` 11.1.3, `share/qemu/edk2-i386-vars.fd`, on the development Mac; the same bytes as CI's build of QEMU 11.1.3 from QEMU's release archive, last compared on 2026-12-22 (`developer-tools/alpha-package/edk2/NOTICE.md`) | `5d2ac383371b408398accee7ec27c8c09ea5b74a0de0ceea6513388b15be5d1e` | BSD-2-Clause-Patent (`developer-tools/alpha-package/edk2/LICENSE`) | 2026-12-19 | 389 |

**For a later row:**
- A file is taken only from a source whose terms allow it to be redistributed.
- Its licence is carried beside it, and its notice goes into the package's `THIRD-PARTY.txt` where the package carries it.
- A source that is not known is written as "not known", never guessed.
