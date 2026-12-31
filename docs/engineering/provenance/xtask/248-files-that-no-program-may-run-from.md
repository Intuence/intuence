# TASKS item 248: four more boots with a program file that is refused, and what the kernel's own boot has to say

- **Files:** `src/first_program.rs`, `src/ring3.rs`, `src/ring3/loader.rs`, `src/boot_scenarios.rs`, `src/listed_names.rs`, and the crate's main file, where `boot-test` takes one scenario more.
- **Authoring agent or contributor:** lane A, a Claude Code session (Claude Opus 5.6), 2026-12-30; the lines of the main file are the coordinating session's, also an AI session.
- **Applicable specifications:** `docs/spec/VNBF.md` §4 and §8.3; `docs/spec/VNBF-manifest-keys.md`, for the declared processor features; RFC 8032 §5.1.7 and FIPS 204, for which bit of a signature can be changed without making its form wrong.
- **Architecture decision:** ADR-0005 Amendment 13, K5 with its note of 2026-12-30, and K6; ADR-0002 Amendment 8, F2; ADR-0013, the row "Program from its file".
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session, an AI session, read the change, 2026-12-30. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** 2026-12-30, on a Mac: xtask's 1,589 host tests passed, and two planted faults were caught there. `boot-test` passed its 29 scenarios in QEMU, with an emulated processor, and five more planted faults were caught by a start or right before one.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Three files with a wrong signature,** each a boot of its own. The boot loader refuses each in words that only this fault gives:

- **Only the Ed25519 half is wrong.** One bit of the signature is changed, at a place where the half keeps its form, so only the equation fails.
- **Only the ML-DSA half is wrong.** One bit is changed again so that only the last comparison fails. The loader checks this half after the other one, so its words also say that the Ed25519 half was right.
- **Both halves are right, by a key that the loader doesn't have.** This key signs with the system's random numbers, because the fixed bytes are for the two test keys alone. A host that gives none can't run this boot, and the message says what they were for.

**One file that declares a processor feature.** The first signed program declares none, and the Loader Service refuses one that does. An ordinary kernel would call such a file another program and never come to the feature. So the build makes a kernel for this boot alone: it writes the block of that program over the good one's in the linked kernel, and no other byte changes. Before that it asks the service's own planner, which has to refuse the program for the feature. If the planner takes it, or gives another reason, no machine starts, since the boot would show nothing.

**The kernel's own boot has four lines more to say,** in their order: the end of each of the three runs with a file that has one thing wrong, with its counts of pages, and that all of it is gone. The kernel's entry for this item says what the three are.

**The names gate lists a second file** that may make an image with a list of hashes of its own: `framekernel/src/first_file/run/refused.rs`, "in no tester's kernel". It passes on the image's own root and changes one hash. If that call ever passes another root, it goes to the Chief Security Architect's session again. The comment beside the entry says so.

**What ran** on 2026-12-30, with Rust 1.100.1 and QEMU 11.2.0:

- **The host tests:** xtask's 1,589 passed. Three more run only when they are asked for. Two planted faults were each caught by the one test that was forecast: a bit changed in the first of two places that are the same, and a kernel that isn't looked at again after the other block was written into it.
- **`boot-test`:** 29 of 29 scenarios, the four new ones among them, in 417 s.
- **Three faults in the verifier's checks,** each in the boot for its file. Without the Ed25519 half, and without the ML-DSA half, the program was verified, and the boot failed there. With any key's number taken as known, a second check of the verifier still refused the file, in other words, and the boot failed for want of the right ones.
- **A planner that takes any feature:** the build ended with "the planner takes a program that needs a processor feature", before any machine. With the build's own question taken out as well, the program ran to its end, and the boot failed for want of the refusal.
