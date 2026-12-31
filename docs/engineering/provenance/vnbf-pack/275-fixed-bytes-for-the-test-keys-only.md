# TASKS items 275 and 248: fixed bytes in a signature, for the test keys only

- **Files:** `src/sign.rs`, `src/tests/sign.rs`, `src/tests/loader.rs`, and a comment in `Cargo.toml`.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30.
- **Applicable specifications:** FIPS 204, for the 32 bytes that an ML-DSA signature takes from whoever asks for it.
- **Architecture decision:** ADR-0001's suite and ADR-0002 Amendment 8, F2, both unchanged; the plan of TASKS items 275 and 248, accepted by the Founder session on 2026-12-30 (owner items 440 and 615), with the Chief Security Architect's five conditions.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. The Chief Security Architect's session, also an AI session, read its plan and set five conditions, and has read none of its code. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** 2026-12-30, on a Mac: five new host tests passed with the crate's others, 173 in all, and twelve planted faults were caught there.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why.** An ML-DSA signature takes 32 bytes from whoever asks for it. For every other key, the project's signing commands take them from the system's random numbers. So the same program would get another signature in each build, and a host that gives no random numbers couldn't build the package. For the two test keys in `boot/uefi/trust` the build can use fixed bytes in their place. The package's kernel was signed with fixed bytes before, by a small part of the build tool. That part is gone, and there is one place now, in this library.

**What keeps the fixed bytes from any other key:**

- **The signing step itself refuses.** Before anything is signed, it compares both public halves of the key with the ones of the two test keys. It goes by no name, role or option.
- **Nothing leads there by accident.** A missing source of random numbers is an error, for the two test keys as for any other.
- **No command can ask for them.** They are behind the crate's feature for the test keys, which no command has.
- **Another test key joins the two only by a reviewed change of its own.**

It takes nothing from the two keys, because anyone can work out their private halves. The fixed bytes aren't zeros, which would look like a source that filled nothing. Such a source is still refused.

**The tests, and what each shows:**

- **`the_fixed_bytes_are_for_the_two_test_keys_alone`:** each of the two gives the same file twice, and the loader's check takes it. Another test key is refused, and so is a key with one half of a test key and another half.
- **`a_failing_source_never_leads_to_the_fixed_bytes`:** a source that fails, and one that fills nothing, for both test keys and for a third key. The answer is an error each time.
- **`the_fixed_bytes_need_nothing_of_the_system`:** both test keys sign in a process that can't open a file any more. It covers a source that is a file.
- **`the_verifier_takes_many_signatures_of_one_content_and_none_with_a_changed_bit`:** 64 signatures by each key with 64 different byte strings, each taken by the loader's verifier, and each refused with one bit changed, in either half. In the boots the two keys always sign with the same bytes, so a verifier that is wrong for some signatures alone would show here.
- **`the_kernels_bytes_do_not_depend_on_the_programs_signature`:** two signatures with the system's random numbers and one with the fixed bytes give three files, and the Loader Service is told the same from each. It is the one host test that signs as a real key will.

**Where they run.** CI ran this crate's tests on Linux alone. GitHub's macOS job for the package now runs all of the library's, and its Windows job runs the verifier's test. The crate's command line and `tests/rustc_kernel.rs` compiled on Unix alone before this item too. Whether `tests/rustc_program.rs` and `tests/rustc_corelib.rs` compile on Windows is not shown.

**Nothing calls `check_no_service` any more.** It refused a kernel that holds the block of a Loader Service, for a kernel that carries none. Every kernel carries one since this item. The function and its one test go with the next change of this library.

**What ran** on 2026-12-30, on a Mac with Rust 1.100.1:

- **The host tests:** the crate's 173 passed. The library's own took 1.24 s with four of the five new ones, and 0.89 s on `main` before this item.
- **Eleven planted faults** ran together, each caught by the test that was forecast for it: the refusal left out; one half compared and not the other, once each way; one half of each test key taken; a failing source that falls back to the fixed bytes, for every key and for the two alone; a verifier that leaves out one half, once each way; a verifier that refuses about one good signature in sixteen; and two with which what the service is told depends on the program's signature, once in the program's digest and once in a place of `system.core`.
- **The twelfth** is a signing step that asks the system for random bytes and throws them away. `the_fixed_bytes_need_nothing_of_the_system` alone caught it.
- **One of them turns another test red each time:** the verifier that refuses one signature in sixteen, since other tests sign with changing bytes. The test that has to catch it caught it each time.

**What is not shown when this is written:** the new steps in GitHub's jobs. *(2026-12-31: shown. In run 52869103496 the macOS job passed all 158 tests of the library, and the Windows job the verifier's test.)*

**TASKS item 248** landed in the same commit. It changes nothing of its own in this crate, so this entry answers for both items.
