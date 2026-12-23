# TASKS item 424: the words between the figures of the two lines on too little memory are named

- **Files:** `src/bootproof.rs`: two public constants beside `TOO_LITTLE_MEMORY`, and nothing else.
  - `TOO_LITTLE_AT_MOST`: the words of a system that stops before it knows what it had for its checks.
  - `TOO_LITTLE_FREE`: the words of the line that the kernel already writes as its checks begin.
- **Authoring agent or contributor:** lane C2 (Claude Opus 5.6), 2026-12-23. The words of the first are of TASKS item 424, whose kernel part is lane A's.
- **Applicable specifications:** none.
- **Architecture decision:** none. Lane C2's plan of Alpha 2's start files (`t424-alpha2-start-files-plan-v2.md`, `e93df1c6…`), which the Founder session accepted under owner item 440.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:** on the development Mac, Rust 1.100.1, 2026-12-23: `cargo clippy` for the kernel's library and tests on the host, with no warning (main log `c85975f7…`). xtask's test `the_words_on_memory_are_the_kernel_s_and_the_loader_s`, in a later commit of the same pull request, holds that both start files have these words and that the kernel writes the second.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Why they are here.** Both start files read these lines and tell a tester what they say. Until now the words stood in the start files with nothing that tied them to the kernel. A changed word in the kernel would have left a tester without the right rows, and no test would have failed.

**Limits:**
- **No kernel writes the first line yet.** That comes with lane A's part of TASKS item 424. Until then a system that stops so early names another reason, and the start files say that one.
- The kernel's own function still has the second line's words written out. The test compares them with the constant.
- No code of the kernel uses either constant in this commit. The lines below them stand eight lines further down, and a fault's place names its line, so the kernel's image can still differ. The images before and after were not compared, and no machine was started for this commit alone.
