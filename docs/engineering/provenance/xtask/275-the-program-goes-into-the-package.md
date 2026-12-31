# TASKS item 275: the signed program goes into the testers' package

- **Files:** `src/package.rs`, `src/first_program.rs`, `src/alpha.rs`, `src/package_test.rs`, `src/empty_checks.rs`, `src/ring3.rs`, `src/ring3/loader.rs`, `src/toolchain.rs`, `src/reproducible.rs`, `src/listed_names.rs`, `src/documents.rs`, `src/merge_rule/macs.rs` and the crate's main file; `.github/workflows/package.yml`; the tables `src/kernel_stops.tsv`, `src/kernel_stops_sites.tsv` and `src/kernel_stops_digests.tsv`.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30; the lines of the main file are the coordinating session's, also an AI session.
- **Applicable specifications:** `docs/spec/VNBF.md` §7.1 and §8.3.
- **Architecture decision:** the plan of TASKS items 275 and 248, accepted by the Founder session on 2026-12-30 (owner items 440 and 615), with the Chief Security Architect's conditions; ADR-0013, the row "Program from its file" and Amendment 6, N1 and N4.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** 2026-12-30, on a Mac: xtask's 1,592 host tests passed, and eleven planted faults were caught there. `boot-alpha` and `package-test` passed in QEMU, with an emulated processor. Four more planted faults were caught, two by the build of the package and two by its start.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**The package has the very file that every boot medium has,** byte for byte: `EFI/INTUENCE/FIRST.PROGRAM`, 47,921 bytes. It is a file like any other of the package, with its own line and SHA-256 in `MANIFEST.txt`. The build holds the package's kernel to that file: the kernel's Loader Service has to know this very program.

**It is signed with fixed bytes, for the test keys only.** So the same program gets the same signature each time, and a host that gives no random numbers can build the package. The library that signs has the one place where that is decided, and its entry for this item says what keeps those bytes from every other key. The package's kernel was signed with fixed bytes before, by a few lines of `src/package.rs`, which are gone.

**What the build does on the host that it didn't do before.** It signs one file more for the package. It also signs the program for the Loader Service's planner when it builds the package's kernel, as it did for our own kernels.

- **On Linux and macOS** the bytes are meant to be the same, and GitHub's jobs compare them. *(2026-12-31: shown for the package with the program in it. GitHub's jobs on Linux and macOS made the same file, and Windows made another, in run 52869103496.)*
- **On Windows** nothing asks for random numbers any more to build a kernel or the package. Windows' own build differs from the others in its bytes, for the two reasons in TASKS item 294 (owner item 517), and nobody is given a package built there.
- It reads no device for that, and it starts no other program.

**The switch for a kernel without a Loader Service is gone.** Until this item one function said which kernel carried the service, and the build signed the program only for those. Every kernel carries it now. What the build says of the program has three ends: the planner's own figures, the signature that failed, or the planner's refusal, and each of the last two ends the build.

**The package's kernel makes one run,** and the build holds it to that. It looks in the finished image for the words of each run that only our own boots make, the second one and the three with a wrong file. The package's kernel may have none of them, and our own has to have all of them (`src/reproducible.rs`). One search does both, so the look at our own kernel shows that it would find them in the other.

**The names gate's reason for the check "sealed image"** (`src/listed_names.rs`) says now which three images it makes. It said four. The rule itself is the same.

**What a start of the package has to say.** It asks for the lines of the one run, and for all eleven lines that the check "sealed image" writes when it had an image. The line of that check when it had none is a failure as soon as it is said, with whatever version of QEMU. With a version that the package isn't tested with, the single lines aren't asked for, as before, and the result says so. A new test, `a_start_without_one_of_sealed_image_s_lines_is_refused`, leaves out each of the eleven in turn, for the emulated processor and for KVM. Under KVM two lines on the I/O APIC end as failed and are expected, and the test also holds that they are let through only exactly as they are.

**Each machine's list of checks with nothing to test** loses the two checks on the program for `boot-alpha` and for the package. A machine whose kernel has no Loader Service stays in the test of those lists, though no build makes one.

**CI's jobs for the package** (`package.yml`): the macOS job runs all tests of the library that signs, on another processor and with that system's random numbers. The Windows job runs the test that gives the loader's verifier many signatures. No new workflow, trigger or right.

**Older tests that changed or went,** each with what holds its subject now:

- `a_kernel_with_the_service_is_refused_without_a_signed_program` asks for all three ends, as before.
- `only_a_kernel_with_the_loader_service_has_the_program_signed` is `each_build_gets_the_flags_on_this_list_and_no_other` now. It compares its list with the file's own functions, word for word as before, and each row has every flag of the loader and of the kernel, written by hand.
- `a_kernel_without_the_service_is_built_where_nothing_can_be_signed` is gone. Its point is held by `the_fixed_bytes_need_nothing_of_the_system`, in the library that signs. It covers a source that is a file.
- `a_flag_with_a_longer_name_or_for_another_target_is_not_the_alphas` is gone with its subject: nothing looks for that flag any more.
- `the_package_s_start_asks_for_no_program` is `the_package_s_start_asks_for_its_program` now. The same lines are asked for in the same places, where they were refused before.
- `a_kernel_without_a_service_says_so_in_the_same_place` is `the_packages_kernel_says_one_run_in_the_same_place` now. It puts the same question to the package's kernel, which has six lines to say in place of one, and fails at a word of each run that this kernel doesn't have.
- `a_medium_without_a_program_is_said_to_be_one_once` is gone with its subject, the check of a package without a program. The package's start is held to what every other start is held to. A boot without the file is still one of `boot-test`'s.
- `each_reason_of_the_record_is_held_against_the_list_s`, of TASKS item 430, has two machines more: the package without a program, and the package without a Loader Service. So it still turns the reasons of the same 15 checks, which it names by hand.

**The kernel stops' tables** follow the kernel. Where the change adds or takes away a caller that a row's reason names, the row has new words. `cargo xtask kernel-stops` held both kernels against them on 2026-12-30.

**What it costs.** The package's kernel grew from 3,082,368 to 3,160,216 bytes before it is signed, by the Loader Service and the check that runs it. The ZIP file of the development package that ran on 2026-12-30 has 20,941,496 bytes.

**What ran** on 2026-12-30, on a Mac with Rust 1.100.1. The starts were in QEMU 11.2.0, the version that the package is tested with, with an emulated processor.

- **The host tests:** xtask's 1,592 passed, and three more run only when they are asked for.
- **Eleven planted faults,** each caught by the test that was forecast for it: the line that "sealed image" had no image is no failure; a wrong list for the package, and one for `boot-alpha`; the lines of "sealed image" not asked for, all of them and one; a failed signature, and a refusal of the planner, that don't end the build; a build without its flag, one with the flag of the alpha's kernel, and a build that isn't on the list; and the two machines taken out of the test of the record's reasons.
- **One planted fault more,** which this entry had left out until 2026-12-31: the program's key signs with random bytes again. It ran in a turn of its own on 2026-12-30, and `the_key_signs_with_the_same_bytes_each_time` caught it. So xtask's host tests caught twelve.
- **`boot-alpha`:** its seven boots passed.
- **`package-test`:** passed, with the program in the package. No start was held to less.
- **Two packages that a start has to refuse:** one without the program's file, and one with a bit of its signature changed. Each start failed first at the line that "sealed image" had no image, and the record has the boot loader's reason: the file is absent, or its Ed25519 signature doesn't verify.
- **Two kernels that the build has to refuse:** with our own second run built into the package's kernel, and with the three wrong files. The build ended with the words that it had found, one for the second run and all three for the files.

**What is not shown when this is written:** the package's build on Windows with the program in it, and the same bytes on Linux and macOS. GitHub's jobs for the package show both. *(2026-12-31: shown for the package with the program in it. GitHub's jobs on Linux and macOS made the same file, and Windows made another, in run 52869103496.)*
