# TASKS item 389: a QEMU with no template for the firmware's variables starts from the package's empty store

- **Files:** `developer-tools/alpha-package/src/launcher.rs` (`FIRMWARE_LAYOUTS`, `store_size`, `store_sizes`, three placeholders and their two writers, and two tests), `src/contents.rs` (`FIRMWARE_VARIABLES_FROM`, `EMPTY_STORES`, `empty_store`, `empty_store_bytes`, the stores in `files`, and a test), `src/start.sh` (the firmware's lists, the template or the empty store, and `run/firmware-variables-from.txt`), `src/start.cmd` (the same), and `tests/start_script.rs` (three tests, and the template's line in another)
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-19.
- **Applicable specifications:** EDK2's `OvmfPkg/README`, "OVMF Flash Layout" (blob `1dbcaad1`, the same at QEMU 11.2.0's EDK2 submodule `2970e569`), for the three layouts' sizes alone. The refusal's words and the stores' names are the HCI Architect session's (`t389-firmware-size-words.md`, SHA-256 `69eda4f6…`), accepted by the Founder session.
- **Architecture decision:** none; TASKS item 389, on lane C's plan `t389-plan-lane-c.md` (SHA-256 `d3bef08b…`), accepted by the Founder session on 2026-12-19 under owner item 440, with three additions.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0). The empty stores are this project's data: every byte 0xFF, with nothing of EDK2's.
- **Test evidence:** owed. The turn on the development Mac and the CI runs are recorded here when they have run.
- **Known external firmware/data dependencies:** QEMU's own UEFI firmware, as before. Where QEMU has no template for its variables, the package's empty store of the code file's layout stands in for it.
- **Open-source references consulted (§3):** no code was read or taken; `docs/research/2026-12-19-qemu-11-2-firmware.md` has the facts. Two were read:
  - EDK2's `OvmfPkg/README` (BSD-2-Clause-Patent), blob `1dbcaad1`, read 2026-12-19. It is a document, read for the flash layouts' sizes, which no specification gives.
  - QEMU's `pc-bios/meson.build`, `pc-bios/descriptors/60-edk2-x86_64.json` and `roms/edk2-build.config` (GPL-2.0-or-later), at `v11.1.3` and `v11.2.0`, read 2026-12-19, for which firmware files QEMU installs and names.

## Narrative

QEMU 11.2 no longer installs `edk2-i386-vars.fd`, the template for the firmware's variables that its list of x86-64 firmware still names. The start files needed it, so a tester whose Homebrew gave QEMU 11.2 could not start the package.

**Where QEMU has a template,** the start files take it, as before. **Where it has none,** they copy the package's empty store of the size that the firmware code file's layout has. The size comes from the code file's length, by EDK2's three layouts; a length that none has is refused, never guessed. The stores are copied into `run/` afresh for each start, and never written to. Which was copied is said in `run/firmware-variables-from.txt`, by its name and never its path, which can hold the person's own name: `QEMU's own template, ` and its file's name, or the store's name in the package.

**A stated limit:** `run/qemu-said.txt` holds what QEMU writes to its error output. Where QEMU fails, that can name the firmware code's absolute path, which can be in a person's home; in a normal start the file is empty. Two further steps are folded into TASKS item 390's plan: giving QEMU a copy of the code in `run/`, and showing a home folder as `~` in QEMU's words. Until then `START-HERE.txt` asks the person to look for their user name in what they attach; those words come in lane C's second pull request.
