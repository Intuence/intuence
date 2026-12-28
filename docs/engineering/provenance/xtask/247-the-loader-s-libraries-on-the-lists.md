# TASKS item 247: the Loader Service's two libraries and their fuzz target join xtask's lists

- **Files:** `src/main.rs`: `intuence-loader-outcome` and `intuence-loader-plan` in `FREESTANDING_LIBS`. `src/fuzz.rs`: the target `loader_plan`, and the example `seeds_programs` in its head. `src/merge_rule/shapes.rs`: `loader_plan` in the list of the job `fuzz`.
- **Authoring agent or contributor:** a Claude Code session (Claude Opus 5.6), 2026-12-26.
- **Applicable specifications:** none.
- **Architecture decision:** none new: a library for programs stands in `FREESTANDING_LIBS`, and a fuzz target in the lists that CI's job `fuzz` is held against.
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged.
- **Code review:** the coordinating session's, one AI review, by reading: every changed line. No person has reviewed it.
- **Licensing status:** unchanged.
- **Test evidence:** one turn on a Mac, 2026-12-27, 01:29Z to 01:33Z: xtask's 1,508 host tests and its Clippy passed, and ten of its gates.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none.

## Narrative

**Two libraries.** The Loader Service will link both, so `cargo xtask check` treats them as it treats `intuence-keys`: their tests on the host, Clippy for the host and for both freestanding targets, and the no-panic check on each library's own object file. That check doesn't see a generic function, which stands in no object of the library. The planner has two, `Plan::draw_image` and `Plan::draw_stack`. The first commit's own turn looked at them through a small caller that is not committed, and found no call that could panic.

**One fuzz target.** `loader_plan` takes up to 64 KiB. It joins the job `fuzz` in CI by one line, and xtask's own tests hold that job's list against `src/fuzz.rs`.

**What ran** in that turn, with Rust 1.100.1: all of xtask's tests, of which three more run only when they are asked for; its Clippy; and the gates for provenance, requirements, `unsafe`, names, documents, host tools, Kani, the merge rule, doctests and dependencies (`cargo deny`). `cargo xtask check` as a whole didn't run in it.
