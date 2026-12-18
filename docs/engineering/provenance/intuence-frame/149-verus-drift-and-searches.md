# TASKS item 149: Verus's drift test, and the bitmap's searches in the form Verus accepts

- **Files:** `framekernel/frame/src/frames.rs`: `is_free`'s `matches!`, `allocate_run`'s restart loop and `free_run`'s two checking loops (D1). `src/lib.rs`: the drift test's module line, under `cfg(test)`. `src/verus_drift.rs`, new, under `cfg(test)`: the drift test, its controls, and div_ceil's host test.
- **Authoring agent or contributor:** lane B (Claude Opus 5.5), 2026-12-17.
- **Applicable specifications:** none of hardware. Verus 0.2026.12.13.c2ee748's guide and vstd's documentation, read on 2026-12-17, for what Verus accepts.
- **Architecture decision:** none; TASKS item 149 under owner items 366, 561 and 571 and the Founder session's word (owner item 440): lane B's plan `t149-plan.md` (SHA-256 `a9db74d2…`), its specification `t149-spec.md` (`d557df05…`), and decision D1 of 2026-12-17. The copy, not the real code, carries Verus's proofs, so the crate has no dependency on Verus (CLAUDE.md §5; owner item 571).
- **Source dependencies:** unchanged.
- **Toolchain requirements:** unchanged for the crate (the workspace's pin). Verus, with its own Rust 1.100.1 and Z3 4.16.0, runs on CI's runners only, never in the kernel's build or on the development Mac (owner item 366).
- **Code review:** the coordinating session and the Founder session read the plan, the specification, D1, the report and the evidence; no person has reviewed it.
- **Licensing status:** unchanged (MIT OR Apache-2.0).
- **Test evidence:**
  - at `cf49d23a`, on the development Mac, Rust 1.100.0: the crate's host tests, 493 passed and 1 ignored; Clippy clean with no new `#[allow]`;
  - at `305152f0` (lane B's fourth turn): `cargo xtask kani --harness frames::proofs::allocate_run_hands_out_a_free_aligned_run` passed (414 s, 3.55 GB) with its 3 controls caught, and `cargo xtask kani --harness frames::proofs::free_run_is_all_or_nothing` passed (956 s, 3.77 GB) with its 4 controls caught;
  - at `ade1c837`, the head pull request 501's runs tested, on 2026-12-17: the drift test's 15 tests passed (`cargo test -p intuence-frame --lib verus_drift`), div_ceil's host test among them; **the control:** with the copy renamed, `the_copy_is_the_real_code` failed (exit 101), naming the copy's path; Clippy with `-D warnings` clean;
  - in CI, pull request 501's run 50027528173 at `ade1c837`: `cargo xtask check` passed; Kani's job for `intuence-frame-frames` passed, "16 harnesses verified" and "33 controls, each caught", among them `run-restarts-unaligned` (caught by `frames::proofs::allocate_run_hands_out_a_free_aligned_run`) and `free-run-without-ownership-check` and `free-run-frees-as-it-checks` (each caught by `frames::proofs::free_run_is_all_or_nothing`); Verus's job passed: "The copy: 45 verified, 0 errors … expected 45 verified" and "Passed: the copy, and 22 controls caught."
  - `c132fa25`, the head that lands, differs from `ade1c837` only in one comment of `.github/ci/install-verus.sh` (+2 −1); none of the runs above was repeated for it.
- **Known external firmware/data dependencies:** none.
- **Open-source references consulted (§3):** none. Asterinas's blog post of 2025-02-13 was read for the approach only; no project's source or proofs were read.

## Narrative

TASKS item 149 evaluates Verus on the frame allocator's bitmap operations. Its proofs run on a copy of `frames.rs` in `tests/verus/frames/`, on CI's runners only.

**The drift test** holds that copy to this crate's code on every `cargo test`. It compares, with Verus's own text taken out:
- the eleven compared methods;
- the struct's fields and types;
- the constants;
- `allocatable`'s body;
- the boot-info stubs.

It fails on a method neither compared nor listed. It reruns the search for every writer of the fields `allocatable` reads, so that a planted `self.kept_count += 1` fails it. Its controls each change one thing and must fail. It reads the copy when it runs, not with `include_str!`, so the package's path gate is unchanged (the Founder session's ruling, owner item 440).

**div_ceil's host test** pins the copy's trusted specification of `u64::div_ceil` against the real function: at its edges, and on 100,000 samples.

**D1:** Verus knows nothing of what `is_some_and` and `Range::find` return, so their five sites are written as `matches!` and loops, with the same behaviour:
- the crate's tests and Kani's harnesses of `allocate_run` and `free_run` pass before and after;
- Kani's three controls of those searches are rewritten to the new text, and each is still caught.

The rewrite changes the kernel's code, so the kernel image's hash changes with it.
