# TASKS item 389: xtask's boots without QEMU's template, and package-test's starts from the empty store

- **Files:**
  - `developer-tools/xtask/src/main.rs`: `Firmware`, `find_firmware` and `stage`, and the help text's lines on `INTUENCE_OVMF_CODE` and `INTUENCE_OVMF_VARS`. Edited with the Edit tool, from windows read through the guarded reader (open span 9982 to 10060, and 466 to 486).
  - `src/settings.rs` (`ovmf`, and the two variables' reading) and `src/settings/tests.rs`.
  - `src/package_test.rs`: `without_template`, `other_code`, `from_an_empty_store`, `carries_a_time`, `verdict_lines`, `behaves_alike`, `named_not_a_path`, `host_marks`, `holds_a_mark`, `copied_from`, `leaves_no_host_path`, `empty_stores`, `starts_from_an_empty_store` and `refuses_a_code_file_of_another_length`, the run's order and sentence, and five tests.
  - `developer-tools/xtask/src/main.rs`, again: `BOOT_FILES`, the boot partition's two files by their folders and names, before `KERNEL_IMAGE`, and `lay_out_boot_partition`'s joins taking them from it, each the same path as before. Edited with the Edit tool, from windows read through the guarded reader at `bf548c7f` (9707 to 9715, and 10066 to 10123).
  - `src/package.rs`: `NETWORK_FILES` and `LICENCES`, the names `build` gives those files, and the names' test with its helpers and its control.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-19.
- **Applicable specifications:** EDK2's `OvmfPkg/README`, "OVMF Flash Layout", through `alpha_package::launcher::FIRMWARE_LAYOUTS`.
- **Architecture decision:** none; TASKS item 389, on lane C's plan `t389-plan-lane-c.md` (SHA-256 `d3bef08b…`), accepted by the Founder session on 2026-12-19 under owner item 440, with three additions.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** owed. The turn on the development Mac and the CI runs are recorded here when they have run.
- **Known external firmware/data dependencies:** QEMU's own UEFI firmware, as before.
- **Open-source references consulted (§3):** as in alpha-package's entry for this item; nothing more.

## Narrative

**xtask's boots** take QEMU's template where there is one, as before, so every boot of this Mac's and CI's pinned QEMU is staged as it was. Where QEMU has none, as QEMU 11.2 has none, or where `INTUENCE_OVMF_CODE` is set alone, the boot gets a fresh empty store of the code file's layout. A code file of a length that no layout has is refused.

**`package-test`** starts the package from the empty store twice, each judged as every start is. On a QEMU with a template, the start file is changed to set the template aside. Between the two starts, what the first wrote to its copy is left in `run/`, so the second shows that each start copies the store afresh.

The two are compared with each other, and with the start from QEMU's template where there is one. The comparison is by the Founder session's rule:
- the lines that say what the checks came to must be alike, or the test fails;
- the other lines are compared with those that carry a time set aside, by the rule `carries_a_time` states, and their differences are printed, as information.

The package's empty stores must have the SHA-256 they had before. Last, a planted firmware code one block longer than the 4 MB layout's must be refused, in the HCI Architect's words, with its length and QEMU's version.

**The package's names.** The ZIP refuses a name over 100 bytes, and every name in it sits under the package's folder, 69 bytes with its `/` for version 0.1.0-dev. The stores' first names came to 101 there, which the third turn's `package-test` found. The test `every_name_in_the_package_fits_the_zip_under_its_folder` now finds such a name on the host. It builds the folder with `contents::name` from the real product name and version, and every name with `contents::files` from the names `build` uses, the boot partition's from `BOOT_FILES` by which the layout writes them, so the test and the package cannot drift apart. Each name goes through `zip::check_name` with no margin, and the test prints the smallest room left. Its control, `today_s_store_names_are_refused`, shows the first names refused.
