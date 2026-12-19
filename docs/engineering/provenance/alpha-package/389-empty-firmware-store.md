# TASKS item 389: a QEMU with no template for the firmware's variables starts from the package's store, QEMU 11.1.3's own template

- **Files:**
  - `developer-tools/alpha-package/edk2/`: `edk2-i386-vars.fd` (EDK2's data, QEMU 11.1.3's own file), `LICENSE` and `NOTICE.md`.
  - `src/contents.rs`: `FIRMWARE_VARIABLES_FROM`, `EMPTY_STORES`, `empty_store`, `STORE`, `STORE_SHA256`, `store`, `empty_store_bytes`, the store in `files`, and three tests.
  - `src/launcher.rs`: `FIRMWARE_LAYOUT`, `store_size`, `QEMUS_FIRMWARE` made public, four placeholders and their writers, and two tests.
  - `src/notices.rs`: EDK2's notice, the HCI Architect's opening, and a test.
  - `src/start.sh` and `src/start.cmd`: the firmware's lists, the template or the store, the refusal, and `run/firmware-variables-from.txt`.
  - `src/START-HERE.txt`: one sentence.
  - `tests/start_script.rs`: three tests, and the template's line in another.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-19.
- **Applicable specifications:** EDK2's `OvmfPkg/README`, "OVMF Flash Layout" (blob `1dbcaad1`, the same at QEMU 11.2.0's EDK2 submodule `2970e569`), for the 4 MB layout's sizes alone. The words are the HCI Architect session's, accepted by the Founder session: the store's name (`t389-store-names-27.md`, `bcbf1a3d…`), the refusal (`t389-2b-size-refusal-2.md`, `1c19bf89…`) and `THIRD-PARTY.txt`'s opening (`t389-third-party-opening.md`, `08581dec…`).
- **Architecture decision:** none; TASKS item 389, on lane C's plans `t389-plan-lane-c.md` (`d3bef08b…`) and, for choice 2b, `t389-2b-plan-lane-c.md` (`603871ed…`) with its revision (`be9e970b…`), accepted by the Founder session on 2026-12-19 under owner items 440 and 441.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** the crate stays MIT OR Apache-2.0. It now carries one file of third-party data, `edk2/edk2-i386-vars.fd`, EDK2's, under BSD-2-Clause-Patent, with its licence in `edk2/LICENSE` and, in the package, in `THIRD-PARTY.txt`.
- **Test evidence:** landed in PR 533, merge `6da68182` (2026-12-19), whose run is in TASKS item 389's entry: on the development Mac, lane C's `turn389h` and `turn389j` (QEMU 11.1.3), with alpha-package's 90 tests and controls K1 to K4 each caught through `start.sh`; on CI, the package's run on four hosts, `start.cmd`'s store starts included on the Windows job, and control PR 534's arms A and B, where QEMU 11.2.0 started from the package's own store by the start file's rule. Control KW, `start.cmd` without its store branch, was caught on draft CONTROL PR 537: CI's Windows package job failed in the store's starts, and `launcher::tests::both_start_files_take_the_one_store_and_refuse_every_other_length` failed. A remaining limitation: QEMU 11.2.0 on CI's macOS job is read once its Homebrew gives it.
- **Known external firmware/data dependencies:** QEMU's own UEFI firmware, as before. And, carried: `edk2/edk2-i386-vars.fd`, QEMU 11.1.3's empty template for its x86-64 firmware's variables, version QEMU 11.1.3's (EDK2 commit: not known), from Homebrew's `qemu` 11.1.3 on the development Mac and the same bytes as CI's build of the pinned QEMU 11.1.3, SHA-256 `5d2ac383…`, BSD-2-Clause-Patent, taken 2026-12-19 (`docs/engineering/FIRMWARE_INVENTORY.md`).
- **Open-source references consulted (§3):** no code was read or taken; `docs/research/2026-12-19-qemu-11-2-firmware.md` has the facts. Three were read:
  - EDK2's `OvmfPkg/README` (BSD-2-Clause-Patent), blob `1dbcaad1`, read 2026-12-19. It is a document, read for the flash layouts' sizes, which no specification gives.
  - QEMU's `pc-bios/meson.build`, `pc-bios/descriptors/60-edk2-x86_64.json` and `roms/edk2-build.config` (GPL-2.0-or-later), at `v11.1.3` and `v11.2.0`, read 2026-12-19, for which firmware files QEMU installs and names.
  - QEMU 11.1.3's installed `share/qemu/edk2-licenses.txt`, read 2026-12-19, for the licence the package carries: its lines 2–52 and 599–649, edk2's and OvmfPkg's `License.txt`, copied word for word; nothing of its other licences.

## Narrative

QEMU 11.2 no longer installs `edk2-i386-vars.fd`, the template for the firmware's variables that its list of x86-64 firmware still names. The start files needed it, so a tester whose Homebrew gave QEMU 11.2 could not start the package.

**The first design** gave such a QEMU an erased store of the code's layout, every byte 0xFF, on the premise that the firmware formats it at its first start. That premise was shown false, on five firmwares, under KVM and the software processor. On an erased store the firmware wrote a 72-byte header, then no variable store and no output, and the start did not end.

**So the package carries a formatted store (choice 2b): QEMU 11.1.3's own empty template**, EDK2's data, byte for byte, under its licence. This reverses the first plan's "no EDK2 bytes". It is compiled in from `edk2/edk2-i386-vars.fd` and named `firmware-variables/528k.fd` in the package. Its SHA-256 is pinned by a host test. CI's build of the pinned QEMU compares its own file with it byte for byte, and package-test checks it again after its starts.

**Where QEMU has a template,** the start files take it, as before. **Where it has none,** they copy the package's store, for a code file of 3,653,632 bytes, the 4 MB layout's. Every other length, the 1 and 2 MB layouts included, meets one refusal in the HCI Architect's words. The store is copied into `run/` afresh for each start, and never written to. Which was copied is said in `run/firmware-variables-from.txt`, by its name and never its path, which can hold the person's own name: `QEMU's own template, ` and its file's name, or the store's name in the package.

**`THIRD-PARTY.txt`** now says what is and is not in the package, in the HCI Architect's words, and carries EDK2's notice last. It says the store "is" QEMU 11.1.3's `edk2-i386-vars.fd`, which is true while the SHA-256 pin holds; if the pin ever changes to bytes of our own making, the sentence becomes "made from".

**A stated limit:** `run/qemu-said.txt` holds what QEMU writes to its error output. In a normal start that is a few lines of QEMU's own about the guest's IOMMU faults, which the kernel's IOMMU proofs cause on purpose, and the line about the signal that ended it; arm B of the control had six, 523 bytes, with no path of the computer's. Where QEMU fails, its words can name the firmware code's absolute path, which can be in a person's home. Two further steps are folded into TASKS item 390's plan: giving QEMU a copy of the code in `run/`, and showing a home folder as `~` in QEMU's words. Until then `START-HERE.txt` asks the person to look for their user name in what they attach; those words come in lane C's second pull request.
