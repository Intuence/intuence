# TASKS item 247: the build writes into the Loader Service what it has to know of its program

- **Files:** `src/loader.rs` and `src/tests/loader.rs`, both new; `src/lib.rs`, `src/tests/mod.rs`, `src/tests/sign.rs` and `Cargo.toml`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26 and 2026-12-27.
- **Applicable specifications:** `docs/spec/VNBF.md` §4.1 and §8.3, with errata EX1 and EX3.
- **Architecture decision:** ADR-0005 Amendment 13, K1 with its notes; ADR-0011 Amendment 2, L3.
- **Source dependencies:** `intuence-loader-outcome` and `intuence-loader-plan`; for its tests alone, `framekernel` and `intuence-syscalls`.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session (an AI session) read the plan and every commit; no independent review yet. No person has reviewed it.
- **Licensing status:** unchanged, new code.
- **Test evidence:** 2026-12-28, on a Mac: the 9 new host tests passed with the crate's others, 168 in all, and 11 planted faults were caught.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

The module `loader` is what the build does between the packed image and the service that will start it.

- **`known`** takes the content digest from the image, and for each import slot the entry point from the very `system.core` that the kernel will carry. An image that was packed against another release is refused.
- **`plan`** is the service's own planner over the signed image. A program that the service would refuse is found here, with the figure.
- **`write_into`** puts the block into the description of the linked service. The place has to be there exactly once, in read-only data, with nothing but zeros behind its mark.
- **`check_kernel`** looks at a finished kernel image: the digest stands in it once, inside the one block, and the block is not empty. The gate that builds everything twice calls it for the ordinary kernel's image.
- **`check_no_service`** refuses a kernel image that holds such a block. The build of the alpha's kernel calls it, until its package has a program file (TASKS item 275).
- **`mapped`** says how many mappings and pages of each kind the plan gives the program, in the words of the kernel's own line. A test here holds the two forms of words against each other.

**The block takes the place of the table that `vnbf-pack exe --imports` writes, and nothing reads that table.**

**One test holds two makers of pages against each other.** From one linker output it takes each page as the service fills it and as the kernel fills it for a program that it carries (`framekernel::program::fill_page`), at three pairs of addresses. Both have to be the same bytes. That test is why this crate's tests use the kernel's library.

**What ran** on 2026-12-28, on a Mac with Rust 1.100.1:

- **The host tests:** 168 passed. The 11 planted faults were each caught by the tests that name them.
- **The build's own use of the module,** for the ordinary kernel: `plan` took the medium's program, with 4 parts and 1 page to copy, and `write_into` wrote the block.
- **`check_kernel`,** in the gate that builds everything twice: it passed, and refused a kernel in which the digest stands twice.
- **`check_no_service`:** it refused an alpha's kernel that had been given the service.
- **`mapped`:** its words were the kernel's own line in each start in QEMU that had a program. With one mapping too many in the program, `boot-test` failed on that line.
