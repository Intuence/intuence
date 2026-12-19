# TASKS item 389: xtask's boots without QEMU's template, and package-test's starts from the package's store

- **Files:**
  - `developer-tools/xtask/src/main.rs`: `Firmware`, `find_firmware` and `stage`, and the help text's lines on `INTUENCE_OVMF_CODE` and `INTUENCE_OVMF_VARS`. Edited with the Edit tool, from windows read through the guarded reader (open span 9982 to 10060, and 466 to 486).
  - `src/settings.rs` (`ovmf`, and the two variables' reading) and `src/settings/tests.rs`.
  - `src/package_test.rs`: `without_template`, `other_code`, `from_an_empty_store`, `carries_a_time`, `verdict_lines`, `behaves_alike`, `named_not_a_path`, `host_marks`, `holds_a_mark`, `copied_from`, `leaves_no_host_path`, `empty_stores`, `starts_from_an_empty_store` and `refuses_a_code_file_of_another_length`, the run's order and sentence, and five tests.
  - `developer-tools/xtask/src/main.rs`, again: `BOOT_FILES`, the boot partition's two files by their folders and names, before `KERNEL_IMAGE`, and `lay_out_boot_partition`'s joins taking them from it, each the same path as before. Edited with the Edit tool, from windows read through the guarded reader at `bf548c7f` (9707 to 9715, and 10066 to 10123).
  - `src/package.rs`: `NETWORK_FILES` and `LICENCES`, the names `build` gives those files, and the names' test with its helpers and its control.
  - Choice 2b: `src/package_test.rs`'s `from_an_empty_store`, `store_name`, `qemus_own_template`, `empty_stores`, `starts_from_an_empty_store`, `store_starts` and `refuses_a_code_file_of_another_length`, and a test's names; and `developer-tools/xtask/src/main.rs`, a third time, in `stage`'s comment and its refusal's words only. Edited with the Edit tool, from the window 10054 to 10086 read through the guarded reader on the coordinating session's word.
- **Authoring agent or contributor:** lane C (Claude Opus 5.5), 2026-12-19.
- **Applicable specifications:** EDK2's `OvmfPkg/README`, "OVMF Flash Layout", through `alpha_package::launcher::FIRMWARE_LAYOUT`.
- **Architecture decision:** none; TASKS item 389, on lane C's plans `t389-plan-lane-c.md` (`d3bef08b…`) and, for choice 2b, `t389-2b-plan-lane-c.md` (`603871ed…`) with its revision (`be9e970b…`), accepted by the Founder session on 2026-12-19 under owner items 440 and 441.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** landed in PR 533, merge `6da68182` (2026-12-19), whose run is in TASKS item 389's entry: on the development Mac, lane C's `turn389h` and `turn389j` (QEMU 11.1.3), with xtask's 1,283 host tests, package-test, one `boot-test` with `INTUENCE_OVMF_CODE` alone, and controls K1 to K4 each caught; on CI, the package's run on four hosts, where on the macOS runner a check not measured in one start was tolerated and named, and control PR 534's arms A and B on QEMU 11.2.0. Owed: control KW, `start.cmd` without its store branch, on CI's Windows job. The comparison of two starts, `came_to` and `alike` in `src/package_test.rs`, as the Founder session narrowed it after PR 533's run on CI's macOS runner (owner item 441), has the host tests `two_starts_are_alike_but_for_a_check_not_measured_in_one` and `every_check_comes_through_the_verdict_s_parse`.
- **Known external firmware/data dependencies:** QEMU's own UEFI firmware, as before; and alpha-package's `edk2/edk2-i386-vars.fd`, QEMU 11.1.3's template, which xtask's boots are given where QEMU has none (alpha-package's entry for this item).
- **Open-source references consulted (§3):** as in alpha-package's entry for this item; nothing more.

## Narrative

**xtask's boots** take QEMU's template where there is one, as before, so every boot of this Mac's and CI's pinned QEMU is staged as it was. Where QEMU has none, as QEMU 11.2 has none, or where `INTUENCE_OVMF_CODE` is set alone, the boot gets a fresh copy of the package's store, QEMU 11.1.3's own template, by the same function the package's store comes from (`contents::empty_store_bytes`), so a boot is never given an erased store. A code file of any length but 3,653,632 bytes is refused, and xtask's comment and refusal say that the package carries a store for one length alone.

**`package-test`** starts the package from its store twice, each judged as every start is. On a QEMU with a template, the start file is changed to set the template aside. Between the two starts, what the first wrote to its copy is left in `run/`, so the second shows that each start copies the store afresh.

The two are compared with each other, and with the start from QEMU's template where there is one. The comparison is by the Founder session's rule:
- the lines that say what the checks came to must be alike, or the test fails, but for a check not measured in one start and passed in the other, which is printed, as information (`alike`, as the Founder session narrowed it under owner item 441);
- the other lines are compared with those that carry a time set aside, by the rule `carries_a_time` states, and their differences are printed, as information.

Which firmware must start from the store was decided before any run: QEMU's own build, whose template is `edk2-i386-vars.fd`, or a QEMU with no template. On another firmware, as Ubuntu's `ovmf`, the starts are reporting only. After the starts, and only then, the store must have QEMU 11.1.3's SHA-256, so that a store changed on purpose is caught by a start that stops, not by the hash alone. Last, a planted firmware code one block longer than the 4 MB layout's must be refused, in the HCI Architect's words, with its length and QEMU's version.

**The package's names.** The ZIP refuses a name over 100 bytes, and every name in it sits under the package's folder, 69 bytes with its `/` for version 0.1.0-dev. The stores' first names came to 101 there, which the third turn's `package-test` found. The test `every_name_in_the_package_fits_the_zip_under_its_folder` now finds such a name on the host. It builds the folder with `contents::name` from the real product name and version, and every name with `contents::files` from the names `build` uses, the boot partition's from `BOOT_FILES` by which the layout writes them, so the test and the package cannot drift apart. Each name goes through `zip::check_name` with no margin, and the test prints the smallest room left. Its control, `today_s_store_names_are_refused`, shows the first names refused.
